use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum IfccadPlotStyle {
    Normal,
    ByLayer,
    ByBlock,
    Named { name: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IfccadPlotStyles {
    pub layout_sources: BTreeMap<u64, IfccadExternalSourceId>,
    pub layer_assignments: BTreeMap<u64, IfccadPlotStyle>,
    pub entity_assignments: BTreeMap<u64, IfccadPlotStyle>,
}

fn valid_style(style: &IfccadPlotStyle, layer: bool) -> bool {
    match style {
        IfccadPlotStyle::ByLayer | IfccadPlotStyle::ByBlock => !layer,
        IfccadPlotStyle::Normal => true,
        IfccadPlotStyle::Named { name } => {
            !name.trim().is_empty()
                && !name.chars().any(char::is_control)
                && !["Normal", "ByLayer", "ByBlock"]
                    .iter()
                    .any(|reserved| name.eq_ignore_ascii_case(reserved))
        }
    }
}

pub(super) fn validate(drawing: &IfccadDocument) -> Result<(), IfccadReport> {
    let plot = &drawing.plot_styles;
    let prefix = format!("/cad/d{}", drawing.drawing_id);
    let problem = |path: String, message: &str| {
        crate::ifccad::diagnostics::failure(
            "IFCCAD-PLOT-STYLE-001",
            &format!("{prefix}/{path}"),
            message,
        )
    };
    let named = drawing.plot_style_mode == IfccadPlotStyleMode::Named;
    let expected = if named {
        IfccadExternalSourceFormat::Stb
    } else {
        IfccadExternalSourceFormat::Ctb
    };
    for (&layout, source) in &plot.layout_sources {
        if !(drawing.model.id == layout
            || drawing.paper_layouts.iter().any(|paper| paper.id == layout))
            || !drawing
                .external_sources
                .iter()
                .any(|table| table.id == *source && table.source.format() == expected)
        {
            return Err(problem(
                format!("layout/{layout}/ifccad::layout/plotStyleSource"),
                "unresolved or incompatible plot-style source",
            ));
        }
    }
    for (&id, style) in &plot.layer_assignments {
        if !named || !valid_style(style, true) || !drawing.layers.iter().any(|layer| layer.id == id)
        {
            return Err(problem(
                format!("layer/{id}/ifccad::layer/plotStyle"),
                "invalid layer plot-style assignment",
            ));
        }
    }
    if !plot.entity_assignments.is_empty() {
        let entities: std::collections::BTreeSet<_> = drawing
            .model
            .entities
            .iter()
            .chain(
                drawing
                    .paper_layouts
                    .iter()
                    .flat_map(|paper| &paper.entities),
            )
            .chain(drawing.blocks.iter().flat_map(|block| &block.entities))
            .filter_map(IfccadEntity::as_native)
            .map(|entity| entity.id)
            .collect();
        for (&id, style) in &plot.entity_assignments {
            if !named || !valid_style(style, false) || !entities.contains(&id) {
                return Err(problem(
                    format!("e{id}/ifccad::entity/plotStyle"),
                    "invalid object plot-style assignment",
                ));
            }
        }
    }
    Ok(())
}
