//! Private IFCX CAD snapshot. The index and each component table are
//! individually framed, optionally with a checksummed Zstd stream.
mod ids;
mod values;
use super::{check_uuid, key, order, Error, File, Node, Uuid};
use minicbor::{Decoder, Encoder};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};

pub(super) const MAGIC: &[u8] = b"IFCSLOT\x07";
const RESTART: usize = 128;
const MAX_BYTES: usize = 512 * 1024 * 1024;
type Writer = Encoder<Vec<u8>>;

/// Transport for the experimental index and each CBOR component table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompactCompression {
    None,
    #[cfg(feature = "ifccad-cbor-zstd")]
    Zstd,
}

fn bad(msg: &str) -> Error {
    Error::Compact(msg.into())
}

impl From<minicbor::decode::Error> for Error {
    fn from(e: minicbor::decode::Error) -> Self {
        Error::Compact(e.to_string())
    }
}
impl From<minicbor::encode::Error<std::convert::Infallible>> for Error {
    fn from(e: minicbor::encode::Error<std::convert::Infallible>) -> Self {
        Error::Compact(e.to_string())
    }
}
fn ordinal(i: usize) -> Result<u32, Error> {
    u32::try_from(i).map_err(|_| bad("index exceeds u32"))
}

impl CompactCompression {
    fn frame(self, out: &mut Vec<u8>, raw: Vec<u8>) -> Result<(), Error> {
        let bytes = match self {
            Self::None => raw,
            #[cfg(feature = "ifccad-cbor-zstd")]
            Self::Zstd => crate::ifccad::encode::encode_frame(&raw, 3)
                .map_err(|e| Error::Compact(e.to_string()))?,
        };
        out.extend_from_slice(&ordinal(bytes.len())?.to_le_bytes());
        out.extend(bytes);
        Ok(())
    }
}

struct Frames<'a> {
    input: &'a [u8],
    compression: CompactCompression,
    remaining: usize,
}
impl Frames<'_> {
    fn next(&mut self) -> Result<Vec<u8>, Error> {
        let (size, rest) = self
            .input
            .split_at_checked(4)
            .ok_or_else(|| bad("truncated frame length"))?;
        let n = u32::from_le_bytes(size.try_into().unwrap()) as usize;
        let (frame, tail) = rest
            .split_at_checked(n)
            .ok_or_else(|| bad("truncated frame"))?;
        self.input = tail;
        let bytes = match self.compression {
            CompactCompression::None => frame.to_vec(),
            #[cfg(feature = "ifccad-cbor-zstd")]
            CompactCompression::Zstd => {
                let mut options = crate::ifccad::IfccadCborZstdReadOptions::default();
                options.cbor.limits.max_input_bytes = self.remaining as u64;
                crate::ifccad::read::decode_frame(frame, options)
                    .map_err(|e| Error::Compact(e.to_string()))?
            }
        };
        self.remaining = self
            .remaining
            .checked_sub(bytes.len())
            .ok_or_else(|| bad("snapshot too large"))?;
        Ok(bytes)
    }
}

