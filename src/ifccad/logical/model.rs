use super::IfccadPlanarPolylineWidths;
use super::IfccadViewport;
use serde::{Deserialize, Serialize};

/// Caller-supplied IFCX header metadata; writing never invents identifiers or dates.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IfccadHeader {
    pub id: String,
    pub data_version: String,
    pub author: String,
    pub timestamp: String,
}

/// Owned, editable CAD projection in the experimental IFCX profile.
///
/// `ifcx` holds what else the file contains, after composition. Original
/// fragments stay in the immutable source graph. For a drawing opened with the
/// UUID adapter, keep its context too: it binds this content to the drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadDocument {
    pub instance_clip_frame: super::IfccadClipFrameMode,
    pub table_data_links: Vec<super::IfccadTableDataLink>,
    pub data_tables: Vec<super::IfccadDataTable>,
    pub table_styles: Vec<super::IfccadTableStyle>,
    pub multi_leader_styles: Vec<super::IfccadMultiLeaderStyle>,
    pub attribute_visibility: super::IfccadAttributeVisibility,
    pub annotation_settings: Option<super::IfccadDrawingAnnotationSettings>,
    pub annotation_views: Vec<super::IfccadAnnotationStoredView>,
    pub annotation_scales: Vec<super::IfccadAnnotationScale>,
    pub dimension_styles: Vec<super::IfccadDimensionStyle>,
    pub external_sources: Vec<super::IfccadExternalSource>,
    pub ifc_views: Vec<super::IfccadIfcView>,
    pub ifc_xref_definitions: Vec<super::IfccadIfcXrefDefinition>,
    pub plot_styles: super::IfccadPlotStyles,
    pub point_display: Option<super::IfccadPointDisplay>,
    pub text_styles: Vec<super::IfccadTextStyle>,
    pub ucs_definitions: Vec<super::IfccadUcsDefinition>,
    pub model_windows: Vec<super::IfccadModelWindow>,
    pub workspace_state: Option<super::IfccadDrawingWorkspaceState>,
    pub model_view_state: Option<super::IfccadModelViewState>,
    pub header: IfccadHeader,
    pub preservation: Option<super::IfccadPreservation>,
    pub drawing_id: u64,
    /// Persistent watermarks; native reading/writing never recomputes them.
    pub id_counters: super::IfccadIdCounters,
    pub length_unit: String,
    pub plot_style_mode: super::IfccadPlotStyleMode,
    pub line_patterns: Vec<IfccadLinePattern>,
    pub line_pattern_scale: f64,
    pub layers: Vec<IfccadLayer>,
    pub model: IfccadLayout,
    /// Collection position is incidental; tab_index defines layout-tab order.
    pub paper_layouts: Vec<IfccadPaperLayout>,
    pub blocks: Vec<IfccadBlockDefinition>,
    pub ifcx: super::IfcxContent,
}

