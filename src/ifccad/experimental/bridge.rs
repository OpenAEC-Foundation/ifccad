//! The 0.15 adapter owns the numeric identifiers. Scope them by drawing and
//! domain, so a layout, block and entity with the same number never alias.
use super::{Error, Node};
use serde_json::Value;
use std::collections::BTreeMap;

pub(super) const NATIVE_ID: &str = "ifccad::experiment::nativeId";
pub(super) const ROOT: &str = "ifccad::drawing";
const DOMAINS: &[(&str, &str)] = &[
    (ROOT, "drawing"),
    ("ifccad::entity", "entity"),
    ("ifccad::blockDefinition", "block"),
    ("ifccad::layout", "layout"),
    ("ifccad::layer", "layer"),
    ("ifccad::linePattern", "linePattern"),
    ("ifccad::annotationScale", "annotationScale"),
    ("ifccad::annotationView", "annotationView"),
    ("ifccad::textStyle", "textStyle"),
    ("ifccad::dimensionStyle", "dimensionStyle"),
    ("ifccad::modelWindow", "modelWindow"),
    ("ifccad::ucsDefinition", "ucs"),
    ("ifccad::externalSource", "externalSource"),
    ("ifccad::ifcView", "ifcView"),
    ("ifccad::ifcXrefDefinition", "ifcXrefDefinition"),
    ("ifccad::multiLeaderStyle", "multiLeaderStyle"),
    ("ifccad::tableStyle", "tableStyle"),
    ("ifccad::tableDataLink", "tableDataLink"),
    ("ifccad::dataTable", "dataTable"),
];

pub(super) fn domain(node: &Node) -> Result<&'static str, Error> {
    let mut found = DOMAINS
        .iter()
        .filter(|(k, _)| node.attributes.contains_key(*k));
    match (found.next(), found.next()) {
        (Some((_, role)), None) => Ok(role),
        _ => Err(Error::Graph(format!(
            "unsupported or ambiguous node {}",
            node.path
        ))),
    }
}

pub(super) fn stem(drawing: u64, role: &str) -> String {
    match role {
        "drawing" => "/cad/d".into(),
        "entity" => format!("/cad/d{drawing}/e"),
        _ => format!("/cad/d{drawing}/{role}/"),
    }
}

pub(super) fn native_id(node: &Node, drawing: u64) -> Result<u64, Error> {
    let stem = stem(drawing, domain(node)?);
    node.path
        .strip_prefix(&stem)
        .and_then(|v| v.parse().ok())
        .ok_or_else(|| Error::Graph(format!("unsupported source path {}", node.path)))
}

pub(super) fn root_key(node: &Node, id: u64) -> Result<String, Error> {
    let prefix = match domain(node)? {
        "layout" if node.attributes["ifccad::layout"]["kind"] == "Model" => {
            return Ok("model".into())
        }
        "layout" => "paper",
        "modelWindow" => "window",
        "drawing" | "entity" => {
            return Err(Error::Graph(format!("invalid drawing child {}", node.path)))
        }
        other => other,
    };
    Ok(format!("{prefix}{id}"))
}

pub(super) type Links = BTreeMap<String, String>;
pub(super) fn resolve(links: &Links, key: &str) -> Result<String, Error> {
    links
        .get(key)
        .cloned()
        .ok_or_else(|| Error::Graph(format!("unresolved reference {key}")))
}

// Only reference-bearing fields may be translated. A text run, label or
// resource name may literally equal a CAD path or a node UUID.
pub(super) fn remap(
    value: &mut Value,
    links: &Links,
    key: &str,
    parent: &str,
) -> Result<(), Error> {
    match value {
        Value::Array(values) => {
            for v in values {
                remap(v, links, key, parent)?;
            }
        }
        Value::Object(obj) => {
            let role = obj
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or(key)
                .to_owned();
            for (k, v) in obj {
                remap(v, links, k, &role)?;
            }
        }
        Value::String(s) => {
            let reference = matches!(
                key,
                "layer"
                    | "scaleId"
                    | "modelWindows"
                    | "activeLayout"
                    | "currentLayer"
                    | "activeModelWindow"
                    | "currentScale"
                    | "textStyle"
                    | "symbolSource"
                    | "annotationEntity"
                    | "secondaryAttributes"
                    | "ifcDefinition"
                    | "dimensionStyle"
                    | "plotStyleSource"
                    | "primarySource"
                    | "annotationScale"
                    | "viewport"
                    | "ucs"
                    | "frozenLayers"
                    | "entityId"
                    | "model"
                    | "view"
                    | "source"
                    | "definition"
                    | "linePattern"
                    | "boundary"
                    | "block"
            ) || (key == "style" && !matches!(parent, "grid" | "snap"))
                || (key == "value" && matches!(parent, "Object" | "linePattern"))
                || (key == "path" && parent == "target");
            if reference {
                if let Some(mapped) = links.get(s) {
                    *s = mapped.clone();
                } else if s.starts_with("/cad/") || uuid::Uuid::try_parse(s).is_ok() {
                    return Err(Error::Graph(format!("unresolved {key} reference {s}")));
                }
            } else if s.starts_with("/cad/")
                && !matches!(
                    key,
                    "name"
                        | "text"
                        | "description"
                        | "tag"
                        | "prompt"
                        | "label"
                        | "content"
                        | "value"
                        | "title"
                )
            {
                return Err(Error::Graph(format!("unsupported path-like field {key}")));
            }
        }
        _ => {}
    }
    Ok(())
}
