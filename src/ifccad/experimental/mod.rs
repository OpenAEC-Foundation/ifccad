//! Experimental stable drawing identities and ordered collections.
//! This opt-in adapter is independent of the native JSON and CBOR entry points.
mod blocks;
mod bridge;
mod compact;
mod dwg;
mod frames;
pub use compact::CompactCompression;
mod issuer;
mod order;
mod preservation;
mod tables;
mod week;
pub use week::WeekSchema;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid compact snapshot: {0}")]
    Compact(String),
    #[error("UUID generation failed: {0}")]
    Entropy(String),
    #[error("{owner} {field}: {detail}")]
    Order {
        owner: String,
        field: String,
        detail: String,
    },
    #[error("invalid experimental graph: {0}")]
    Graph(String),
    #[error(transparent)]
    Encode(#[from] super::IfccadEncodeError),
    #[error(transparent)]
    Read(#[from] super::IfccadReadError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Validation(#[from] super::IfccadReport),
}

use super::{IfccadDocument, IfccadReadOptions};
use bridge::{Links, Numbers, ROOT};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};
pub use uuid::Uuid;

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct File {
    header: Value,
    imports: Value,
    schemas: Value,
    data: Vec<Node>,
}

#[derive(Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Node {
    path: String,
    #[serde(default)]
    inherits: BTreeMap<String, String>,
    #[serde(default)]
    children: Map<String, Value>,
    attributes: Map<String, Value>,
}

impl Serialize for Node {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        // A graphics group with zero parts still needs an explicit map in the native projection.
        let children =
            !self.children.is_empty() || self.attributes.contains_key("ifccad::dimensionGraphics");
        let mut node = serializer.serialize_struct(
            "Node",
            2 + usize::from(children) + usize::from(!self.inherits.is_empty()),
        )?;
        node.serialize_field("path", &self.path)?;
        if !self.inherits.is_empty() {
            node.serialize_field("inherits", &self.inherits)?;
        }
        if children {
            node.serialize_field("children", &self.children)?;
        }
        node.serialize_field("attributes", &self.attributes)?;
        node.end()
    }
}

fn key(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .ok_or_else(|| Error::Graph("expected a direct child path".into()))
}

fn check_uuid(path: &str) -> Result<Uuid, Error> {
    Uuid::try_parse(path)
        .ok()
        .filter(|v| !v.is_nil() && v.to_string() == path)
        .ok_or_else(|| Error::Graph(format!("expected a canonical non-nil UUID, got {path}")))
}

/// A child address is scoped to its parent. The key is independent of the target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChildSlot {
    pub parent: Uuid,
    pub key: Uuid,
}

/// Explicit intent to keep an existing slot when changing its target entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityReplacement {
    pub previous: u64,
    pub replacement: u64,
}

/// Persisted identities for one drawing. Keep this context with the editable
/// CAD projection and use a new context for an unrelated drawing or fresh import.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct UuidContext {
    schema: WeekSchema,
    drawing: Option<(u64, String)>,
    ids: BTreeMap<String, Uuid>,
    // The native CAD projection has one owner per node except the drawing.
    // Inherited occurrences are not independently authored ownership edges.
    slots: BTreeMap<Uuid, ChildSlot>,
    graph: blocks::Authored,
    dwg: dwg::State,
    // These identities stay reserved without creating phantom drawing nodes.
    missing: BTreeMap<String, Uuid>,
}

impl UuidContext {
    /// Start a fresh drawing with a verified release instead of the development import.
    pub fn with_schema(schema: WeekSchema) -> Self {
        Self {
            schema,
            ..Default::default()
        }
    }

    pub fn schema(&self) -> &WeekSchema {
        &self.schema
    }

    fn lookup(&self, domain: &str, id: u64) -> Option<Uuid> {
        self.ids
            .get(&format!(
                "{}{id}",
                bridge::stem(self.drawing.as_ref()?.0, domain)
            ))
            .copied()
    }
    pub fn entity(&self, id: u64) -> Option<Uuid> {
        self.lookup("entity", id)
    }
    pub fn layer(&self, id: u64) -> Option<Uuid> {
        self.lookup("layer", id)
    }
    pub fn block(&self, id: u64) -> Option<Uuid> {
        self.lookup("block", id)
    }
    pub fn layout(&self, id: u64) -> Option<Uuid> {
        self.lookup("layout", id)
    }

