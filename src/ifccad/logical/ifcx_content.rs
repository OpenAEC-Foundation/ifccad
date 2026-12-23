// Generic content model from IFCCAD #45 (e2630d9).
use super::IfccadReport;
use crate::ifccad::diagnostics::failure;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Additional IFCX content alongside a CAD drawing.
///
/// A node at the path of a CAD object adds to that object, as same-path IFCX
/// fragments do. CAD information itself belongs in the typed document and stays
/// separate from this content.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct IfcxContent {
    /// Header members beyond the ones in `IfccadHeader`.
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub header: Map<String, Value>,
    /// Imports beyond the selected CAD schema, in file order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<Value>,
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub schemas: Map<String, Value>,
    /// Nodes by path.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub nodes: BTreeMap<String, IfcxNode>,
}

/// One composed IFCX node. A null child keeps its IFCX meaning.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct IfcxNode {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub children: BTreeMap<String, Option<String>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub inherits: BTreeMap<String, Option<String>>,
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub attributes: Map<String, Value>,
}

impl IfcxNode {
    pub fn is_empty(&self) -> bool {
        self.children.is_empty() && self.inherits.is_empty() && self.attributes.is_empty()
    }
}

impl IfcxContent {
    pub(crate) const HEADER_MEMBERS: [&'static str; 5] =
        ["id", "ifcxVersion", "dataVersion", "author", "timestamp"];

    pub(crate) fn validate(&self) -> Result<(), IfccadReport> {
        let invalid = |path: &str, message: &str| failure("IFCCAD-WIRE-006", path, message);
        if let Some(key) = Self::HEADER_MEMBERS
            .iter()
            .find(|k| self.header.contains_key(**k))
        {
            return Err(invalid(
                &format!("/header/{key}"),
                "duplicate CAD header field",
            ));
        }
        for import in &self.imports {
            let uri = import["uri"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| invalid("/imports", "missing URI"))?;
            if uri.starts_with("urn:example:ifccad:") {
                return Err(invalid("/imports", "conflicting CAD profile import"));
            }
        }
        if let Some(key) = self.schemas.keys().find(|k| k.starts_with("ifccad::")) {
            return Err(invalid(
                &format!("/schemas/{key}"),
                "reserved CAD declaration",
            ));
        }
        for (path, node) in &self.nodes {
            if path.is_empty() {
                return Err(invalid("/data", "empty IFCX path"));
            }
            if let Some(key) = node.attributes.keys().find(|k| k.starts_with("ifccad::")) {
                return Err(invalid(&format!("{path}/{key}"), "reserved CAD property"));
            }
        }
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.header.is_empty()
            && self.imports.is_empty()
            && self.schemas.is_empty()
            && self.nodes.is_empty()
    }
}
