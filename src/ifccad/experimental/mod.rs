//! Experimental stable drawing identities and ordered collections.
//! This opt-in adapter is independent of the released 0.15 JSON and CBOR entry points.
mod bridge;
mod issuer;
mod order;

#[derive(Debug, thiserror::Error)]
pub enum Error {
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
use bridge::{Links, NATIVE_ID, ROOT};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};
pub use uuid::Uuid;

const PROFILE: &str = "urn:example:ifccad:experiment:uuid-order-1";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    header: Value,
    imports: Value,
    schemas: Value,
    data: Vec<Node>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Node {
    path: String,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    children: Map<String, Value>,
    attributes: Map<String, Value>,
}

fn schemas() -> Value {
    let order =
        json!({"value":{"dataType":"Array","arrayRestrictions":{"value":{"dataType":"String"}}}});
    json!({ (order::DRAW):order, (order::ATTRIBUTES):order, (NATIVE_ID):{"value":{"dataType":"Integer"}} })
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
        .ok_or_else(|| Error::Graph(format!("expected a canonical direct UUID, got {path}")))
}

/// Persisted identities for one drawing. Keep this context with the editable
/// CAD projection and use a new context for an unrelated drawing or fresh import.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct UuidContext {
    drawing: Option<(u64, String)>,
    ids: BTreeMap<String, Uuid>,
}

impl UuidContext {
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
    pub fn block(&self, id: u64) -> Option<Uuid> {
        self.lookup("block", id)
    }
    pub fn layout(&self, id: u64) -> Option<Uuid> {
        self.lookup("layout", id)
    }

    /// Allocate identities only for newly encountered nodes. Failed writes leave
    /// the context unchanged. A successful write retires removed nodes.
    pub fn encode(&mut self, document: &IfccadDocument) -> Result<Vec<u8>, Error> {
        if self
            .drawing
            .as_ref()
            .is_some_and(|(id, header)| *id != document.drawing_id || header != &document.header.id)
        {
            return Err(Error::Graph("different drawing scope".into()));
        }
        super::validate_ifccad_document(document)?;
        let mut file: File = serde_json::from_slice(&super::codec::json::encode_bytes(document)?)?;
        let mut writer = issuer::Issuer::new(self.ids.values().copied());
        let mut links = Links::new();
        for node in &file.data {
            let id = match self.ids.get(&node.path) {
                Some(id) => *id,
                None => writer.issue()?,
            };
            links.insert(node.path.clone(), id.to_string());
        }
        for node in &mut file.data {
            let id = bridge::native_id(node, document.drawing_id)?;
            node.path = bridge::resolve(&links, &node.path)?;
            for (name, value) in &mut node.attributes {
                bridge::remap(value, &links, name, "")?;
            }
            node.attributes.insert(NATIVE_ID.into(), json!(id));
            let original = std::mem::take(&mut node.children);
            if let Some(field) = order::field(&node.attributes) {
                let mut sequence = Vec::with_capacity(original.len());
                // JSON object keys sort lexically. Position 10 comes after 9.
                for i in 0..original.len() {
                    let child = original.get(&i.to_string()).ok_or_else(|| {
                        Error::Graph(format!("{} missing native child {i}", node.path))
                    })?;
                    let target = bridge::resolve(&links, key(child)?)?;
                    node.children.insert(target.clone(), json!(target));
                    sequence.push(target);
                }
                node.attributes.insert(field.into(), json!(sequence));
            } else if node.attributes.contains_key(ROOT) {
                for (role, child) in original {
                    let target = bridge::resolve(&links, key(&child)?)?;
                    let name = if role == "model" {
                        role
                    } else {
                        target.clone()
                    };
                    node.children.insert(name, json!(target));
                }
            } else if !original.is_empty() {
                return Err(Error::Graph(format!(
                    "unsupported child collection at {}",
                    node.path
                )));
            }
        }
        file.imports = json!([{"uri":PROFILE}]);
        file.schemas = schemas();
        let bytes = serde_json::to_vec_pretty(&file)?;
        drop(file);
        drop(links);
        let (candidate, native) = restore(&bytes, IfccadReadOptions::default())?;
        super::encode::verify_readback(&native, document)?;
        *self = candidate;
        Ok(bytes)
    }