    /// Direct source of an occurrence, even after resolving inherited properties.
    pub fn block_definition(&self, instance: Uuid) -> Option<Uuid> {
        self.graph.instances.get(&instance).copied()
    }
    /// Definition members in effective drawing order, without materializing copies.
    pub fn inherited_members(&self, instance: Uuid) -> Option<&[Uuid]> {
        self.graph
            .members
            .get(&self.block_definition(instance)?)
            .map(Vec::as_slice)
    }
    /// Address of a bound attribute override in the composed graph.
    pub fn attribute_path(&self, attribute: Uuid) -> Option<&str> {
        self.graph.paths.get(&attribute).map(String::as_str)
    }
    /// Look up the authored ownership edge of a direct target UUID.
    pub fn child_slot(&self, target: Uuid) -> Option<ChildSlot> {
        self.slots
            .get(&target)
            .copied()
            .or_else(|| self.graph.embedded_slot(target))
    }

    /// Allocate identities only for newly encountered nodes. Failed writes leave
    /// the context unchanged. A successful write retires removed nodes.
    pub fn encode(&mut self, document: &IfccadDocument) -> Result<Vec<u8>, Error> {
        self.encode_replacing(document, &[])
    }

    /// Preserve a slot only for a declared same-parent replacement. The old
    /// entity must disappear and the new entity must have a fresh CAD ID.
    /// A plain delete followed by an insertion allocates a different slot.
    pub fn encode_replacing(
        &mut self,
        document: &IfccadDocument,
        replacements: &[EntityReplacement],
    ) -> Result<Vec<u8>, Error> {
        self.encode_as(document, replacements, None)
    }

    /// Write one complete binary snapshot with separate node and child UUIDs.
    pub fn encode_compact(
        &mut self,
        document: &IfccadDocument,
        compression: CompactCompression,
    ) -> Result<Vec<u8>, Error> {
        self.encode_compact_replacing(document, &[], compression)
    }

    /// Use the same explicit slot transfers as the JSON writer.
    pub fn encode_compact_replacing(
        &mut self,
        document: &IfccadDocument,
        replacements: &[EntityReplacement],
        compression: CompactCompression,
    ) -> Result<Vec<u8>, Error> {
        self.encode_as(document, replacements, Some(compression))
    }

    /// Refresh inherited attribute values after editing a definition in the CAD
    /// model. Changed instance properties become explicit overrides. Refresh
    /// both objects atomically, leaving the existing pair intact on failure.
    pub fn recompose(&mut self, document: &mut IfccadDocument) -> Result<(), Error> {
        let (file, numbers) = self.project(document, &[])?;
        let (context, bytes) = restore(file, &self.schema, Some(numbers))?;
        let mut resolved = super::load_ifccad_bytes(&bytes, Default::default())?.into_document();
        resolved.id_counters.allocation = document.id_counters.allocation;
        *document = resolved;
        *self = context;
        Ok(())
    }

