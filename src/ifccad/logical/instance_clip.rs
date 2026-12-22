use super::{IfccadPlacement, IfccadReport};
use crate::geometry_kernel::numeric::{exact, round_nearest};
use num_rational::BigRational;
use num_traits::Zero;
use serde::{Deserialize, Serialize};

/// A clip-local coordinate map into the unplaced definition or source.
#[derive(Clone, Debug, PartialEq)]
pub enum IfccadClipPlacement {
    Rigid(IfccadPlacement),
    Affine(IfccadAffinePlacement),
}

/// Factors are applied in stored list order, without persistent baking.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IfccadAffinePlacement {
    pub factors: Vec<IfccadAffineFactor>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IfccadAffineFactor {
    pub transform: IfccadAffineTransform,
    pub operation: IfccadAffineOperation,
}

/// Forward maps p to origin + u_axis*p.x + v_axis*p.y + w_axis*p.z.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IfccadAffineTransform {
    pub origin: [f64; 3],
    pub u_axis: [f64; 3],
    pub v_axis: [f64; 3],
    pub w_axis: [f64; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IfccadAffineOperation {
    Forward,
    Inverse,
}

type ExactPoint = [BigRational; 3];

/// A clip owned by one block or external drawing occurrence.
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadInstanceClip {
    pub boundary: IfccadClipBoundary,
    pub placement: IfccadClipPlacement,
    pub enabled: bool,
    pub front_clip: Option<f64>,
    pub back_clip: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum IfccadClipOutline {
    Rectangle { corners: [[f64; 2]; 2] },
    Polygon { vertices: Vec<[f64; 2]> },
}

#[derive(Clone, Debug, PartialEq)]
pub enum IfccadClipBoundary {
    Regular(IfccadClipOutline),
    Inverted(IfccadInvertedClipBoundary),
}

/// The operative ring is distinct from the user editing boundary.
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadInvertedClipBoundary {
    pub outline: IfccadClipOutline,
    pub filter_ring: Vec<[f64; 2]>,
    pub cad_user_boundary: Vec<[f64; 3]>,
    pub cad_comparison_boundary: Vec<[f64; 3]>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IfccadClipFrameMode {
    Hidden,
    DisplayAndPlot,
    #[default]
    DisplayOnly,
}

impl IfccadInstanceClip {
    pub fn is_inverted(&self) -> bool {
        matches!(self.boundary, IfccadClipBoundary::Inverted(_))
    }

    /// Validate stored values without resolving sources or modifying parameters.
    pub fn validate(&self) -> Result<(), IfccadReport> {
        self.placement.validate()?;
        if self
            .front_clip
            .into_iter()
            .chain(self.back_clip)
            .any(|v| !v.is_finite())
        {
            return Err(failure("clip depths must be finite"));
        }
        if matches!((self.back_clip,self.front_clip), (Some(back),Some(front)) if back>front) {
            return Err(failure("back clip exceeds front clip"));
        }
        match &self.boundary {
            IfccadClipBoundary::Regular(outline) => outline.validate(),
            IfccadClipBoundary::Inverted(boundary) => {
                boundary.outline.validate()?;
                let outline: &[[f64; 2]] = match &boundary.outline {
                    IfccadClipOutline::Rectangle { corners } => corners,
                    IfccadClipOutline::Polygon { vertices } => vertices,
                };
                let matches_xy = |points: &[[f64; 2]], record: &[[f64; 3]]| {
                    points.len() == record.len()
                        && points
                            .iter()
                            .zip(record)
                            .all(|(p, r)| p[0] == r[0] && p[1] == r[1])
                };
                if !matches_xy(outline, &boundary.cad_user_boundary)
                    || !matches_xy(&boundary.filter_ring, &boundary.cad_comparison_boundary)
                {
                    return Err(failure(
                        "inverted clip records conflict with outline or operative ring",
                    ));
                }
                if boundary.filter_ring.len() < 3
                    || boundary.cad_user_boundary.len() < 2
                    || boundary.cad_comparison_boundary.len() < 3
                {
                    return Err(failure("inverted clip records are incomplete"));
                }
                if boundary
                    .filter_ring
                    .iter()
                    .flatten()
                    .chain(boundary.cad_user_boundary.iter().flatten())
                    .chain(boundary.cad_comparison_boundary.iter().flatten())
                    .any(|v| !v.is_finite())
                {
                    return Err(failure("inverted clip coordinates must be finite"));
                }
                Ok(())
            }
        }
    }
}

impl IfccadClipOutline {
    pub(super) fn validate(&self) -> Result<(), IfccadReport> {
        match self {
            Self::Rectangle { corners } => {
                if corners.iter().flatten().any(|v| !v.is_finite())
                    || corners[0][0] == corners[1][0]
                    || corners[0][1] == corners[1][1]
                {
                    return Err(failure(
                        "rectangle requires two finite opposite nondegenerate corners",
                    ));
                }
                Ok(())
            }
            Self::Polygon { vertices } => validate_polygon(vertices),
        }
    }
}

fn validate_polygon(vertices: &[[f64; 2]]) -> Result<(), IfccadReport> {
    let vertices = if vertices.len() > 1 && vertices.first() == vertices.last() {
        &vertices[..vertices.len() - 1]
    } else {
        vertices
    };
    if vertices.len() < 3 || vertices.iter().flatten().any(|v| !v.is_finite()) {
        return Err(failure("polygon requires at least three finite vertices"));
    }
    let points: Vec<_> = vertices.iter().map(|p| p.map(exact)).collect();
    type P = [BigRational; 2];
    fn orientation(a: &P, b: &P, c: &P) -> BigRational {
        (&b[0] - &a[0]) * (&c[1] - &a[1]) - (&b[1] - &a[1]) * (&c[0] - &a[0])
    }
    fn on_segment(a: &P, b: &P, p: &P) -> bool {
        (0..2).all(|i| {
            p[i] >= a[i].clone().min(b[i].clone()) && p[i] <= a[i].clone().max(b[i].clone())
        })
    }
    let n = points.len();
    let mut area = BigRational::zero();
    for i in 0..n {
        let a = &points[i];
        let b = &points[(i + 1) % n];
        if a == b {
            return Err(failure("polygon has a zero-length edge"));
        }
        area += &a[0] * &b[1] - &a[1] * &b[0];
        for j in i + 1..n {
            if j == i + 1 || (i == 0 && j == n - 1) {
                continue;
            }
            let c = &points[j];
            let d = &points[(j + 1) % n];
            let abc = orientation(a, b, c);
            let abd = orientation(a, b, d);
            let cda = orientation(c, d, a);
            let cdb = orientation(c, d, b);
            let z = BigRational::zero();
            if (abc.is_zero() && on_segment(a, b, c))
                || (abd.is_zero() && on_segment(a, b, d))
                || (cda.is_zero() && on_segment(c, d, a))
                || (cdb.is_zero() && on_segment(c, d, b))
                || ((abc < z) != (abd < z)
                    && (cda < z) != (cdb < z)
                    && !abc.is_zero()
                    && !abd.is_zero()
                    && !cda.is_zero()
                    && !cdb.is_zero())
            {
                return Err(failure("polygon is self-intersecting"));
            }
        }
    }
    if area.is_zero() {
        return Err(failure("polygon has zero area"));
    }
    Ok(())
}

fn failure(message: &str) -> IfccadReport {
    crate::ifccad::diagnostics::failure("IFCCAD-CLIP-001", "/placement", message)
}

fn point(value: [f64; 3]) -> Result<ExactPoint, IfccadReport> {
    if !value.into_iter().all(f64::is_finite) {
        return Err(failure("clip coordinates must be finite"));
    }
    Ok(value.map(exact))
}

fn cross(a: &ExactPoint, b: &ExactPoint) -> ExactPoint {
    std::array::from_fn(|i| {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        &a[j] * &b[k] - &a[k] * &b[j]
    })
}

fn dot(a: &ExactPoint, b: &ExactPoint) -> BigRational {
    (0..3).map(|i| &a[i] * &b[i]).sum()
}

fn apply(
    value: ExactPoint,
    origin: ExactPoint,
    axes: [ExactPoint; 3],
    operation: IfccadAffineOperation,
) -> Result<ExactPoint, IfccadReport> {
    let determinant = dot(&axes[0], &cross(&axes[1], &axes[2]));
    if determinant.is_zero() {
        return Err(failure("singular clip transform"));
    }
    match operation {
        IfccadAffineOperation::Forward => Ok(std::array::from_fn(|i| {
            &origin[i] + (0..3).map(|j| &axes[j][i] * &value[j]).sum::<BigRational>()
        })),
        IfccadAffineOperation::Inverse => {
            let delta = std::array::from_fn(|i| &value[i] - &origin[i]);
            Ok(std::array::from_fn(|i| {
                dot(&delta, &cross(&axes[(i + 1) % 3], &axes[(i + 2) % 3])) / &determinant
            }))
        }
    }
}

impl IfccadClipPlacement {
    fn validate(&self) -> Result<(), IfccadReport> {
        match self {
            Self::Rigid(frame) => {
                frame.coordinate_frame()?;
            }
            Self::Affine(placement) => {
                if !(1..=4).contains(&placement.factors.len()) {
                    return Err(failure(
                        "affine clip placement requires one to four factors",
                    ));
                }
                for factor in &placement.factors {
                    let t = &factor.transform;
                    apply(
                        [
                            BigRational::zero(),
                            BigRational::zero(),
                            BigRational::zero(),
                        ],
                        point(t.origin)?,
                        [point(t.u_axis)?, point(t.v_axis)?, point(t.w_axis)?],
                        factor.operation,
                    )?;
                }
            }
        }
        Ok(())
    }
    /// Evaluate with exact factor arithmetic and one final binary64 rounding.
    /// Invalid or unrepresentable results are diagnosed; never use identity.
    pub fn transform_point(&self, value: [f64; 3]) -> Result<[f64; 3], IfccadReport> {
        let mut value = point(value)?;
        match self {
            Self::Rigid(frame) => {
                frame.coordinate_frame()?;
                let x = point(frame.x_axis)?;
                let y = point(frame.y_axis)?;
                let z = cross(&x, &y);
                value = apply(
                    value,
                    point(frame.origin)?,
                    [x, y, z],
                    IfccadAffineOperation::Forward,
                )?;
            }
            Self::Affine(placement) => {
                if !(1..=4).contains(&placement.factors.len()) {
                    return Err(failure(
                        "affine clip placement requires one to four factors",
                    ));
                }
                for factor in &placement.factors {
                    let transform = &factor.transform;
                    value = apply(
                        value,
                        point(transform.origin)?,
                        [
                            point(transform.u_axis)?,
                            point(transform.v_axis)?,
                            point(transform.w_axis)?,
                        ],
                        factor.operation,
                    )?;
                }
            }
        }
        let mut rounded = [0.; 3];
        for i in 0..3 {
            rounded[i] = round_nearest(&value[i])
                .map_err(|_| failure("clip transform result outside finite binary64 range"))?;
            if rounded[i] == 0. && !value[i].is_zero() {
                return Err(failure("clip transform result underflows binary64"));
            }
        }
        Ok(rounded)
    }
}
