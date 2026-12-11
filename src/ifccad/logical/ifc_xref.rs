use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const IFCCAD_IFC_CONTINUITY_MAX_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IfccadIfcViewId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IfccadIfcXrefDefinitionId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IfccadIfcViewKind {
    DownwardPlan,
}

/// A source-scoped view recipe. Both lengths are expressed in metres.
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadIfcView {
    pub id: IfccadIfcViewId,
    pub source_id: IfccadExternalSourceId,
    pub kind: IfccadIfcViewKind,
    pub storey_global_id: Option<String>,
    pub cut_offset_m: f64,
    pub depth_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IfccadIfcXrefMethod {
    LegacyV1,
    LegacyV2,
    Tracked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IfccadIfcXrefReloadChoice {
    Legacy,
    Current,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IfccadIfcContinuityFormat {
    Ocs,
}

/// Accepted data from the producer. The core retains the packet verbatim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IfccadIfcContinuity {
    pub format: IfccadIfcContinuityFormat,
    pub generation: u32,
    pub token: String,
    pub bytes: Vec<u8>,
}

/// A placed reference's definition can be shared by multiple occurrences.
/// The comparison packet follows this definition through save and reload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IfccadIfcXrefDefinition {
    pub id: IfccadIfcXrefDefinitionId,
    pub view_id: IfccadIfcViewId,
    pub method: IfccadIfcXrefMethod,
    pub reload_choice: Option<IfccadIfcXrefReloadChoice>,
    pub continuity: Option<IfccadIfcContinuity>,
}

pub(super) fn valid_ifc_id(value: &str) -> bool {
    !value.is_empty() && !value.contains('\0')
}

fn failure(path: &str, message: &str) -> IfccadReport {
    crate::ifccad::diagnostics::failure("IFCCAD-IFC-XREF-001", path, message)
}

pub(super) fn validate(document: &IfccadDocument) -> Result<(), IfccadReport> {
    let prefix = format!("/cad/d{}", document.drawing_id);
    let source_ids: BTreeSet<_> = document
        .external_sources
        .iter()
        .filter(|s| matches!(s.source, IfccadExternalSourceContent::Ifc { .. }))
        .map(|s| s.id)
        .collect();
    let mut views = BTreeSet::new();
    for view in &document.ifc_views {
        let path = format!("{prefix}/ifcView/{}", view.id.0);
        if !views.insert(view.id) {
            return Err(failure(&path, "duplicate IFC view identity"));
        }
        if !source_ids.contains(&view.source_id) {
            return Err(failure(
                &path,
                "IFC view requires a drawing-local IFC source",
            ));
        }
        if view
            .storey_global_id
            .as_deref()
            .is_some_and(|s| !valid_ifc_id(s))
            || !view.cut_offset_m.is_finite()
            || !view.depth_m.is_finite()
            || view.depth_m <= 0.0
        {
            return Err(failure(&path, "invalid IFC view recipe"));
        }
    }

    let mut definitions = BTreeSet::new();
    let mut tokens = BTreeSet::new();
    for definition in &document.ifc_xref_definitions {
        let path = format!("{prefix}/ifcXrefDefinition/{}", definition.id.0);
        if !definitions.insert(definition.id) || !views.contains(&definition.view_id) {
            return Err(failure(
                &path,
                "duplicate IFC definition or unresolved IFC view",
            ));
        }
        match (definition.method, definition.continuity.as_ref()) {
            (IfccadIfcXrefMethod::Tracked, Some(packet))
                if matches!(packet.generation, 2..=4)
                    && (1..=IFCCAD_IFC_CONTINUITY_MAX_BYTES).contains(&packet.bytes.len())
                    && (1..=128).contains(&packet.token.len())
                    && packet
                        .token
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
                    && tokens.insert(packet.token.to_ascii_lowercase()) => {}
            (IfccadIfcXrefMethod::LegacyV1 | IfccadIfcXrefMethod::LegacyV2, None) => {}
            _ => {
                return Err(failure(
                    &path,
                    "invalid or duplicate IFC comparison package binding",
                ))
            }
        }
    }
    Ok(())
}