pub(super) fn encode(file: &File, mode: CompactCompression) -> Result<Vec<u8>, Error> {
    let mut paths = BTreeMap::new();
    let mut ids = Vec::new();
    for (i, node) in file.data.iter().enumerate() {
        paths.insert(node.path.as_str(), ordinal(i)?);
        if !node.path.contains('/') {
            ids.push(check_uuid(&node.path)?);
        }
    }
    let direct = ids.len();
    let mut slot_indices = BTreeMap::new();
    let mut inherits = Vec::new();
    for (i, node) in file.data.iter().enumerate() {
        if let Some(target) = node.inherits.get("block") {
            inherits.push((
                ordinal(i)?,
                *paths
                    .get(target.as_str())
                    .ok_or_else(|| bad("unknown inherited definition"))?,
            ));
        }
    }
    let mut fields = BTreeMap::new();
    let mut tables: Vec<(&str, Vec<&Value>)> = Vec::new();
    let mut records = Writer::new(Vec::new());
    let mut previous = Vec::new();
    for (i, node) in file.data.iter().enumerate() {
        // Each ordered relation occurs exactly once, in its authored order.
        let field = order::field(&node.attributes);
        records.u32(ordinal(node.children.len())?)?;
        let mut last = 0i64;
        let mut edge = |k: &str| -> Result<(), Error> {
            slot_indices.insert(k.to_owned(), ordinal(ids.len() - direct)?);
            ids.push(check_uuid(k)?);
            let path = key(node
                .children
                .get(k)
                .ok_or_else(|| bad("unknown child key"))?)?;
            let dest = i64::from(*paths.get(path).ok_or_else(|| bad("unknown child target"))?);
            records.i64(dest - last)?;
            last = dest;
            Ok(())
        };
        if let Some(name) = field {
            let sequence = node
                .attributes
                .get(name)
                .and_then(Value::as_array)
                .ok_or_else(|| bad("missing order"))?;
            for k in sequence {
                edge(key(k)?)?;
            }
        } else {
            for k in node.children.keys() {
                edge(k)?;
            }
        }
        let count = node.attributes.len() - usize::from(field.is_some());
        records.u32(ordinal(count)?)?;
        if i % RESTART == 0 {
            previous.fill(0);
        }
        for (k, v) in &node.attributes {
            if Some(k.as_str()) == field {
                continue;
            }
            let t = *fields.entry(k.as_str()).or_insert_with(|| {
                previous.push(0i64);
                tables.push((k, Vec::new()));
                tables.len() - 1
            });
            let row = i64::from(ordinal(tables[t].1.len())?);
            records.u32(ordinal(t)?)?.i64(row - previous[t])?;
            previous[t] = row;
            tables[t].1.push(v);
        }
    }
    let (prefixes, stream) = ids::pack(&ids);
    let mut index = Writer::new(Vec::new());
    index
        .bytes(&serde_json::to_vec(&file.header)?)?
        .bytes(&serde_json::to_vec(&file.imports)?)?
        .u32(ordinal(file.data.len())?)?
        .u32(ordinal(direct)?)?
        .u32(ordinal(ids.len() - direct)?)?
        .bytes(&prefixes)?
        .bytes(&stream)?;
    // Sparse path records use node ordinals and authored edge ordinals.
    // Inheritance and overrides do not consume ownership edges.
    for (i, node) in file.data.iter().enumerate() {
        if let Some((root, tail)) = node.path.split_once('/') {
            index
                .u32(ordinal(i)?)?
                .u32(
                    *paths
                        .get(root)
                        .ok_or_else(|| bad("missing override owner"))?,
                )?
                .u32(ordinal(tail.split('/').count())?)?;
            for k in tail.split('/') {
                index.u32(
                    *slot_indices
                        .get(k)
                        .ok_or_else(|| bad("unknown override key"))?,
                )?;
            }
        }
    }
    index.u32(ordinal(inherits.len())?)?;
    for (owner, target) in inherits {
        index.u32(owner)?.u32(target)?;
    }
    for (k, i) in &slot_indices {
        paths.insert(k.as_str(), ordinal(file.data.len() + *i as usize)?);
    }
    index.u32(ordinal(tables.len())?)?;
    for (name, _) in &tables {
        index.str(name)?;
    }
    let mut index = index.into_writer();
    index.extend(records.into_writer());
    let mut out = MAGIC.to_vec();
    out.push(match mode {
        CompactCompression::None => 0,
        #[cfg(feature = "ifccad-cbor-zstd")]
        CompactCompression::Zstd => 1,
    });
    mode.frame(&mut out, index)?;
    for (_, values) in tables {
        let mut e = Writer::new(Vec::new());
        e.array(values.len() as u64)?;
        for v in values {
            values::write(&mut e, v, &paths)?;
        }
        mode.frame(&mut out, e.into_writer())?;
    }
    Ok(out)
}

