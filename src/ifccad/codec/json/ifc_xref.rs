use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ViewValue {
    source: String,
    kind: IfccadIfcViewKind,
    #[serde(default, deserialize_with = "crate::dimension::present_option")]
    storey_global_id: Option<String>,
    cut_offset_m: f64,
    depth_m: f64,
}

impl ViewValue {
    pub(super) fn into_view(self, id: u64, prefix: &str) -> Result<IfccadIfcView, IfccadReport> {
        Ok(IfccadIfcView {
            id: IfccadIfcViewId(id),
            source_id: IfccadExternalSourceId(super::validate::numbered(
                &self.source,
                &format!("{prefix}/externalSource/"),
            )?),
            kind: self.kind,
            storey_global_id: self.storey_global_id,
            cut_offset_m: self.cut_offset_m,
            depth_m: self.depth_m,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct DefinitionValue {
    view: String,
    method: IfccadIfcXrefMethod,
    #[serde(default, deserialize_with = "crate::dimension::present_option")]
    reload_choice: Option<IfccadIfcXrefReloadChoice>,
    #[serde(default, deserialize_with = "crate::dimension::present_option")]
    continuity: Option<ContinuityValue>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContinuityValue {
    format: IfccadIfcContinuityFormat,
    generation: u32,
    token: String,
    bytes: String,
}

impl DefinitionValue {
    pub(super) fn into_definition(
        self,
        id: u64,
        prefix: &str,
    ) -> Result<IfccadIfcXrefDefinition, IfccadReport> {
        let path = format!("{prefix}/ifcXrefDefinition/{id}");
        let continuity = self
            .continuity
            .map(|value| {
                let error = |message| {
                    crate::ifccad::diagnostics::failure("IFCCAD-IFC-XREF-001", &path, message)
                };
                let max_encoded = IFCCAD_IFC_CONTINUITY_MAX_BYTES.div_ceil(3) * 4;
                if value.bytes.len() > max_encoded {
                    return Err(error("IFC comparison packet exceeds 64 MiB"));
                }
                let bytes = STANDARD
                    .decode(value.bytes)
                    .map_err(|_| error("invalid Base64 IFC comparison packet"))?;
                Ok(IfccadIfcContinuity {
                    format: value.format,
                    generation: value.generation,
                    token: value.token,
                    bytes,
                })
            })
            .transpose()?;
        Ok(IfccadIfcXrefDefinition {
            id: IfccadIfcXrefDefinitionId(id),
            view_id: IfccadIfcViewId(super::validate::numbered(
                &self.view,
                &format!("{prefix}/ifcView/"),
            )?),
            method: self.method,
            reload_choice: self.reload_choice,
            continuity,
        })
    }
}

pub(super) fn encode_view(view: &IfccadIfcView, prefix: &str) -> Value {
    let mut value = json!({
        "source": format!("{prefix}/externalSource/{}", view.source_id.0),
        "kind": view.kind,
        "cutOffsetM": view.cut_offset_m,
        "depthM": view.depth_m,
    });
    if let Some(storey) = &view.storey_global_id {
        value["storeyGlobalId"] = json!(storey);
    }
    value
}

pub(super) fn encode_definition(definition: &IfccadIfcXrefDefinition, prefix: &str) -> Value {
    let mut value = json!({
        "view": format!("{prefix}/ifcView/{}", definition.view_id.0),
        "method": definition.method,
    });
    if let Some(choice) = definition.reload_choice {
        value["reloadChoice"] = json!(choice);
    }
    if let Some(packet) = &definition.continuity {
        value["continuity"] = json!({
            "format": packet.format,
            "generation": packet.generation,
            "token": packet.token,
            "bytes": STANDARD.encode(&packet.bytes),
        });
    }
    value
}
