use super::encode::NodeOut;
use crate::ifccad::profile;
use crate::ifccad::{diagnostics::failure, logical::CAD_NAMESPACE};
use crate::{IfccadReport, IfcxContent, IfcxNode};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

fn is_cad(attribute: &str) -> bool {
    attribute.starts_with(CAD_NAMESPACE)
}

fn attributes(node: &Value) -> impl Iterator<Item = (&String, &Value)> {
    node.get("attributes")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
}

fn is_cad_node(node: &Value) -> bool {
    attributes(node).any(|(key, _)| is_cad(key))
}

fn node(value: &Value, path: &str) -> Result<IfcxNode, IfccadReport> {
    let mut members = value.as_object().cloned().unwrap_or_default();
    members.remove("path");
    serde_json::from_value(Value::Object(members)).map_err(|error| {
        failure(
            "IFCCAD-WIRE-006",
            path,
            format!("invalid IFCX node: {error}"),
        )
    })
}

/// Nodes that exist for one entity or for the drawing. Their readers check every
/// numbered link and every link to a CAD node.
const PART_OWNERS: [&str; 11] = [
    "ifccad::dimensionGraphics",
    "ifccad::dimensionGraphicsPart",
    "ifccad::tableGraphics",
    "ifccad::tableGraphicsPart",
    "ifccad::leaderGraphics",
    "ifccad::multiLeaderBlockLabels",
    "ifccad::multiLeaderBranch",
    "ifccad::multiLeaderBranches",
    "ifccad::multiLeaderContent",
    "ifccad::multiLeaderPresentation",
    "ifccad::preservation",
];

/// Which child links of a CAD node the drawing itself is made of. Any other
/// link on that node belongs to whoever added it, wherever it leads.
enum Links {
    /// The resources and layouts of the drawing.
    Drawing,
    /// Members by number: a layout, a block, the attributes of a block instance.
    Numbered,
    /// Parts of an entity, which are nodes below its path.
    Parts,
    /// Everything that leads to a CAD node, for one of [`PART_OWNERS`].
    Cad,
    None,
}

impl Links {
    fn of(node: &Value) -> Self {
        let has = |name: &str| attributes(node).any(|(key, _)| key == name);
        if has("ifccad::drawing") {
            Self::Drawing
        } else if has("ifccad::layout")
            || has("ifccad::blockDefinition")
            || has("ifccad::blockInstance")
        {
            Self::Numbered
        } else if has("ifccad::entity") {
            Self::Parts
        } else if attributes(node).any(|(key, _)| PART_OWNERS.contains(&key.as_str())) {
            Self::Cad
        } else {
            Self::None
        }
    }
}

