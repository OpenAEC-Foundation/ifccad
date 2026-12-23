//! Private IFCX variant F. The direct ownership tree at the CAD boundary
//! is different from the authored graph. Only explicit bindings qualify.
mod presentation;
mod properties;
use super::{
    check_uuid,
    frames::{self, bad, Attrs, Frame, FACTORS, ID, OP, PLACEMENT, ROUND},
    issuer::Issuer,
    key, order, ChildSlot, Error, File, Node, Uuid,
};
use properties::{Role, MTEXT, TEXT};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

const INSERT: &str = "ifccad::blockInstance";
const BLOCK: &str = "ifccad::blockDefinition";
const XREF: &str = "ifccad::xref";
const DEF: &str = "ifccad::attributeDefinition";
const VALUE: &str = "ifccad::blockAttribute";
const DETACHED: &str = "ifccad::attribute::detachedIdentity";
const ENTITY: &str = "ifccad::entity";

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub(super) struct Authored {
    pub instances: BTreeMap<Uuid, Uuid>,
    pub members: BTreeMap<Uuid, Vec<Uuid>>,
    pub paths: BTreeMap<Uuid, String>,
    // Outer CAD entity -> independent embedded node and edge.
    embedded: BTreeMap<Uuid, (Uuid, Uuid)>,
    sparse: BTreeMap<String, properties::Snapshot>,
}
impl Authored {
    pub fn reserved(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.embedded.values().flat_map(|&(id, k)| [id, k])
    }
    pub fn embedded_slot(&self, target: Uuid) -> Option<ChildSlot> {
        self.embedded
            .iter()
            .find_map(|(&parent, &(id, key))| (id == target).then_some(ChildSlot { parent, key }))
    }
}

fn object(v: &mut Value) -> Result<&mut Attrs, Error> {
    v.as_object_mut().ok_or_else(|| bad("expected object"))
}
fn take(a: &mut Attrs, k: &str) -> Result<Value, Error> {
    a.remove(k)
        .ok_or_else(|| Error::Graph(format!("missing {k}")))
}
fn entry<'a>(a: &'a mut Attrs, k: &str) -> Result<&'a mut Value, Error> {
    a.get_mut(k)
        .ok_or_else(|| Error::Graph(format!("missing {k}")))
}

// A block's base is subtracted once on each direct member. An ATTRIB is
// already placed in its INSERT's enclosing CAD coordinate system.
fn bases(data: &[Node]) -> Result<HashMap<String, Frame>, Error> {
    let mut out = HashMap::new();
    for n in data {
        if let Some(b) = n.attributes.get(BLOCK) {
            let base = Frame::translation(serde_json::from_value(b["basePoint"].clone())?);
            if base != ID {
                for target in n.children.values() {
                    if out.insert(key(target)?.to_string(), base).is_some() {
                        return Err(bad("ambiguous block ownership"));
                    }
                }
            }
        }
    }
    Ok(out)
}

fn embedded_ids(id: Uuid, old: &Authored, writer: &mut Issuer) -> Result<(Uuid, Uuid), Error> {
    match old.embedded.get(&id) {
        Some(&pair) => Ok(pair),
        None => Ok((writer.issue()?, writer.issue()?)),
    }
}

struct Owner {
    parent: Frame,
    binding: Option<(String, String, String)>, // override path, native slot, ATTDEF
}

