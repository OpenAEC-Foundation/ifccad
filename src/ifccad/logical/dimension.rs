use super::*;
use crate::dimension::*;
use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IfccadDimensionStyleId(pub u64);
pub type IfccadDimensionSettings =
    DimensionStyleSettings<IfccadTextStyleId, u64, IfccadColor, IfccadLinePatternId>;
pub type IfccadDimensionOverrides =
    DimensionStyleOverrides<IfccadTextStyleId, u64, IfccadColor, IfccadLinePatternId>;
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadDimensionStyle {
    /// Independent leader arrow (CAD DIMLDRBLK), distinct from dimension arrow pairs.
    pub leader_arrow: super::IfccadLeaderArrow,
    pub annotative: bool,
    pub id: IfccadDimensionStyleId,
    pub name: String,
    pub settings: IfccadDimensionSettings,
    pub type_overrides: BTreeMap<DimensionKind, IfccadDimensionOverrides>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadDimensionAssociation {
    pub role: DimensionRole,
    pub source_entity_id: u64,
    pub selector: DimensionPointSelector,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IfccadIfcLineAnchorPoint {
    Start,
    End,
    Midpoint,
}

/// A point on a source line in the placed IFC definition's comparison scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IfccadIfcXrefAnchor {
    pub role: DimensionRole,
    pub placement_entity_id: u64,
    pub source_line_handle: u64,
    pub point: IfccadIfcLineAnchorPoint,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IfccadDimension {
    pub annotation: Option<Box<IfccadAnnotation<IfccadDimensionAnnotationContext>>>,
    pub placement: IfccadPlacement,
    pub style_id: IfccadDimensionStyleId,
    pub definition: DimensionDefinition,
    pub text_placement: DimensionTextPlacement,
    pub label: DimensionLabel,
    pub overrides: IfccadDimensionOverrides,
    pub associations: Vec<IfccadDimensionAssociation>,
    pub ifc_xref_anchors: Vec<IfccadIfcXrefAnchor>,
    /// Optional independent worked-out picture, in the Dimension frame.
    pub graphics: Option<IfccadDimensionGraphics>,
}
