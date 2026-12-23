//! Independent enclosure evidence, estimates and atomic preparation.
use super::line_pattern_bounds::{effective_context, marker_contribution, AppearanceContext};
use super::*;
use crate::geometry_kernel::{
    numeric::Interval, paper_frame_bounds, polyline_width_display_bounds, BlockTransform,
    PaperFrame, Point3, PreparedBlockTransform, Scale3,
};
use crate::text::*;
use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IfccadScopeId {
    Layout(u64),
    BlockDefinition(u64),
}
type Owner = IfccadScopeId;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfccadGeometryCompleteness {
    Empty,
    Complete,
    Unavailable,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IfccadBoundsQuality {
    Enclosing,
    Estimated,
    Partial,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IfccadPolylineWidthBoundsIssue {
    pub source_path: String,
    pub occurrence_path: Vec<u64>,
    pub reason: crate::geometry_kernel::PolylineWidthBoundsReason,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IfccadAnnotationBoundsIssue {
    pub source_path: String,
    pub occurrence_path: Vec<u64>,
    pub reason: IfccadAnnotationBoundsReason,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfccadAnnotationBoundsReason {
    PresentationUnassessed,
    DefinitionSizingUnassessed,
    ViewProjectionUnassessed,
}
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadScopeBoundsAssessment {
    pub scope_id: IfccadScopeId,
    pub bounds: Option<IfccadBounds3d>,
    pub quality: Option<IfccadBoundsQuality>,
    pub enclosure_verified: bool,
    pub text_reasons: Vec<TextExtentReason>,
    pub annotation_reasons: Vec<IfccadAnnotationBoundsIssue>,
    pub line_pattern_reasons: Vec<crate::line_pattern::LinePatternBoundsReason>,
    pub polyline_width_reasons: Vec<IfccadPolylineWidthBoundsIssue>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadBoundsAssessment {
    pub scopes: BTreeMap<IfccadScopeId, IfccadScopeBoundsAssessment>,
}
#[derive(Clone, Default)]
struct Extents {
    all: Option<IfccadBounds3d>,
    proven: Option<IfccadBounds3d>,
    unavailable: bool,
    estimated: bool,
    reasons: Vec<TextExtentReason>,
    annotation_reasons: Vec<IfccadAnnotationBoundsIssue>,
    marker_unavailable: bool,
    width_unavailable: bool,
    polyline_width_reasons: Vec<IfccadPolylineWidthBoundsIssue>,
    line_pattern_reasons: Vec<crate::line_pattern::LinePatternBoundsReason>,
}
impl Extents {
    fn bounds(&self) -> Option<IfccadBounds3d> {
        if self.unavailable || self.marker_unavailable || self.width_unavailable {
            None
        } else {
            self.all
        }
    }
    fn quality(&self) -> Option<IfccadBoundsQuality> {
        if self.unavailable || self.marker_unavailable || self.width_unavailable {
            Some(IfccadBoundsQuality::Partial)
        } else if self.all.is_none() {
            None
        } else if self.estimated {
            Some(IfccadBoundsQuality::Estimated)
        } else {
            Some(IfccadBoundsQuality::Enclosing)
        }
    }
    fn completeness(&self) -> IfccadGeometryCompleteness {
        if self.unavailable || self.marker_unavailable || self.width_unavailable {
            IfccadGeometryCompleteness::Unavailable
        } else if self.all.is_some() {
            IfccadGeometryCompleteness::Complete
        } else {
            IfccadGeometryCompleteness::Empty
        }
    }
    fn merge(&mut self, other: Self) {
        if let Some(b) = other.all {
            union(&mut self.all, b);
        }
        if let Some(b) = other.proven {
            union(&mut self.proven, b);
        }
        self.unavailable |= other.unavailable;
        self.marker_unavailable |= other.marker_unavailable;
        self.width_unavailable |= other.width_unavailable;
        self.polyline_width_reasons
            .extend(other.polyline_width_reasons);
        for r in other.line_pattern_reasons {
            if !self.line_pattern_reasons.contains(&r) {
                self.line_pattern_reasons.push(r);
            }
        }
        self.annotation_reasons.extend(other.annotation_reasons);
        self.estimated |= other.estimated;
        for r in other.reasons {
            if !self.reasons.contains(&r) {
                self.reasons.push(r);
            }
        }
    }
}
fn error(owner: Owner, message: &str) -> IfccadReport {
    let path = match owner {
        Owner::Layout(id) => format!("/layout/{id}/ifccad::layout/bounds"),
        Owner::BlockDefinition(id) => format!("/block/{id}/ifccad::blockDefinition/bounds"),
    };
    crate::ifccad::diagnostics::failure("IFCCAD-BOUNDS-002", &path, message)
}
fn union(target: &mut Option<IfccadBounds3d>, value: IfccadBounds3d) {
    match target {
        Some(b) => {
            for i in 0..3 {
                b.min[i] = b.min[i].min(value.min[i]);
                b.max[i] = b.max[i].max(value.max[i]);
            }
        }
        None => *target = Some(value),
    }
}
fn annotation_positions<P>(
    extents: &mut Extents,
    annotation: Option<&IfccadAnnotation<P>>,
    placement: &IfccadPlacement,
    points: impl Fn(&P) -> Vec<[f64; 3]>,
    source_path: &str,
    owner: Owner,
) -> Result<(), IfccadReport> {
    let Some(a) = annotation else { return Ok(()) };
    if a.mode == IfccadAnnotationMode::Disabled && a.contexts.is_empty() {
        return Ok(());
    }
    let transform =
        BlockTransform::try_new(placement.coordinate_frame()?, 0., Scale3::new(1., 1., 1.))
            .map_err(|e| error(owner, &e.to_string()))?;
    let prepared = PreparedBlockTransform::new(transform, Point3::new(0., 0., 0.))
        .ok_or_else(|| error(owner, "cannot evaluate annotation placement"))?;
    let mut reason = |path: String| {
        extents
            .annotation_reasons
            .push(IfccadAnnotationBoundsIssue {
                source_path: path,
                occurrence_path: vec![],
                reason: IfccadAnnotationBoundsReason::PresentationUnassessed,
            });
    };
    if a.contexts.is_empty() {
        reason(format!("{source_path}/ifccad::annotation"));
    }
    for c in &a.contexts {
        reason(format!(
            "{source_path}/ifccad::annotation/contexts/scale{}",
            c.key.scale_id.0
        ));
    }
    for c in &a.contexts {
        if let Some(p) = &c.presentation {
            for point in points(p) {
                let b = prepared
                    .apply_intervals(point.map(Interval::point))
                    .ok_or_else(|| error(owner, "annotation position exceeds finite range"))?;
                let b = IfccadBounds3d {
                    min: b.map(|v| v.lower),
                    max: b.map(|v| v.upper),
                };
                union(&mut extents.all, b);
                union(&mut extents.proven, b);
            }
        }
    }
    extents.unavailable = true;
    Ok(())
}
fn native(b: crate::geometry_kernel::Bounds3d) -> IfccadBounds3d {
    IfccadBounds3d {
        min: b.min().components(),
        max: b.max().components(),
    }
}
fn frame_stroke(
    d: &IfccadDocument,
    owner: Owner,
    weight: Option<f64>,
) -> Result<Option<f64>, TextExtentError> {
    use num_rational::BigRational as Q;
    use num_traits::ToPrimitive;
    let Some(weight) = weight else {
        return Ok(None);
    };
    if weight == 0. {
        return Ok(Some(0.));
    }
    let q = |n: i64, den: i64| Q::new(n.into(), den.into());
    let paper = match owner {
        Owner::Layout(id) => d.paper_layouts.iter().find(|p| p.id == id),
        _ => None,
    };
    let scale = if let Some(paper) = paper {
        let Some(plot) = paper.settings.plot_settings.as_ref() else {
            return Ok(None);
        };
        let crate::plot_kernel::PlotScale::Fixed {
            output_length,
            scope_length,
        } = plot.mapping.scale
        else {
            return Ok(None);
        };
        if !output_length.is_finite()
            || output_length <= 0.
            || !scope_length.is_finite()
            || scope_length <= 0.
        {
            return Err(TextExtentError::OutOfRange);
        }
        let metres = match plot.plot_unit {
            crate::plot_kernel::PlotUnit::Millimetre => q(1, 1000),
            crate::plot_kernel::PlotUnit::Inch => q(127, 5000),
            crate::plot_kernel::PlotUnit::Pixel => return Ok(None),
        };
        Q::from_float(scope_length).ok_or(TextExtentError::OutOfRange)?
            / (metres * Q::from_float(output_length).ok_or(TextExtentError::OutOfRange)?)
    } else {
        let Some((_, upper)) =
            crate::geometry_kernel::CoordinateLengthUnit::from_token(&d.length_unit)
                .and_then(|u| u.coordinates_per_metre())
        else {
            return Ok(None);
        };
        upper
    };
    let exact = Q::from_float(weight).ok_or(TextExtentError::OutOfRange)? * q(1, 1000) * scale;
    let mut value = exact
        .to_f64()
        .filter(|v| v.is_finite())
        .ok_or(TextExtentError::OutOfRange)?;
    if Q::from_float(value).ok_or(TextExtentError::OutOfRange)? < exact {
        value = value.next_up();
    }
    if !value.is_finite() {
        return Err(TextExtentError::OutOfRange);
    }
    Ok(Some(value))
}
struct ExtentContext<'a> {
    entity_id: u64,
    source_path: &'a str,
    appearance: &'a IfccadEntityAppearance,
    layer_id: Option<u64>,
    occurrence: AppearanceContext,
    line_pattern_scale: f64,
}
struct Evaluation<'a> {
    drawing: &'a IfccadDocument,
    contents: BTreeMap<Owner, &'a [IfccadEntity]>,
    blocks: BTreeMap<u64, &'a IfccadBlockDefinition>,
    completed: BTreeMap<(Owner, Option<AppearanceContext>), Extents>,
}
impl<'a> Evaluation<'a> {
    fn new(d: &'a IfccadDocument) -> Self {
        Self {
            drawing: d,
            contents: std::iter::once((Owner::Layout(d.model.id), d.model.entities.as_slice()))
                .chain(
                    d.paper_layouts
                        .iter()
                        .map(|p| (Owner::Layout(p.id), p.entities.as_slice())),
                )
                .chain(
                    d.blocks
                        .iter()
                        .map(|b| (Owner::BlockDefinition(b.id), b.entities.as_slice())),
                )
                .collect(),
            blocks: d.blocks.iter().map(|b| (b.id, b)).collect(),
            completed: BTreeMap::new(),
        }
    }
    fn scope(
        &mut self,
        owner: Owner,
        parent: Option<AppearanceContext>,
    ) -> Result<Extents, IfccadReport> {
        let key = (owner, parent);
        if let Some(b) = self.completed.get(&key) {
            return Ok(b.clone());
        }
        let mut combined = Extents::default();
        for e in self.contents[&owner] {
            let Some(e) = e.as_native() else {
                combined.unavailable = true;
                continue;
            };
            let context = effective_context(
                e,
                parent,
                matches!(owner, Owner::BlockDefinition(_)),
                self.drawing,
            );
            let value = self.kind_extents(
                owner,
                &e.kind,
                ExtentContext {
                    entity_id: e.id,
                    source_path: &format!("/cad/d{}/e{}", self.drawing.drawing_id, e.id),
                    appearance: &e.appearance,
                    layer_id: Some(e.layer_id),
                    occurrence: context,
                    line_pattern_scale: e.line_pattern_scale,
                },
            )?;
            combined.merge(value);
        }
        if owner == Owner::Layout(self.drawing.model.id)
            && combined.all.is_some()
            && self.drawing.annotation_settings.is_some_and(|s| {
                s.model_linetype_scaling
                    == Some(IfccadModelLinetypeAnnotationMode::ByAnnotationScale)
            })
        {
            combined.unavailable = true;
            combined
                .annotation_reasons
                .push(IfccadAnnotationBoundsIssue {
                    source_path: format!(
                        "/cad/d{}/ifccad::drawing/annotationSettings/modelLinetypeScaling",
                        self.drawing.drawing_id
                    ),
                    occurrence_path: vec![],
                    reason: IfccadAnnotationBoundsReason::DefinitionSizingUnassessed,
                });
        }
        self.completed.insert(key, combined.clone());
        Ok(combined)
    }
    fn attribute_extents(
        &mut self,
        owner: Owner,
        text: &IfccadText,
        mtext: Option<&IfccadAttributeMText>,
        annotation: Option<&IfccadAnnotation<IfccadAttributeAnnotationContext>>,
        input: ExtentContext<'_>,
    ) -> Result<Extents, IfccadReport> {
        let (kind, input) = if let Some(m) = mtext {
            (
                IfccadEntityKind::MText(Box::new(m.text.clone())),
                ExtentContext {
                    appearance: &m.appearance,
                    layer_id: Some(m.layer_id),
                    line_pattern_scale: m.line_pattern_scale,
                    ..input
                },
            )
        } else {
            (IfccadEntityKind::Text(text.clone()), input)
        };
        let source_path = input.source_path.to_owned();
        let mut result = self.kind_extents(owner, &kind, input)?;
        if let Some(a) = annotation {
            if a.mode != IfccadAnnotationMode::Disabled || !a.contexts.is_empty() {
                result.unavailable = true;
                result.annotation_reasons.push(IfccadAnnotationBoundsIssue {
                    source_path,
                    occurrence_path: vec![],
                    reason: IfccadAnnotationBoundsReason::PresentationUnassessed,
                });
            }
        }
        Ok(result)
    }
    fn kind_extents(
        &mut self,
        owner: Owner,
        kind: &IfccadEntityKind,
        input: ExtentContext<'_>,
    ) -> Result<Extents, IfccadReport> {
        let ExtentContext {
            entity_id,
            source_path,
            appearance,
            layer_id,
            occurrence: context,
            line_pattern_scale,
        } = input;
        let mut value = match kind {
            IfccadEntityKind::BlockInstance {
                definition_id,
                transform,
                annotation,
                attributes,
                clip: _,
            } => {
                let block = self.blocks[definition_id];
                let mut local =
                    self.scope(Owner::BlockDefinition(*definition_id), Some(context))?;
                for issue in &mut local.annotation_reasons {
                    issue.occurrence_path.insert(0, entity_id);
                }
                for issue in &mut local.polyline_width_reasons {
                    issue.occurrence_path.insert(0, entity_id);
                }
                let source = local;
                let apply_transform =
                    |transform: &IfccadBlockTransform| -> Result<Extents, IfccadReport> {
                        let mut local = source.clone();
                        let t = BlockTransform::try_new(
                            transform.placement.coordinate_frame()?,
                            transform.rotation,
                            Scale3::new(transform.scale[0], transform.scale[1], transform.scale[2]),
                        )
                        .map_err(|e| error(owner, &e.to_string()))?;
                        let base = block.base_point;
                        let prepared =
                            PreparedBlockTransform::new(t, Point3::new(base[0], base[1], base[2]))
                                .ok_or_else(|| error(owner, "cannot evaluate block transform"))?;
                        let apply = |b: IfccadBounds3d| -> Result<IfccadBounds3d, IfccadReport> {
                            let result = prepared
                                .apply_intervals(std::array::from_fn(|i| Interval {
                                    lower: b.min[i],
                                    upper: b.max[i],
                                }))
                                .ok_or_else(|| {
                                    error(owner, "transformed block enclosure exceeds finite range")
                                })?;
                            Ok(IfccadBounds3d {
                                min: result.map(|v| v.lower),
                                max: result.map(|v| v.upper),
                            })
                        };
                        if block.entities.is_empty() && local.all.is_none() && !local.unavailable {
                            let b = IfccadBounds3d {
                                min: transform.placement.origin,
                                max: transform.placement.origin,
                            };
                            local.all = Some(b);
                            local.proven = Some(b);
                        } else {
                            local.all = local.all.map(apply).transpose()?;
                            local.proven = local.proven.map(apply).transpose()?;
                        }
                        Ok(local)
                    };
                let mut local = apply_transform(transform)?;
                if let Some(a) = annotation {
                    for p in a.contexts.iter().filter_map(|c| c.presentation.as_ref()) {
                        local.merge(apply_transform(&p.transform)?);
                    }
                }
                let enabled =
                    annotation
                        .as_ref()
                        .map_or(block.annotation.enabled, |a| match a.mode {
                            IfccadAnnotationMode::Enabled => true,
                            IfccadAnnotationMode::Disabled => false,
                            IfccadAnnotationMode::ByDefinition => block.annotation.enabled,
                        });
                if enabled || annotation.as_ref().is_some_and(|a| !a.contexts.is_empty()) {
                    local.unavailable = true;
                    local.annotation_reasons.push(IfccadAnnotationBoundsIssue {
                        source_path: if annotation.as_ref().is_some_and(|a| {
                            a.mode != IfccadAnnotationMode::ByDefinition || !a.contexts.is_empty()
                        }) {
                            format!("{source_path}/ifccad::annotation")
                        } else {
                            format!("{source_path}/definition/annotation")
                        },
                        occurrence_path: vec![entity_id],
                        reason: if annotation.as_ref().is_some_and(|a| !a.contexts.is_empty()) {
                            IfccadAnnotationBoundsReason::PresentationUnassessed
                        } else {
                            IfccadAnnotationBoundsReason::DefinitionSizingUnassessed
                        },
                    });
                }
                for a in attributes {
                    let child = self.attribute_extents(
                        owner,
                        &a.value.text,
                        a.value.m_text.as_deref(),
                        a.value.annotation.as_deref(),
                        ExtentContext {
                            entity_id: a.id,
                            source_path: &format!("/cad/d{}/e{}", self.drawing.drawing_id, a.id),
                            appearance: &a.appearance,
                            layer_id: Some(a.layer_id),
                            occurrence: context,
                            line_pattern_scale: a.line_pattern_scale,
                        },
                    )?;
                    local.merge(child);
                }
                local
            }
            IfccadEntityKind::AttributeDefinition(a) => {
                if matches!(owner, Owner::BlockDefinition(_)) && !a.flags.constant {
                    Extents::default()
                } else {
                    let mut text = a.text.clone();
                    if !a.flags.constant {
                        text.content = vec![TextRun {
                            text: a.tag.clone(),
                            ..Default::default()
                        }];
                    }
                    self.attribute_extents(
                        owner,
                        &text,
                        a.m_text.as_deref(),
                        a.annotation.as_deref(),
                        ExtentContext {
                            entity_id,
                            source_path,
                            appearance,
                            layer_id,
                            occurrence: context,
                            line_pattern_scale,
                        },
                    )?
                }
            }
            IfccadEntityKind::Text(t) => {
                let style = self
                    .drawing
                    .text_styles
                    .iter()
                    .find(|s| s.id == t.style_id)
                    .expect("validated style");
                let estimate = estimate_text_extent(&ResolvedTextExtentInput {
                    content: &t.content,
                    layout: t.layout,
                    placement: t.placement.coordinate_frame()?,
                    rotation: t.rotation,
                    backward: t.backward,
                    upside_down: t.upside_down,
                    oblique_angle: t.oblique_angle,
                    thickness: t.thickness,
                    vertical: style.properties.vertical,
                })
                .map_err(|e| error(owner, &e.to_string()))?;
                let mut result = Self::estimate(estimate);
                annotation_positions(
                    &mut result,
                    t.annotation.as_deref(),
                    &t.placement,
                    |p| {
                        vec![
                            [p.insertion[0], p.insertion[1], 0.],
                            [p.alignment[0], p.alignment[1], 0.],
                        ]
                    },
                    source_path,
                    owner,
                )?;
                result
            }
            IfccadEntityKind::MText(t) => {
                let style = self
                    .drawing
                    .text_styles
                    .iter()
                    .find(|s| s.id == t.style_id)
                    .expect("validated style");
                let weight = match appearance.line_weight {
                    IfccadMode::Explicit(w) => Some(w),
                    IfccadMode::ByLayer => self
                        .drawing
                        .layers
                        .iter()
                        .find(|l| Some(l.id) == layer_id)
                        .map(|l| l.appearance.line_weight),
                    IfccadMode::ByBlock => None,
                };
                let estimate = estimate_mtext_extent(&ResolvedMTextExtentInput {
                    content: &t.content,
                    style: &style.properties,
                    character_format: &t.character_format,
                    paragraph_format: &t.paragraph_format,
                    height: t.height,
                    attachment: t.attachment,
                    flow: t.flow,
                    wrap_width: t.wrap_width,
                    columns: t.columns.as_ref(),
                    background: t.background.as_ref(),
                    frame_stroke_width: frame_stroke(self.drawing, owner, weight)
                        .map_err(|e| error(owner, &e.to_string()))?,
                    placement: t.placement.coordinate_frame()?,
                    rotation: t.rotation,
                    backward: t.backward,
                    upside_down: t.upside_down,
                })
                .map_err(|e| error(owner, &e.to_string()))?;
                let mut result = Self::estimate(estimate);
                annotation_positions(
                    &mut result,
                    t.annotation.as_deref(),
                    &t.placement,
                    |p| vec![p.insertion],
                    source_path,
                    owner,
                )?;
                result
            }
            IfccadEntityKind::Hatch(h) => {
                let frame = h.placement.coordinate_frame()?;
                let b = native(
                    crate::geometry_kernel::hatch::hatch_bounds(
                        frame,
                        h.loops.iter().map(|l| &l.boundary),
                    )
                    .map_err(|e| error(owner, &e.to_string()))?,
                );
                let mut result = Extents {
                    all: Some(b),
                    proven: Some(b),
                    ..Default::default()
                };
                let mut presentations = Vec::new();
                if let Some(a) = &h.annotation {
                    if a.contexts.is_empty() && a.mode != IfccadAnnotationMode::Disabled {
                        result.unavailable = true;
                        result.annotation_reasons.push(IfccadAnnotationBoundsIssue {
                            source_path: format!("{source_path}/ifccad::annotation"),
                            occurrence_path: vec![],
                            reason: IfccadAnnotationBoundsReason::PresentationUnassessed,
                        });
                    }
                    for c in &a.contexts {
                        let path = format!(
                            "{source_path}/ifccad::annotation/contexts/scale{}",
                            c.key.scale_id.0
                        );
                        if let Some(p) = &c.presentation {
                            presentations.push((path, p));
                        } else {
                            result.unavailable = true;
                            result.annotation_reasons.push(IfccadAnnotationBoundsIssue {
                                source_path: path,
                                occurrence_path: vec![],
                                reason: IfccadAnnotationBoundsReason::PresentationUnassessed,
                            });
                        }
                    }
                    if a.mode != IfccadAnnotationMode::Disabled
                        && a.orientation == Some(IfccadAnnotationOrientation::MatchLayout)
                    {
                        result.unavailable = true;
                        result.annotation_reasons.push(IfccadAnnotationBoundsIssue {
                            source_path: format!("{source_path}/ifccad::annotation/orientation"),
                            occurrence_path: vec![],
                            reason: IfccadAnnotationBoundsReason::ViewProjectionUnassessed,
                        });
                    }
                }
                if let Some(a) = &h.annotation_view_contexts {
                    for c in &a.contexts {
                        let path = format!(
                            "{source_path}/ifccad::hatchAnnotationViews/contexts/{}",
                            c.id.0
                        );
                        presentations.push((path.clone(), &c.presentation));
                        result.unavailable = true;
                        result.annotation_reasons.push(IfccadAnnotationBoundsIssue {
                            source_path: path,
                            occurrence_path: vec![],
                            reason: IfccadAnnotationBoundsReason::ViewProjectionUnassessed,
                        });
                    }
                }
                for (path, p) in presentations {
                    if p.loops.is_empty() {
                        result.unavailable = true;
                        result.annotation_reasons.push(IfccadAnnotationBoundsIssue {
                            source_path: path,
                            occurrence_path: vec![],
                            reason: IfccadAnnotationBoundsReason::PresentationUnassessed,
                        });
                        continue;
                    }
                    let b = native(
                        crate::geometry_kernel::hatch::hatch_bounds(
                            h.placement.coordinate_frame()?,
                            super::annotation_hatch::boundaries(h, p),
                        )
                        .map_err(|e| error(owner, &e.to_string()))?,
                    );
                    union(&mut result.all, b);
                    union(&mut result.proven, b);
                }
                result
            }
            IfccadEntityKind::Mesh(mesh) => {
                let bounds = mesh.bounds();
                Extents {
                    all: bounds,
                    proven: bounds,
                    ..Default::default()
                }
            }
            IfccadEntityKind::Image(image) => {
                let bounds = image.bounds();
                Extents {
                    all: bounds,
                    proven: bounds,
                    unavailable: bounds.is_none(),
                    ..Default::default()
                }
            }
            IfccadEntityKind::Xref(_)
            | IfccadEntityKind::Leader(_)
            | IfccadEntityKind::MultiLeader(_)
            | IfccadEntityKind::Tolerance(_)
            | IfccadEntityKind::Table(_) => Extents {
                unavailable: true,
                ..Default::default()
            },
            IfccadEntityKind::Spline(value)
                if value
                    .control_basis()
                    .is_none_or(|basis| basis.prepare().is_err()) =>
            {
                Extents {
                    unavailable: true,
                    ..Default::default()
                }
            }
            IfccadEntityKind::Dimension(dimension) => {
                let mut local = Extents {
                    unavailable: dimension.graphics.is_none(),
                    ..Default::default()
                };
                let base = dimension
                    .graphics
                    .as_ref()
                    .map(|g| ("graphics".to_string(), g));
                let contexts = dimension
                    .annotation
                    .iter()
                    .flat_map(|a| &a.contexts)
                    .filter_map(|c| {
                        c.presentation
                            .as_ref()
                            .and_then(|p| p.graphics.as_ref())
                            .map(|g| {
                                (
                                    format!(
                                        "ifccad::annotation/contexts/scale{}/presentation/graphics",
                                        c.key.scale_id.0
                                    ),
                                    g,
                                )
                            })
                    });
                for (picture_path, graphics) in base.into_iter().chain(contexts) {
                    for (part_index, part) in graphics.parts.iter().enumerate() {
                        if part.purpose == IfccadDimensionGraphicsPurpose::ReferencePoint {
                            continue;
                        }
                        let context = super::line_pattern_bounds::graphics_context(
                            part,
                            context,
                            self.drawing,
                        );
                        let scale = Interval::point(line_pattern_scale)
                            .mul(Interval::point(part.line_pattern_scale))
                            .ok_or_else(|| {
                                error(owner, "dimension part pattern scale exceeds finite range")
                            })?
                            .upper;
                        let kind = IfccadEntityKind::from(part.kind.clone());
                        let part_path = format!("{source_path}/{picture_path}/p{part_index}");
                        let mut contribution = self.kind_extents(
                            owner,
                            &kind,
                            ExtentContext {
                                entity_id,
                                source_path: &part_path,
                                appearance: &part.appearance,
                                layer_id: context.layer_id,
                                occurrence: context,
                                line_pattern_scale: scale,
                            },
                        )?;
                        if matches!(part.kind, IfccadDimensionGraphicsKind::BlockInstance { .. }) {
                            // Bounds responsibility is the dependent picture part; leaf/handle
                            // identities remain in the separate numerical geometry assessment.
                            for issue in &mut contribution.polyline_width_reasons {
                                issue.source_path = part_path.clone();
                            }
                        }
                        local.merge(contribution);
                    }
                }
                let transform = BlockTransform::try_new(
                    dimension.placement.coordinate_frame()?,
                    0.,
                    Scale3::new(1., 1., 1.),
                )
                .map_err(|e| error(owner, &e.to_string()))?;
                let prepared = PreparedBlockTransform::new(transform, Point3::new(0., 0., 0.))
                    .ok_or_else(|| error(owner, "cannot evaluate dimension placement"))?;
                let apply = |b: IfccadBounds3d| -> Result<IfccadBounds3d, IfccadReport> {
                    let b = prepared
                        .apply_intervals(std::array::from_fn(|i| Interval {
                            lower: b.min[i],
                            upper: b.max[i],
                        }))
                        .ok_or_else(|| {
                            error(owner, "dimension picture enclosure exceeds finite range")
                        })?;
                    Ok(IfccadBounds3d {
                        min: b.map(|v| v.lower),
                        max: b.map(|v| v.upper),
                    })
                };
                local.all = local.all.map(apply).transpose()?;
                local.proven = local.proven.map(apply).transpose()?;
                let inherited = self
                    .drawing
                    .dimension_styles
                    .iter()
                    .find(|s| s.id == dimension.style_id)
                    .is_some_and(|s| s.annotative);
                annotation_positions(
                    &mut local,
                    dimension.annotation.as_deref().filter(|a| {
                        a.mode != IfccadAnnotationMode::ByDefinition
                            || inherited
                            || !a.contexts.is_empty()
                    }),
                    &dimension.placement,
                    |p| {
                        std::iter::once([p.text_location[0], p.text_location[1], 0.])
                            .chain(p.geometry.points())
                            .collect()
                    },
                    source_path,
                    owner,
                )?;
                if dimension.annotation.is_none() && inherited {
                    local.unavailable = true;
                    local.annotation_reasons.push(IfccadAnnotationBoundsIssue {
                        source_path: format!("{source_path}/definition/annotation"),
                        occurrence_path: vec![entity_id],
                        reason: IfccadAnnotationBoundsReason::DefinitionSizingUnassessed,
                    });
                }
                local
            }
            IfccadEntityKind::Viewport(v) => {
                let b = native(
                    paper_frame_bounds(PaperFrame {
                        center: v.frame.center,
                        width: v.frame.width,
                        height: v.frame.height,
                    })
                    .map_err(|e| error(owner, &e.to_string()))?,
                );
                Extents {
                    all: Some(b),
                    proven: Some(b),
                    ..Default::default()
                }
            }
            kind => {
                let shared = kind.as_shared_geometry()?.expect("primitive branch");
                let display = polyline_width_display_bounds(shared)
                    .map_err(|e| error(owner, &e.to_string()))?;
                let mut value = Extents::default();
                for b in display.proven_segment_bounds {
                    let b = native(b);
                    union(&mut value.all, b);
                    union(&mut value.proven, b);
                }
                let mut reasons = display.reasons;
                if let IfccadEntityKind::PlanarPolyline {
                    widths,
                    vertices,
                    closed,
                    ..
                } = kind
                {
                    let count = if *closed {
                        vertices.len()
                    } else {
                        vertices.len().saturating_sub(1)
                    };
                    let active_wide = widths
                        .effective_widths(vertices.len())
                        .map_err(|e| error(owner, &e.to_string()))?
                        .iter()
                        .take(count)
                        .flatten()
                        .any(|v| *v != 0.);
                    let continuous = context
                        .pattern_id
                        .and_then(|id| self.drawing.line_patterns.iter().find(|p| p.id == id))
                        .is_some_and(|p| p.pattern.is_empty());
                    if active_wide && !continuous {
                        reasons.push(crate::geometry_kernel::PolylineWidthBoundsReason::UnassessedPatternInteraction);
                    }
                }
                value.width_unavailable = !reasons.is_empty();
                value.polyline_width_reasons = reasons
                    .into_iter()
                    .map(|reason| IfccadPolylineWidthBoundsIssue {
                        source_path: format!("{source_path}/ifccad::geom::planarPolyline/widths"),
                        occurrence_path: vec![],
                        reason,
                    })
                    .collect();
                value
            }
        };
        if matches!(
            kind,
            IfccadEntityKind::LineSegment { .. }
                | IfccadEntityKind::Circle { .. }
                | IfccadEntityKind::Arc { .. }
                | IfccadEntityKind::Ellipse { .. }
                | IfccadEntityKind::EllipseArc { .. }
                | IfccadEntityKind::PlanarPolyline { .. }
                | IfccadEntityKind::SpatialPolyline { .. }
        ) {
            let markers =
                marker_contribution(context.pattern_id, line_pattern_scale, self.drawing)?;
            value.marker_unavailable |= markers.unavailable;
            value.estimated |= markers.radius.is_some();
            value.reasons.extend(markers.reasons);
            value.line_pattern_reasons.extend(markers.bounds_reasons);
            if let (Some(b), Some(radius)) = (value.all, markers.radius) {
                let (min, max) = crate::line_pattern::inflate_range((b.min, b.max), radius)
                    .ok_or_else(|| error(owner, "text marker estimate exceeds finite range"))?;
                value.all = Some(IfccadBounds3d { min, max });
            }
        }
        Ok(value)
    }
    fn estimate(e: TextExtentEstimate) -> Extents {
        Extents {
            all: e.bounds.map(native),
            proven: None,
            unavailable: e.status == TextExtentStatus::Unavailable,
            estimated: e.status != TextExtentStatus::Empty,
            reasons: e.reasons,
            ..Default::default()
        }
    }
}
pub(super) fn validate_supplied(d: &IfccadDocument) -> Result<(), IfccadReport> {
    let scopes = std::iter::once((
        Owner::Layout(d.model.id),
        d.model.bounds,
        d.model.bounds_quality,
    ))
    .chain(
        d.paper_layouts
            .iter()
            .map(|p| (Owner::Layout(p.id), p.bounds, p.bounds_quality)),
    )
    .chain(
        d.blocks
            .iter()
            .map(|b| (Owner::BlockDefinition(b.id), b.bounds, b.bounds_quality)),
    );
    let mut evaluation = Evaluation::new(d);
    for (owner, supplied, quality) in scopes {
        if quality.is_some() && supplied.is_none() {
            return Err(error(owner, "boundsQuality requires bounds"));
        }
        if quality == Some(IfccadBoundsQuality::Partial) {
            return Err(error(
                owner,
                "partial is derived, never a stored box quality",
            ));
        }
        // Missing extents do not disable arithmetic checks for known content.
        let actual = evaluation.scope(owner, None)?;
        let Some(b) = supplied else {
            continue;
        };
        if b.min.into_iter().chain(b.max).any(|v| !v.is_finite())
            || (0..3).any(|i| b.min[i] > b.max[i])
        {
            return Err(error(owner, "bounds need finite ordered XYZ values"));
        }
        if actual.unavailable {
            return Err(error(
                owner,
                "opaque or unavailable geometry requires absent complete bounds",
            ));
        }
        if actual.all.is_none() {
            return Err(error(owner, "empty owner requires absent bounds"));
        }
        if actual
            .proven
            .is_some_and(|p| (0..3).any(|i| b.min[i] > p.min[i] || b.max[i] < p.max[i]))
        {
            return Err(error(
                owner,
                "supplied bounds do not enclose the conservative geometry envelope",
            ));
        }
    }
    Ok(())
}
/// Replace boxes and qualities only after all scopes evaluate successfully.
pub fn recompute_ifccad_document_bounds(d: &mut IfccadDocument) -> Result<(), IfccadReport> {
    let a = assess_ifccad_document_bounds(d)?;
    let set =
        |id, bounds: &mut Option<IfccadBounds3d>, quality: &mut Option<IfccadBoundsQuality>| {
            let s = &a.scopes[&id];
            *bounds = s.bounds;
            *quality = if s.bounds.is_some() { s.quality } else { None };
        };
    set(
        Owner::Layout(d.model.id),
        &mut d.model.bounds,
        &mut d.model.bounds_quality,
    );
    for p in &mut d.paper_layouts {
        set(Owner::Layout(p.id), &mut p.bounds, &mut p.bounds_quality);
    }
    for b in &mut d.blocks {
        set(
            Owner::BlockDefinition(b.id),
            &mut b.bounds,
            &mut b.bounds_quality,
        );
    }
    Ok(())
}
/// Evidence is independent of supplied producer declarations.
pub fn assess_ifccad_document_bounds(
    d: &IfccadDocument,
) -> Result<IfccadBoundsAssessment, IfccadReport> {
    super::document_validation::validate_document(
        d,
        super::document_validation::ValidationPhase::BeforeBounds,
    )?;
    let mut evaluation = Evaluation::new(d);
    let owners: Vec<_> = evaluation.contents.keys().copied().collect();
    let scopes = owners
        .into_iter()
        .map(|owner| {
            let e = evaluation.scope(owner, None)?;
            Ok((
                owner,
                IfccadScopeBoundsAssessment {
                    scope_id: owner,
                    bounds: e.bounds(),
                    quality: e.quality(),
                    enclosure_verified: !e.unavailable
                        && !e.marker_unavailable
                        && !e.width_unavailable
                        && !e.estimated,
                    text_reasons: e.reasons,
                    annotation_reasons: e.annotation_reasons,
                    line_pattern_reasons: e.line_pattern_reasons,
                    polyline_width_reasons: e.polyline_width_reasons,
                },
            ))
        })
        .collect::<Result<_, IfccadReport>>()
        .map_err(|report| {
            crate::ifccad::diagnostics::context(
                report,
                "IFCCAD-BOUNDS-002",
                &format!("/cad/d{}", d.drawing_id),
            )
        })?;
    Ok(IfccadBoundsAssessment { scopes })
}
/// Complete availability can include estimates; it is not a glyph certificate.
pub fn derive_ifccad_geometry_completeness(
    d: &IfccadDocument,
) -> Result<BTreeMap<IfccadScopeId, IfccadGeometryCompleteness>, IfccadReport> {
    super::document_validation::validate_document(
        d,
        super::document_validation::ValidationPhase::BeforeBounds,
    )?;
    let mut evaluation = Evaluation::new(d);
    let owners: Vec<_> = evaluation.contents.keys().copied().collect();
    owners
        .into_iter()
        .map(|owner| {
            evaluation
                .scope(owner, None)
                .map(|e| (owner, e.completeness()))
        })
        .collect::<Result<_, IfccadReport>>()
        .map_err(|report| {
            crate::ifccad::diagnostics::context(
                report,
                "IFCCAD-BOUNDS-002",
                &format!("/cad/d{}", d.drawing_id),
            )
        })
}
