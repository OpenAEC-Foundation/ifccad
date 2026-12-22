fn initial_workspace_id() -> u64 {
    1
}
use super::*;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

fn table_resource_nodes<T: serde::de::DeserializeOwned>(
    nodes: &BTreeMap<String, &Value>,
    prefix: &str,
    kind: &str,
    paths: &mut BTreeSet<String>,
) -> Result<Vec<(u64, T)>, IfccadReport> {
    let role = format!("ifccad::{kind}");
    let path_prefix = format!("{prefix}/{kind}/");
    let mut resources = Vec::new();
    for (path, node) in nodes {
        if let Some(value) = attr(node, &role) {
            super::supplemental::validate_value(&role, value, path)?;
            if node["attributes"]
                .as_object()
                .is_none_or(|attrs| attrs.len() != 1)
                || node.get("children").is_some_and(|children| {
                    !children.as_object().is_some_and(serde_json::Map::is_empty)
                })
            {
                return Err(problem(format!(
                    "{path} {kind} has incompatible role or children"
                )));
            }
            let id = numbered(path, &path_prefix)?;
            let mut value = value.clone();
            if kind == "tableDataLink" {
                super::table_sources::decode_settings_source(&mut value, prefix, path)?;
            }
            let settings = serde_json::from_value(value)
                .map_err(|error| problem(format!("{path} invalid {kind}: {error}")))?;
            paths.insert(path.clone());
            resources.push((id, settings));
        }
    }
    resources.sort_by_key(|(id, _)| *id);
    Ok(resources)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DrawingValue {
    #[serde(default)]
    instance_clip_frame: IfccadClipFrameMode,
    #[serde(default = "initial_workspace_id")]
    next_table_data_link_id: u64,
    #[serde(default = "initial_workspace_id")]
    next_data_table_id: u64,
    #[serde(default = "initial_workspace_id")]
    next_table_style_id: u64,
    #[serde(default = "initial_workspace_id")]
    next_multi_leader_style_id: u64,
    #[serde(default)]
    attribute_visibility: IfccadAttributeVisibility,
    #[serde(default, deserialize_with = "crate::dimension::present_option")]
    annotation_settings: Option<IfccadDrawingAnnotationSettings>,
    #[serde(default, deserialize_with = "super::presentation::present")]
    point_display: Option<Value>,
    #[serde(default, rename = "modelWindows")]
    _model_windows: Option<Vec<String>>,
    profile_version: String,
    length_unit: String,
    next_entity_id: u64,
    next_layer_id: u64,
    next_layout_id: u64,
    next_block_id: u64,
    next_line_pattern_id: u64,
    #[serde(default = "initial_workspace_id")]
    next_external_source_id: u64,
    #[serde(default = "initial_workspace_id")]
    next_ifc_view_id: u64,
    #[serde(default = "initial_workspace_id")]
    next_ifc_xref_definition_id: u64,
    next_text_style_id: Option<u64>,
    #[serde(default, deserialize_with = "crate::dimension::present_option")]
    next_dimension_style_id: Option<u64>,
    next_preservation_record_id: Option<u64>,
    #[serde(default = "initial_workspace_id")]
    next_ucs_id: u64,
    #[serde(default = "initial_workspace_id")]
    next_model_window_id: u64,
    next_annotation_scale_id: u64,
    #[serde(default = "initial_workspace_id")]
    next_annotation_view_id: u64,
    #[serde(default = "crate::ifccad::logical::patterns::one")]
    line_pattern_scale: f64,
    plot_style_mode: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LayoutValue {
    #[serde(
        default,
        rename = "plotStyleSource",
        deserialize_with = "crate::dimension::present_option"
    )]
    _plot_style_source: Option<String>,
    #[serde(default, deserialize_with = "crate::dimension::present_option")]
    annotation_state: Option<super::annotation_policy::State>,
    bounds_quality: Option<IfccadBoundsQuality>,
    kind: String,
    tab_index: u32,
    name: Option<String>,
    media: Option<Value>,
    limits: Option<Value>,
    limits_checking: Option<bool>,
    paper_space_linetype_scaling: Option<bool>,
    plot_settings: Option<Value>,
    bounds: Option<IfccadBounds3d>,
}
impl LayoutValue {
    fn output(&self) -> Option<IfccadLayoutSettings> {
        let mut v = serde_json::json!({});
        for (key, value) in [
            ("media", &self.media),
            ("limits", &self.limits),
            ("plotSettings", &self.plot_settings),
        ] {
            if let Some(value) = value {
                v[key] = value.clone();
            }
        }
        if let Some(b) = self.limits_checking {
            v["limitsChecking"] = serde_json::json!(b);
        }
        if let Some(b) = self.paper_space_linetype_scaling {
            v["paperSpaceLinetypeScaling"] = serde_json::json!(b);
        }
        super::layout::decode_output(&v)
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LayerValue {
    #[serde(
        default,
        rename = "plotStyle",
        deserialize_with = "crate::dimension::present_option"
    )]
    _plot_style: Option<IfccadPlotStyle>,
    name: String,
    #[serde(default, deserialize_with = "super::presentation::present")]
    description: Option<String>,
    #[serde(default = "default_enabled")]
    visible: bool,
    #[serde(default)]
    frozen: bool,
    #[serde(default)]
    locked: bool,
    #[serde(default = "default_enabled")]
    plottable: bool,
    #[serde(default)]
    frozen_in_new_viewports: bool,
    appearance: super::wire::LayerAppearance,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DefinitionValue {
    #[serde(default)]
    annotation: IfccadAnnotationDefinition,
    #[serde(default)]
    description: String,
    #[serde(default)]
    anonymous: bool,
    #[serde(default = "default_enabled")]
    explodable: bool,
    #[serde(default)]
    uniform_scaling: bool,
    bounds_quality: Option<IfccadBoundsQuality>,
    name: String,
    base_point: [f64; 3],
    insertion_unit: String,
    bounds: Option<IfccadBounds3d>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EntityValue {
    #[serde(
        default,
        rename = "plotStyle",
        deserialize_with = "crate::dimension::present_option"
    )]
    _plot_style: Option<IfccadPlotStyle>,
    #[serde(default = "default_enabled")]
    visible: bool,
    #[serde(default = "crate::ifccad::logical::patterns::one")]
    line_pattern_scale: f64,
    layer: String,
    #[serde(
        default,
        rename = "appearance",
        deserialize_with = "super::presentation::present"
    )]
    _appearance: Option<Value>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InstanceValue {
    definition: String,
    transform: super::wire::BlockTransformValue,
}

