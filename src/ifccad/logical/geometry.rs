//! The IFCCAD primitive adapter; ownership and file syntax remain independent.
use super::*;
use crate::geometry_kernel::{CoordinateFrame3, GeometryRef as G, PlanarVertices, Point3, Vector3};

impl IfccadPlacement {
    pub fn coordinate_frame(&self) -> Result<CoordinateFrame3, IfccadReport> {
        let o = self.origin;
        let x = self.x_axis;
        let y = self.y_axis;
        CoordinateFrame3::try_new(
            Point3::new(o[0], o[1], o[2]),
            Vector3::new(x[0], x[1], x[2]),
            Vector3::new(y[0], y[1], y[2]),
        )
        .map_err(|e| {
            crate::ifccad::diagnostics::failure(
                "IFCCAD-GEOMETRY-001",
                "/ifccad::geom::placement",
                format!("invalid placement: {e}"),
            )
        })
    }
}
impl IfccadEntityKind {
    /// Borrows primitive geometry without copying entity identity or file fields.
    pub fn as_shared_geometry(&self) -> Result<Option<G<'_>>, IfccadReport> {
        Ok(Some(match self {
            Self::Spline(value) => {
                let Some(control) = value.control_basis() else {
                    return Ok(None);
                };
                G::Spline {
                    control,
                    closed: value.topology != IfccadSplineTopology::Open,
                }
            }
            Self::Solid(v) | Self::Trace(v) => G::FilledQuadrilateral {
                placement: v.placement.coordinate_frame().map_err(|e| {
                    crate::ifccad::diagnostics::failure(
                        "IFCCAD-FILLED-002",
                        "/",
                        format!("invalid filled placement: {e:?}"),
                    )
                })?,
                corners: &v.corners,
                thickness: v.thickness,
            },
            Self::LineSegment {
                start,
                end,
                thickness,
                extrusion_direction,
                ..
            } => G::Line {
                start: *start,
                end: *end,
                thickness: *thickness,
                extrusion_direction: *extrusion_direction,
            },
            Self::Point {
                placement,
                thickness,
                ..
            } => G::Point {
                placement: placement.coordinate_frame()?,
                thickness: *thickness,
            },
            Self::Circle {
                placement,
                radius,
                thickness,
                ..
            } => G::Circle {
                placement: placement.coordinate_frame()?,
                radius: *radius,
                thickness: *thickness,
            },
            Self::Arc {
                placement,
                radius,
                start_parameter,
                sweep_parameter,
                thickness,
                ..
            } => G::Arc {
                placement: placement.coordinate_frame()?,
                radius: *radius,
                start: *start_parameter,
                sweep: *sweep_parameter,
                thickness: *thickness,
            },
            Self::Ellipse {
                placement,
                semi_major_radius,
                semi_minor_radius,
            } => G::Ellipse {
                placement: placement.coordinate_frame()?,
                major: *semi_major_radius,
                minor: *semi_minor_radius,
                arc: None,
            },
            Self::EllipseArc {
                placement,
                semi_major_radius,
                semi_minor_radius,
                start_parameter,
                sweep_parameter,
            } => G::Ellipse {
                placement: placement.coordinate_frame()?,
                major: *semi_major_radius,
                minor: *semi_minor_radius,
                arc: Some((*start_parameter, *sweep_parameter)),
            },
            Self::PlanarPolyline {
                widths,
                placement,
                vertices,
                bulges,
                closed,
                thickness,
                ..
            } => G::PlanarPolyline {
                widths,
                placement: placement.coordinate_frame()?,
                vertices: PlanarVertices::Separate {
                    xy: vertices,
                    bulges,
                },
                closed: *closed,
                thickness: *thickness,
            },
            Self::SpatialPolyline {
                vertices, closed, ..
            } => G::SpatialPolyline {
                vertices,
                closed: *closed,
            },
            Self::Xref(_)
            | Self::Mesh(_)
            | Self::Image(_)
            | Self::BlockInstance { .. }
            | Self::Viewport(_)
            | Self::Text(_)
            | Self::MText(_)
            | Self::Hatch(_) => return Ok(None),
            Self::Dimension(_)
            | Self::AttributeDefinition(_)
            | Self::Leader(_)
            | Self::MultiLeader(_)
            | Self::Tolerance(_)
            | Self::Table(_) => return Ok(None),
        }))
    }
}

impl IfccadDimensionGraphicsKind {
    /// Borrows primitive geometry without copying entity identity or file fields.
    pub fn as_shared_geometry(&self) -> Result<Option<G<'_>>, IfccadReport> {
        Ok(Some(match self {
            Self::Solid(v) | Self::Trace(v) => G::FilledQuadrilateral {
                placement: v.placement.coordinate_frame().map_err(|e| {
                    crate::ifccad::diagnostics::failure(
                        "IFCCAD-FILLED-002",
                        "/",
                        format!("invalid filled placement: {e:?}"),
                    )
                })?,
                corners: &v.corners,
                thickness: v.thickness,
            },
            Self::LineSegment {
                start,
                end,
                thickness,
                extrusion_direction,
                ..
            } => G::Line {
                start: *start,
                end: *end,
                thickness: *thickness,
                extrusion_direction: *extrusion_direction,
            },
            Self::Point {
                placement,
                thickness,
                ..
            } => G::Point {
                placement: placement.coordinate_frame()?,
                thickness: *thickness,
            },
            Self::Circle {
                placement,
                radius,
                thickness,
                ..
            } => G::Circle {
                placement: placement.coordinate_frame()?,
                radius: *radius,
                thickness: *thickness,
            },
            Self::Arc {
                placement,
                radius,
                start_parameter,
                sweep_parameter,
                thickness,
                ..
            } => G::Arc {
                placement: placement.coordinate_frame()?,
                radius: *radius,
                start: *start_parameter,
                sweep: *sweep_parameter,
                thickness: *thickness,
            },
            Self::Ellipse {
                placement,
                semi_major_radius,
                semi_minor_radius,
            } => G::Ellipse {
                placement: placement.coordinate_frame()?,
                major: *semi_major_radius,
                minor: *semi_minor_radius,
                arc: None,
            },
            Self::EllipseArc {
                placement,
                semi_major_radius,
                semi_minor_radius,
                start_parameter,
                sweep_parameter,
            } => G::Ellipse {
                placement: placement.coordinate_frame()?,
                major: *semi_major_radius,
                minor: *semi_minor_radius,
                arc: Some((*start_parameter, *sweep_parameter)),
            },
            Self::PlanarPolyline {
                widths,
                placement,
                vertices,
                bulges,
                closed,
                thickness,
                ..
            } => G::PlanarPolyline {
                widths,
                placement: placement.coordinate_frame()?,
                vertices: PlanarVertices::Separate {
                    xy: vertices,
                    bulges,
                },
                closed: *closed,
                thickness: *thickness,
            },
            Self::SpatialPolyline {
                vertices, closed, ..
            } => G::SpatialPolyline {
                vertices,
                closed: *closed,
            },
            Self::BlockInstance { .. } | Self::Text(_) | Self::MText(_) | Self::Hatch(_) => {
                return Ok(None)
            }
        }))
    }
}
