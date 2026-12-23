//! Adapter for the OpenCadDocument record vocabulary. Only the exchange
//! boundary sees dwg::* attributes and native dictionary edges.
use super::{
    bridge, check_uuid,
    frames::bad,
    issuer::Issuer,
    key,
    preservation::{accepts, GROUP, RECORD},
    week, Error, File, Links, Node, Numbers, Uuid, UuidContext,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};

const LOCAL: &str = "ifccad::preservation::dwg::handle";
const SUBJECT: &str = "nativeSubject";
const DWG: &str = "ifccad::preservation::dwg";
const UNSUPPORTED: &str = "additional IFCX content requires native JSON or CBOR";
const SOURCE: &str = "opencaddocument";
const REVISION: &str = "dwg-records-v1";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct State {
    // Native source key -> independent record and ownership edge.
    records: BTreeMap<String, (Uuid, Uuid)>,
    source: Option<Value>,
    // The source key survives reassignment of an editable native handle.
    origins: BTreeMap<String, String>,
    handles: BTreeMap<String, u64>,
}

impl State {
    pub fn reserved(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.records.values().flat_map(|&(id, slot)| [id, slot])
    }
    pub fn active(&self) -> bool {
        self.source.is_some()
    }
}

fn standalone(path: &str, root: &str) -> bool {
    path.strip_prefix(root).is_some_and(|p| {
        p == "/namedObjects"
            || p.strip_prefix("/record/")
                .is_some_and(|n| n.parse::<u64>().is_ok_and(|v| v > 0 && v.to_string() == n))
    })
}

fn subject(domain: &str) -> Result<(&str, &str), Error> {
    match domain {
        "drawing" | "entity" | "layout" => Ok((domain, domain)),
        "block" => Ok(("blockDefinition", "table")),
        "dimensionStyle" | "tableStyle" | "linePattern" | "layer" => Ok((domain, "table")),
        _ => Err(bad("unsupported preservation subject")),
    }
}

// Aliases are local to the preservation collection. Native providers may
// already use s1. Never silently adopt their namespace.
fn add_source(group: &mut Node, old: &State) -> Result<String, Error> {
    let sources = group.attributes.get_mut(GROUP).unwrap()["sources"]
        .as_array_mut()
        .unwrap();
    let source = if let Some(source) = &old.source {
        source.clone()
    } else {
        let used: HashSet<_> = sources.iter().filter_map(|s| s["id"].as_str()).collect();
        let id = (1..)
            .map(|i| format!("s{i}"))
            .find(|id| !used.contains(id.as_str()))
            .unwrap();
        json!({"id":id,"provider":SOURCE,"providerRevision":REVISION,"origin":"cadDocument"})
    };
    let id = key(&source["id"])?.to_owned();
    sources.push(source);
    Ok(id)
}

// Reuse the pinned DWG declarations for the legacy inline schemas. No second
// field list in Rust that could drift from the shared provider module.
fn declaration(name: &str) -> Result<Value, Error> {
    if matches!(name, "xdata" | "reactors") {
        return Ok(week::DEFINITIONS[format!("{DWG}::{name}")].clone());
    }
    let mut field = week::DEFINITIONS[DWG]["value"]["objectRestrictions"]["values"]
        .get(name)
        .filter(|_| name != "version")
        .cloned()
        .ok_or_else(|| bad(UNSUPPORTED))?;
    field.as_object_mut().unwrap().remove("optional");
    Ok(json!({"value":field}))
}

