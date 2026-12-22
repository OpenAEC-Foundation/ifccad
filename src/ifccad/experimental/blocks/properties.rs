//! Only presentation properties participate in inheritance. Keep content,
//! fields, prompts, annotation records and CAD identity on their own record.
use super::*;
const EX: &str = "ifccad::experiment::";
const OUTER: &[(&str, &str)] = &[
    ("tag", ""),
    ("lockPosition", ""),
    ("invisible", "/flags"),
    ("style", "/text"),
    ("height", "/text/layout"),
    ("horizontal", "/text/layout"),
    ("vertical", "/text/layout"),
    ("widthFactor", "/text/layout"),
    ("layer", "entity"),
];
const MULTI: &[(&str, &str)] = &[
    ("layer", ""),
    ("visible", ""),
    ("style", "/text"),
    ("height", "/text"),
    ("attachment", "/text"),
];
const EFFECTS: &[&str] = &["rotation", "backward", "upsideDown", "obliqueAngle"];
const APPEARANCE: &[&str] = &["appearance", "visible", "linePatternScale"];
fn prop(k: &str) -> String {
    format!("{EX}{k}")
}
pub(super) fn declare(s: &mut Value) {
    for (k, _) in OUTER.iter().chain(MULTI) {
        let t = match *k {
            "height" | "widthFactor" => "Real",
            "invisible" | "visible" | "lockPosition" => "Boolean",
            _ => "String",
        };
        s[prop(k)] = json!({"value":{"dataType":t}});
    }
    for k in ["effects", "appearance", "wrapping"] {
        s[prop(k)] = json!({"value":{"dataType":"Object"}});
    }
}

fn fields(role: &str) -> &'static [(&'static str, &'static str)] {
    if role == EMBED {
        MULTI
    } else {
        OUTER
    }
}
fn record<'a>(a: &'a mut Attrs, role: &str, p: &str) -> Result<&'a mut Attrs, Error> {
    if p == "entity" {
        return object(entry(a, ENTITY)?);
    }
    object(
        entry(a, role)?
            .pointer_mut(p)
            .ok_or_else(|| bad("missing attribute record"))?,
    )
}
fn groups(role: &str) -> Vec<(&'static str, &'static str, &'static [&'static str])> {
    if role == EMBED {
        // The empty group pins "unwrapped" independently of the ATTDEF.
        vec![
            ("appearance", "", &["appearance", "linePatternScale"]),
            ("wrapping", "/text", &["wrapWidth"]),
        ]
    } else {
        vec![
            ("appearance", "entity", APPEARANCE),
            ("effects", "/text", EFFECTS),
        ]
    }
}
pub(super) fn split(a: &mut Attrs, role: &str) -> Result<(), Error> {
    for &(k, p) in fields(role) {
        if let Some(v) = record(a, role, p)?.remove(k) {
            a.insert(prop(k), v);
        }
    }
    for (k, p, members) in groups(role) {
        let raw = record(a, role, p)?;
        let mut group = Attrs::new();
        for &name in members {
            if let Some(v) = raw.remove(name) {
                group.insert(name.into(), v);
            }
        }
        a.insert(prop(k), Value::Object(group));
    }
    Ok(())
}

pub(super) fn join(a: &mut Attrs, role: &str) -> Result<(), Error> {
    for &(k, p) in fields(role) {
        if let Some(v) = a.remove(&prop(k)) {
            if record(a, role, p)?.insert(k.into(), v).is_some() {
                return Err(bad("duplicate attribute property"));
            }
        }
    }
    for (k, p, members) in groups(role) {
        let mut group = take(a, &prop(k))?;
        let raw = record(a, role, p)?;
        for (name, v) in std::mem::take(object(&mut group)?) {
            if !members.contains(&name.as_str()) || raw.insert(name, v).is_some() {
                return Err(bad("invalid attribute property group"));
            }
        }
    }
    Ok(())
}

// The editable CAD model holds materialized values. Remember which equal
// values were authored, including values transformed at the CAD boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Snapshot {
    followed: BTreeMap<String, (Option<Value>, Option<Value>)>,
    placement: Option<Value>,
}
impl Snapshot {
    pub fn apply(&self, a: &mut Attrs, frame: Frame) -> Result<(), Error> {
        if self.placement.as_ref() == Some(&frame.placement()?) {
            a.remove(OP);
            a.remove(ROUND);
        }
        for (k, (resolved, source)) in &self.followed {
            if a.get(k) == resolved.as_ref() {
                if let Some(s) = source {
                    a.insert(k.clone(), s.clone());
                } else {
                    a.remove(k);
                }
            }
        }
        Ok(())
    }
}

