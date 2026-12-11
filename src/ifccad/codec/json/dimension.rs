use super::dimension_values::*;
use crate::{dimension::*, *};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Association {
    role: DimensionRole,
    source: String,
    selector: DimensionPointSelector,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct IfcAnchor {
    role: DimensionRole,
    placement: String,
    source_line_handle: String,
    point: IfccadIfcLineAnchorPoint,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DimensionValue {
    style: String,
    definition: DimensionDefinition,
    text_placement: DimensionTextPlacement,
    label: DimensionLabel,
    overrides: WireOverrides,
    associations: Vec<Association>,
    #[serde(default)]
    ifc_xref_anchors: Vec<IfcAnchor>,
}
pub(super) fn encode(v: &IfccadDimension, prefix: &str) -> Value {
    let mut value = json!({"style":format!("{prefix}/dimensionStyle/{}",v.style_id.0),"definition":v.definition,"textPlacement":v.text_placement,"label":v.label,"overrides":encode_overrides(&v.overrides,prefix),"associations":v.associations.iter().map(|a|Association{role:a.role,source:format!("{prefix}/e{}",a.source_entity_id),selector:a.selector}).collect::<Vec<_>>()});
    if !v.ifc_xref_anchors.is_empty() {
        value["ifcXrefAnchors"] = json!(v
            .ifc_xref_anchors
            .iter()
            .map(|anchor| IfcAnchor {
                role: anchor.role,
                placement: format!("{prefix}/e{}", anchor.placement_entity_id),
                source_line_handle: format!("{:X}", anchor.source_line_handle),
                point: anchor.point,
            })
            .collect::<Vec<_>>());
    }
    value
}
pub(super) fn decode(
    v: &Value,
    placement: &Value,
    prefix: &str,
    path: &str,
) -> Result<IfccadEntityKind, IfccadReport> {
    super::supplemental::validate_value("ifccad::dimension", v, path)?;
    let fail = |e: serde_json::Error| {
        crate::ifccad::diagnostics::failure("IFCCAD-DIMENSION-001", path, e.to_string())
    };
    let v: DimensionValue = serde_json::from_value(v.clone()).map_err(fail)?;
    let placement: IfccadPlacement = serde_json::from_value(placement.clone()).map_err(fail)?;
    let mut associations = Vec::new();
    for a in v.associations {
        associations.push(IfccadDimensionAssociation {
            role: a.role,
            source_entity_id: reference(prefix, "e", &a.source, path)?,
            selector: a.selector,
        });
    }
    let ifc_xref_anchors = v
        .ifc_xref_anchors
        .into_iter()
        .map(|anchor| {
            let source_line_handle =
                u64::from_str_radix(&anchor.source_line_handle, 16).map_err(|error| {
                    crate::ifccad::diagnostics::failure(
                        "IFCCAD-DIMENSION-001",
                        path,
                        format!("invalid IFC source line handle: {error}"),
                    )
                })?;
            Ok(IfccadIfcXrefAnchor {
                role: anchor.role,
                placement_entity_id: reference(prefix, "e", &anchor.placement, path)?,
                source_line_handle,
                point: anchor.point,
            })
        })
        .collect::<Result<Vec<_>, IfccadReport>>()?;
    Ok(IfccadEntityKind::Dimension(Box::new(IfccadDimension {
        annotation: None,
        graphics: None,
        placement,
        style_id: IfccadDimensionStyleId(reference(prefix, "dimensionStyle/", &v.style, path)?),
        definition: v.definition,
        text_placement: v.text_placement,
        label: v.label,
        overrides: decode_overrides(&v.overrides, prefix, path)?,
        associations,
        ifc_xref_anchors,
    })))
}