    fn project(
        &self,
        document: &IfccadDocument,
        replacements: &[EntityReplacement],
    ) -> Result<(File, Numbers), Error> {
        if self
            .drawing
            .as_ref()
            .is_some_and(|(id, header)| *id != document.drawing_id || header != &document.header.id)
        {
            return Err(Error::Graph("different drawing scope".into()));
        }
        super::validate_ifccad_document(document)?;
        let mut file: File = serde_json::from_slice(&super::codec::json::encode_with_content(
            document,
            &Default::default(),
        )?)?;
        if document.preservation.is_none() && !document.ifcx.is_empty() {
            preservation::add_collection(&mut file, document.drawing_id)?;
        }
        let mut writer = issuer::Issuer::new(
            self.ids
                .values()
                .copied()
                .chain(self.slots.values().map(|slot| slot.key))
                .chain(self.graph.reserved())
                .chain(self.dwg.reserved())
                .chain(self.missing.values().copied()),
        );
        let mut links = Links::new();
        let mut numbers = Numbers::default();
        // Issue fresh UUIDs in native number order within each domain. These
        // numbers never form part of a UUID path. Source DWG handles are
        // retained separately when the provider needs them.
        let mut records = Vec::with_capacity(file.data.len());
        for node in &file.data {
            records.push((bridge::native_id(node, document.drawing_id)?, node));
        }
        records.sort_by_key(|(local, _)| *local);
        let drawing_wide =
            document.id_counters.allocation == super::IfccadIdAllocation::DrawingWide;
        let mut previous = None;
        for (local, node) in records {
            if drawing_wide
                && !matches!(
                    bridge::domain(node)?,
                    "drawing" | "graphics" | "part" | "preservation"
                )
            {
                if local < bridge::FIRST_HANDLE || previous == Some(local) {
                    return Err(Error::Graph(format!(
                        "reserved or repeated CAD handle {local}"
                    )));
                }
                previous = Some(local);
            }
            if self.missing.contains_key(&node.path) {
                return Err(Error::Graph("reused a preserved absent identity".into()));
            }
            let id = match self.ids.get(&node.path) {
                Some(id) => *id,
                None => writer.issue()?,
            };
            numbers.ids.insert(id.to_string(), local);
            links.insert(node.path.clone(), id.to_string());
        }
        let mut transfers = BTreeMap::new();
        let stem = bridge::stem(document.drawing_id, "entity");
        for change in replacements {
            let previous = self
                .entity(change.previous)
                .and_then(|id| self.child_slot(id))
                .ok_or_else(|| {
                    Error::Graph(format!("unknown previous entity {}", change.previous))
                })?;
            let next = format!("{stem}{}", change.replacement);
            if links.contains_key(&format!("{stem}{}", change.previous))
                || self.ids.contains_key(&next)
                || transfers.insert(next, previous).is_some()
            {
                return Err(Error::Graph(format!("invalid replacement {change:?}")));
            }
        }
        for node in &mut file.data {
            if let Some(root) = node.attributes.get_mut(ROOT) {
                numbers.extract(root);
            }
            node.path = bridge::resolve(&links, &node.path)?;
            for (name, value) in &mut node.attributes {
                if name == preservation::RECORD {
                    preservation::write_refs(value, &links, self, &mut numbers, &mut writer)?;
                } else if name != preservation::GROUP {
                    bridge::remap(value, &links, name, "")?;
                }
                tables::write(name, value, &links, document.drawing_id)?;
            }
            let original = std::mem::take(&mut node.children);
            let parent = check_uuid(&node.path)?;
            let mut attach = |child: &Value| -> Result<String, Error> {
                let path = key(child)?;
                let target = bridge::resolve(&links, path)?;
                let slot = if let Some(slot) = transfers.remove(path) {
                    if slot.parent != parent {
                        return Err(Error::Graph(
                            "cannot transfer a child key between parents".into(),
                        ));
                    }
                    slot.key
                } else if let Some(slot) = self
                    .child_slot(check_uuid(&target)?)
                    .filter(|s| s.parent == parent)
                {
                    slot.key
                } else {
                    writer.issue()?
                };
                let name = slot.to_string();
                if node
                    .children
                    .insert(name.clone(), Value::String(target))
                    .is_some()
                {
                    return Err(Error::Graph(format!("repeated child key {name}")));
                }
                Ok(name)
            };
            if let Some(field) = order::field(&node.attributes) {
                let mut sequence = Vec::with_capacity(original.len());
                // JSON object keys sort lexically. Position 10 comes after 9.
                for i in 0..original.len() {
                    let child = original.get(&i.to_string()).ok_or_else(|| {
                        Error::Graph(format!("{} missing native child {i}", node.path))
                    })?;
                    sequence.push(attach(child)?);
                }
                node.attributes.insert(field.into(), json!(sequence));
            } else if node.attributes.contains_key("ifccad::dimension")
                && original.len() == 1
                && original.contains_key("graphics")
            {
                attach(&original["graphics"])?;
            } else if node.attributes.contains_key(ROOT)
                || node.attributes.contains_key(preservation::GROUP)
            {
                for child in original.values() {
                    attach(child)?;
                }
            } else if !original.is_empty() {
                return Err(Error::Graph(format!(
                    "unsupported child collection at {}",
                    node.path
                )));
            }
        }
        if !transfers.is_empty() {
            return Err(Error::Graph("replacement target was not attached".into()));
        }
        file.imports = json!([{"uri":self.schema.uri()}]);
        let native_len = file.data.len();
        dwg::project(&mut file, document, self, &links, &numbers, &mut writer)?;
        let records = file.data.split_off(native_len);
        drop(links);
        blocks::project(&mut file, &self.graph, &mut writer)?;
        file.data.extend(records);
        // Native resource order can change when handles are rebuilt. Only sort
        // the composed records here, never fragments or authored order lists.
        file.data.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        Ok((file, numbers))
    }

