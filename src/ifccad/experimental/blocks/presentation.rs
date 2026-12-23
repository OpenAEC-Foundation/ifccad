//! One IFCX opinion per CAD property. Mode and value stay together,
//! so switching to ByLayer cannot retain an explicit value.
use super::*;

const LAYER: &str = "ifccad::layer";
const MEMBER: &str = "ifccad::entity::layer";
const NAME: &str = "ifccad::layer::name";
const PLOT: &str = "ifccad::entity::plotStyle";
const VISIBLE: &str = "ifccad::entity::visible";
const SCALE: &str = "ifccad::entity::linePatternScale";

struct Mapping {
    native: &'static str,
    fields: &'static [(&'static str, &'static str)],
    appearance: &'static [(&'static str, &'static str)],
}
const ENTITY_FIELDS: Mapping = Mapping {
    native: ENTITY,
    fields: &[
        (MEMBER, "layer"),
        (VISIBLE, "visible"),
        (SCALE, "linePatternScale"),
        (PLOT, "plotStyle"),
    ],
    appearance: &[
        ("ifccad::entity::color", "color"),
        ("ifccad::entity::opacity", "opacity"),
        ("ifccad::entity::linePattern", "linePattern"),
        ("ifccad::entity::lineWeight", "lineWeight"),
    ],
};
const LAYER_FIELDS: Mapping = Mapping {
    native: LAYER,
    fields: &[
        (NAME, "name"),
        ("ifccad::layer::description", "description"),
        ("ifccad::layer::visible", "visible"),
        ("ifccad::layer::frozen", "frozen"),
        ("ifccad::layer::locked", "locked"),
        ("ifccad::layer::plottable", "plottable"),
        (
            "ifccad::layer::frozenInNewViewports",
            "frozenInNewViewports",
        ),
        ("ifccad::layer::plotStyle", "plotStyle"),
    ],
    appearance: &[
        ("ifccad::layer::color", "color"),
        ("ifccad::layer::opacity", "opacity"),
        ("ifccad::layer::linePattern", "linePattern"),
        ("ifccad::layer::lineWeight", "lineWeight"),
    ],
};

// The native encoder omits defaults. A bound ATTRIB that explicitly
// uses ByLayer must keep doing so when its ATTDEF changes to Explicit.
pub(super) fn entity_default(name: &str) -> Option<Value> {
    match name {
        VISIBLE => Some(Value::Bool(true)),
        SCALE => Some(json!(1.0)),
        PLOT => Some(json!({"kind":"ByLayer"})),
        "ifccad::entity::color"
        | "ifccad::entity::opacity"
        | "ifccad::entity::linePattern"
        | "ifccad::entity::lineWeight" => Some(json!({"mode":"ByLayer"})),
        _ => None,
    }
}

pub(super) fn inheritable(embedded: bool) -> impl Iterator<Item = &'static str> {
    ENTITY_FIELDS
        .fields
        .iter()
        .chain(ENTITY_FIELDS.appearance)
        .map(|&(name, _)| name)
        .filter(move |&name| !embedded || name != PLOT)
}

pub(super) fn split(a: &mut Attrs, embedded: bool) -> Result<(), Error> {
    let (mapping, mut body) = if let Some(v) = a.remove(ENTITY) {
        (&ENTITY_FIELDS, v)
    } else if let Some(v) = a.remove(LAYER) {
        (&LAYER_FIELDS, v)
    } else {
        return Ok(());
    };
    let body = object(&mut body)?;
    let mut appearance = body
        .remove("appearance")
        .unwrap_or_else(|| Value::Object(Attrs::new()));
    let appearance = object(&mut appearance)?;
    let pin = embedded || a.contains_key(DEF) || a.contains_key(VALUE);
    for (fields, record) in [(mapping.fields, body), (mapping.appearance, appearance)] {
        for &(name, field) in fields {
            if embedded && name == PLOT {
                continue;
            }
            if let Some(v) =
                record
                    .remove(field)
                    .or_else(|| if pin { entity_default(name) } else { None })
            {
                a.insert(name.into(), v);
            }
        }
        if !record.is_empty() {
            return Err(bad("unmapped CAD presentation property"));
        }
    }
    Ok(())
}

pub(super) fn join(a: &mut Attrs, embedded: bool) -> Result<(), Error> {
    if a.contains_key(ENTITY) || a.contains_key(LAYER) {
        return Err(bad("obsolete grouped entity or layer"));
    }
    let mapping = if a.contains_key(MEMBER) {
        &ENTITY_FIELDS
    } else if a.contains_key(NAME) && !embedded {
        &LAYER_FIELDS
    } else {
        return Ok(());
    };
    let mut body = Attrs::new();
    let mut appearance = Attrs::new();
    for (fields, record) in [
        (mapping.fields, &mut body),
        (mapping.appearance, &mut appearance),
    ] {
        for &(name, field) in fields {
            if let Some(v) = a.remove(name) {
                if v.is_null() || (embedded && name == PLOT) {
                    return Err(Error::Graph(format!("invalid {name}")));
                }
                record.insert(field.into(), v);
            }
        }
    }
    if !appearance.is_empty() {
        body.insert("appearance".into(), Value::Object(appearance));
    }
    a.insert(mapping.native.into(), Value::Object(body));
    Ok(())
}