pub(super) fn project(file: &mut File, old: &Authored, writer: &mut Issuer) -> Result<(), Error> {
    let base = bases(&file.data)?;
    let mut templates = HashMap::new();
    let mut text_ids = HashMap::new();
    let mut definitions = HashSet::new();
    for n in &file.data {
        if let Some(v) = n.attributes.get(DEF) {
            if v["flags"]["constant"] != true {
                definitions.insert(n.path.clone());
            }
            if v.get("mText").is_some() {
                text_ids.insert(
                    n.path.clone(),
                    embedded_ids(check_uuid(&n.path)?, old, writer)?,
                );
            }
        }
    }
    for n in &file.data {
        if n.attributes.contains_key(BLOCK) {
            for (k, target) in &n.children {
                let id = key(target)?;
                if definitions.contains(id) {
                    templates.insert(id.to_owned(), (n.path.clone(), k.clone()));
                }
            }
        }
    }
    let links: HashMap<_, _> = file
        .data
        .iter()
        .filter_map(|n| {
            Some((
                n.path.clone(),
                n.attributes
                    .get(VALUE)?
                    .get("definition")?
                    .as_str()?
                    .to_owned(),
            ))
        })
        .collect();
    let mut owners = HashMap::new();
    for n in &mut file.data {
        let a = &mut n.attributes;
        let origin = base.get(&n.path).copied().unwrap_or(ID);
        if let Some(mut insert) = a.remove(INSERT) {
            let target = key(&insert["definition"])?.to_owned();
            n.inherits.insert("block".into(), target.clone());
            let parent = frames::put_insert(a, insert["transform"].take(), origin)?;
            // Ambiguous duplicate links must not change meaning on reorder.
            let mut multiplicity = HashMap::new();
            for id in n.children.values().filter_map(|v| links.get(v.as_str()?)) {
                *multiplicity.entry(id).or_insert(0usize) += 1;
            }
            let mut sequence = take(a, order::ATTRIBUTES)?;
            for item in sequence
                .as_array_mut()
                .ok_or_else(|| bad("missing attribute order"))?
            {
                let k = key(item)?.to_owned();
                let child =
                    key(n.children.get(&k).ok_or_else(|| bad("missing attribute"))?)?.to_owned();
                let binding = links.get(&child).and_then(|id| {
                    let (block, slot) = templates.get(id)?;
                    if block != &target || multiplicity.get(id) != Some(&1) {
                        return None;
                    }
                    *item = json!(slot);
                    n.children.remove(&k);
                    Some((format!("{}/{slot}", n.path), k, id.clone()))
                });
                owners.insert(child, Owner { parent, binding });
            }
            a.insert(order::ATTRIBUTES.into(), sequence);
        } else if let Some(x) = a.get_mut(XREF) {
            let t = take(object(x)?, "transform")?;
            frames::put_insert(a, t, origin)?;
        }
    }
    let mut extra = Vec::new();
    for n in &mut file.data {
        let a = &mut n.attributes;
        let base = base.get(&n.path).copied().unwrap_or(ID);
        presentation::split(a, false)?;
        if a.contains_key(DEF) || a.contains_key(VALUE) {
            let id = check_uuid(&n.path)?;
            let role = if a.contains_key(DEF) { DEF } else { VALUE };
            let owner = owners.remove(&n.path);
            let parent = owner.as_ref().map_or(base, |o| o.parent);
            let outer = Frame::native(take(a, PLACEMENT)?)?;
            let mut template = None;
            if let Some((path, slot, definition)) = owner.and_then(|o| o.binding) {
                object(entry(a, VALUE)?)?.remove("definition");
                a.insert(DETACHED.into(), json!({"path":id,"childKey":slot}));
                n.path = path;
                template = Some(definition);
            }
            outer.write(a, parent, template.is_some())?;
            if let Some(mut m) = object(entry(a, role)?)?.remove("mText") {
                let frame = Frame::native(take(object(&mut m)?, "placement")?)?;
                let inherited = template.as_ref().and_then(|t| text_ids.get(t));
                let path = if let Some((_, k)) = inherited {
                    format!("{}/{k}", n.path)
                } else {
                    let (mid, k) = match text_ids.get(&n.path) {
                        Some(&p) => p,
                        None => embedded_ids(id, old, writer)?,
                    };
                    n.children.insert(k.to_string(), json!(mid));
                    mid.to_string()
                };
                let text = take(object(&mut m)?, "text")?;
                let mut attrs = Attrs::from_iter([(ENTITY.into(), m), (MTEXT.into(), text)]);
                frame.write(&mut attrs, outer, inherited.is_some())?;
                presentation::split(&mut attrs, true)?;
                properties::split(&mut attrs, Role::Embedded)?;
                if let Some(saved) = old.sparse.get(&path) {
                    saved.apply(&mut attrs, frame)?;
                }
                extra.push(Node {
                    path,
                    attributes: attrs,
                    children: Attrs::new(),
                    inherits: BTreeMap::new(),
                });
            }
            properties::split(a, Role::Attribute(role))?;
            if let Some(saved) = old.sparse.get(&n.path) {
                saved.apply(a, outer)?;
            }
        } else if n.inherits.is_empty() && !a.contains_key(XREF) {
            if let Some(role) = Role::standalone(a)? {
                properties::split(a, role)?;
            }
            if a.contains_key(frames::IMAGE) {
                frames::project_image(a, base)?;
            } else if frames::requires_placement(a) {
                Frame::native(take(a, PLACEMENT)?)?.write(a, base, false)?;
            } else if a.contains_key(PLACEMENT) {
                return Err(bad("unrecognized native placement role"));
            } else if base != ID {
                ID.write(a, base, false)?;
            }
        }
    }
    file.data.extend(extra);
    for n in &mut file.data {
        for v in n.attributes.values_mut() {
            frames::nested(v, false)?;
        }
    }
    Ok(())
}

