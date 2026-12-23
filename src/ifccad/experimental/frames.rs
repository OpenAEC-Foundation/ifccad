//! USD row-vector transforms. CAD uses orthonormal text frames and separate
//! signed INSERT factors. Do the change of basis only at the adapter boundary.
use super::{json, Error, Map, Value};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Correction {
    index: usize,
    computed: f64,
    original: f64,
}

pub(super) type Attrs = Map<String, Value>;
pub(super) type V = [f64; 3];
pub(super) const OP: &str = "usd::xformop";
pub(super) const FACTORS: &str = "ifccad::transform::factors";
pub(super) const ROUND: &str = "ifccad::transform::roundoff";
pub(super) const PLACEMENT: &str = "ifccad::geom::placement";
const X: V = [1., 0., 0.];
const Y: V = [0., 1., 0.];
const Z: V = [0., 0., 1.];
pub(super) const ID: Frame = Frame([X, Y, Z, [0.; 3]]);
pub(super) fn bad(msg: &str) -> Error {
    Error::Graph(msg.into())
}

fn add(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] + b[i])
}
fn sub(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    std::array::from_fn(|i| {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        a[j] * b[k] - a[k] * b[j]
    })
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Frame(pub [V; 4]);

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Placement {
    origin: V,
    x_axis: V,
    y_axis: V,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Transform {
    placement: Placement,
    rotation: Option<f64>,
    scale: Option<V>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Op {
    transform: [[f64; 4]; 4],
}

impl Frame {
    pub fn translation(v: V) -> Self {
        Self([X, Y, Z, v])
    }
    fn from_placement(p: Placement) -> Self {
        Self([p.x_axis, p.y_axis, cross(p.x_axis, p.y_axis), p.origin])
    }
    pub fn native(p: Value) -> Result<Self, Error> {
        Ok(Self::from_placement(serde_json::from_value(p)?))
    }
    pub fn rigid(self) -> bool {
        let [x, y, z, _] = self.0;
        (dot(x, x) - 1.).abs() < 1e-10
            && (dot(y, y) - 1.).abs() < 1e-10
            && dot(x, y).abs() < 1e-10
            && sub(cross(x, y), z).iter().all(|n| n.abs() < 1e-10)
    }
    pub fn placement(self) -> Result<Value, Error> {
        if !self.rigid() {
            return Err(bad(
                "non-rigid transform cannot be stored as a CAD placement",
            ));
        }
        Ok(json!({"origin":self.0[3],"xAxis":self.0[0],"yAxis":self.0[1]}))
    }
    fn checked(self) -> Result<Self, Error> {
        let [x, y, z, _] = self.0;
        let det = dot(x, cross(y, z));
        if det == 0. || !det.is_finite() || !self.0.iter().flatten().all(|n| n.is_finite()) {
            return Err(bad("singular or non-finite USD transform"));
        }
        Ok(self)
    }
    fn scaled(self, rotation: f64, [sx, sy, sz]: V) -> Result<Self, Error> {
        let [x, y, z, p] = self.0;
        let (s, c) = rotation.sin_cos();
        Self([
            std::array::from_fn(|i| (c * x[i] + s * y[i]) * sx),
            std::array::from_fn(|i| (-s * x[i] + c * y[i]) * sy),
            z.map(|a| a * sz),
            p,
        ])
        .checked()
    }
    fn local(self, parent: Self) -> Result<Self, Error> {
        if parent == ID {
            return self.checked();
        }
        let [x, y, z, p] = parent.0;
        let cols = [cross(y, z), cross(z, x), cross(x, y)];
        let det = dot(x, cols[0]);
        let mut rows = self.0;
        rows[3] = sub(rows[3], p);
        Self(rows.map(|v| cols.map(|col| dot(v, col) / det))).checked()
    }
    fn placed(self, parent: Self) -> Result<Self, Error> {
        if parent == ID {
            return self.checked();
        }
        let mut rows = self.0.map(|v| {
            std::array::from_fn(|i| dot(v, [parent.0[0][i], parent.0[1][i], parent.0[2][i]]))
        });
        rows[3] = add(rows[3], parent.0[3]);
        Self(rows).checked()
    }
    fn op(self) -> Value {
        let mut rows = self.0.map(|[x, y, z]| [x, y, z, 0.]);
        rows[3][3] = 1.;
        json!({"transform":rows})
    }
    fn parse(value: Value) -> Result<Self, Error> {
        let Op { transform: m } = serde_json::from_value(value)?;
        if m.map(|v| v[3]) != [0., 0., 0., 1.] {
            return Err(bad("expected affine USD row matrix"));
        }
        Self(m.map(|[x, y, z, _]| [x, y, z])).checked()
    }
    // Keep only actual floating-point differences, with an exact guard against
    // reapplying a correction after a transform edit.
    pub fn write(self, a: &mut Attrs, parent: Self, pinned: bool) -> Result<(), Error> {
        let local = self.local(parent)?;
        if local != ID || pinned {
            a.insert(OP.into(), local.op());
        }
        let projected = local.placed(parent)?;
        let mut corrections = Vec::new();
        for (i, (x, y)) in projected
            .0
            .iter()
            .flatten()
            .zip(self.0.iter().flatten())
            .enumerate()
        {
            if x != y {
                corrections.push(Correction {
                    index: i,
                    computed: *x,
                    original: *y,
                });
            }
        }
        if !corrections.is_empty() {
            a.insert(ROUND.into(), json!(corrections));
        }
        Ok(())
    }
    pub fn read(a: &mut Attrs, parent: Self) -> Result<Self, Error> {
        let local = a.remove(OP).map(Self::parse).transpose()?.unwrap_or(ID);
        let mut result = local.placed(parent)?;
        if let Some(raw) = a.remove(ROUND) {
            if !raw
                .as_array()
                .is_some_and(|items| !items.is_empty() && items.iter().all(Value::is_object))
            {
                return Err(bad("invalid roundoff records"));
            }
            let fixes: Vec<Correction> = serde_json::from_value(raw)?;
            let mut previous = None;
            for Correction {
                index: i,
                computed: x,
                original: y,
            } in fixes
            {
                if i >= 12
                    || previous.is_some_and(|p| i <= p)
                    || !x.is_finite()
                    || !y.is_finite()
                    || (x - y).abs() > 1e-9 * (1. + x.abs().max(y.abs()))
                {
                    return Err(bad("invalid coordinate roundoff"));
                }
                previous = Some(i);
                let v = &mut result.0[i / 3][i % 3];
                if v.to_bits() == x.to_bits() {
                    *v = y;
                }
            }
        }
        result.checked()
    }
}

pub(super) const IMAGE: &str = "ifccad::image";

// Image axes are pixel steps. A rigid CAD placement would lose shear and scale.
// A canonical third row makes the 2D embedding reversible.
fn image_normal(x: V, y: V) -> Result<V, Error> {
    let n = cross(x, y);
    let len = n[0].hypot(n[1]).hypot(n[2]);
    if !len.is_finite() || len == 0. {
        return Err(bad("degenerate image pixel basis"));
    }
    Ok(n.map(|v| v / len))
}

pub(super) fn project_image(a: &mut Attrs, base: Frame) -> Result<(), Error> {
    let image = a
        .get_mut(IMAGE)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| bad("invalid image"))?;
    let mut take = |field: &str| -> Result<V, Error> {
        Ok(serde_json::from_value(
            image
                .remove(field)
                .ok_or_else(|| bad("missing pixel placement"))?,
        )?)
    };
    let (x, y, p) = (take("pixelX")?, take("pixelY")?, take("origin")?);
    Frame([x, y, image_normal(x, y)?, p]).write(a, base, false)
}

pub(super) fn restore_image(a: &mut Attrs, base: Frame) -> Result<(), Error> {
    let Frame([x, y, z, p]) = Frame::read(a, base)?;
    if sub(z, image_normal(x, y)?).iter().any(|v| v.abs() > 1e-12) {
        return Err(bad("noncanonical image normal"));
    }
    let image = a
        .get_mut(IMAGE)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| bad("invalid image"))?;
    for (name, value) in [("pixelX", x), ("pixelY", y), ("origin", p)] {
        if image.insert(name.into(), json!(value)).is_some() {
            return Err(bad("duplicate image placement"));
        }
    }
    Ok(())
}

pub(super) fn put_insert(a: &mut Attrs, transform: Value, base: Frame) -> Result<Frame, Error> {
    let t: Transform = serde_json::from_value(transform)?;
    let unit = Frame::from_placement(t.placement);
    let world = unit.scaled(t.rotation.unwrap_or_default(), t.scale.unwrap_or([1.; 3]))?;
    if t.rotation.is_some() || t.scale.is_some() {
        let mut f = json!({"xAxis":unit.0[0],"yAxis":unit.0[1]});
        if let Some(r) = t.rotation {
            f["rotation"] = json!(r);
        }
        if let Some(s) = t.scale {
            f["scale"] = json!(s);
        }
        a.insert(FACTORS.into(), f);
    }
    world.write(a, base, false)?;
    Ok(world)
}

pub(super) fn take_insert(a: &mut Attrs, base: Frame) -> Result<(Frame, Value), Error> {
    let world = Frame::read(a, base)?;
    let mut t = json!({});
    if let Some(f) = a.remove(FACTORS) {
        let mut f = f
            .as_object()
            .cloned()
            .ok_or_else(|| bad("invalid INSERT factors"))?;
        for k in ["rotation", "scale"] {
            if let Some(v) = f.remove(k) {
                t[k] = v;
            }
        }
        if f.insert("origin".into(), json!(world.0[3])).is_some() {
            return Err(bad("translation belongs to USD, not CAD factors"));
        }
        t["placement"] = Value::Object(f);
        let factors: Transform = serde_json::from_value(t.clone())?;
        let check = Frame::from_placement(factors.placement).scaled(
            factors.rotation.unwrap_or_default(),
            factors.scale.unwrap_or([1.; 3]),
        )?;
        if check
            .0
            .iter()
            .flatten()
            .zip(world.0.iter().flatten())
            .any(|(x, y)| (x - y).abs() > 1e-12 * x.abs().max(1.))
        {
            return Err(bad("CAD factors disagree with USD transform"));
        }
    } else {
        t["placement"] = world.placement()?;
    }
    Ok((world, t))
}

// The CAD payload determines which ordinary entities need a frame on
// readback. Block references, XREFs and attribute records have dedicated
// composition rules. A direct XYZ member can have a base-point correction
// without acquiring a native placement.
pub(super) fn requires_placement(a: &Attrs) -> bool {
    a.keys().any(|k| {
        matches!(
            k.as_str(),
            "ifccad::geom::point"
                | "ifccad::geom::solid"
                | "ifccad::geom::trace"
                | "ifccad::geom::circle"
                | "ifccad::geom::arc"
                | "ifccad::geom::ellipse"
                | "ifccad::geom::ellipseArc"
                | "ifccad::geom::planarPolyline"
                | "ifccad::text"
                | "ifccad::mText"
                | "ifccad::hatch"
                | "ifccad::dimension"
                | "ifccad::table"
                | "ifccad::leader"
                | "ifccad::tolerance"
        )
    })
}

// Named CAD frame fields already convey the placement role. An empty
// object inside one of these fields represents the identity. Never apply
// that convention to arbitrary empty objects (e.g. appearance or formatting).
pub(super) fn nested(v: &mut Value, reverse: bool) -> Result<(), Error> {
    match v {
        Value::Array(values) => {
            for item in values {
                nested(item, reverse)?;
            }
        }
        Value::Object(obj) => {
            for (name, item) in obj {
                if matches!(name.as_str(), "placement" | "plane" | "frame")
                    && convert_frame(item, reverse)?
                {
                    continue;
                }
                nested(item, reverse)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn convert_frame(item: &mut Value, reverse: bool) -> Result<bool, Error> {
    let Value::Object(frame) = item else {
        return Ok(false);
    };
    if reverse && (frame.is_empty() || frame.contains_key(OP)) {
        let f = Frame::read(frame, ID)?;
        if !frame.is_empty() {
            return Err(bad("unexpected nested frame property"));
        }
        *item = f.placement()?;
        return Ok(true);
    }
    // The same names can also denote a viewport rectangle or a plot setting.
    if !["origin", "xAxis", "yAxis"]
        .iter()
        .all(|k| frame.contains_key(*k))
    {
        return Ok(false);
    }
    if reverse {
        return Err(bad("expected nested USD placement"));
    }
    let f = Frame::native(item.take())?;
    let mut attrs = Attrs::new();
    f.write(&mut attrs, ID, false)?;
    *item = Value::Object(attrs);
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_frame_scope_does_not_consume_other_empty_objects() {
        let mut value = json!({
        "appearance":{},
        "ucs":{"frame":ID.placement().unwrap()},
        "view":{"frame":{"center":[0,0],"width":2,"height":3}},
        "list":[{"plane":ID.placement().unwrap()},{"placement":Frame::translation([2.,3.,4.]).placement().unwrap()}]
        });
        let original = value.clone();
        nested(&mut value, false).unwrap();
        assert_eq!(value["ucs"]["frame"], json!({}));
        assert_eq!(value["view"], original["view"]);
        assert_eq!(value["list"][0]["plane"], json!({}));
        assert_eq!(
            value["list"][1]["placement"][OP]["transform"][3],
            json!([2., 3., 4., 1.])
        );
        nested(&mut value, true).unwrap();
        assert_eq!(value, original);
    }
}