pub(super) fn problem(message: impl Into<String>) -> IfccadReport {
    crate::ifccad::diagnostics::failure("IFCCAD-WIRE-004", "/", message)
}
fn default_enabled() -> bool {
    true
}
fn preservation_node_role(node: &Value, key: &str) -> Result<(), IfccadReport> {
    let attributes = node["attributes"]
        .as_object()
        .ok_or_else(|| problem("preservation node attributes required"))?;
    if attributes
        .keys()
        .any(|name| name.starts_with("ifccad::") && name != key)
    {
        return Err(problem(
            "preservation node has an incompatible CAD attribute role",
        ));
    }
    Ok(())
}
fn attr<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    node.get("attributes")?.get(key)
}
fn required<T: for<'de> Deserialize<'de>>(node: &Value, key: &str) -> Result<T, IfccadReport> {
    let path = node["path"].as_str().unwrap_or("(unknown path)");
    let value = attr(node, key).ok_or_else(|| {
        crate::ifccad::diagnostics::failure(
            super::supplemental::rule_id(key),
            &format!("{path}/{key}"),
            "missing required attribute",
        )
    })?;
    super::supplemental::validate_value(key, value, path)?;
    let parsed = serde_json::from_value(value.clone()).map_err(|e| {
        crate::ifccad::diagnostics::failure(
            super::supplemental::rule_id(key),
            &format!("{path}/{key}"),
            e.to_string(),
        )
    })?;
    Ok(parsed)
}
pub(super) fn numbered(path: &str, prefix: &str) -> Result<u64, IfccadReport> {
    let suffix = path.strip_prefix(prefix).ok_or_else(|| {
        crate::ifccad::diagnostics::failure(
            "IFCCAD-ID-001",
            path,
            format!("invalid CAD path; expected {prefix}N"),
        )
    })?;
    let number = suffix.parse::<u64>().map_err(|_| {
        crate::ifccad::diagnostics::failure("IFCCAD-ID-001", path, "invalid CAD path")
    })?;
    if number.to_string() != suffix {
        return Err(crate::ifccad::diagnostics::failure(
            "IFCCAD-ID-001",
            path,
            "noncanonical CAD path",
        ));
    }
    Ok(number)
}
fn drawing_prefix(id: u64) -> String {
    format!("/cad/d{id}")
}
fn node_map(raw: &Value) -> Result<BTreeMap<String, &Value>, IfccadReport> {
    let mut nodes = BTreeMap::new();
    for node in raw["data"]
        .as_array()
        .ok_or_else(|| problem("IFCX data must be an array"))?
    {
        for key in ["ifccad::layout", "ifccad::blockDefinition"] {
            if attr(node, key)
                .and_then(|v| v.get("boundsQuality"))
                .is_some_and(Value::is_null)
            {
                return Err(problem(
                    "explicit null boundsQuality is invalid; omit absent quality",
                ));
            }
            if attr(node, key)
                .and_then(|v| v.get("bounds"))
                .is_some_and(Value::is_null)
            {
                return Err(problem(
                    "explicit null bounds are invalid; omit absent bounds",
                ));
            }
        }

        let path = node
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| problem("IFCX node needs string path"))?;
        if nodes.insert(path.to_owned(), node).is_some() {
            return Err(problem(format!("duplicate path {path}")));
        }
    }
    Ok(nodes)
}
fn children(node: &Value) -> Result<Vec<String>, IfccadReport> {
    let path = node["path"].as_str().unwrap_or("(unknown path)");
    let mut ordered = BTreeMap::<usize, String>::new();
    if let Some(children) = node.get("children") {
        for (key, value) in children
            .as_object()
            .ok_or_else(|| problem(format!("{path} children must be a map")))?
        {
            if key.chars().all(|c| c.is_ascii_digit()) && !key.is_empty() {
                let index = key
                    .parse::<usize>()
                    .map_err(|_| problem(format!("{path} child key out of range")))?;
                if index.to_string() != *key {
                    return Err(problem(format!("{path} noncanonical child key {key}")));
                }
                let target = value
                    .as_str()
                    .ok_or_else(|| problem(format!("{path} child {key} must reference a path")))?;
                ordered.insert(index, target.to_owned());
            }
        }
    }
    for (expected, actual) in ordered.keys().enumerate() {
        if expected != *actual {
            return Err(problem(format!("{path} numbered children have a gap")));
        }
    }
    Ok(ordered.into_values().collect())
}
fn entity(
    node: &Value,
    prefix: &str,
    layer_paths: &BTreeMap<String, u64>,
    block_paths: &BTreeMap<String, u64>,
    pattern_paths: &BTreeMap<String, IfccadLinePatternId>,
    style_paths: &BTreeMap<String, IfccadTextStyleId>,
    leaders: Option<&mut super::leader_graph::Reader<'_>>,
) -> Result<IfccadEntity, IfccadReport> {
    let path = node["path"].as_str().unwrap();
    let id = numbered(path, &format!("{prefix}/e"))?;
    if let Some(value) = attr(node, "ifccad::opaqueEntity") {
        let attributes = node["attributes"]
            .as_object()
            .ok_or_else(|| problem("opaque attributes required"))?;
        if attributes
            .keys()
            .any(|k| k.starts_with("ifccad::") && k != "ifccad::opaqueEntity")
        {
            return Err(problem("opaque and native attributes cannot coexist"));
        }
        super::supplemental::validate_value("ifccad::opaqueEntity", value, path)?;
        return super::preservation::decode_opaque(value, id, prefix, pattern_paths);
    }
    // Retain specific mode/value diagnostics before the broad schema supplement.
    let appearance = super::wire::decode_native_appearance(
        node["attributes"]["ifccad::entity"].get("appearance"),
        pattern_paths,
    )
    .map_err(|report| {
        crate::ifccad::diagnostics::context(
            report,
            "IFCCAD-APPEARANCE-001",
            &format!("{path}/ifccad::entity/appearance"),
        )
    })?;
    let value: EntityValue = required(node, "ifccad::entity")?;
    let layer_id = *layer_paths.get(&value.layer).ok_or_else(|| {
        crate::ifccad::diagnostics::failure(
            "IFCCAD-APPEARANCE-001",
            &format!("{path}/ifccad::entity/layer"),
            format!("unresolved layer {}", value.layer),
        )
    })?;
    let attrs = node
        .get("attributes")
        .and_then(Value::as_object)
        .ok_or_else(|| problem(format!("{path} missing attributes")))?;
    let kind = decode_payload(
        attrs,
        prefix,
        path,
        block_paths,
        style_paths,
        pattern_paths,
        leaders,
    )?;
    Ok(IfccadEntity::Native(IfccadNativeEntity {
        id,
        visible: value.visible,
        layer_id,
        appearance,
        line_pattern_scale: value.line_pattern_scale,
        kind,
    }))
}
pub(super) fn appearance_modes(value: &Value, path: &str) -> Result<(), IfccadReport> {
    let modes = value
        .as_object()
        .ok_or_else(|| problem(format!("{path} missing entity appearance")))?;
    if modes.len() != 4 {
        return Err(problem(format!(
            "{path} appearance requires exactly four native properties"
        )));
    }
    for property in ["color", "opacity", "linePattern", "lineWeight"] {
        let fields = modes
            .get(property)
            .and_then(Value::as_object)
            .ok_or_else(|| problem(format!("{path} missing {property} appearance mode")))?;
        let mode = fields
            .get("mode")
            .and_then(Value::as_str)
            .ok_or_else(|| problem(format!("{path} missing {property} mode")))?;
        let valid = match mode {
            "Explicit" => fields.len() == 2 && fields.contains_key("value"),
            "ByLayer" | "ByBlock" => fields.len() == 1,
            _ => false,
        };
        if !valid {
            return Err(problem(format!(
                "{path} invalid {property} mode/value combination"
            )));
        }
    }
    Ok(())
}
pub(crate) fn project(raw: &Value) -> Result<IfccadDocument, IfccadReport> {
    let owner = raw["data"]
        .as_array()
        .and_then(|nodes| {
            nodes
                .iter()
                .find(|node| attr(node, "ifccad::drawing").is_some())
        })
        .and_then(|node| node["path"].as_str())
        .unwrap_or("/");
    project_inner(raw)
        .map_err(|report| crate::ifccad::diagnostics::context(report, "IFCCAD-WIRE-004", owner))
}

