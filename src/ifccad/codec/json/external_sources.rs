use super::*;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SourceValue {
    pub name: String,
    pub location: IfccadExternalSourceLocation,
    pub source: IfccadExternalSourceContent,
    #[serde(
        rename = "cadPathSpelling",
        default,
        deserialize_with = "crate::dimension::present_option"
    )]
    pub cad_path_spelling: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct XrefValue {
    #[serde(default, deserialize_with = "crate::dimension::present_option")]
    source: Option<String>,
    #[serde(
        rename = "ifcDefinition",
        default,
        deserialize_with = "crate::dimension::present_option"
    )]
    ifc_definition: Option<String>,
    transform: IfccadBlockTransform,
    #[serde(default, rename = "referenceType")]
    reference_type: IfccadXrefReferenceType,
}

pub(super) fn encode_source(source: &IfccadExternalSource) -> Value {
    let mut value = json!({"name":source.name,"location":source.location,"source":source.source});
    if let Some(spelling) = &source.cad_path_spelling {
        value["cadPathSpelling"] = json!(spelling);
    }
    value
}

pub(super) fn decode_xref(
    attrs: &serde_json::Map<String, Value>,
    prefix: &str,
    path: &str,
) -> Result<IfccadEntityKind, IfccadReport> {
    let value: XrefValue = serde_json::from_value(attrs["ifccad::xref"].clone())
        .map_err(|e| super::validate::problem(format!("{path}: {e}")))?;
    let target = match (value.source, value.ifc_definition) {
        (Some(source), None) => IfccadXrefTarget::Drawing(IfccadExternalSourceId(
            super::validate::numbered(&source, &format!("{prefix}/externalSource/"))?,
        )),
        (None, Some(definition)) => IfccadXrefTarget::IfcView(IfccadIfcXrefDefinitionId(
            super::validate::numbered(&definition, &format!("{prefix}/ifcXrefDefinition/"))?,
        )),
        _ => {
            return Err(super::validate::problem(format!(
                "{path} XREF must have exactly one source or IFC definition"
            )))
        }
    };
    if attrs.contains_key("ifccad::geom::placement") {
        return Err(super::validate::problem(format!(
            "{path} XREF placement belongs exclusively in transform"
        )));
    }
    Ok(IfccadEntityKind::Xref(IfccadXref {
        clip: None,
        target,
        transform: value.transform,
        reference_type: value.reference_type,
    }))
}