/// The CAD graph of a file by itself, and everything else the file holds.
///
/// The rules for CAD nodes then judge CAD content alone, whatever other
/// schemas attach to the same nodes.
pub(super) fn separate(raw: &Value) -> Result<(Value, IfcxContent), IfccadReport> {
    let nodes = raw["data"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let path = |node: &Value| node["path"].as_str().unwrap_or_default().to_owned();
    let cad_paths: BTreeSet<_> = nodes.iter().filter(|n| is_cad_node(n)).map(path).collect();
    let is_entity = |node: &&Value| attributes(node).any(|(key, _)| key == "ifccad::entity");
    let entities: BTreeSet<_> = nodes.iter().filter(is_entity).map(path).collect();
    let mut content = IfcxContent {
        header: raw["header"].as_object().cloned().unwrap_or_default(),
        imports: raw["imports"].as_array().cloned().unwrap_or_default(),
        schemas: raw["schemas"].as_object().cloned().unwrap_or_default(),
        nodes: BTreeMap::new(),
    };
    content
        .header
        .retain(|key, _| !IfcxContent::HEADER_MEMBERS.contains(&key.as_str()));
    content
        .imports
        .retain(|import| !profile::is_profile(import));
    content.schemas.retain(|key, _| !is_cad(key));
    let mut cad = Vec::with_capacity(cad_paths.len());
    for value in nodes {
        let path = path(value);
        if !cad_paths.contains(&path) {
            let node = node(value, &path)?;
            if content.nodes.insert(path.clone(), node).is_some() {
                return Err(failure("IFCCAD-WIRE-006", &path, "duplicate path"));
            }
            continue;
        }
        let links = Links::of(value);
        let mut own = Map::new();
        let mut other = Map::new();
        for (member, value) in value.as_object().into_iter().flatten() {
            let (cad, foreign) = match (member.as_str(), value) {
                ("path", _) => (Some(value.clone()), None),
                ("attributes", Value::Object(all)) => part(all, |key, _| is_cad(key)),
                ("children", Value::Object(all)) => part(all, |name, target| {
                    let numbered = name.bytes().all(|digit| digit.is_ascii_digit());
                    let target = target.as_str();
                    match links {
                        Links::Drawing => {
                            target.is_some_and(|t| cad_paths.contains(t) && !entities.contains(t))
                        }
                        Links::Numbered => numbered,
                        Links::Parts => target
                            .and_then(|t| t.strip_prefix(path.as_str()))
                            .is_some_and(|below| below.starts_with('/')),
                        Links::Cad => numbered || target.is_some_and(|t| cad_paths.contains(t)),
                        Links::None => false,
                    }
                }),
                ("attributes" | "children", _) => (Some(value.clone()), None),
                _ => (None, Some(value.clone())),
            };
            own.extend(cad.map(|value| (member.clone(), value)));
            other.extend(foreign.map(|value| (member.clone(), value)));
        }
        if matches!(links, Links::Drawing) {
            // The drawing names each part once, so a second name would vanish.
            let mut named = BTreeSet::new();
            let children = own.get("children").and_then(Value::as_object);
            if !(children.into_iter().flat_map(Map::values)).all(|t| named.insert(t.as_str())) {
                let twice = "the drawing links to one of its parts twice";
                return Err(failure("IFCCAD-WIRE-006", &path, twice));
            }
        }
        cad.push(Value::Object(own));
        let node = node(&Value::Object(other), &path)?;
        if !node.is_empty() {
            content.nodes.insert(path, node);
        }
    }
    let mut graph = Map::new();
    for member in ["header", "imports", "schemas"] {
        graph.extend(
            raw.get(member)
                .map(|value| (member.to_owned(), value.clone())),
        );
    }
    graph.insert("data".into(), Value::Array(cad));
    Ok((Value::Object(graph), content))
}

fn part(
    all: &Map<String, Value>,
    is_own: impl Fn(&str, &Value) -> bool,
) -> (Option<Value>, Option<Value>) {
    let (own, other): (Vec<_>, Vec<_>) = all.iter().partition(|(key, value)| is_own(key, value));
    let map = |entries: Vec<(&String, &Value)>| {
        let entries = entries
            .into_iter()
            .map(|(key, value)| (key.clone(), value.clone()));
        Value::Object(entries.collect())
    };
    let other = (!other.is_empty()).then(|| map(other));
    (Some(map(own)), other)
}

#[derive(Serialize)]
pub(super) struct ComposedNode<'a> {
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    children: Option<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inherits: Option<&'a BTreeMap<String, Option<String>>>,
    #[serde(skip_serializing_if = "Map::is_empty")]
    attributes: Map<String, Value>,
}

pub(super) fn compose(cad: Vec<NodeOut>, content: &IfcxContent) -> Vec<ComposedNode<'_>> {
    let mut remaining: BTreeMap<_, _> = content.nodes.iter().collect();
    let mut nodes: Vec<_> = cad
        .into_iter()
        .map(|node| {
            let added = remaining.remove(&node.path);
            join(node.path, node.children, node.attributes, added)
        })
        .collect();
    nodes.extend(
        remaining
            .into_iter()
            .map(|(path, node)| join(path.clone(), None, Map::new(), Some(node))),
    );
    nodes
}

fn join(
    path: String,
    mut children: Option<Map<String, Value>>,
    mut attributes: Map<String, Value>,
    added: Option<&IfcxNode>,
) -> ComposedNode<'_> {
    if let Some(added) = added {
        for (name, child) in &added.children {
            children
                .get_or_insert_default()
                .entry(name)
                .or_insert_with(|| child.clone().map_or(Value::Null, Value::String));
        }
        attributes.extend(added.attributes.clone());
    }
    ComposedNode {
        path,
        children,
        inherits: added.map(|a| &a.inherits).filter(|i| !i.is_empty()),
        attributes,
    }
}