    fn encode_as(
        &mut self,
        document: &IfccadDocument,
        replacements: &[EntityReplacement],
        compression: Option<CompactCompression>,
    ) -> Result<Vec<u8>, Error> {
        let (file, numbers) = self.project(document, replacements)?;
        let (bytes, decoded) = if let Some(mode) = compression {
            let bytes = compact::encode(&file, mode)?;
            let decoded = compact::decode(&bytes)?;
            if decoded != file {
                return Err(Error::Compact("graph changed during readback".into()));
            }
            (bytes, decoded)
        } else {
            let bytes = serde_json::to_vec_pretty(&file)?;
            let decoded = parse(&bytes, IfccadReadOptions::default())?;
            (bytes, decoded)
        };
        drop(file);
        let (candidate, native) = restore(decoded, &self.schema, Some(numbers))?;
        super::encode::verify_readback(&native, document)?;
        *self = candidate;
        Ok(bytes)
    }

    /// Load a development snapshot or development IFCX JSON. The composition
    /// policy applies to JSON fragments. Both inputs require complete orders.
    /// The released reader validates the recovered CAD document. Use
    /// [Self::load_with_schema] for numbered releases.
    pub fn load(bytes: &[u8], options: IfccadReadOptions) -> Result<(Self, IfccadDocument), Error> {
        Self::load_with_schema(bytes, options, &WeekSchema::default())
    }

    /// Open a drawing with an explicitly checked schema. Imports must match exactly.
    /// The returned document allocates new CAD handles across all domains.
    /// Keep its counters and this context together for the editing session.
    pub fn load_with_schema(
        bytes: &[u8],
        options: IfccadReadOptions,
        schema: &WeekSchema,
    ) -> Result<(Self, IfccadDocument), Error> {
        let (context, native) = restore(parse(bytes, options)?, schema, None)?;
        let mut document = super::load_ifccad_bytes(&native, Default::default())?.into_document();
        document.id_counters.allocation = super::IfccadIdAllocation::DrawingWide;
        Ok((context, document))
    }
}

fn parse(bytes: &[u8], options: IfccadReadOptions) -> Result<File, Error> {
    if bytes.starts_with(compact::MAGIC) {
        return compact::decode(bytes);
    }
    Ok(serde_json::from_value(super::source::compose(
        bytes,
        options.composition_policy,
    )?)?)
}

