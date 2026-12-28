use super::IfccadReport;
use crate::ifccad::diagnostics::failure;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub(crate) const CAD_NAMESPACE: &str = "ifccad::";
const CAD_PROFILES: &str = "urn:example:ifccad:";
const RULE: &str = "IFCCAD-WIRE-006";

/// Everything an IFCX file holds besides its CAD drawing.
///
/// A node at the path of a CAD object adds to that object, as same-path IFCX
/// fragments do. CAD information itself belongs in the typed document and is
/// rejected here.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct IfcxContent {
    /// Header members beyond the ones in `IfccadHeader`.
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub header: Map<String, Value>,
    /// Imports beyond the CAD profile, in file order.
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

    pub fn is_empty(&self) -> bool {
        self.header.is_empty()
            && self.imports.is_empty()
            && self.schemas.is_empty()
            && self.nodes.is_empty()
    }

    pub(crate) fn validate(&self) -> Result<(), IfccadReport> {
        let reserved = |location: String| {
            Err(failure(
                RULE,
                &location,
                "CAD information belongs in the drawing, not in its IFCX content",
            ))
        };
        if let Some(key) = Self::HEADER_MEMBERS
            .iter()
            .find(|k| self.header.contains_key(**k))
        {
            return reserved(format!("/header/{key}"));
        }
        for import in &self.imports {
            let Some(uri) = import["uri"].as_str().filter(|uri| !uri.is_empty()) else {
                return Err(failure(RULE, "/imports", "an import needs a uri"));
            };
            if uri.starts_with(CAD_PROFILES) {
                return reserved("/imports".into());
            }
        }
        if let Some(key) = self.schemas.keys().find(|k| k.starts_with(CAD_NAMESPACE)) {
            return reserved(format!("/schemas/{key}"));
        }
        for (path, node) in &self.nodes {
            if path.is_empty() {
                return Err(failure(RULE, "/data", "an IFCX node needs a path"));
            }
            if let Some(key) = node
                .attributes
                .keys()
                .find(|k| k.starts_with(CAD_NAMESPACE))
            {
                return reserved(format!("{path}/{key}"));
            }
        }
        Ok(())
    }
}