pub(super) fn compose(
    n: &mut Node,
    template: Option<&Attrs>,
    parent: Frame,
    negative_x: bool,
    multi: bool,
    graph: &mut Authored,
) -> Result<Frame, Error> {
    let a = &mut n.attributes;
    let Some(defaults) = template else {
        return Frame::read(a, parent);
    };
    let role = if a.contains_key(EMBED) { EMBED } else { VALUE };
    let inherited = !a.contains_key(OP);
    let mut saved = Snapshot {
        followed: BTreeMap::new(),
        placement: None,
    };
    let keys = fields(role)
        .iter()
        .map(|(k, _)| *k)
        .chain(groups(role).into_iter().map(|(k, _, _)| k));
    for name in keys {
        let k = prop(name);
        if role == VALUE
            && matches!(name, "height" | "widthFactor" | "horizontal" | "vertical")
            && a.get(VALUE).and_then(|v| v.pointer("/text/layout/kind"))
                != defaults
                    .get(DEF)
                    .and_then(|v| v.pointer("/text/layout/kind"))
        {
            continue;
        }
        if !a.contains_key(&k) {
            if let Some(v) = defaults.get(&k) {
                a.insert(k.clone(), v.clone());
                saved.followed.insert(k, (Some(v.clone()), None));
            }
        } else if inherited && matches!(name, "height" | "widthFactor" | "effects") {
            saved
                .followed
                .insert(k.clone(), (a.get(&k).cloned(), a.get(&k).cloned()));
        }
    }
    if inherited {
        a.remove(ROUND);
        if let Some(op) = defaults.get(OP) {
            a.insert(OP.into(), op.clone());
        }
    }
    let mut frame = Frame::read(a, parent)?;
    if !frame.rigid() {
        if multi {
            return Err(bad(
                "non-rigid MText requires explicit outer and embedded placement overrides",
            ));
        }
        if !inherited {
            return Err(bad("non-rigid explicit attribute placement"));
        }
        frame = flatten(a, frame, negative_x)?;
        for (k, (resolved, _)) in &mut saved.followed {
            *resolved = a.get(k).cloned();
        }
    }
    if inherited {
        saved.placement = Some(frame.placement()?);
    }
    if inherited || !saved.followed.is_empty() {
        graph.sparse.insert(n.path.clone(), saved);
    }
    Ok(frame)
}

// A planar orthogonal reflection/stretch can be represented exactly by
// anchored single-line text effects. Never fit a shear or distorted MText.
fn flatten(a: &mut Attrs, frame: Frame, negative_x: bool) -> Result<Frame, Error> {
    if a.get(VALUE)
        .and_then(|v| v.pointer("/text/layout/kind"))
        .and_then(Value::as_str)
        != Some("anchored")
    {
        return Err(bad("scaled text reset requires anchored text"));
    }
    let [x, y, z, origin] = frame.0;
    let mut sx = x[0].hypot(x[1]);
    let mut sy = y[0].hypot(y[1]);
    let effects = object(entry(a, &prop("effects"))?)?;
    if x[2] != 0.
        || y[2] != 0.
        || z != [0., 0., 1.]
        || sx == 0.
        || sy == 0.
        || (x[0] * y[0] + x[1] * y[1]).abs() > 1e-12 * sx * sy
        || ["rotation", "obliqueAngle"]
            .iter()
            .any(|k| effects.get(*k).is_some_and(|v| v.as_f64() != Some(0.)))
    {
        return Err(bad(
            "unsupported inherited TEXT shear, rotation or 3D basis",
        ));
    }
    if negative_x {
        sx = -sx;
    }
    if (x[0] * y[1] - x[1] * y[0]) * sx < 0. {
        sy = -sy;
    }
    let angle = (x[1] / sx).atan2(x[0] / sx);
    if angle != 0. {
        effects.insert("rotation".into(), json!(angle));
    }
    for (k, flip) in [("backward", sx < 0.), ("upsideDown", sy < 0.)] {
        if flip {
            let flag = effects
                .get(k)
                .map(|v| v.as_bool().ok_or_else(|| bad("invalid text effect")))
                .transpose()?
                .unwrap_or(false);
            if flag {
                effects.remove(k);
            } else {
                effects.insert(k.into(), json!(true));
            }
        }
    }
    for (k, s) in [("height", sy.abs()), ("widthFactor", (sx / sy).abs())] {
        let name = prop(k);
        let v = match a.get(&name) {
            None if k == "widthFactor" => 1.,
            Some(v) => v.as_f64().ok_or_else(|| bad("invalid text factor"))?,
            _ => return Err(bad("unsupported text layout")),
        };
        a.insert(name, json!(v * s));
    }
    Ok(Frame::translation(origin))
}
