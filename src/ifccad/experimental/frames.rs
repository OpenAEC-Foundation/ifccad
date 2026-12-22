//! USD row-vector transforms. CAD uses orthonormal text frames and separate
//! signed INSERT factors. Do the change of basis only at the adapter boundary.
use super::{json, Error, Map, Value};
use serde::Deserialize;

pub(super) type Attrs = Map<String, Value>;
pub(super) type V = [f64; 3];
pub(super) const OP: &str = "usd::xformop";
pub(super) const FACTORS: &str = "ifccad::experiment::factors";
pub(super) const ROUND: &str = "ifccad::experiment::roundoff";
pub(super) const FRAME: &str = "ifccad::experiment::placed";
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
                corrections.push((i, *x, *y));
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
            let fixes: Vec<(usize, f64, f64)> = serde_json::from_value(raw)?;
            let mut previous = None;
            for (i, x, y) in fixes {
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
        f.insert("origin".into(), json!(world.0[3]));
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

// Nested CAD records (saved presentations, clipping planes, etc.) have
// their own frame, not another transform on the containing entity.
pub(super) fn nested(v: &mut Value, reverse: bool) -> Result<(), Error> {
    match v {
        Value::Array(values) => {
            for item in values {
                nested(item, reverse)?;
            }
        }
        Value::Object(obj) => {
            if !reverse
                && obj.len() == 3
                && ["origin", "xAxis", "yAxis"]
                    .iter()
                    .all(|k| obj.contains_key(*k))
            {
                let f = Frame::native(v.take())?;
                *v = if f == ID {
                    json!({(FRAME):true})
                } else {
                    json!({(OP):f.op()})
                };
            } else if reverse && obj.len() == 1 && (obj.contains_key(OP) || obj.contains_key(FRAME))
            {
                if let Some(flag) = obj.remove(FRAME) {
                    if flag != true {
                        return Err(bad("invalid nested identity"));
                    }
                }
                *v = Frame::read(obj, ID)?.placement()?;
            } else {
                for item in obj.values_mut() {
                    nested(item, reverse)?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}
