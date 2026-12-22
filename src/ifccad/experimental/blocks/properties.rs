//! Text and MText use one projection for standalone entities, graphics parts
//! and block attributes. A component is an atomic IFCX opinion. Only fields
//! that can follow a template independently need their own component.
use super::*;

pub(super) const TEXT: &str = "ifccad::text";
pub(super) const MTEXT: &str = "ifccad::mText";
const HEIGHT: &str = "ifccad::text::height";
const WIDTH: &str = "ifccad::text::widthFactor";
const EFFECTS: &str = "ifccad::text::effects";
const STYLE: &str = "ifccad::text::style";
const APPEARANCE: &str = "ifccad::entity::appearance";
const LAYER: &str = "ifccad::entity::layer";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Role {
    Attribute(&'static str),
    Embedded,
    Text,
    MText,
}
use Role::*;

#[derive(Clone, Copy)]
enum Source {
    Entity,
    AttributeRecord,
    Flags,
    Layout,
    Body,
}
use Source::*;
#[derive(Clone, Copy)]
enum Field {
    Single(&'static str),
    Group(&'static [&'static str]),
}
use Field::*;
type Property = (&'static str, Source, Field);

const SINGLE: &[Property] = &[
    (STYLE, Body, Single("style")),
    (HEIGHT, Layout, Single("height")),
    (WIDTH, Layout, Single("widthFactor")),
    ("ifccad::text::horizontal", Layout, Single("horizontal")),
    ("ifccad::text::vertical", Layout, Single("vertical")),
    (
        EFFECTS,
        Body,
        Group(&["rotation", "backward", "upsideDown", "obliqueAngle"]),
    ),
];
const MULTI: &[Property] = &[
    (STYLE, Body, Single("style")),
    (HEIGHT, Body, Single("height")),
    ("ifccad::mText::attachment", Body, Single("attachment")),
    // Empty means that an unwrapped value stays unwrapped even if its template wraps.
    ("ifccad::mText::wrapping", Body, Group(&["wrapWidth"])),
];
const ATTRIBUTE: &[Property] = &[
    ("ifccad::attribute::tag", AttributeRecord, Single("tag")),
    (
        "ifccad::attribute::lockPosition",
        AttributeRecord,
        Single("lockPosition"),
    ),
    ("ifccad::attribute::invisible", Flags, Single("invisible")),
    (LAYER, Entity, Single("layer")),
    (
        APPEARANCE,
        Entity,
        Group(&["appearance", "visible", "linePatternScale"]),
    ),
];
const EMBEDDED: &[Property] = &[
    (LAYER, Entity, Single("layer")),
    ("ifccad::entity::visible", Entity, Single("visible")),
    (
        APPEARANCE,
        Entity,
        Group(&["appearance", "linePatternScale"]),
    ),
];

impl Role {
    pub fn standalone(a: &Attrs) -> Result<Option<Self>, Error> {
        match (a.contains_key(TEXT), a.contains_key(MTEXT)) {
            (true, true) => Err(bad("ambiguous text roles")),
            (true, false) => Ok(Some(Text)),
            (false, true) => Ok(Some(MText)),
            _ => Ok(None),
        }
    }
    fn body(self) -> &'static str {
        match self {
            Text | Attribute(_) => TEXT,
            Embedded | MText => MTEXT,
        }
    }
    fn fields(self) -> impl Iterator<Item = Property> {
        let text = if self.body() == MTEXT { MULTI } else { SINGLE };
        let extra = match self {
            Attribute(_) => ATTRIBUTE,
            Embedded => EMBEDDED,
            _ => &[],
        };
        text.iter().chain(extra).copied()
    }
    fn record(self, a: &mut Attrs, source: Source) -> Result<&mut Attrs, Error> {
        match source {
            Entity => object(entry(a, ENTITY)?),
            Body => object(entry(a, self.body())?),
            Layout => object(entry(object(entry(a, TEXT)?)?, "layout")?),
            AttributeRecord | Flags => {
                let Attribute(k) = self else {
                    return Err(bad("missing block attribute role"));
                };
                let record = object(entry(a, k)?)?;
                if matches!(source, Flags) {
                    object(entry(record, "flags")?)
                } else {
                    Ok(record)
                }
            }
        }
    }
}

pub(super) fn split(a: &mut Attrs, role: Role) -> Result<(), Error> {
    if let Attribute(k) = role {
        let body = take(object(entry(a, k)?)?, "text")?;
        a.insert(TEXT.into(), body);
    }
    for (name, src, field) in role.fields() {
        let record = role.record(a, src)?;
        let value = match field {
            Single(key) => record.remove(key),
            Group(members) => {
                let group = members
                    .iter()
                    .filter_map(|&key| Some((key.to_owned(), record.remove(key)?)))
                    .collect();
                Some(Value::Object(group))
            }
        };
        if let Some(v) = value {
            a.insert(name.into(), v);
        }
    }
    if matches!(role, Embedded | Attribute(_))
        && a.get(ENTITY)
            .and_then(Value::as_object)
            .is_some_and(Attrs::is_empty)
    {
        a.remove(ENTITY);
    }
    Ok(())
}

pub(super) fn join(a: &mut Attrs, role: Role) -> Result<(), Error> {
    if matches!(role, Embedded | Attribute(_)) {
        a.entry(ENTITY)
            .or_insert_with(|| Value::Object(Attrs::new()));
    }
    for (name, src, field) in role.fields() {
        let value = a.remove(name);
        let record = role.record(a, src)?;
        match field {
            Single(key) => {
                if record.contains_key(key) {
                    return Err(bad("nested copy of a shared property"));
                }
                if let Some(v) = value {
                    record.insert(key.into(), v);
                }
            }
            Group(members) => {
                let Some(Value::Object(group)) = value else {
                    return Err(Error::Graph(format!("missing or invalid {name}")));
                };
                if members.iter().any(|k| record.contains_key(*k))
                    || group.keys().any(|k| !members.contains(&k.as_str()))
                {
                    return Err(bad("invalid text or entity property group"));
                }
                record.extend(group);
            }
        }
    }
    if let Attribute(k) = role {
        let text = take(a, TEXT)?;
        if object(entry(a, k)?)?.insert("text".into(), text).is_some() {
            return Err(bad("duplicate attribute text"));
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
    let role = if a.contains_key(MTEXT) {
        Embedded
    } else {
        Attribute(VALUE)
    };
    let inherited = !a.contains_key(OP);
    let mut saved = Snapshot {
        followed: BTreeMap::new(),
        placement: None,
    };
    for (name, source, _) in role.fields() {
        if matches!(source, Layout)
            && a.get(TEXT).and_then(|v| v.pointer("/layout/kind"))
                != defaults.get(TEXT).and_then(|v| v.pointer("/layout/kind"))
        {
            continue;
        }
        let k = name.to_string();
        if !a.contains_key(&k) {
            if let Some(v) = defaults.get(&k) {
                a.insert(k.clone(), v.clone());
                saved.followed.insert(k, (Some(v.clone()), None));
            }
        } else if inherited && matches!(name, HEIGHT | WIDTH | EFFECTS) {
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
    if a.get(TEXT)
        .and_then(|v| v.pointer("/layout/kind"))
        .and_then(Value::as_str)
        != Some("anchored")
    {
        return Err(bad("scaled text reset requires anchored text"));
    }
    let [x, y, z, origin] = frame.0;
    let mut sx = x[0].hypot(x[1]);
    let mut sy = y[0].hypot(y[1]);
    let effects = object(entry(a, EFFECTS)?)?;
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
    for (k, s) in [(HEIGHT, sy.abs()), (WIDTH, (sx / sy).abs())] {
        let name = k.to_owned();
        let v = match a.get(&name) {
            None if k == WIDTH => 1.,
            Some(v) => v.as_f64().ok_or_else(|| bad("invalid text factor"))?,
            _ => return Err(bad("unsupported text layout")),
        };
        a.insert(name, json!(v * s));
    }
    Ok(Frame::translation(origin))
}
