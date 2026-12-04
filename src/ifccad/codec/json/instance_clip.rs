use super::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

fn enabled_default() -> bool {
    true
}
fn is_true(value: &bool) -> bool {
    *value
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ClipValue {
    boundary: BoundaryValue,
    placement: PlacementValue,
    #[serde(default = "enabled_default", skip_serializing_if = "is_true")]
    enabled: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::dimension::present_option"
    )]
    front_clip: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::dimension::present_option"
    )]
    back_clip: Option<f64>,
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
enum BoundaryValue {
    Regular {
        outline: IfccadClipOutline,
    },
    Inverted {
        outline: IfccadClipOutline,
        #[serde(rename = "filterRing")]
        filter_ring: Vec<[f64; 2]>,
        #[serde(rename = "cadUserBoundary")]
        cad_user_boundary: Vec<[f64; 3]>,
        #[serde(rename = "cadComparisonBoundary")]
        cad_comparison_boundary: Vec<[f64; 3]>,
    },
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
enum PlacementValue {
    Rigid { placement: IfccadPlacement },
    Affine { factors: Vec<IfccadAffineFactor> },
}

pub(super) fn encode(clip: &IfccadInstanceClip) -> Value {
    let boundary = match &clip.boundary {
        IfccadClipBoundary::Regular(outline) => BoundaryValue::Regular {
            outline: outline.clone(),
        },
        IfccadClipBoundary::Inverted(v) => BoundaryValue::Inverted {
            outline: v.outline.clone(),
            filter_ring: v.filter_ring.clone(),
            cad_user_boundary: v.cad_user_boundary.clone(),
            cad_comparison_boundary: v.cad_comparison_boundary.clone(),
        },
    };
    let placement = match &clip.placement {
        IfccadClipPlacement::Rigid(p) => PlacementValue::Rigid {
            placement: p.clone(),
        },
        IfccadClipPlacement::Affine(p) => PlacementValue::Affine {
            factors: p.factors.clone(),
        },
    };
    serde_json::to_value(ClipValue {
        boundary,
        placement,
        enabled: clip.enabled,
        front_clip: clip.front_clip,
        back_clip: clip.back_clip,
    })
    .expect("validated finite clip")
}

pub(super) fn attach(
    kind: &mut IfccadEntityKind,
    value: &Value,
    path: &str,
) -> Result<(), IfccadReport> {
    super::supplemental::validate_value("ifccad::instanceClip", value, path)?;
    let parsed: ClipValue = serde_json::from_value(value.clone())
        .map_err(|e| super::validate::problem(format!("{path}/ifccad::instanceClip: {e}")))?;
    let boundary = match parsed.boundary {
        BoundaryValue::Regular { outline } => IfccadClipBoundary::Regular(outline),
        BoundaryValue::Inverted {
            outline,
            filter_ring,
            cad_user_boundary,
            cad_comparison_boundary,
        } => IfccadClipBoundary::Inverted(IfccadInvertedClipBoundary {
            outline,
            filter_ring,
            cad_user_boundary,
            cad_comparison_boundary,
        }),
    };
    let placement = match parsed.placement {
        PlacementValue::Rigid { placement } => IfccadClipPlacement::Rigid(placement),
        PlacementValue::Affine { factors } => {
            IfccadClipPlacement::Affine(IfccadAffinePlacement { factors })
        }
    };
    let clip = Box::new(IfccadInstanceClip {
        boundary,
        placement,
        enabled: parsed.enabled,
        front_clip: parsed.front_clip,
        back_clip: parsed.back_clip,
    });
    clip.validate()?;
    match kind {
        IfccadEntityKind::Xref(xref) => xref.clip = Some(clip),
        IfccadEntityKind::BlockInstance { clip: value, .. } => *value = Some(clip),
        _ => {
            return Err(super::validate::problem(format!(
                "{path}: clip requires block or XREF instance"
            )))
        }
    }
    Ok(())
}

pub(super) fn encode_attrs(kind: &IfccadEntityKind, attrs: &mut Map<String, Value>) {
    let value = match kind {
        IfccadEntityKind::Xref(xref) => xref.clip.as_ref(),
        IfccadEntityKind::BlockInstance { clip, .. } => clip.as_ref(),
        _ => None,
    };
    if let Some(clip) = value {
        attrs.insert("ifccad::instanceClip".into(), encode(clip));
    }
}
