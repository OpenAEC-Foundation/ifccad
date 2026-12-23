//! An opaque drawable has an ordinary CAD slot. Its preservation record belongs to the drawing.
//! Translate declared references, never provider keys, baselines or payload bytes.
use super::{
    bridge, check_uuid, frames::bad, issuer::Issuer, key, week, Error, File, Links, Node, Numbers,
    UuidContext, ROOT,
};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

pub(super) const GROUP: &str = "ifccad::preservation";
pub(super) const RECORD: &str = "ifccad::preservationRecord";

// A DWG-only collection has no counterpart in the native envelope. Native
// IfcxContent already carries the data consumed by the Document adapter.
pub(super) fn add_collection(file: &mut File, drawing: u64) -> Result<(), Error> {
    let path = format!("/cad/d{drawing}/preservation");
    let root = file
        .data
        .iter_mut()
        .find(|n| n.attributes.contains_key(ROOT))
        .ok_or_else(|| bad("missing drawing"))?;
    root.children.insert("preservation".into(), json!(path));
    file.data.push(Node {
        path,
        children: Map::new(),
        inherits: Default::default(),
        attributes: Map::from_iter([(GROUP.into(), json!({"version":2,"sources":[]}))]),
    });
    Ok(())
}

pub(super) fn remove_empty_collection(file: &mut File) {
    let empty = file.data.iter().any(|n| {
        n.attributes
            .get(GROUP)
            .is_some_and(|g| g["sources"] == json!([]))
            && n.children.is_empty()
    });
    if empty {
        file.data.retain(|n| !n.attributes.contains_key(GROUP));
        for n in &mut file.data {
            if n.attributes.contains_key(ROOT) {
                n.children.remove("preservation");
            }
        }
    }
}

pub(super) fn validate(file: &File) -> Result<(), Error> {
    let mut group = None;
    let mut records = HashSet::new();
    let mut identities = HashSet::new();
    for n in &file.data {
        if let Some(g) = n.attributes.get(GROUP) {
            if group.replace(n).is_some()
                || !n.inherits.is_empty()
                || n.attributes.len() != 1
                || !accepts(&week::DEFINITIONS[GROUP]["value"], g)
                || g["version"] != 2
            {
                return Err(bad("invalid preservation collection"));
            }
        }
        if let Some(r) = n.attributes.get(RECORD) {
            if !n.inherits.is_empty()
                || !n.children.is_empty()
                || !accepts(&week::DEFINITIONS[RECORD]["value"], r)
                || !records.insert(n.path.as_str())
                || !identities.insert((key(&r["sourceId"])?, key(&r["sourceKey"])?))
            {
                return Err(bad(
                    "invalid preservation record or duplicate source identity",
                ));
            }
        }
    }
    if let Some(n) = group {
        let mut sources = HashSet::new();
        for src in n.attributes[GROUP]["sources"].as_array().unwrap() {
            if key(&src["id"])?.is_empty() || !sources.insert(key(&src["id"])?) {
                return Err(bad("ambiguous preservation source"));
            }
        }
        if identities.iter().any(|(s, _)| !sources.contains(s)) {
            return Err(bad("unknown preservation source"));
        }
        for target in n.children.values() {
            if !records.remove(key(target)?) {
                return Err(bad("invalid preservation child"));
            }
        }
    }
    if !records.is_empty() {
        return Err(bad("unowned preservation record"));
    }
    Ok(())
}

// The native reader checks role-specific paths, payload exclusivity, reciprocal
// subjects, counters and backing ownership after the paths have been translated.
fn translate(
    record: &mut Value,
    links: &Links,
    mut absent: impl FnMut(&str, &str) -> Result<String, Error>,
) -> Result<(), Error> {
    if let Some(backing) = record.get_mut("storageBacking") {
        *backing = json!(bridge::resolve(links, key(backing)?)?);
    }
    if let Some(subject) = record.get_mut("subject") {
        subject["path"] = json!(bridge::resolve(links, key(&subject["path"])?)?);
    }
    for field in ["conditions", "bindings"] {
        for entry in record[field]
            .as_array_mut()
            .ok_or_else(|| bad("invalid preservation references"))?
        {
            let target = &mut entry["target"];
            let path = key(&target["path"])?;
            target["path"] = json!(match links.get(path) {
                Some(s) => s.clone(),
                None => absent(path, key(&target["role"])?)?,
            });
        }
    }
    Ok(())
}

pub(super) fn write_refs(
    record: &mut Value,
    links: &Links,
    old: &UuidContext,
    numbers: &mut Numbers,
    writer: &mut Issuer,
) -> Result<(), Error> {
    translate(record, links, |path, _| {
        if let Some(id) = numbers.missing.get(path) {
            return Ok(id.clone());
        }
        // Retiring a live dependency preserves its old UUID, even if a
        // replacement takes over the same child slot.
        let id = match old.ids.get(path).or_else(|| old.missing.get(path)) {
            Some(id) => *id,
            None => writer.issue()?,
        }
        .to_string();
        numbers.missing.insert(path.to_owned(), id.clone());
        Ok(id)
    })
}

pub(super) fn read_refs(
    file: &mut File,
    links: &Links,
    context: &mut UuidContext,
    numbers: &mut Numbers,
    drawing: u64,
    fresh: bool,
) -> Result<(), Error> {
    let mut absent: Links = std::mem::take(&mut numbers.missing)
        .into_iter()
        .map(|(p, u)| (u, p))
        .collect();
    for node in &mut file.data {
        if let Some(r) = node.attributes.get_mut(RECORD) {
            translate(r, links, |id, role| {
                let uuid = check_uuid(id)?;
                let path = if let Some(path) = absent.get(id) {
                    path.clone()
                } else if fresh
                    && matches!(
                        role,
                        "entity"
                            | "blockDefinition"
                            | "layer"
                            | "layout"
                            | "linePattern"
                            | "record"
                    )
                {
                    let domain = if role == "blockDefinition" {
                        "block"
                    } else {
                        role
                    };
                    let path = format!(
                        "{}{}",
                        bridge::stem(drawing, domain),
                        numbers.reserve_absent()?
                    );
                    absent.insert(id.to_owned(), path.clone());
                    path
                } else {
                    return Err(bad("unresolved preservation target"));
                };
                context.missing.insert(path.clone(), uuid);
                Ok(path)
            })?;
        }
    }
    Ok(())
}

pub(super) fn accepts(def: &Value, v: &Value) -> bool {
    match def["dataType"].as_str() {
        Some("Integer") => v.is_i64() || v.is_u64(),
        Some("String") => v.is_string(),
        Some("Boolean") => v.is_boolean(),
        Some("Reference") => v.as_str().is_some_and(|s| check_uuid(s).is_ok()),
        Some("Enum") => def["enumRestrictions"]["options"]
            .as_array()
            .is_some_and(|items| items.contains(v)),
        Some("Array") => v.as_array().is_some_and(|a| {
            a.iter()
                .all(|i| accepts(&def["arrayRestrictions"]["value"], i))
        }),
        Some("Object") => {
            let Some(m) = v.as_object() else { return false };
            let fields = def["objectRestrictions"]["values"].as_object().unwrap();
            m.keys().all(|k| fields.contains_key(k))
                && fields.iter().all(|(k, f)| match m.get(k) {
                    Some(child) => accepts(f, child),
                    None => f["optional"] == true,
                })
        }
        _ => false,
    }
}