fn validate_payload(payload: &Value) -> Result<(), Error> {
    let fields = payload
        .as_object()
        .ok_or_else(|| bad("invalid DWG payload"))?;
    let grouped = &week::DEFINITIONS[DWG]["value"]["objectRestrictions"]["values"];
    if payload["version"] != 2
        || !fields.iter().all(|(name, v)| {
            let def = match name.as_str() {
                "xdata" | "reactors" => &week::DEFINITIONS[format!("{DWG}::{name}")]["value"],
                _ => &grouped[name],
            };
            accepts(def, v)
        })
    {
        return Err(bad("invalid DWG preservation data"));
    }
    for field in ["values", "insteadOf", "xdata", "header", "handles"] {
        if let Some(items) = payload[field].as_array() {
            if !items.len().is_multiple_of(2)
                || (field != "handles"
                    && items
                        .iter()
                        .step_by(2)
                        .any(|v| v.as_str().unwrap().trim().parse::<i32>().is_err()))
            {
                return Err(bad("invalid DWG group pairs"));
            }
        }
    }
    if let Some(r) = payload.get("record") {
        let raw = STANDARD
            .decode(key(&r["data"])?)
            .map_err(|_| bad("invalid DWG record bytes"))?;
        if payload.get("values").is_some()
            || r["handleBits"]
                .as_u64()
                .is_none_or(|n| n > 8 * raw.len() as u64)
        {
            return Err(bad("ambiguous DWG record or invalid bit length"));
        }
    }
    Ok(())
}