    /// Compose keyed fragments before enforcing the complete order on each parent.
    /// The released reader validates the recovered CAD document.
    pub fn load(bytes: &[u8], options: IfccadReadOptions) -> Result<(Self, IfccadDocument), Error> {
        let (context, native) = restore(bytes, options)?;
        let document = super::load_ifccad_bytes(&native, Default::default())?.into_document();
        Ok((context, document))
    }
}

fn local_id(node: &Node) -> Result<u64, Error> {
    node.attributes
        .get(NATIVE_ID)
        .and_then(Value::as_u64)
        .ok_or_else(|| Error::Graph(format!("missing or invalid {NATIVE_ID} on {}", node.path)))
}

fn restore(bytes: &[u8], options: IfccadReadOptions) -> Result<(UuidContext, Vec<u8>), Error> {
    let mut file: File =
        serde_json::from_value(super::source::compose(bytes, options.composition_policy)?)?;
    if file.imports != json!([{"uri":PROFILE}]) || file.schemas != schemas() {
        return Err(Error::Graph(
            "expected the experimental UUID/order profile".into(),
        ));
    }
    let mut roots = file
        .data
        .iter()
        .filter(|node| node.attributes.contains_key(ROOT));
    let root = roots
        .next()
        .ok_or_else(|| Error::Graph("missing drawing".into()))?;
    let drawing = local_id(root)?;
    if roots.next().is_some() {
        return Err(Error::Graph("multiple drawing roots".into()));
    }
    let mut context = UuidContext {
        drawing: Some((
            drawing,
            file.header["id"]
                .as_str()
                .ok_or_else(|| Error::Graph("missing header ID".into()))?
                .to_owned(),
        )),
        ids: BTreeMap::new(),
    };
    let mut links = Links::new();
    let mut roles = Links::new();
    for node in &file.data {
        let id = check_uuid(&node.path)?;
        let local = local_id(node)?;
        let domain = bridge::domain(node)?;
        let path = format!("{}{local}", bridge::stem(drawing, domain));
        if context.ids.insert(path.clone(), id).is_some() {
            return Err(Error::Graph(format!("duplicate native identity {path}")));
        }
        if domain != "drawing" && domain != "entity" {
            roles.insert(node.path.clone(), bridge::root_key(node, local)?);
        }
        links.insert(node.path.clone(), path);
    }
    for node in &mut file.data {
        // A later IFCX child tombstone removes that key before the order is checked.
        node.children.retain(|_, v| !v.is_null());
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
            for (i, child) in sequence.iter().enumerate() {
                children.insert(i.to_string(), json!(bridge::resolve(&links, key(child)?)?));
            }
            node.children = children;
        } else if node.attributes.contains_key(ROOT) {
            let mut seen = HashSet::new();
            for (name, value) in std::mem::take(&mut node.children) {
                let target = key(&value)?;
                let role = bridge::resolve(&roles, target)?;
                if name != if role == "model" { "model" } else { target }
                    || !seen.insert(role.clone())
                {
                    return Err(Error::Graph(format!("invalid drawing child {name}")));
                }
                node.children
                    .insert(role, json!(bridge::resolve(&links, target)?));
            }
            if seen.len() != roles.len() {
                return Err(Error::Graph("incomplete drawing children".into()));
            }
        } else if !node.children.is_empty() {
            return Err(Error::Graph(format!(
                "unexpected children on {}",
                node.path
            )));
        }
        node.path = bridge::resolve(&links, &node.path)?;
        node.attributes.remove(NATIVE_ID);
        for (name, value) in &mut node.attributes {
            bridge::remap(value, &links, name, "")?;
        }
    }
    file.imports = json!([{"uri":super::PROFILE_URI}]);
    file.schemas = json!({});
    Ok((context, serde_json::to_vec(&file)?))
}