impl IfccadDocument {
    /// Put everything whose position in its collection says nothing in the
    /// order of the ids: resources, blocks and preservation records. Paper
    /// layouts follow their tabs. Entities keep their draw order.
    ///
    /// Every IFCX JSON file is read back in this order.
    pub fn sort_by_id(&mut self) {
        self.annotation_scales.sort_by_key(|scale| scale.id);
        self.annotation_views.sort_by_key(|view| view.id);
        self.blocks.sort_by_key(|block| block.id);
        self.data_tables.sort_by_key(|table| table.id);
        self.dimension_styles.sort_by_key(|style| style.id);
        self.external_sources.sort_by_key(|source| source.id);
        self.ifc_views.sort_by_key(|view| view.id);
        self.ifc_xref_definitions
            .sort_by_key(|definition| definition.id);
        self.layers.sort_by_key(|layer| layer.id);
        self.line_patterns.sort_by_key(|pattern| pattern.id);
        self.multi_leader_styles.sort_by_key(|style| style.id);
        self.paper_layouts.sort_by_key(|layout| layout.tab_index);
        self.table_data_links.sort_by_key(|link| link.id);
        self.table_styles.sort_by_key(|style| style.id);
        self.text_styles.sort_by_key(|style| style.id);
        self.ucs_definitions.sort_by_key(|ucs| ucs.id);
        if let Some(preservation) = &mut self.preservation {
            preservation.records.sort_by_key(|record| record.id);
        }
        let blocks = self.blocks.iter_mut().map(|block| &mut block.entities);
        let papers = (self.paper_layouts.iter_mut()).map(|paper| &mut paper.entities);
        for entity in blocks
            .chain(papers)
            .chain([&mut self.model.entities])
            .flatten()
        {
            if let Some(super::IfccadEntityKind::Viewport(viewport)) =
                entity.as_native_mut().map(|entity| &mut entity.kind)
            {
                viewport.layer_overrides.sort_by_key(|row| row.layer_id);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IfccadLayer {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub visible: bool,
    pub frozen: bool,
    pub locked: bool,
    pub plottable: bool,
    pub frozen_in_new_viewports: bool,
    pub appearance: IfccadLayerAppearance,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IfccadLayerAppearance {
    pub color: super::IfccadColor,
    pub opacity: f64,
    pub line_pattern: IfccadLinePatternId,
    pub line_weight: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IfccadLayout {
    pub annotation_state: Option<super::IfccadLayoutAnnotationState>,
    pub bounds_quality: Option<super::IfccadBoundsQuality>,
    pub settings: super::IfccadLayoutSettings,
    pub id: u64,
    pub tab_index: u32,
    pub bounds: Option<IfccadBounds3d>,
    /// Vector position is the CAD draw order.
    pub entities: Vec<IfccadEntity>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IfccadPaperLayout {
    pub annotation_state: Option<super::IfccadLayoutAnnotationState>,
    pub bounds_quality: Option<super::IfccadBoundsQuality>,
    pub canvas: Option<super::IfccadPaperCanvas>,
    pub id: u64,
    pub name: String,
    pub tab_index: u32,
    pub settings: super::IfccadLayoutSettings,
    pub bounds: Option<IfccadBounds3d>,
    /// Vector position is this paper layout's CAD draw order.
    pub entities: Vec<IfccadEntity>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IfccadBlockDefinition {
    pub annotation: super::IfccadAnnotationDefinition,
    pub description: String,
    pub anonymous: bool,
    pub explodable: bool,
    pub uniform_scaling: bool,
    pub bounds_quality: Option<super::IfccadBoundsQuality>,
    pub id: u64,
    pub name: String,
    pub base_point: [f64; 3],
    pub insertion_unit: String,
    pub bounds: Option<IfccadBounds3d>,
    pub entities: Vec<IfccadEntity>,
}

/// Optional conservative XYZ enclosure in the owning numerical coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IfccadBounds3d {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", content = "value", deny_unknown_fields)]
pub enum IfccadMode<T> {
    ByLayer,
    ByBlock,
    Explicit(T),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IfccadEntityAppearance {
    pub color: IfccadMode<super::IfccadColor>,
    pub opacity: IfccadMode<f64>,
    pub line_pattern: IfccadMode<IfccadLinePatternId>,
    pub line_weight: IfccadMode<f64>,
}

/// Ordered native or preserved drawing content; opaque data has no invented geometry.
#[derive(Clone, Debug, PartialEq)]
// Keep the existing native value inline; a new per-native heap allocation is
// not justified by this preservation slice. Opaque values share that enum space.
#[allow(clippy::large_enum_variant)]
pub enum IfccadEntity {
    Native(IfccadNativeEntity),
    Opaque(IfccadOpaqueEntity),
}
impl IfccadEntity {
    pub fn id(&self) -> u64 {
        match self {
            Self::Native(e) => e.id,
            Self::Opaque(e) => e.id,
        }
    }
    pub fn as_native(&self) -> Option<&IfccadNativeEntity> {
        match self {
            Self::Native(e) => Some(e),
            _ => None,
        }
    }
    pub fn as_native_mut(&mut self) -> Option<&mut IfccadNativeEntity> {
        match self {
            Self::Native(e) => Some(e),
            _ => None,
        }
    }
    pub fn as_opaque(&self) -> Option<&IfccadOpaqueEntity> {
        match self {
            Self::Opaque(e) => Some(e),
            _ => None,
        }
    }
    pub fn as_opaque_mut(&mut self) -> Option<&mut IfccadOpaqueEntity> {
        match self {
            Self::Opaque(e) => Some(e),
            _ => None,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadOpaqueEntity {
    pub id: u64,
    pub preservation_record_id: super::IfccadPreservationRecordId,
    pub layer_id: Option<u64>,
    pub appearance: Option<IfccadOpaqueAppearance>,
    pub visible: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadOpaqueAppearance {
    pub appearance: IfccadEntityAppearance,
    pub line_pattern_scale: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IfccadNativeEntity {
    pub id: u64,
    pub visible: bool,
    pub layer_id: u64,
    pub appearance: IfccadEntityAppearance,
    pub line_pattern_scale: f64,
    pub kind: IfccadEntityKind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IfccadPlacement {
    pub origin: [f64; 3],
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IfccadBlockTransform {
    pub placement: IfccadPlacement,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default = "unit_block_scale")]
    pub scale: [f64; 3],
}
fn unit_block_scale() -> [f64; 3] {
    [1.; 3]
}

#[derive(Clone, Debug, PartialEq)]
// Keep the existing direct public Hatch value. Its independent optional editing
// records increase the variant size; do not change ownership/allocation as an
// unmeasured side effect of extending the logical contract.
#[allow(clippy::large_enum_variant)]
pub enum IfccadEntityKind {
    Xref(super::IfccadXref),
    Mesh(Box<super::IfccadMesh>),
    Image(Box<super::IfccadImage>),
    Leader(Box<super::IfccadLeader>),
    MultiLeader(Box<super::IfccadMultiLeader>),
    Tolerance(Box<super::IfccadTolerance>),
    Table(Box<super::IfccadTable>),
    Spline(Box<super::IfccadSpline>),
    AttributeDefinition(Box<super::IfccadAttributeDefinition>),
    Solid(IfccadFilledQuadrilateral),
    Trace(IfccadFilledQuadrilateral),
    Dimension(Box<super::IfccadDimension>),
    Hatch(super::IfccadHatch),
    Text(super::IfccadText),
    MText(Box<super::IfccadMText>),
    Viewport(IfccadViewport),
    Point {
        placement: IfccadPlacement,
        thickness: f64,
    },
    Arc {
        radius: f64,
        start_parameter: f64,
        sweep_parameter: f64,
        placement: IfccadPlacement,
        thickness: f64,
    },
    Ellipse {
        semi_major_radius: f64,
        semi_minor_radius: f64,
        placement: IfccadPlacement,
    },
    EllipseArc {
        semi_major_radius: f64,
        semi_minor_radius: f64,
        start_parameter: f64,
        sweep_parameter: f64,
        placement: IfccadPlacement,
    },
    LineSegment {
        start: [f64; 3],
        end: [f64; 3],
        thickness: f64,
        extrusion_direction: [f64; 3],
    },
    PlanarPolyline {
        widths: IfccadPlanarPolylineWidths,
        vertices: Vec<[f64; 2]>,
        bulges: Vec<f64>,
        closed: bool,
        placement: IfccadPlacement,
        line_pattern_generation: IfccadLinePatternGeneration,
        thickness: f64,
    },
    SpatialPolyline {
        vertices: Vec<[f64; 3]>,
        closed: bool,
        line_pattern_generation: IfccadLinePatternGeneration,
    },
    Circle {
        radius: f64,
        placement: IfccadPlacement,
        thickness: f64,
    },
    BlockInstance {
        clip: Option<Box<super::IfccadInstanceClip>>,
        attributes: Vec<super::IfccadBlockAttribute>,
        annotation: Option<Box<super::IfccadAnnotation<super::IfccadBlockAnnotationContext>>>,
        definition_id: u64,
        transform: IfccadBlockTransform,
    },
}

impl IfccadEntityKind {
    /// Boundary-providing native kinds, without geometric reconstruction or owner checks.
    pub fn is_hatch_boundary_source(&self) -> bool {
        matches!(
            self,
            Self::LineSegment { .. }
                | Self::Circle { .. }
                | Self::Arc { .. }
                | Self::Ellipse { .. }
                | Self::EllipseArc { .. }
                | Self::PlanarPolyline { .. }
                | Self::SpatialPolyline { .. }
                | Self::Spline(_)
                | Self::Text(_)
                | Self::MText(_)
                | Self::BlockInstance { .. }
                | Self::Viewport(_)
        )
    }
}

/// Drawing-local pattern identity; its complete IFCX path is the wire reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct IfccadLinePatternId(pub u64);

#[derive(Clone, Debug, PartialEq)]
pub struct IfccadLinePattern {
    pub id: IfccadLinePatternId,
    pub name: String,
    pub description: Option<String>,
    pub pattern: Vec<super::IfccadLinePatternElement>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum IfccadLinePatternGeneration {
    #[default]
    PerSegment,
    Continuous,
}

/// Four ordered local corner slots (CAD boundary 1,2,4,3), with signed sweep.
/// Every finite corner topology is valid; storage does not prescribe host filling.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IfccadFilledQuadrilateral {
    pub placement: IfccadPlacement,
    pub corners: [[f64; 2]; 4],
    #[serde(default, skip_serializing_if = "filled_positive_zero")]
    pub thickness: f64,
}
fn filled_positive_zero(v: &f64) -> bool {
    v.to_bits() == 0
}