struct Binding {
    target: String,
    parent: Frame,
    negative_x: bool,
}

// Validate the composed order against detached edges plus inherited overrides,
// then recover the independent CAD child slots for the native adapter.
fn bind(
    data: &mut [Node],
    graph: &mut Authored,
    base: &HashMap<String, Frame>,
) -> Result<HashMap<String, Binding>, Error> {
    let mut definitions = HashMap::new();
    let mut by_path = HashMap::new();
    let mut overrides: HashMap<String, Attrs> = HashMap::new();
    for n in data.iter() {
        if n.attributes.contains_key(INSERT) || n.attributes.contains_key(PLACEMENT) {
            return Err(bad("legacy INSERT or placement in experimental graph"));
        }
        if n.attributes.contains_key(BLOCK) {
            let members = order::validate(
                &n.path,
                order::DRAW,
                &n.children,
                n.attributes.get(order::DRAW),
            )?;
            graph.members.insert(
                check_uuid(&n.path)?,
                members
                    .into_iter()
                    .map(check_uuid)
                    .collect::<Result<_, _>>()?,
            );
            definitions.insert(n.path.clone(), n.children.clone());
        }
        if let Some((owner, k)) = n.path.split_once('/') {
            if !n.attributes.contains_key(VALUE) || k.contains('/') || !n.inherits.is_empty() {
                return Err(bad("invalid attribute override path"));
            }
            let pair = n
                .attributes
                .get(DETACHED)
                .and_then(Value::as_object)
                .filter(|m| m.len() == 2)
                .ok_or_else(|| bad("invalid detached identity"))?;
            let id = check_uuid(key(pair
                .get("path")
                .ok_or_else(|| bad("missing attribute UUID"))?)?)?;
            let slot = pair
                .get("childKey")
                .ok_or_else(|| bad("missing attribute slot"))?;
            check_uuid(key(slot)?)?;
            by_path.insert(n.path.clone(), id);
            if graph.paths.insert(id, n.path.clone()).is_some() {
                return Err(bad("duplicate detached identity"));
            }
            overrides
                .entry(owner.into())
                .or_default()
                .insert(k.into(), slot.clone());
        }
    }
    let mut bindings = HashMap::new();
    for n in data.iter_mut() {
        if n.inherits.is_empty() {
            continue;
        }
        let target = n
            .inherits
            .remove("block")
            .ok_or_else(|| bad("unsupported inheritance"))?;
        if !n.inherits.is_empty()
            || n.attributes.contains_key(BLOCK)
            || n.attributes.contains_key(XREF)
            || n.attributes.contains_key(VALUE)
            || n.attributes.contains_key(DEF)
        {
            return Err(bad("conflicting occurrence roles"));
        }
        let members = definitions
            .get(&target)
            .ok_or_else(|| bad("inherits.block must resolve to a block definition"))?;
        graph
            .instances
            .insert(check_uuid(&n.path)?, check_uuid(&target)?);
        let origin = base.get(&n.path).copied().unwrap_or(ID);
        let (parent, transform) = frames::take_insert(&mut n.attributes, origin)?;
        let negative_x = transform["scale"][0].as_f64().is_some_and(|x| x < 0.);
        n.attributes.insert(
            INSERT.into(),
            json!({"definition":target,"transform":transform}),
        );
        let mut collection = n.children.clone();
        for child in n.children.values() {
            let id = key(child)?;
            if bindings
                .insert(
                    id.into(),
                    Binding {
                        target: String::new(),
                        parent,
                        negative_x,
                    },
                )
                .is_some()
            {
                return Err(bad("shared detached attribute"));
            }
        }
        let slots = overrides.remove(&n.path).unwrap_or_default();
        for (k, slot) in &slots {
            let definition = key(members
                .get(k)
                .ok_or_else(|| bad("unknown inherited ATTDEF key"))?)?;
            if collection.insert(k.clone(), slot.clone()).is_some() {
                return Err(bad("override shadows direct child"));
            }
            let path = format!("{}/{k}", n.path);
            bindings.insert(
                path,
                Binding {
                    target: definition.into(),
                    parent,
                    negative_x,
                },
            );
        }
        let mut seq = take(&mut n.attributes, order::ATTRIBUTES).map_err(|_| Error::Order {
            owner: n.path.clone(),
            field: order::ATTRIBUTES.into(),
            detail: "missing order".into(),
        })?;
        order::validate(&n.path, order::ATTRIBUTES, &collection, Some(&seq))?;
        for k in seq.as_array_mut().unwrap() {
            if let Some(slot) = slots.get(key(k)?) {
                let path = format!("{}/{}", n.path, key(k)?);
                let id = by_path
                    .get(&path)
                    .copied()
                    .ok_or_else(|| bad("missing override identity"))?;
                if n.children.insert(key(slot)?.into(), json!(id)).is_some() {
                    return Err(bad("duplicate CAD attribute slot"));
                }
                *k = slot.clone();
            }
        }
        n.attributes.insert(order::ATTRIBUTES.into(), seq);
    }
    if !overrides.is_empty() {
        return Err(bad("orphan override"));
    }
    Ok(bindings)
}