pub(super) fn project(
    file: &mut File,
    document: &crate::IfccadDocument,
    old: &UuidContext,
    links: &Links,
    numbers: &Numbers,
    writer: &mut Issuer,
) -> Result<(), Error> {
    let content = &document.ifcx;
    if content.is_empty() {
        return Ok(());
    }
    if !content.header.is_empty() || !content.imports.is_empty() || content.nodes.is_empty() {
        return Err(bad(UNSUPPORTED));
    }
    let root = format!("/cad/d{}", document.drawing_id);
    let source_key = |path: &str| {
        links
            .get(path)
            .and_then(|id| old.dwg.origins.get(id))
            .cloned()
            .unwrap_or_else(|| path.to_owned())
    };
    let mut records = BTreeMap::new();
    let mut used = HashSet::new();
    for (p, n) in &content.nodes {
        if !n.inherits.is_empty()
            || n.is_empty()
            || !(links.contains_key(p) || standalone(p, &root))
        {
            return Err(bad(UNSUPPORTED));
        }
        for name in n.attributes.keys() {
            let field = name.strip_prefix("dwg::").ok_or_else(|| bad(UNSUPPORTED))?;
            if content.schemas.get(name) != Some(&declaration(field)?) {
                return Err(bad(UNSUPPORTED));
            }
            used.insert(name);
        }
        let pair = match old.dwg.records.get(&source_key(p)) {
            Some(pair) => *pair,
            None => (writer.issue()?, writer.issue()?),
        };
        records.insert(p, pair);
    }
    if used.len() != content.schemas.len() {
        return Err(bad(UNSUPPORTED));
    }
    let index = file
        .data
        .iter()
        .position(|n| n.attributes.contains_key(GROUP))
        .ok_or_else(|| bad("missing preservation collection"))?;
    let alias = add_source(&mut file.data[index], &old.dwg)?;
    let mut children = Map::new();
    let roles: BTreeMap<_, _> = file
        .data
        .iter()
        .map(|n| Ok((n.path.clone(), bridge::domain(n)?)))
        .collect::<Result<_, Error>>()?;
    for (p, n) in &content.nodes {
        let (id, slot) = records[p];
        children.insert(slot.to_string(), json!(id));
        let mut bindings = n
            .children
            .iter()
            .map(|(slot, target)| {
                if slot == SUBJECT {
                    return Err(bad("reserved DWG dictionary slot"));
                }
                let path = target
                    .as_ref()
                    .filter(|v| standalone(v, &root))
                    .ok_or_else(|| bad(UNSUPPORTED))?;
                let (to, _) = records
                    .get(path)
                    .ok_or_else(|| bad("missing DWG dictionary record"))?;
                Ok(json!({"slot":slot,"sourceKey":path,"target":{"role":"record","path":to}}))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let opaque = n.attributes.contains_key("dwg::record");
        let mut meta = json!({
            "sourceId":alias, "sourceKey":source_key(p),
            "role":"complete", "category":"object",
            "representation":if opaque {"codecOpaque"} else {"codecTyped"},
            "dependencyCoverage":"unknown", "conditions":[]
        });
        if let Some(target) = links.get(p) {
            let (role, category) = subject(roles[target])?;
            bindings.push(json!({"slot":SUBJECT,"sourceKey":source_key(p),"target":{"role":role,"path":target}}));
            meta["role"] = json!("supplement");
            meta["category"] = json!(category);
        }
        meta["bindings"] = Value::Array(bindings);
        let mut payload = json!({"version":2});
        for (k, v) in &n.attributes {
            payload[&k[5..]] = v.clone();
        }
        if p == &root && payload.get("handles").is_some() {
            // Keep source CAD handles addressable inside opaque records. Never
            // promote a newly allocated virtual resource to a source handle.

            validate_payload(&payload)?;
            let named: BTreeMap<_, _> = payload["handles"]
                .as_array()
                .unwrap()
                .as_chunks::<2>()
                .0
                .iter()
                .filter_map(|pair| {
                    Some((
                        pair[0].as_str()?.strip_prefix("LTYPE/")?.to_lowercase(),
                        pair[1].as_str()?,
                    ))
                })
                .collect();
            for node in &mut file.data[..roles.len()] {
                let target = &node.path;
                if matches!(
                    roles[target],
                    "drawing" | "graphics" | "part" | "preservation" | "record"
                ) || node.attributes.contains_key("ifccad::opaqueEntity")
                {
                    continue;
                }
                let local = numbers.get(node)?;
                if let Some(handle_text) = node
                    .attributes
                    .get("ifccad::linePattern")
                    .and_then(|v| v["name"].as_str())
                    .and_then(|name| named.get(&name.to_lowercase()))
                {
                    if local != 0 && local != handle(handle_text)? {
                        return Err(bad("mismatched DWG line pattern identity"));
                    }
                    continue;
                }
                if local >= bridge::FIRST_HANDLE
                    && (!old.dwg.active() || old.dwg.handles.contains_key(target))
                {
                    if old.dwg.handles.get(target).is_some_and(|&h| h != local) {
                        return Err(bad("attempted handle reassignment"));
                    }
                    node.attributes.insert(
                        LOCAL.into(),
                        json!({"sourceId":alias,"value":format!("{local:X}")}),
                    );
                }
            }
        }
        file.data.push(Node {
            path: id.to_string(),
            children: Map::new(),
            inherits: BTreeMap::new(),
            attributes: {
                let mut out = Map::new();
                for name in ["xdata", "reactors"] {
                    if let Some(value) = payload.as_object_mut().unwrap().remove(name) {
                        out.insert(format!("{DWG}::{name}"), value);
                    }
                }
                out.insert(RECORD.into(), meta);
                out.insert(DWG.into(), payload);
                out
            },
        });
    }
    file.data[index].children.extend(children);
    Ok(())
}

// Extract before block expansion. A source dictionary edge is never CAD
// ownership and cannot participate in inheritance, draw order or transforms.
#[derive(Default)]
pub(super) struct Layer {
    records: Vec<Node>,
    pub pins: BTreeMap<String, u64>,
    pub high: u64,
    named_patterns: BTreeMap<String, u64>,
}

fn handle(text: &str) -> Result<u64, Error> {
    u64::from_str_radix(text, 16)
        .ok()
        .filter(|n| *n != 0 && *n < (1u64 << 63))
        .ok_or_else(|| bad("invalid DWG handle"))
}

pub(super) fn separate(file: &mut File, state: &mut State) -> Result<Layer, Error> {
    let mut layer = Layer::default();
    let mut reserved = HashSet::new();
    let mut source_ids = HashSet::new();
    let mut has_table = false;
    if !file.data.iter().any(|n| {
        [
            DWG,
            LOCAL,
            "ifccad::preservation::dwg::xdata",
            "ifccad::preservation::dwg::reactors",
        ]
        .iter()
        .any(|k| n.attributes.contains_key(*k))
    }) {
        return Ok(layer);
    }
    let mut plain = Vec::with_capacity(file.data.len());
    for mut node in std::mem::take(&mut file.data) {
        for name in ["xdata", "reactors"] {
            if node
                .attributes
                .get(DWG)
                .is_some_and(|p| p.get(name).is_some())
            {
                return Err(bad("legacy grouped property in split record"));
            }
            if let Some(value) = node.attributes.remove(&format!("{DWG}::{name}")) {
                let group = node
                    .attributes
                    .get_mut(DWG)
                    .and_then(Value::as_object_mut)
                    .ok_or_else(|| bad("orphaned split record"))?;
                group.insert(name.to_owned(), value);
            }
        }

        let a = &node.attributes;
        if a.contains_key(DWG) {
            if a.len() != 2
                || !a.contains_key(RECORD)
                || !node.children.is_empty()
                || !node.inherits.is_empty()
            {
                return Err(bad("ambiguous DWG preservation record"));
            }
            // The common validator checked the record before the split.
            // Only complete opaque drawables use a reciprocal subject.
            let meta = node.attributes.get_mut(RECORD).unwrap();
            if meta.get("subject").is_some() {
                return Err(bad("unexpected DWG subject"));
            }
            let bindings = meta["bindings"].as_array_mut().unwrap();
            if let Some(pos) = bindings.iter().position(|b| b["slot"] == SUBJECT) {
                let binding = bindings.remove(pos);
                if binding["sourceKey"] != meta["sourceKey"] || meta["role"] != "supplement" {
                    return Err(bad("inconsistent DWG subject binding"));
                }
                meta["subject"] = binding["target"].clone();
            }
            layer.records.push(node);
        } else {
            plain.push(node);
        }
    }
    file.data = plain;
    let group = file
        .data
        .iter_mut()
        .find(|n| n.attributes.contains_key(GROUP))
        .ok_or_else(|| bad("missing preservation collection"))?;
    let alias = layer
        .records
        .first()
        .map(|n| &n.attributes[RECORD]["sourceId"])
        .ok_or_else(|| bad("local handle without DWG records"))?;
    let sources = group.attributes.get_mut(GROUP).unwrap()["sources"]
        .as_array_mut()
        .unwrap();
    let index = sources
        .iter()
        .position(|s| {
            s["id"] == *alias && s["provider"] == SOURCE && s["providerRevision"] == REVISION
        })
        .ok_or_else(|| bad("unknown structured DWG source"))?;
    state.source = Some(sources.remove(index));
    let mut children: BTreeMap<_, _> = std::mem::take(&mut group.children)
        .into_iter()
        .map(|(slot, target)| Ok((key(&target)?.to_owned(), check_uuid(&slot)?)))
        .collect::<Result<_, Error>>()?;
    for node in &layer.records {
        let meta = &node.attributes[RECORD];
        let payload = &node.attributes[DWG];
        validate_payload(payload)?;
        if !accepts(&week::DEFINITIONS[RECORD]["value"], meta)
            || meta.get("payload").is_some()
            || meta.get("storageBacking").is_some()
            || meta["sourceId"] != *alias
            || meta["dependencyCoverage"] != "unknown"
            || meta["conditions"] != json!([])
            || meta["representation"]
                != if payload.get("record").is_some() {
                    "codecOpaque"
                } else {
                    "codecTyped"
                }
        {
            return Err(bad("invalid or unsupported DWG record metadata"));
        }
        let source = key(&meta["sourceKey"])?;
        if let Some(t) = meta.get("subject") {
            let id = key(&t["path"])?;
            if source.is_empty() || state.origins.insert(id.into(), source.into()).is_some() {
                return Err(bad("ambiguous DWG preservation subject"));
            }
        }
        let slot = children
            .remove(&node.path)
            .ok_or_else(|| bad("unowned DWG preservation record"))?;
        if state
            .records
            .insert(source.to_owned(), (check_uuid(&node.path)?, slot))
            .is_some()
        {
            return Err(bad("duplicate DWG source identity"));
        }
        if let Some(handles) = payload.get("handles") {
            has_table = true;
            if meta["subject"]["role"] != "drawing" {
                return Err(bad("DWG handles need a drawing and source mapping"));
            }
            for pair in handles.as_array().unwrap().as_chunks::<2>().0 {
                let id = handle(key(&pair[1])?)?;
                if !source_ids.insert(id) {
                    return Err(bad("ambiguous DWG named handle"));
                }
                if let Some(name) = key(&pair[0])?.strip_prefix("LTYPE/") {
                    if layer
                        .named_patterns
                        .insert(name.to_lowercase(), id)
                        .is_some()
                    {
                        return Err(bad("ambiguous DWG line pattern name"));
                    }
                }
                layer.high = layer.high.max(id);
            }
        }
        if let Some((_, n)) = source.split_once("/record/") {
            let id = n
                .parse::<u64>()
                .map_err(|_| bad("invalid DWG record path"))?;
            if !source_ids.insert(id) || id >= 1u64 << 63 {
                return Err(bad("conflicting DWG record handle"));
            }
            layer.high = layer.high.max(id);
        }
    }
    for (target, slot) in children {
        group.children.insert(slot.to_string(), json!(target));
    }
    // Consume only an authored handle. A definition's identity never
    // becomes the identity of an INSERT or ATTRIB via inheritance.
    for node in &mut file.data {
        let Some(local) = node.attributes.remove(LOCAL) else {
            continue;
        };
        if !has_table
            || !accepts(&week::DEFINITIONS[LOCAL]["value"], &local)
            || local["sourceId"] != *alias
        {
            return Err(bad("unbound source for local handle"));
        }
        let raw = key(&local["value"])?;
        let id = handle(raw)?;
        let target = if node.path.contains('/') {
            let detached = node
                .attributes
                .get("ifccad::attribute::detachedIdentity")
                .ok_or_else(|| bad("handle on unowned override"))?;
            key(&detached["path"])?
        } else {
            &node.path
        };
        check_uuid(target)?;
        if id < bridge::FIRST_HANDLE
            || raw != format!("{id:X}")
            || !reserved.insert(id)
            || layer.pins.insert(target.into(), id).is_some()
        {
            return Err(bad("duplicate, reserved or noncanonical local handle"));
        }
        layer.high = layer.high.max(id);
    }
    // Check understood references before allocating new numbers. Binary and
    // vendor-specific dependencies still require a provider replay decision.
    for node in &layer.records {
        let p = &node.attributes[DWG];
        let known = |n: u64| reserved.contains(&n) || source_ids.contains(&n) || n == 0;
        for pair in p["xdata"]
            .as_array()
            .map_or(&[][..], Vec::as_slice)
            .as_chunks::<2>()
            .0
        {
            if key(&pair[0])?.trim().parse::<i32>() == Ok(1005) {
                let target = u64::from_str_radix(key(&pair[1])?, 16)
                    .map_err(|_| bad("invalid 1005 handle"))?;
                if !known(target) {
                    return Err(bad("unresolved XDATA 1005 reference"));
                }
            }
        }
        for r in p["reactors"].as_array().into_iter().flatten() {
            if !known(handle(key(r)?)?) {
                return Err(bad("unresolved reactor"));
            }
        }
    }
    if !reserved.is_disjoint(&source_ids) {
        return Err(bad("dangling record or conflicting DWG handle"));
    }
    state.handles.clone_from(&layer.pins);
    Ok(layer)
}

impl Layer {
    // The Document adapter can use virtual id 0 for Continuous. On a
    // fresh open its real CAD handle comes from LTYPE/<name>. Keep the
    // original named table as the only serialized source for that handle.
    pub fn allocate(&self, nodes: &[Node]) -> Result<Numbers, Error> {
        if self.named_patterns.is_empty() {
            return Numbers::allocate(nodes, &self.pins, self.high);
        }
        let mut assignments = self.pins.clone();
        let mut used = HashSet::new();
        for n in nodes {
            let Some(name) = n
                .attributes
                .get("ifccad::linePattern")
                .and_then(|v| v["name"].as_str())
            else {
                continue;
            };
            if let Some(&id) = self.named_patterns.get(&name.to_lowercase()) {
                if id < bridge::FIRST_HANDLE
                    || !used.insert(id)
                    || assignments.insert(n.path.clone(), id).is_some()
                {
                    return Err(bad("conflicting DWG line pattern handle"));
                }
            }
        }
        Numbers::allocate(nodes, &assignments, self.high)
    }

    pub fn restore(
        self,
        file: &mut File,
        links: &Links,
        state: &State,
        drawing: u64,
    ) -> Result<(), Error> {
        if self.records.is_empty() {
            return Ok(());
        }
        let root = format!("/cad/d{drawing}");
        let mut indices: BTreeMap<_, _> = file
            .data
            .iter()
            .enumerate()
            .map(|(i, n)| (n.path.clone(), i))
            .collect();
        for (target, id) in self.pins {
            let path = bridge::resolve(links, &target)?;
            let node = &file.data[*indices
                .get(&path)
                .ok_or_else(|| bad("missing handle target"))?];
            if matches!(
                bridge::domain(node)?,
                "drawing" | "graphics" | "part" | "preservation" | "record"
            ) || node.attributes.contains_key("ifccad::opaqueEntity")
                || bridge::native_id(node, drawing)? != id
            {
                return Err(bad("stale CAD handle mapping"));
            }
        }
        for record in self.records {
            let meta = &record.attributes[RECORD];
            let source = key(&meta["sourceKey"])?;
            let i = if let Some(t) = meta.get("subject") {
                let path = bridge::resolve(links, key(&t["path"])?)?;
                let i = *indices
                    .get(&path)
                    .ok_or_else(|| bad("missing DWG subject"))?;
                let (role, category) = subject(bridge::domain(&file.data[i])?)?;
                if meta["role"] != "supplement"
                    || meta["category"] != category
                    || t["role"] != role
                    || (state.handles.contains_key(key(&t["path"])?) && source != path)
                {
                    return Err(bad("stale or incompatible DWG subject"));
                }
                i
            } else {
                if meta["role"] != "complete"
                    || meta["category"] != "object"
                    || !standalone(source, &root)
                    || indices.contains_key(source)
                {
                    return Err(bad("unsupported DWG standalone record"));
                }
                let index = file.data.len();
                indices.insert(source.to_string(), index);
                file.data.push(Node {
                    path: source.into(),
                    children: Map::new(),
                    inherits: BTreeMap::new(),
                    attributes: Map::new(),
                });
                index
            };
            let target = &mut file.data[i];
            let mut used = false;
            for (name, value) in record.attributes[DWG].as_object().unwrap() {
                if name == "version" {
                    continue;
                }
                let field = format!("dwg::{name}");
                file.schemas[&field] = declaration(name)?;
                target.attributes.insert(field, value.clone());
                used = true;
            }
            for binding in meta["bindings"].as_array().unwrap() {
                let path = key(&binding["sourceKey"])?;
                let slot = key(&binding["slot"])?;
                let to = &binding["target"];
                if !standalone(path, &root)
                    || slot.is_empty()
                    || slot == SUBJECT
                    || to["role"] != "record"
                    || state
                        .records
                        .get(path)
                        .is_none_or(|(id, _)| to["path"] != id.to_string())
                    || target.children.insert(slot.into(), json!(path)).is_some()
                {
                    return Err(bad("invalid DWG dictionary binding"));
                }
                used = true;
            }
            if !used {
                return Err(bad("empty DWG preservation record"));
            }
        }
        Ok(())
    }
}
