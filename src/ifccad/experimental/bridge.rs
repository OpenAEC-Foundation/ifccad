//! The 0.15 adapter owns the numeric identifiers. Scope them by drawing and
//! domain, so a layout, block and entity with the same number never alias.
use super::{Error, Node};
use serde_json::Value;
use std::collections::BTreeMap;

pub(super) const ROOT: &str = "ifccad::drawing";
const DOMAINS: &[(&str, &str)] = &[
    (ROOT, "drawing"),
    ("ifccad::dimensionGraphics", "graphics"),
    ("ifccad::dimensionGraphicsPart", "part"),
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
    let domain = domain(node)?;
    if matches!(domain, "graphics" | "part") {
        return node
            .path
            .strip_prefix(&stem(drawing, "entity"))
            .and_then(|p| p.split_once('/'))
            .and_then(|(id, _)| id.parse().ok())
            .ok_or_else(|| Error::Graph("invalid dimension graphics owner".into()));
    }
    let stem = stem(drawing, domain);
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

// Graphics have no native handles. Preserve the owner ID and recover the
// native /pN address from the validated order, never JSON map iteration.
pub(super) fn graphics_parts<'a>(
    nodes: &'a [Node],
    numbers: &Numbers,
) -> Result<BTreeMap<&'a str, (u64, usize)>, Error> {
    let mut parts = BTreeMap::new();
    for node in nodes
        .iter()
        .filter(|n| n.attributes.contains_key("ifccad::dimensionGraphics"))
    {
        let owner = numbers.get(node)?;
        let order = super::order::DRAW;
        let targets = super::order::validate(
            &node.path,
            order,
            &node.children,
            node.attributes.get(order),
        )?;
        for (i, p) in targets.into_iter().enumerate() {
            if parts.insert(p, (owner, i)).is_some() {
                return Err(Error::Graph("duplicate graphics part".into()));
            }
        }
    }
    Ok(parts)
}

// The writer verifies a save against the caller's exact in-memory numbers.
// Fresh opens reconstruct compact per-domain numbers without a sidecar.
#[derive(Default)]
pub(super) struct Numbers {
    pub ids: BTreeMap<String, u64>,
    pub fields: serde_json::Map<String, Value>,
}

const COUNTERS: &[(&str, &str)] = &[
    ("entity", "nextEntityId"),
    ("layer", "nextLayerId"),
    ("layout", "nextLayoutId"),
    ("block", "nextBlockId"),
    ("linePattern", "nextLinePatternId"),
    ("externalSource", "nextExternalSourceId"),
    ("ifcView", "nextIfcViewId"),
    ("ifcXrefDefinition", "nextIfcXrefDefinitionId"),
    ("ucs", "nextUcsId"),
    ("modelWindow", "nextModelWindowId"),
    ("annotationScale", "nextAnnotationScaleId"),
    ("multiLeaderStyle", "nextMultiLeaderStyleId"),
    ("annotationView", "nextAnnotationViewId"),
    ("textStyle", "nextTextStyleId"),
    ("dimensionStyle", "nextDimensionStyleId"),
    ("tableStyle", "nextTableStyleId"),
    ("tableDataLink", "nextTableDataLinkId"),
    ("dataTable", "nextDataTableId"),
    ("preservationRecord", "nextPreservationRecordId"),
];

impl Numbers {
    pub fn extract(&mut self, root: &mut Value) {
        for name in COUNTERS
            .iter()
            .map(|(_, name)| *name)
            .chain(["profileVersion"])
        {
            if let Some(value) = root.as_object_mut().unwrap().remove(name) {
                self.fields.insert(name.into(), value);
            }
        }
    }

    pub fn allocate(nodes: &[Node]) -> Result<Self, Error> {
        let mut out = Self::default();
        let mut next = BTreeMap::new();
        // Reordering data or changing drawOrder must not move existing bindings.
        let mut sorted: Vec<_> = nodes.iter().collect();
        sorted.sort_unstable_by_key(|n| &n.path);
        for n in sorted {
            let role = domain(n)?;
            if matches!(role, "graphics" | "part") {
                continue;
            }
            let counter = next
                .entry(role)
                .or_insert(if role == "linePattern" { 0 } else { 1 });
            out.ids.insert(n.path.clone(), *counter);
            *counter += 1;
        }
        for (domain, name) in COUNTERS {
            if *domain != "preservationRecord" {
                out.fields.insert(
                    (*name).into(),
                    Value::from(next.get(domain).copied().unwrap_or(1)),
                );
            }
        }
        out.fields
            .insert("profileVersion".into(), Value::from("0.15.0"));
        // Graphics and their ordered parts share the owning dimension's number.
        for n in nodes
            .iter()
            .filter(|n| n.attributes.contains_key("ifccad::dimension"))
        {
            for target in n.children.values() {
                let key = super::key(target)?;
                let owner = out.get(n)?;
                if out.ids.insert(key.into(), owner).is_some() {
                    return Err(Error::Graph("invalid dimension graphics ownership".into()));
                }
            }
        }
        Ok(out)
    }

    pub fn get(&self, n: &Node) -> Result<u64, Error> {
        self.ids
            .get(&n.path)
            .copied()
            .ok_or_else(|| Error::Graph(format!("unresolved CAD identity {}", n.path)))
    }
}