pub(super) fn resolve(file: &mut File, graph: &mut Authored) -> Result<(), Error> {
    // A direct MText child of ATTDEF/ATTRIB or an override through two
    // inherited keys is embedded. A free MText uses the same text schema.
    let mut owned = HashSet::new();
    for parent in &file.data {
        if parent.attributes.contains_key(DEF) || parent.attributes.contains_key(VALUE) {
            for target in parent.children.values() {
                owned.insert(key(target)?.to_owned());
            }
        }
    }
    let mut embedded = HashMap::new();
    let mut data = Vec::with_capacity(file.data.len());
    for mut n in std::mem::take(&mut file.data) {
        for (k, v) in &mut n.attributes {
            if k != OP {
                frames::nested(v, true)?;
            }
        }
        if n.attributes.contains_key(MTEXT)
            && (owned.contains(&n.path) || n.path.matches('/').count() == 2)
        {
            if n.attributes.contains_key(TEXT)
                || !n.inherits.is_empty()
                || !n.children.is_empty()
                || embedded.insert(n.path.clone(), n).is_some()
            {
                return Err(bad("invalid embedded MText node"));
            }
        } else {
            data.push(n);
        }
    }
    let base = bases(&data)?;
    let mut bindings = bind(&mut data, graph, &base)?;
    let mut templates = HashMap::new();
    for n in &data {
        if let Some(def) = n.attributes.get(DEF) {
            if def["flags"]["constant"] == true {
                continue;
            }
            let child = match n.children.iter().next() {
                Some((slot, target)) => Some((
                    slot.clone(),
                    embedded
                        .get(key(target)?)
                        .ok_or_else(|| bad("missing embedded template"))?
                        .attributes
                        .clone(),
                )),
                None => None,
            };
            templates.insert(n.path.clone(), (n.attributes.clone(), child));
        }
    }
    for n in &mut data {
        let origin = base.get(&n.path).copied().unwrap_or(ID);
        let a = &mut n.attributes;
        if a.contains_key(DEF) || a.contains_key(VALUE) {
            let role = if a.contains_key(DEF) { DEF } else { VALUE };
            if a.contains_key(MTEXT)
                || !a.contains_key(TEXT)
                || (a.contains_key(DEF) && a.contains_key(VALUE))
            {
                return Err(bad("ambiguous or missing block attribute text"));
            }
            let owner = bindings.remove(&n.path);
            if owner.is_some() != (role == VALUE) {
                return Err(bad("incorrect attribute owner"));
            }
            let parent = owner.as_ref().map_or(origin, |o| o.parent);
            let negative_x = owner.as_ref().is_some_and(|o| o.negative_x);
            let target = owner
                .as_ref()
                .filter(|o| !o.target.is_empty())
                .map(|o| &o.target);
            let template = target
                .map(|t| {
                    templates
                        .get(t)
                        .ok_or_else(|| bad("override must target a nonconstant ATTDEF"))
                })
                .transpose()?;
            let inherited = template
                .and_then(|(_, m)| m.as_ref())
                .map(|(slot, attrs)| (format!("{}/{slot}", n.path), attrs))
                .filter(|(p, _)| embedded.contains_key(p));
            let multi = inherited.is_some() || !n.children.is_empty();
            let outer = properties::compose(
                n,
                template.map(|(t, _)| t),
                parent,
                negative_x,
                multi,
                graph,
            )?;
            let a = &mut n.attributes;
            if let Some(t) = target {
                if object(entry(a, role)?)?
                    .insert("definition".into(), json!(t))
                    .is_some()
                {
                    return Err(bad("ambiguous attribute definition"));
                }
                n.path = key(&take(a, DETACHED)?["path"])?.to_owned();
            } else if a.contains_key(DETACHED) {
                return Err(bad("override metadata on direct node"));
            }
            a.insert(PLACEMENT.into(), outer.placement()?);
            properties::join(a, Role::Attribute(role))?;
            if multi {
                let (path, defaults) = if let Some((path, defaults)) = inherited {
                    if !n.children.is_empty() {
                        return Err(bad("duplicate embedded MText"));
                    }
                    (path, Some(defaults))
                } else {
                    if n.children.len() != 1 {
                        return Err(bad("expected one embedded MText child"));
                    }
                    let (k, id) = std::mem::take(&mut n.children).into_iter().next().unwrap();
                    let mid = check_uuid(key(&id)?)?;
                    graph
                        .embedded
                        .insert(check_uuid(&n.path)?, (mid, check_uuid(&k)?));
                    (mid.to_string(), None)
                };
                let mut child = embedded
                    .remove(&path)
                    .ok_or_else(|| bad("missing or shared embedded MText"))?;
                let frame = properties::compose(&mut child, defaults, outer, false, true, graph)?;
                properties::join(&mut child.attributes, Role::Embedded)?;
                presentation::join(&mut child.attributes, true)?;
                let mut value = take(&mut child.attributes, ENTITY)?;
                let text = take(&mut child.attributes, MTEXT)?;
                if object(&mut value)?.insert("text".into(), text).is_some() {
                    return Err(bad("duplicate embedded MText content"));
                }
                if !child.attributes.is_empty()
                    || object(&mut value)?
                        .insert("placement".into(), frame.placement()?)
                        .is_some()
                    || object(entry(a, role)?)?
                        .insert("mText".into(), value)
                        .is_some()
                {
                    return Err(bad("invalid nested MText properties"));
                }
            }
        } else if let Some(mut x) = a.remove(XREF) {
            let (_, t) = frames::take_insert(a, origin)?;
            if object(&mut x)?.insert("transform".into(), t).is_some() {
                return Err(bad("duplicate XREF transform"));
            }
            a.insert(XREF.into(), x);
        } else if !a.contains_key(INSERT) {
            if let Some(role) = Role::standalone(a)? {
                properties::join(a, role)?;
            }
            if a.contains_key(frames::IMAGE) {
                frames::restore_image(a, origin)?;
            } else if frames::requires_placement(a) {
                let frame = Frame::read(a, origin)?;
                a.insert(PLACEMENT.into(), frame.placement()?);
            } else if origin != ID {
                // Direct coordinates are already in the enclosing CAD scope.
                // Only the exact inverse block-base correction may be consumed.
                if !a.contains_key(OP) || Frame::read(a, origin)? != ID {
                    return Err(bad("invalid block member base correction"));
                }
            }
        }
        presentation::join(&mut n.attributes, false)?;
        let a = &n.attributes;
        if a.keys().any(|k| {
            k.starts_with("ifccad::text::")
                || k.starts_with("ifccad::mText::")
                || k.starts_with("ifccad::attribute::")
                || k.starts_with("ifccad::entity::")
                || k.starts_with("ifccad::layer::")
        }) {
            return Err(bad("shared property on incompatible role"));
        }
        if [OP, ROUND, FACTORS, DETACHED]
            .iter()
            .any(|k| a.contains_key(*k))
        {
            return Err(bad("unexpected experimental placement or binding"));
        }
    }
    if !bindings.is_empty() || !embedded.is_empty() {
        return Err(bad("orphan MText or unmatched attribute ownership"));
    }
    file.data = data;
    Ok(())
}