fn project_inner(raw: &Value) -> Result<IfccadDocument, IfccadReport> {
    let imports = raw
        .get("imports")
        .and_then(Value::as_array)
        .ok_or_else(|| problem("IFCX imports must be an array"))?;
    let imported_profile = imports
        .iter()
        .any(|item| item.get("uri").and_then(Value::as_str) == Some(PROFILE_URI));
    let schemas = raw
        .get("schemas")
        .and_then(Value::as_object)
        .ok_or_else(|| problem("IFCX schemas must be an object"))?;
    let profile_module: Value = serde_json::from_str(include_str!(
        "../../../../schemas/ifccad/ifccad-profile-0.16.0.ifcx"
    ))
    .map_err(|e| problem(format!("invalid built-in CAD schema module: {e}")))?;
    let known = profile_module["schemas"]
        .as_object()
        .expect("built-in schema module has schemas");
    for node in raw["data"]
        .as_array()
        .ok_or_else(|| problem("IFCX data must be an array"))?
    {
        if let Some(attributes) = node.get("attributes").and_then(Value::as_object) {
            if attributes.contains_key("ifccad::instanceClip")
                && (!attributes.contains_key("ifccad::entity")
                    || !(attributes.contains_key("ifccad::xref")
                        || attributes.contains_key("ifccad::blockInstance")))
            {
                return Err(crate::ifccad::diagnostics::failure(
                    "IFCCAD-CLIP-001",
                    &format!(
                        "{}/ifccad::instanceClip",
                        node["path"].as_str().unwrap_or("/")
                    ),
                    "clip requires an ordinary block or XREF entity owner",
                ));
            }
            for key in attributes.keys().filter(|key| key.starts_with("ifccad::")) {
                if let Some(expected) = known.get(key) {
                    if schemas.get(key).is_some_and(|actual| actual != expected)
                        || (schemas.get(key).is_none() && !imported_profile)
                    {
                        return Err(crate::ifccad::diagnostics::failure(
                            "IFCCAD-WIRE-001",
                            &format!("/schemas/{key}"),
                            "missing or changed CAD schema",
                        ));
                    }
                } else {
                    return Err(problem(format!("unsupported CAD profile attribute {key}")));
                }
            }
        }
    }
    let header = raw.get("header").ok_or_else(|| {
        crate::ifccad::diagnostics::failure("IFCCAD-WIRE-001", "/header", "missing IFCX header")
    })?;
    if header.get("ifcxVersion").and_then(Value::as_str) != Some("ifcx_alpha") {
        return Err(crate::ifccad::diagnostics::failure(
            "IFCCAD-WIRE-001",
            "/header/ifcxVersion",
            "unsupported IFCX version",
        ));
    }
    let header: IfccadHeader = serde_json::from_value(header.clone()).map_err(|e| {
        crate::ifccad::diagnostics::failure(
            "IFCCAD-WIRE-001",
            "/header",
            format!("invalid IFCX header: {e}"),
        )
    })?;
    let nodes = node_map(raw)?;
    let drawings: Vec<_> = nodes
        .iter()
        .filter(|(_, n)| attr(n, "ifccad::drawing").is_some())
        .collect();
    if drawings.len() != 1 {
        return Err(problem("expected exactly one CAD drawing"));
    }
    let (drawing_path, drawing_node) = drawings[0];
    let drawing_id = numbered(drawing_path, "/cad/d")?;
    let prefix = drawing_prefix(drawing_id);
    let drawing: DrawingValue = required(drawing_node, "ifccad::drawing")?;
    if drawing.profile_version != "0.16.0" {
        return Err(crate::ifccad::diagnostics::failure(
            "IFCCAD-WIRE-001",
            &format!("{drawing_path}/ifccad::drawing/profileVersion"),
            "unsupported CAD profile version",
        ));
    }
    let mut pattern_paths = BTreeMap::new();
    let mut style_paths = BTreeMap::new();
    let mut external_source_paths = BTreeSet::new();
    let external_sources = table_resource_nodes::<super::external_sources::SourceValue>(
        &nodes,
        &prefix,
        "externalSource",
        &mut external_source_paths,
    )?
    .into_iter()
    .map(|(id, v)| IfccadExternalSource {
        id: IfccadExternalSourceId(id),
        name: v.name,
        location: v.location,
        source: v.source,
        cad_path_spelling: v.cad_path_spelling,
    })
    .collect();
    let ifc_views = table_resource_nodes::<super::ifc_xref::ViewValue>(
        &nodes,
        &prefix,
        "ifcView",
        &mut external_source_paths,
    )?
    .into_iter()
    .map(|(id, value)| value.into_view(id, &prefix))
    .collect::<Result<Vec<_>, _>>()?;
    let ifc_xref_definitions = table_resource_nodes::<super::ifc_xref::DefinitionValue>(
        &nodes,
        &prefix,
        "ifcXrefDefinition",
        &mut external_source_paths,
    )?
    .into_iter()
    .map(|(id, value)| value.into_definition(id, &prefix))
    .collect::<Result<Vec<_>, _>>()?;
    let mut plot_styles = IfccadPlotStyles::default();
    for (path, node) in &nodes {
        if attr(node, "ifccad::plotStyleSource").is_some()
            || attr(node, "ifccad::symbolSource").is_some()
        {
            return Err(problem(format!(
                "{path}: retired separate file-source registry"
            )));
        }
        if let Some(source) =
            attr(node, "ifccad::layout").and_then(|layout| layout.get("plotStyleSource"))
        {
            let source = source
                .as_str()
                .ok_or_else(|| problem(format!("{path} requires a plot-style source path")))?;
            plot_styles.layout_sources.insert(
                numbered(path, &format!("{prefix}/layout/"))?,
                IfccadExternalSourceId(numbered(source, &format!("{prefix}/externalSource/"))?),
            );
        }
        for (attribute, path_prefix, default, assignments) in [
            (
                "ifccad::layer",
                format!("{prefix}/layer/"),
                IfccadPlotStyle::Normal,
                &mut plot_styles.layer_assignments,
            ),
            (
                "ifccad::entity",
                format!("{prefix}/e"),
                IfccadPlotStyle::ByLayer,
                &mut plot_styles.entity_assignments,
            ),
        ] {
            if let Some(value) = attr(node, attribute).and_then(|owner| owner.get("plotStyle")) {
                let style = serde_json::from_value(value.clone())
                    .map_err(|err| problem(format!("{path}: {err}")))?;
                if style != default {
                    assignments.insert(numbered(path, &path_prefix)?, style);
                }
            }
        }
    }
    let mut text_styles = Vec::new();
    for (path, node) in &nodes {
        if let Some(value) = attr(node, "ifccad::textStyle") {
            let attributes = node["attributes"]
                .as_object()
                .ok_or_else(|| problem("style attributes required"))?;
            if attributes
                .keys()
                .any(|key| key.starts_with("ifccad::") && key != "ifccad::textStyle")
            {
                return Err(problem(format!(
                    "{path} text style has incompatible CAD role"
                )));
            }
            let id = IfccadTextStyleId(numbered(path, &format!("{prefix}/textStyle/"))?);
            let (name, properties, annotation) = super::text::decode_style(value, path, &prefix)?;
            style_paths.insert(path.clone(), id);
            text_styles.push(IfccadTextStyle {
                annotation,
                id,
                name,
                properties,
            });
        }
    }
    if attr(drawing_node, "ifccad::drawing")
        .and_then(|v| v.get("nextTextStyleId"))
        .is_some_and(Value::is_null)
    {
        return Err(problem("nextTextStyleId cannot be null"));
    }
    let next_text_style_id = match drawing.next_text_style_id {
        Some(next) => next,
        None if text_styles.is_empty() => 1,
        None => return Err(problem("text styles require nextTextStyleId")),
    };
    text_styles.sort_by_key(|style| style.id);
    let mut line_patterns = Vec::new();
    for (path, node) in &nodes {
        if let Some(value) = attr(node, "ifccad::linePattern") {
            super::supplemental::validate_value("ifccad::linePattern", value, path)?;
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Definition {
                name: String,
                description: Option<String>,
                pattern: Value,
            }
            let value: Definition = serde_json::from_value(value.clone())
                .map_err(|e| problem(format!("{path} invalid line pattern: {e}")))?;
            let id = IfccadLinePatternId(numbered(path, &format!("{prefix}/linePattern/"))?);
            pattern_paths.insert(path.clone(), id);
            line_patterns.push(IfccadLinePattern {
                id,
                name: value.name,
                description: value.description,
                pattern: super::line_pattern_values::decode_pattern_elements(
                    &value.pattern,
                    &prefix,
                    &format!("{path}/ifccad::linePattern/pattern"),
                )?,
            });
        }
    }
    let mut layer_paths = BTreeMap::new();
    let mut layers = Vec::new();
    let mut block_paths = BTreeMap::new();
    let mut model_path = None;
    let mut paper_paths = BTreeMap::new();
    for (path, node) in &nodes {
        if attr(node, "ifccad::layer").is_some() {
            let id = numbered(path, &format!("{prefix}/layer/"))?;
            let value: LayerValue = required(node, "ifccad::layer")?;
            let appearance = value.appearance.typed(&pattern_paths).map_err(|report| {
                crate::ifccad::diagnostics::context(
                    report,
                    "IFCCAD-APPEARANCE-001",
                    &format!("{path}/ifccad::layer/appearance"),
                )
            })?;
            layer_paths.insert(path.clone(), id);
            layers.push(IfccadLayer {
                id,
                name: value.name,
                description: value.description,
                visible: value.visible,
                frozen: value.frozen,
                locked: value.locked,
                plottable: value.plottable,
                frozen_in_new_viewports: value.frozen_in_new_viewports,
                appearance,
            });
        }
        if attr(node, "ifccad::blockDefinition").is_some() {
            block_paths.insert(path.clone(), numbered(path, &format!("{prefix}/block/"))?);
        }
        if attr(node, "ifccad::layout").is_some() {
            let raw = attr(node, "ifccad::layout").unwrap();
            if [
                "media",
                "limits",
                "plotSettings",
                "limitsChecking",
                "paperSpaceLinetypeScaling",
            ]
            .into_iter()
            .any(|key| raw.get(key).is_some_and(Value::is_null))
            {
                return Err(problem(format!(
                    "{path} layout output fields cannot be null"
                )));
            }
            let layout: LayoutValue = required(node, "ifccad::layout")?;
            let id = numbered(path, &format!("{prefix}/layout/"))?;
            match layout.kind.as_str() {
                "Model" => {
                    if ["name"].iter().any(|key| {
                        attr(node, "ifccad::layout").is_some_and(|v| v.get(key).is_some())
                    }) || layout.tab_index != 0
                    {
                        return Err(problem(format!("{path} Model layout has paper metadata")));
                    }
                    if model_path.replace(path.clone()).is_some() {
                        return Err(problem("expected exactly one Model layout"));
                    }
                }
                "Paper" => {
                    let name = layout
                        .name
                        .ok_or_else(|| problem(format!("{path} Paper layout needs a name")))?;
                    paper_paths.insert(id, (path.clone(), name, layout.tab_index));
                }
                _ => {
                    return Err(problem(format!(
                        "{path} unsupported layout kind {}",
                        layout.kind
                    )))
                }
            }
        }
    }
    let model_path = model_path.ok_or_else(|| problem("missing Model layout"))?;
    let mut dimension_paths = BTreeMap::new();
    let mut dimension_styles = Vec::new();
    for (path, node) in &nodes {
        if let Some(v) = attr(node, "ifccad::dimensionStyle") {
            if node["attributes"].as_object().is_none_or(|a| {
                a.keys()
                    .any(|k| k.starts_with("ifccad::") && k != "ifccad::dimensionStyle")
            }) {
                return Err(problem("DimensionStyle has incompatible role"));
            }
            let id = IfccadDimensionStyleId(numbered(path, &format!("{prefix}/dimensionStyle/"))?);
            dimension_paths.insert(path.clone(), id);
            dimension_styles.push(super::dimension_style::decode_style(v, id, &prefix, path)?);
        }
    }
    dimension_styles.sort_by_key(|s| s.id);
    let mut multi_leader_paths = BTreeMap::new();
    let mut multi_leader_styles = Vec::new();
    for (path, node) in &nodes {
        if let Some(value) = attr(node, "ifccad::multiLeaderStyle") {
            if node["attributes"]
                .as_object()
                .is_none_or(|attrs| attrs.len() != 1)
                || node.get("children").is_some_and(|children| {
                    !children.as_object().is_some_and(serde_json::Map::is_empty)
                })
            {
                return Err(problem(
                    "MultiLeaderStyle has incompatible role or children",
                ));
            }
            let id =
                IfccadMultiLeaderStyleId(numbered(path, &format!("{prefix}/multiLeaderStyle/"))?);
            multi_leader_paths.insert(path.clone(), id);
            multi_leader_styles.push(super::leader_graph::read_style(value, id, &prefix, path)?);
        }
    }
    multi_leader_styles.sort_by_key(|style| style.id);
    let mut table_resource_paths = BTreeSet::new();
    let table_styles =
        table_resource_nodes(&nodes, &prefix, "tableStyle", &mut table_resource_paths)?
            .into_iter()
            .map(|(id, settings)| IfccadTableStyle {
                id: IfccadTableStyleId(id),
                settings,
            })
            .collect();
    let table_data_links =
        table_resource_nodes(&nodes, &prefix, "tableDataLink", &mut table_resource_paths)?
            .into_iter()
            .map(|(id, settings)| IfccadTableDataLink {
                id: IfccadTableDataLinkId(id),
                settings,
            })
            .collect();
    let data_tables =
        table_resource_nodes(&nodes, &prefix, "dataTable", &mut table_resource_paths)?
            .into_iter()
            .map(|(id, settings)| IfccadDataTable {
                id: IfccadDataTableId(id),
                settings,
            })
            .collect();
    let next_dimension_style_id = match drawing.next_dimension_style_id {
        Some(v) => v,
        None if dimension_styles.is_empty() => 1,
        None => return Err(problem("DimensionStyles require nextDimensionStyleId")),
    };
    let declared: BTreeSet<_> = drawing_node
        .get("children")
        .and_then(Value::as_object)
        .ok_or_else(|| problem("drawing needs children map"))?
        .values()
        .filter_map(Value::as_str)
        .collect();
    for path in layer_paths
        .keys()
        .chain(block_paths.keys())
        .chain(pattern_paths.keys())
        .chain(style_paths.keys())
        .chain(dimension_paths.keys())
        .chain(multi_leader_paths.keys())
        .chain(table_resource_paths.iter())
        .chain(external_source_paths.iter())
        .chain(std::iter::once(&model_path))
        .chain(paper_paths.values().map(|(path, ..)| path))
    {
        if !declared.contains(path.as_str()) {
            return Err(problem(format!("drawing does not reference {path}")));
        }
    }
    let mut graphics = super::dimension_graphics::Reader {
        nodes: &nodes,
        prefix: &prefix,
        layers: &layer_paths,
        blocks: &block_paths,
        patterns: &pattern_paths,
        styles: &style_paths,
        seen: BTreeSet::new(),
    };
    let mut owners = BTreeSet::new();
    let mut leaders = super::leader_graph::Reader::new(&nodes, &prefix);
    let mut parse_owner = |path: &str| -> Result<Vec<IfccadEntity>, IfccadReport> {
        let node = nodes
            .get(path)
            .ok_or_else(|| problem(format!("missing owner {path}")))?;
        children(node)?
            .iter()
            .map(|target| {
                if !owners.insert(target.clone()) {
                    return Err(problem(format!("entity {target} has more than one owner")));
                }
                let child = nodes
                    .get(target)
                    .ok_or_else(|| problem(format!("{path} missing child {target}")))?;
                let mut entity = entity(
                    child,
                    &prefix,
                    &layer_paths,
                    &block_paths,
                    &pattern_paths,
                    &style_paths,
                    Some(&mut leaders),
                )?;
                if !matches!(
                    entity.as_native().map(|entity| &entity.kind),
                    Some(
                        IfccadEntityKind::Leader(_)
                            | IfccadEntityKind::MultiLeader(_)
                            | IfccadEntityKind::Tolerance(_)
                    )
                ) {
                    graphics.attach(&mut entity, child)?;
                }
                if let Some(IfccadNativeEntity {
                    kind: IfccadEntityKind::BlockInstance { attributes, .. },
                    ..
                }) = entity.as_native_mut()
                {
                    for attribute_path in children(child)? {
                        if !owners.insert(attribute_path.clone()) {
                            return Err(problem("attribute has more than one owner"));
                        }
                        let child_node = nodes
                            .get(&attribute_path)
                            .ok_or_else(|| problem("missing INSERT child"))?;
                        if !children(child_node)?.is_empty() {
                            return Err(problem("attribute cannot own drawable children"));
                        }
                        let payload =
                            attr(child_node, "ifccad::blockAttribute").ok_or_else(|| {
                                problem("INSERT numeric children must be block attributes")
                            })?;
                        let (_, value) = super::attributes::decode_value(
                            payload,
                            &child_node["attributes"]["ifccad::geom::placement"],
                            &prefix,
                            &attribute_path,
                            &style_paths,
                            &pattern_paths,
                            false,
                        )?;
                        let mut ordinary = (*child_node).clone();
                        let attrs = ordinary["attributes"]
                            .as_object_mut()
                            .ok_or_else(|| problem("attribute object required"))?;
                        attrs.remove("ifccad::blockAttribute");
                        attrs.insert("ifccad::text".into(), payload["text"].clone());
                        let common = self::entity(
                            &ordinary,
                            &prefix,
                            &layer_paths,
                            &block_paths,
                            &pattern_paths,
                            &style_paths,
                            None,
                        )?;
                        let common = common
                            .as_native()
                            .ok_or_else(|| problem("attribute needs native properties"))?;
                        attributes.push(IfccadBlockAttribute {
                            id: common.id,
                            visible: common.visible,
                            layer_id: common.layer_id,
                            appearance: common.appearance.clone(),
                            line_pattern_scale: common.line_pattern_scale,
                            value,
                        });
                    }
                }
                Ok(entity)
            })
            .collect()
    };
    let model = IfccadLayout {
        annotation_state: required::<LayoutValue>(nodes[&model_path], "ifccad::layout")?
            .annotation_state
            .map(|s| s.decode(&prefix))
            .transpose()?,
        bounds_quality: required::<LayoutValue>(nodes[&model_path], "ifccad::layout")?
            .bounds_quality,
        settings: required::<LayoutValue>(nodes[&model_path], "ifccad::layout")?
            .output()
            .ok_or_else(|| problem("invalid Model layout output"))?,
        bounds: required::<LayoutValue>(nodes[&model_path], "ifccad::layout")?.bounds,
        id: numbered(&model_path, &format!("{prefix}/layout/"))?,
        tab_index: 0,
        entities: parse_owner(&model_path)?,
    };
    let mut paper_layouts = Vec::new();
    for (id, (path, name, tab_index)) in paper_paths {
        paper_layouts.push(IfccadPaperLayout {
            annotation_state: required::<LayoutValue>(nodes[&path], "ifccad::layout")?
                .annotation_state
                .map(|s| s.decode(&prefix))
                .transpose()?,
            bounds_quality: required::<LayoutValue>(nodes[&path], "ifccad::layout")?.bounds_quality,
            canvas: None,

            bounds: required::<LayoutValue>(nodes[&path], "ifccad::layout")?.bounds,
            id,
            name,
            tab_index,
            settings: required::<LayoutValue>(nodes[&path], "ifccad::layout")?
                .output()
                .ok_or_else(|| problem("invalid Paper layout output"))?,
            entities: parse_owner(&path)?,
        });
    }
    paper_layouts.sort_by_key(|layout| layout.tab_index);
    let mut blocks = Vec::new();
    for (path, id) in &block_paths {
        let node = nodes[path];
        let value: DefinitionValue = required(node, "ifccad::blockDefinition")?;
        blocks.push(IfccadBlockDefinition {
            annotation: value.annotation,
            description: value.description,
            anonymous: value.anonymous,
            explodable: value.explodable,
            uniform_scaling: value.uniform_scaling,
            bounds_quality: value.bounds_quality,
            bounds: value.bounds,
            id: *id,
            name: value.name,
            base_point: value.base_point,
            insertion_unit: value.insertion_unit,
            entities: parse_owner(path)?,
        });
    }
    graphics.finish()?;
    leaders.finish()?;
    let entity_paths: BTreeSet<_> = nodes
        .iter()
        .filter(|(_, n)| {
            attr(n, "ifccad::entity").is_some() || attr(n, "ifccad::opaqueEntity").is_some()
        })
        .map(|(p, _)| p)
        .collect();
    if entity_paths.len() != owners.len() || entity_paths.iter().any(|p| !owners.contains(*p)) {
        return Err(problem("CAD entity without exactly one owner"));
    }
    if attr(drawing_node, "ifccad::drawing")
        .and_then(|v| v.get("plotStyleMode"))
        .is_some_and(Value::is_null)
    {
        return Err(problem("plotStyleMode cannot be null"));
    }
    let preservation_path = format!("{prefix}/preservation");
    let preservation = if let Some(node) = nodes.get(&preservation_path) {
        if !declared.contains(preservation_path.as_str()) {
            return Err(problem("drawing must reference preservation collection"));
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        struct Collection {
            version: u32,
            sources: Vec<IfccadPreservationSource>,
        }
        preservation_node_role(node, "ifccad::preservation")?;
        let collection: Collection = required(node, "ifccad::preservation")?;
        if attr(node, "ifccad::preservation")
            .and_then(|v| v.get("sources"))
            .and_then(Value::as_array)
            .is_some_and(|sources| {
                sources
                    .iter()
                    .any(|s| s.get("sourceVersion").is_some_and(Value::is_null))
            })
        {
            return Err(problem("omit absent source version"));
        }
        if collection
            .sources
            .iter()
            .any(|s| s.source_version.as_ref().is_some_and(String::is_empty))
        {
            return Err(problem("invalid source version"));
        }
        let record_children = node["children"]
            .as_object()
            .ok_or_else(|| problem("preservation children map required"))?;
        let mut records = Vec::new();
        let mut declared_records = BTreeSet::new();
        for (key, path) in record_children {
            let path = path
                .as_str()
                .ok_or_else(|| problem("record child path required"))?;
            let id = numbered(path, &format!("{prefix}/preservation/r"))?;
            if key != &format!("r{id}") || !declared_records.insert(path) {
                return Err(problem("noncanonical or duplicate record child"));
            }
            let node = nodes
                .get(path)
                .ok_or_else(|| problem("missing preservation record node"))?;
            preservation_node_role(node, "ifccad::preservationRecord")?;
            let value = attr(node, "ifccad::preservationRecord")
                .ok_or_else(|| problem("record attribute required"))?;
            super::supplemental::validate_value("ifccad::preservationRecord", value, path)?;
            records.push(
                super::preservation::decode_record(value, id, &prefix).map_err(|report| {
                    crate::ifccad::diagnostics::context(
                        report,
                        "IFCCAD-PRESERVATION-001",
                        &format!("{path}/ifccad::preservationRecord"),
                    )
                })?,
            );
        }
        if nodes.iter().any(|(path, node)| {
            attr(node, "ifccad::preservationRecord").is_some()
                && !declared_records.contains(path.as_str())
        }) {
            return Err(problem("unowned preservation record"));
        }
        // Collection membership is unordered; match the encoder's numeric ID order.
        records.sort_by_key(|record| record.id.0);
        Some(IfccadPreservation {
            version: collection.version,
            sources: collection.sources,
            records,
        })
    } else {
        if nodes.values().any(|node| {
            attr(node, "ifccad::preservationRecord").is_some()
                || attr(node, "ifccad::preservation").is_some()
        }) {
            return Err(problem("misplaced preservation node"));
        }
        None
    };
    if attr(drawing_node, "ifccad::drawing")
        .and_then(|v| v.get("nextPreservationRecordId"))
        .is_some_and(Value::is_null)
    {
        return Err(problem("omit absent preservation watermark"));
    }
    let next_preservation_record_id = match drawing.next_preservation_record_id {
        Some(id) => id,
        None if preservation.is_none() => 1,
        _ => return Err(problem("preservation requires allocation watermark")),
    };
    let mut document = IfccadDocument {
        instance_clip_frame: drawing.instance_clip_frame,
        table_data_links,
        data_tables,
        table_styles,
        multi_leader_styles,
        attribute_visibility: drawing.attribute_visibility,
        annotation_settings: drawing.annotation_settings,
        annotation_views: vec![],
        annotation_scales: vec![],
        dimension_styles,
        external_sources,
        ifc_views,
        ifc_xref_definitions,
        plot_styles,
        point_display: drawing
            .point_display
            .as_ref()
            .map(super::presentation::decode_point_display)
            .transpose()?,
        ucs_definitions: vec![],
        model_windows: vec![],
        workspace_state: None,
        model_view_state: None,
        text_styles,
        preservation,
        header,
        drawing_id,
        id_counters: IfccadIdCounters {
            next_table_data_link_id: drawing.next_table_data_link_id,
            next_data_table_id: drawing.next_data_table_id,
            next_table_style_id: drawing.next_table_style_id,
            next_multi_leader_style_id: drawing.next_multi_leader_style_id,
            next_annotation_view_id: drawing.next_annotation_view_id,
            next_annotation_scale_id: drawing.next_annotation_scale_id,
            next_dimension_style_id,
            next_external_source_id: drawing.next_external_source_id,
            next_ifc_view_id: drawing.next_ifc_view_id,
            next_ifc_xref_definition_id: drawing.next_ifc_xref_definition_id,
            next_text_style_id,
            next_preservation_record_id,

            next_ucs_id: drawing.next_ucs_id,
            next_model_window_id: drawing.next_model_window_id,

            next_entity_id: drawing.next_entity_id,
            next_layer_id: drawing.next_layer_id,
            next_layout_id: drawing.next_layout_id,
            next_block_id: drawing.next_block_id,
            next_line_pattern_id: drawing.next_line_pattern_id,
        },
        length_unit: drawing.length_unit,
        plot_style_mode: match drawing.plot_style_mode.as_deref() {
            None | Some("colorDependent") => IfccadPlotStyleMode::ColorDependent,
            Some("named") => IfccadPlotStyleMode::Named,
            _ => return Err(problem("invalid plot style mode")),
        },
        line_patterns,
        line_pattern_scale: drawing.line_pattern_scale,
        layers,
        model,
        paper_layouts,
        blocks,
        ifcx: super::content::read(raw)?,
    };
    super::workspace::decode_document(raw, &mut document)?;
    super::annotation::decode_scales(raw, &mut document)?;
    super::annotation::decode_views(raw, &mut document)?;
    validate_ifccad_document(&document)?;
    Ok(document)
}

pub(super) fn decode_payload(
    attrs: &serde_json::Map<String, Value>,
    prefix: &str,
    path: &str,
    block_paths: &BTreeMap<String, u64>,
    style_paths: &BTreeMap<String, IfccadTextStyleId>,
    pattern_paths: &BTreeMap<String, IfccadLinePatternId>,
    leaders: Option<&mut super::leader_graph::Reader<'_>>,
) -> Result<IfccadEntityKind, IfccadReport> {
    let mut payloads = super::geometry::PAYLOADS.to_vec();
    payloads.extend([
        "ifccad::attributeDefinition",
        "ifccad::viewport",
        "ifccad::blockInstance",
        "ifccad::text",
        "ifccad::mText",
        "ifccad::hatch",
        "ifccad::dimension",
        "ifccad::leader",
        "ifccad::multiLeader",
        "ifccad::tolerance",
        "ifccad::xref",
        "ifccad::image",
        "ifccad::table",
    ]);
    let present: Vec<_> = payloads
        .iter()
        .filter(|key| attrs.contains_key(**key))
        .collect();
    if present.len() != 1 {
        return Err(problem(format!(
            "{path} needs exactly one drawable payload"
        )));
    }
    if attrs.keys().any(|key| {
        key.starts_with("ifccad::geom::")
            && key != "ifccad::geom::placement"
            && !payloads.contains(&key.as_str())
    }) {
        return Err(problem(format!("{path} unsupported CAD geometry")));
    }
    let mut kind = match *present[0] {
        "ifccad::xref" => super::external_sources::decode_xref(attrs, prefix, path)?,
        "ifccad::image" => {
            super::supplemental::validate_value("ifccad::image", &attrs["ifccad::image"], path)?;
            super::image::decode(attrs, prefix, path)?
        }
        "ifccad::table" => {
            let placement = super::geometry::decode(
                attrs
                    .get("ifccad::geom::placement")
                    .ok_or_else(|| problem(format!("{path} missing table placement")))?,
                path,
            )?;
            let value = &attrs["ifccad::table"];
            super::supplemental::validate_value("ifccad::table", value, path)?;
            let grid = super::geometry::decode(value, path)?;
            IfccadEntityKind::Table(Box::new(IfccadTable {
                placement,
                grid,
                graphics: None,
            }))
        }
        "ifccad::leader" => IfccadEntityKind::Leader(Box::new(
            leaders
                .ok_or_else(|| problem("Leader requires owned graph reader"))?
                .read_leader(path)?,
        )),
        "ifccad::multiLeader" => IfccadEntityKind::MultiLeader(Box::new(
            leaders
                .ok_or_else(|| problem("MultiLeader requires owned graph reader"))?
                .read_multi_leader(path)?,
        )),
        "ifccad::tolerance" => IfccadEntityKind::Tolerance(Box::new(
            leaders
                .ok_or_else(|| problem("Tolerance requires owned graph reader"))?
                .read_tolerance(path)?,
        )),
        "ifccad::attributeDefinition" => {
            IfccadEntityKind::AttributeDefinition(Box::new(super::attributes::definition(
                &attrs["ifccad::attributeDefinition"],
                &attrs["ifccad::geom::placement"],
                prefix,
                path,
                style_paths,
                pattern_paths,
            )?))
        }
        "ifccad::dimension" => super::dimension::decode(
            &attrs["ifccad::dimension"],
            attrs
                .get("ifccad::geom::placement")
                .ok_or_else(|| problem("Dimension placement required"))?,
            prefix,
            path,
        )?,
        "ifccad::hatch" => super::hatch::decode_hatch(
            &attrs["ifccad::hatch"],
            attrs
                .get("ifccad::geom::placement")
                .ok_or_else(|| problem("Hatch placement required"))?,
            prefix,
            path,
        )?,
        key @ ("ifccad::text" | "ifccad::mText") => super::text::decode_entity(
            &attrs[key],
            &attrs["ifccad::geom::placement"],
            key,
            path,
            style_paths,
            prefix,
        )?,
        "ifccad::viewport" => {
            if attrs.contains_key("ifccad::geom::placement") {
                return Err(problem(format!("{path} viewport has a geometry placement")));
            }
            super::supplemental::validate_value(
                "ifccad::viewport",
                &attrs["ifccad::viewport"],
                path,
            )?;
            IfccadEntityKind::Viewport(super::viewports::decode_viewport(
                &attrs["ifccad::viewport"],
                prefix,
                path,
            )?)
        }
        "ifccad::blockInstance" => {
            super::supplemental::validate_value(
                "ifccad::blockInstance",
                &attrs["ifccad::blockInstance"],
                path,
            )?;
            let instance: InstanceValue =
                serde_json::from_value(attrs["ifccad::blockInstance"].clone())
                    .map_err(|e| problem(e.to_string()))?;
            let definition_id = *block_paths.get(&instance.definition).ok_or_else(|| {
                problem(format!(
                    "{path} unresolved block definition {}",
                    instance.definition
                ))
            })?;
            IfccadEntityKind::BlockInstance {
                clip: None,
                attributes: Vec::new(),
                annotation: None,
                definition_id,
                transform: instance.transform.into_typed(),
            }
        }
        key => super::geometry::decode_kind(attrs, key, path)?,
    };
    if let Some(a) = attrs.get("ifccad::annotation") {
        if !matches!(
            kind,
            IfccadEntityKind::Leader(_)
                | IfccadEntityKind::MultiLeader(_)
                | IfccadEntityKind::Tolerance(_)
        ) {
            super::annotation::attach(&mut kind, a, prefix, path)?;
        }
    }
    if let Some(a) = attrs.get("ifccad::hatchAnnotationViews") {
        super::annotation_hatch::attach_views(&mut kind, a, prefix, path)?;
    }
    if let Some(value) = attrs.get("ifccad::instanceClip") {
        super::instance_clip::attach(&mut kind, value, path)?;
    }
    Ok(kind)
}