fn add_delta(prev: &mut i64, delta: i64) -> Result<u32, Error> {
    let v = prev
        .checked_add(delta)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| bad("invalid index difference"))?;
    *prev = i64::from(v);
    Ok(v)
}

// Decode once into the existing logical graph, then run shared CAD validation.
pub(super) fn decode(bytes: &[u8]) -> Result<File, Error> {
    if bytes.len() > MAX_BYTES {
        return Err(bad("snapshot too large"));
    }
    let (&flag, input) = bytes
        .strip_prefix(MAGIC)
        .and_then(|b| b.split_first())
        .ok_or_else(|| bad("invalid snapshot header"))?;
    let compression = match flag {
        0 => CompactCompression::None,
        #[cfg(feature = "ifccad-cbor-zstd")]
        1 => CompactCompression::Zstd,
        _ => return Err(bad("unsupported snapshot compression")),
    };
    let mut frames = Frames {
        input,
        compression,
        remaining: MAX_BYTES,
    };
    let raw = frames.next()?;
    let mut d = Decoder::new(&raw);
    let header = serde_json::from_slice(d.bytes()?)?;
    let imports = serde_json::from_slice(d.bytes()?)?;
    let count = d.u32()? as usize;
    if count == 0 || count > raw.len() / 2 {
        return Err(bad("invalid node count"));
    }
    let direct = d.u32()? as usize;
    let edges = d.u32()? as usize;
    if direct == 0 || direct > count || edges > raw.len() {
        return Err(bad("invalid identity counts"));
    }
    let uuids = ids::unpack(d.bytes()?, d.bytes()?, direct + edges)?;
    let mut slots = uuids[direct..].iter();
    let mut overrides = BTreeMap::new();
    for _ in direct..count {
        let i = d.u32()? as usize;
        let root = d.u32()? as usize;
        let depth = d.u32()?;
        if i >= count || root >= count || !(1..=2).contains(&depth) {
            return Err(bad("invalid override path"));
        }
        let mut tail = String::new();
        for _ in 0..depth {
            let k = uuids[direct..]
                .get(d.u32()? as usize)
                .ok_or_else(|| bad("invalid path slot"))?;
            tail.push('/');
            tail.push_str(&k.to_string());
        }
        if overrides.insert(i, (root, tail)).is_some() {
            return Err(bad("duplicate override record"));
        }
    }
    let mut source = uuids[..direct].iter();
    let mut paths: Vec<_> = (0..count)
        .map(|i| {
            if overrides.contains_key(&i) {
                String::new()
            } else {
                source.next().unwrap().to_string()
            }
        })
        .collect();
    for (&i, (owner, tail)) in &overrides {
        if overrides.contains_key(owner) {
            return Err(bad("indirect override root"));
        }
        paths[i] = format!("{}{tail}", paths[*owner]);
    }
    let mut bases = BTreeMap::new();
    for _ in 0..d.u32()? {
        let owner = d.u32()? as usize;
        let target = d.u32()? as usize;
        if owner >= count || target >= count || bases.insert(owner, target).is_some() {
            return Err(bad("invalid inherits record"));
        }
    }
    let types = d.u32()? as usize;
    let mut names = HashSet::new();
    let mut tables = Vec::new();
    for _ in 0..types {
        let name = d.str()?;
        if name.len() > 1024 || !names.insert(name) || name == order::DRAW {
            return Err(bad("invalid table name"));
        }
        tables.push((name, 0i64, Vec::new()));
    }
    let mut data = Vec::new();
    let mut orders = Vec::new();
    for (i, path) in paths.iter().enumerate() {
        let mut children = Map::new();
        let mut sequence = Vec::new();
        let mut last = 0;
        for _ in 0..d.u32()? {
            let k = slots
                .next()
                .ok_or_else(|| bad("missing child identity"))?
                .to_string();
            let target = add_delta(&mut last, d.i64()?)? as usize;
            let v = paths
                .get(target)
                .ok_or_else(|| bad("invalid target ordinal"))?;
            if children
                .insert(k.clone(), Value::String(v.clone()))
                .is_some()
            {
                return Err(bad("duplicate child key"));
            }
            sequence.push(Value::String(k));
        }
        orders.push(sequence);
        data.push(Node {
            path: path.clone(),
            inherits: bases
                .get(&i)
                .map(|t| BTreeMap::from([("block".to_owned(), paths[*t].clone())]))
                .unwrap_or_default(),
            children,
            attributes: Map::new(),
        });
        if i % RESTART == 0 {
            for (_, prev, _) in &mut tables {
                *prev = 0;
            }
        }
        let n = d.u32()? as usize;
        if n > types {
            return Err(bad("invalid component count"));
        }
        for _ in 0..n {
            let t = d.u32()? as usize;
            let (_, prev, rows) = tables
                .get_mut(t)
                .ok_or_else(|| bad("unknown component type"))?;
            let row = add_delta(prev, d.i64()?)?;
            rows.push((row, i));
        }
    }
    if slots.len() != 0 || d.position() != raw.len() {
        return Err(bad("unused index data"));
    }
    paths.extend(uuids[direct..].iter().map(Uuid::to_string));
    for (name, _, mut rows) in tables {
        let part = frames.next()?;
        let mut d = Decoder::new(&part);
        if rows.is_empty() || d.array()? != Some(rows.len() as u64) {
            return Err(bad("wrong table length"));
        }
        // This revision uses one dense row per contribution. Consume each once.
        rows.sort_unstable();
        for (expected, (row, i)) in rows.into_iter().enumerate() {
            if row as usize != expected {
                return Err(bad("missing or duplicate component row"));
            }
            let value = values::read(&mut d, &paths, 0)?;
            if data[i].attributes.insert(name.to_owned(), value).is_some() {
                return Err(bad("duplicate component"));
            }
        }
        if d.position() != part.len() {
            return Err(bad("trailing table data"));
        }
    }
    if !frames.input.is_empty() {
        return Err(bad("trailing snapshot data"));
    }
    for (node, seq) in data.iter_mut().zip(orders) {
        if let Some(field) = order::field(&node.attributes) {
            node.attributes.insert(field.into(), Value::Array(seq));
        }
    }
    Ok(File {
        header,
        imports,
        schemas: json!({}),
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_bad_component_rows_and_targets() {
        // Minimal index with a single node, one table, and no children.
        let mut index = Writer::new(Vec::new());
        index
            .bytes(b"{}")
            .unwrap()
            .bytes(b"[]")
            .unwrap()
            .u32(1)
            .unwrap()
            .u32(1)
            .unwrap()
            .u32(0)
            .unwrap()
            .bytes(&[7; 12])
            .unwrap()
            .bytes(&[2])
            .unwrap()
            .u32(0)
            .unwrap()
            .u32(1)
            .unwrap()
            .str("a")
            .unwrap();
        let base = index.into_writer();
        let wire = |record: &[u8]| {
            let mut input = MAGIC.to_vec();
            input.push(0);
            let mut raw = base.clone();
            raw.extend(record);
            CompactCompression::None.frame(&mut input, raw).unwrap();
            CompactCompression::None
                .frame(&mut input, vec![0x81, 1])
                .unwrap();
            input
        };
        assert!(decode(&wire(&[0, 1, 0, 0])).is_ok());
        for record in [
            &[0, 1, 0, 1][..],
            &[0, 1, 0, 0x20],
            &[0, 1, 1, 0],
            &[0, 0],
            &[1, 0, 1, 0, 0],
            &[0, 1, 0, 0, 0],
        ] {
            assert!(decode(&wire(record)).is_err());
        }
    }
}
