use super::encode::NodeOut;
use super::PROFILE_URI;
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

pub(super) fn read(raw: &Value) -> Result<IfcxContent, IfccadReport> {
    let nodes = raw["data"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let path = |node: &Value| node["path"].as_str().unwrap_or_default().to_owned();
    let cad_paths: BTreeSet<_> = nodes.iter().filter(|n| is_cad_node(n)).map(path).collect();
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
        .retain(|import| import["uri"] != PROFILE_URI);
    content.schemas.retain(|key, _| !is_cad(key));
    for value in nodes {
        let path = path(value);
        let mut node = node(value, &path)?;
        if cad_paths.contains(&path) {
            node.attributes.retain(|key, _| !is_cad(key));
            node.children
                .retain(|_, target| !target.as_ref().is_some_and(|t| cad_paths.contains(t)));
            if node.is_empty() {
                continue;
            }
        }
        content.nodes.insert(path, node);
    }
    Ok(content)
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
