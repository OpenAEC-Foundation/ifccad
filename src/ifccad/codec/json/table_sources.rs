//! Scoped file references for table adapters; adapter connection text is opaque.
use super::*;
use serde_json::{json, Value};

pub(super) fn decode_settings_source(
    value: &mut Value,
    prefix: &str,
    path: &str,
) -> Result<(), IfccadReport> {
    if value["source"]["kind"] == "file" {
        let reference = value["source"]["source"].as_str().ok_or_else(|| {
            super::validate::problem(format!("{path}: table file source reference required"))
        })?;
        let id = super::validate::numbered(reference, &format!("{prefix}/externalSource/"))?;
        value["source"]["source"] = json!(id);
    }
    Ok(())
}

pub(super) fn encode_settings(settings: &IfccadTableDataLinkSettings, prefix: &str) -> Value {
    let mut value = serde_json::to_value(settings).expect("validated table settings");
    if let IfccadTableDataLinkSource::File { source_id, .. } = &settings.source {
        value["source"]["source"] = json!(format!("{prefix}/externalSource/{}", source_id.0));
    }
    value
}