fn restore(
    mut file: File,
    schema: &WeekSchema,
    numbers: Option<Numbers>,
) -> Result<(UuidContext, Vec<u8>), Error> {
    if file.imports != json!([{"uri":schema.uri()}]) || file.schemas != json!({}) {
        return Err(Error::Graph(format!(
            "expected the OpenAEC import {} and empty inline schemas",
            schema.uri()
        )));
    }
    let mut context = UuidContext::with_schema(schema.clone());
    let mut links = Links::new();
    let mut roles = Links::new();
    for n in &mut file.data {
        n.children.retain(|_, v| !v.is_null());
        for name in n.attributes.keys() {
            if week::DEFINITIONS.get(name).is_none() {
                return Err(Error::Graph(format!("undeclared CAD property {name}")));
            }
        }
    }
    preservation::validate(&file)?;
    let layer = dwg::separate(&mut file, &mut context.dwg)?;
    blocks::resolve(&mut file, &mut context.graph)?;
    let fresh = numbers.is_none();
    let mut numbers = match numbers {
        Some(numbers) => numbers,
        None => layer.allocate(&file.data)?,
    };
    let mut roots = file
        .data
        .iter_mut()
        .filter(|n| n.attributes.contains_key(ROOT));
    let root = roots
        .next()
        .ok_or_else(|| Error::Graph("missing drawing".into()))?;
    if roots.next().is_some() {
        return Err(Error::Graph("multiple drawing roots".into()));
    }
    let drawing = numbers.get(root)?;
    let fields = root
        .attributes
        .get_mut(ROOT)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::Graph("invalid drawing".into()))?;
    if fields
        .keys()
        .any(|k| k == "profileVersion" || k.starts_with("next"))
    {
        return Err(Error::Graph(
            "legacy drawing metadata in week schema".into(),
        ));
    }

    context.drawing = Some((
        drawing,
        file.header["id"]
            .as_str()
            .ok_or_else(|| Error::Graph("missing header ID".into()))?
            .to_owned(),
    ));
    let parts = bridge::graphics_parts(&file.data, &numbers)?;
    for node in &file.data {
        let id = check_uuid(&node.path)?;
        let domain = bridge::domain(node)?;
        let local = if domain == "part" {
            parts
                .get(node.path.as_str())
                .ok_or_else(|| Error::Graph("orphan graphics part".into()))?
                .0
        } else {
            numbers.get(node)?
        };
        let path = match domain {
            "preservation" => format!("/cad/d{drawing}/preservation"),
            "graphics" => format!("/cad/d{drawing}/e{local}/graphics"),
            "part" => {
                let index = parts[node.path.as_str()].1;
                format!("/cad/d{drawing}/e{local}/graphics/p{index}")
            }
            _ => format!("{}{local}", bridge::stem(drawing, domain)),
        };
        if context.ids.insert(path.clone(), id).is_some() {
            return Err(Error::Graph(format!("duplicate native identity {path}")));
        }
        if !matches!(
            domain,
            "drawing" | "entity" | "graphics" | "part" | "record"
        ) {
            roles.insert(node.path.clone(), bridge::root_key(node, local)?);
        }
        if links.insert(node.path.clone(), path).is_some() {
            return Err(Error::Graph("duplicate node UUID".into()));
        }
    }
    preservation::read_refs(
        &mut file,
        &links,
        &mut context,
        &mut numbers,
        drawing,
        fresh,
    )?;
    let mut keys = HashSet::new();
    for node in &mut file.data {
        let parent = check_uuid(&node.path)?;
        for (name, value) in &node.children {
            let slot = check_uuid(name)?;
            if links.contains_key(name) || !keys.insert(slot) {
                return Err(Error::Graph(format!(
                    "child key {slot} collides with another identity"
                )));
            }
            let target = check_uuid(key(value)?)?;
            if context
                .slots
                .insert(target, ChildSlot { parent, key: slot })
                .is_some()
            {
                return Err(Error::Graph(format!("duplicate CAD ownership of {target}")));
            }
        }
        let expected = order::field(&node.attributes);
        for field in [order::DRAW, order::ATTRIBUTES] {
            if Some(field) != expected && node.attributes.contains_key(field) {
                return Err(Error::Graph(format!("unexpected {field} on {}", node.path)));
            }
        }
        if let Some(field) = expected {
            let value = node.attributes.remove(field);
            let sequence = order::validate(&node.path, field, &node.children, value.as_ref())?;
            let mut children = Map::new();
            for (i, target) in sequence.into_iter().enumerate() {
                children.insert(
                    i.to_string(),
                    Value::String(bridge::resolve(&links, target)?),
                );
            }
            node.children = children;
        } else if node.attributes.contains_key(preservation::GROUP) {
            for target in std::mem::take(&mut node.children).into_values() {
                let path = bridge::resolve(&links, key(&target)?)?;
                let record = path
                    .strip_prefix(&format!("/cad/d{drawing}/preservation/"))
                    .ok_or_else(|| frames::bad("expected preservation record"))?;
                node.children.insert(record.to_owned(), json!(path));
            }
        } else if node.attributes.contains_key(ROOT) {
            node.attributes
                .get_mut(ROOT)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .extend(numbers.fields.clone());
            let mut seen = HashSet::new();
            for value in std::mem::take(&mut node.children).into_values() {
                let target = key(&value)?;
                let role = bridge::resolve(&roles, target)?;
                if !seen.insert(role.clone()) {
                    return Err(Error::Graph(format!("invalid drawing child {target}")));
                }
                node.children
                    .insert(role, json!(bridge::resolve(&links, target)?));
            }
            if seen.len() != roles.len() {
                return Err(Error::Graph("incomplete drawing children".into()));
            }
        } else if node.attributes.contains_key("ifccad::dimension") && node.children.len() == 1 {
            let value = node.children.values().next().unwrap();
            let target = bridge::resolve(&links, key(value)?)?;
            node.children = Map::from_iter([("graphics".into(), Value::String(target))]);
        } else if !node.children.is_empty() {
            return Err(Error::Graph(format!(
                "unexpected children on {}",
                node.path
            )));
        }
        node.path = bridge::resolve(&links, &node.path)?;
        for (name, value) in &mut node.attributes {
            tables::read(name, value, &links, drawing)?;
            if !matches!(name.as_str(), preservation::RECORD | preservation::GROUP) {
                bridge::remap(value, &links, name, "")?;
            }
        }
    }
    for reserved in context
        .graph
        .reserved()
        .chain(context.dwg.reserved())
        .chain(context.missing.values().copied())
    {
        if links.contains_key(&reserved.to_string()) || !keys.insert(reserved) {
            return Err(Error::Graph(
                "colliding embedded or preservation identity".into(),
            ));
        }
    }
    file.imports = json!([{"uri":super::PROFILE_URI}]);
    file.schemas = json!({});
    if context.dwg.active() {
        preservation::remove_empty_collection(&mut file);
    }
    layer.restore(&mut file, &links, &context.dwg, drawing)?;
    Ok((context, serde_json::to_vec(&file)?))
}
