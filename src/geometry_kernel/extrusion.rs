//! Signed primitive sweeps; no CAD runtime or surface tessellation.
use super::{
    numeric::{dot_is_near, exact, round_down, round_up},
    Bounds3d, CoordinateFrame3, GeometryRef, GeometryValidationError as Error, Point3,
};
use num_rational::BigRational as Q;
use num_traits::Signed;

/// How far and along what a primitive is swept.
struct Sweep {
    distance: f64,
    direction: Direction,
}
enum Direction {
    Stored([f64; 3]),
    Normal(CoordinateFrame3),
}
impl Direction {
    fn exact(self) -> [Q; 3] {
        match self {
            Self::Stored(direction) => direction.map(exact),
            Self::Normal(frame) => {
                let x = frame.x_axis().components().map(exact);
                let y = frame.y_axis().components().map(exact);
                std::array::from_fn(|i| {
                    &x[(i + 1) % 3] * &y[(i + 2) % 3] - &x[(i + 2) % 3] * &y[(i + 1) % 3]
                })
            }
        }
    }
}

fn sweep(g: GeometryRef<'_>) -> Option<Sweep> {
    let (distance, direction) = match g {
        GeometryRef::Line {
            thickness,
            extrusion_direction,
            ..
        } => (thickness, Direction::Stored(extrusion_direction)),
        GeometryRef::Point {
            thickness,
            placement,
            ..
        }
        | GeometryRef::Circle {
            thickness,
            placement,
            ..
        }
        | GeometryRef::Arc {
            thickness,
            placement,
            ..
        }
        | GeometryRef::PlanarPolyline {
            thickness,
            placement,
            ..
        } => (thickness, Direction::Normal(placement)),
        _ => return None,
    };
    Some(Sweep {
        distance,
        direction,
    })
}
pub(super) fn validate(g: GeometryRef<'_>) -> Result<(), Error> {
    if let GeometryRef::Line {
        extrusion_direction,
        ..
    } = g
    {
        if !extrusion_direction.into_iter().all(f64::is_finite)
            || !dot_is_near(extrusion_direction, extrusion_direction, 1.0, 1e-12)
        {
            return Err(Error::InvalidGeometry);
        }
    }
    if sweep(g).is_some_and(|sweep| !sweep.distance.is_finite()) {
        return Err(Error::InvalidGeometry);
    }
    Ok(())
}
pub(super) fn extrude_bounds(base: Bounds3d, g: GeometryRef<'_>) -> Result<Bounds3d, Error> {
    validate(g)?;
    let Some(sweep) = sweep(g).filter(|sweep| sweep.distance != 0.) else {
        return Ok(base);
    };
    let (h, d) = (sweep.distance, sweep.direction.exact());
    let mut lo = base.min().components();
    let mut hi = base.max().components();
    for i in 0..3 {
        let shift = &d[i] * exact(h);
        if shift.is_negative() {
            lo[i] = round_down(&(exact(lo[i]) + shift)).map_err(|_| Error::EnclosureOutOfRange)?
        } else {
            hi[i] = round_up(&(exact(hi[i]) + shift)).map_err(|_| Error::EnclosureOutOfRange)?
        }
    }
    Ok(Bounds3d::new(
        Point3::new(lo[0], lo[1], lo[2]),
        Point3::new(hi[0], hi[1], hi[2]),
    ))
}
