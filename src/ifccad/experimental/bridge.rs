//! The native adapter owns the numeric identifiers. Scope them by drawing and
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
    ("ifccad::opaqueEntity", "entity"),
    (super::preservation::GROUP, "preservation"),
    (super::preservation::RECORD, "record"),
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
        "record" => format!("/cad/d{drawing}/preservation/r"),
        _ => format!("/cad/d{drawing}/{role}/"),
    }
}

pub(super) fn native_id(node: &Node, drawing: u64) -> Result<u64, Error> {
    let domain = domain(node)?;
    if domain == "preservation" {
        return Ok(0);
    }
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
        "preservation" => return Ok("preservation".into()),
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
                    | "nativeLayer"
                    | "preservationRecord"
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
// Fresh opens reconstruct one compact number range without a sidecar.
#[derive(Default)]
pub(super) struct Numbers {
    pub ids: BTreeMap<String, u64>,
    // Exact native targets of soft references for the writer's readback.
    pub missing: Links,
    pub fields: serde_json::Map<String, Value>,
}

// A new CAD document owns the low-numbered table handles.
pub(super) const FIRST_HANDLE: u64 = 0x10;

const COUNTERS: &[&str] = &[
    "nextEntityId",
    "nextLayerId",
    "nextLayoutId",
    "nextBlockId",
    "nextLinePatternId",
    "nextExternalSourceId",
    "nextIfcViewId",
    "nextIfcXrefDefinitionId",
    "nextUcsId",
    "nextModelWindowId",
    "nextAnnotationScaleId",
    "nextMultiLeaderStyleId",
    "nextAnnotationViewId",
    "nextTextStyleId",
    "nextDimensionStyleId",
    "nextTableStyleId",
    "nextTableDataLinkId",
    "nextDataTableId",
    "nextPreservationRecordId",
];

impl Numbers {
    pub fn extract(&mut self, root: &mut Value) {
        for name in COUNTERS.iter().copied().chain(["profileVersion"]) {
            if let Some(value) = root.as_object_mut().unwrap().remove(name) {
                self.fields.insert(name.into(), value);
            }
        }
    }

    pub fn allocate(
        nodes: &[Node],
        pins: &BTreeMap<String, u64>,
        high: u64,
    ) -> Result<Self, Error> {
        let mut out = Self::default();
        let mut next = FIRST_HANDLE.max(
            high.checked_add(1)
                .ok_or_else(|| Error::Graph("CAD source handle range exhausted".into()))?,
        );
        // Reordering data or changing drawOrder must not move existing bindings.
        let mut sorted: Vec<_> = nodes.iter().collect();
        sorted.sort_unstable_by_key(|n| &n.path);
        for n in sorted {
            let id = match domain(n)? {
                // The root is a scope, graphics belong to their dimension.
                "drawing" => 1,
                "preservation" => 0,
                "graphics" | "part" => continue,
                _ if pins.contains_key(&n.path) => pins[&n.path],
                _ => {
                    let id = next;
                    next = next
                        .checked_add(1)
                        .ok_or_else(|| Error::Graph("CAD handle range exhausted".into()))?;
                    id
                }
            };
            out.ids.insert(n.path.clone(), id);
        }
        for name in COUNTERS {
            out.fields.insert((*name).into(), Value::from(next));
        }
        out.fields.insert(
            "profileVersion".into(),
            Value::from(crate::ifccad::profile::PROFILE_VERSION),
        );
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

    pub fn reserve_absent(&mut self) -> Result<u64, Error> {
        let id = self.fields["nextEntityId"].as_u64().unwrap();
        let next = id
            .checked_add(1)
            .ok_or_else(|| Error::Graph("CAD identity range exhausted".into()))?;
        for name in COUNTERS {
            self.fields.insert((*name).into(), Value::from(next));
        }
        Ok(id)
    }

    pub fn get(&self, n: &Node) -> Result<u64, Error> {
        self.ids
            .get(&n.path)
            .copied()
            .ok_or_else(|| Error::Graph(format!("unresolved CAD identity {}", n.path)))
    }
}
