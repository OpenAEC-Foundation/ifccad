//! Preserve only additional opinions from the editable file. No import is followed.
mod history;
use super::{bridge::Links, frames::OP, json, order, Error, File, Map, Value, WeekSchema, ROOT};
use crate::ifccad::{source, IfccadReadOptions, IfcxContent, IfcxNode};
use history::History;
use std::collections::{BTreeMap, HashMap};

pub(super) struct Parsed {
    pub file: File,
    pub ifcx: IfcxContent,
    pub source: Source,
}

impl Parsed {
    pub fn cad_only(file: File) -> Self {
        Self {
            file,
            ifcx: IfcxContent::default(),
            source: Source::default(),
        }
    }
}

// Original layout and identity information only. The editable values are
// always read from IfccadDocument::ifcx, including after a clone or undo.
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub(super) struct Source {
    read_options: IfccadReadOptions,
    import_index: usize,
    // Composition alone loses both previous opinions and inheritance removals.
    fragments: BTreeMap<String, History>,
    // Locally bound addresses, including the underlying identity of overrides.
    bindings: BTreeMap<String, String>,
}

fn invalid(path: &str, detail: &str) -> Error {
    Error::Graph(format!("{path}: {detail}"))
}

fn object<'a>(value: &'a mut Value, path: &str) -> Result<&'a mut Map<String, Value>, Error> {
    value
        .as_object_mut()
        .ok_or_else(|| invalid(path, "expected object"))
}

// A UUID key is reserved for ownership only on parents which have CAD slots.
// A line can have any additional links, even to another local entity.
#[derive(Clone, Copy)]
enum Role {
    Independent,
    Leaf,
    Parent,
}

impl Role {
    fn of(node: &Value) -> Self {
        let Some(a) = node["attributes"].as_object() else {
            return Self::Independent;
        };
        if !a.keys().any(|k| k.starts_with("ifccad::")) {
            Self::Independent
        } else if order::field(a).is_some()
            || [
                ROOT,
                order::ATTRIBUTES,
                "ifccad::dimension",
                "ifccad::attributeDefinition",
                "ifccad::blockAttribute",
            ]
            .iter()
            .any(|k| a.contains_key(*k))
        {
            Self::Parent
        } else {
            Self::Leaf
        }
    }

    fn split(self, node: &mut Value, path: &str) -> Result<IfcxNode, Error> {
        if matches!(self, Self::Independent) {
            object(node, path)?.remove("path");
            return Ok(serde_json::from_value(node.take())?);
        }
        let mut extra = Map::new();
        for field in ["children", "inherits", "attributes"] {
            let Some(values) = node.get_mut(field) else {
                continue;
            };
            let values = object(values, path)?;
            let mut other = Map::new();
            values.retain(|name, value| {
                let owned = match field {
                    "children" => {
                        matches!(self, Self::Parent)
                            && !value.is_null()
                            && super::Uuid::try_parse(name).is_ok()
                    }
                    "inherits" => name == "block",
                    _ => name.starts_with("ifccad::") || name == OP,
                };
                if !owned {
                    other.insert(name.clone(), value.take());
                }
                owned
            });
            if !other.is_empty() {
                extra.insert(field.into(), Value::Object(other));
            }
        }
        if extra.is_empty() {
            Ok(IfcxNode::default())
        } else {
            Ok(serde_json::from_value(Value::Object(extra))?)
        }
    }
}

impl Source {
    pub fn parse(
        bytes: &[u8],
        options: IfccadReadOptions,
        schema: &WeekSchema,
    ) -> Result<Parsed, Error> {
        let raw = source::parse_unique(bytes)?;
        let mut history = authored_fragments(&raw)?;
        let mut file = source::compose_value(raw, options.composition_policy)?;
        let mut saved = Self::default();
        let mut ifcx = IfcxContent::default();
        saved.split_metadata(&mut file, schema, &mut ifcx)?;
        let data = file["data"].as_array_mut().unwrap(); // checked by composition
        let mut cad = Vec::with_capacity(data.len());
        for mut node in std::mem::take(data) {
            let path = node["path"].as_str().unwrap().to_owned();
            let role = Role::of(&node);
            let extra = role.split(&mut node, &path)?;
            let independent = matches!(role, Role::Independent);
            if let Some(raw) = history.remove(&path) {
                let mut opinions = Vec::new();
                for mut fragment in raw {
                    let opinion = role.split(&mut fragment, &path)?;
                    if !opinion.is_empty() {
                        opinions.push(opinion);
                    }
                }
                if !opinions.is_empty() && opinions.as_slice() != std::slice::from_ref(&extra) {
                    saved
                        .fragments
                        .insert(path.clone(), History::capture(opinions, &extra));
                }
            }
            if independent || !extra.is_empty() || saved.fragments.contains_key(&path) {
                ifcx.nodes.insert(path, extra);
            }
            if !independent {
                cad.push(node);
            }
        }
        *data = cad;
        let file = serde_json::from_value(file)?;
        if !ifcx.is_empty() {
            ifcx.validate()?;
            validate_schema(&ifcx, schema)?;
            saved.read_options = options;
            saved.bindings = Self::bind(&file, &ifcx, &BTreeMap::new())?;
        }
        Ok(Parsed {
            file,
            ifcx,
            source: saved,
        })
    }

    fn split_metadata(
        &mut self,
        file: &mut Value,
        schema: &WeekSchema,
        ifcx: &mut IfcxContent,
    ) -> Result<(), Error> {
        object(&mut file["header"], "header")?.retain(|name, value| {
            if IfcxContent::HEADER_MEMBERS.contains(&name.as_str()) {
                return true;
            }
            ifcx.header.insert(name.clone(), value.take());
            false
        });
        let imports = file["imports"]
            .as_array_mut()
            .ok_or_else(|| invalid("imports", "expected array"))?;
        let expected = json!({"uri":schema.uri()});
        let position = imports.iter().position(|v| v == &expected).ok_or_else(|| {
            invalid(
                "imports",
                &format!("missing checked schema {}", schema.uri()),
            )
        })?;
        self.import_index = position;
        imports.remove(position);
        ifcx.imports = std::mem::replace(imports, vec![expected]);
        ifcx.schemas = std::mem::take(object(&mut file["schemas"], "schemas")?);
        Ok(())
    }

    // Bind only explicit links and schema-declared References. Unresolved paths
    // are valid offline. Equal string literals have no bearing on CAD edits.
    fn bind(
        file: &File,
        content: &IfcxContent,
        previous: &BTreeMap<String, String>,
    ) -> Result<BTreeMap<String, String>, Error> {
        let mut bound = BTreeMap::new();
        if content.nodes.is_empty() {
            return Ok(bound);
        }
        let local: HashMap<_, _> = file
            .data
            .iter()
            .map(|n| {
                let id = n
                    .attributes
                    .get("ifccad::attribute::detachedIdentity")
                    .and_then(|v| v["path"].as_str())
                    .unwrap_or(&n.path);
                (n.path.as_str(), id)
            })
            .collect();
        let mut conflict = None;
        let mut record = |path: &str| {
            if previous
                .get(path)
                .is_some_and(|id| local.get(path).copied() != Some(id.as_str()))
            {
                conflict = Some(invalid(path, "additional IFCX owner or reference changed"));
            }
            if let Some(id) = local.get(path) {
                bound.insert(path.to_owned(), (*id).to_owned());
            }
        };
        for (path, node) in &content.nodes {
            record(path);
            for target in node
                .children
                .values()
                .chain(node.inherits.values())
                .flatten()
            {
                record(target);
            }
            for (name, value) in &node.attributes {
                if let Some(schema) = content.schemas.get(name) {
                    references(&schema["value"], value, &mut record);
                }
            }
        }
        conflict.map_or(Ok(bound), Err)
    }

    pub fn roundtrip(
        &self,
        file: &File,
        content: &IfcxContent,
        schema: &WeekSchema,
    ) -> Result<(Vec<u8>, Parsed), Error> {
        validate_schema(content, schema)?;
        let bindings = Self::bind(file, content, &self.bindings)?;
        let bytes = self.encode(file, content)?;
        let decoded = Self::parse(&bytes, self.read_options, schema)?;
        if decoded.ifcx != *content
            || decoded.source.bindings != bindings
            || (!content.is_empty() && decoded.file != *file)
        {
            return Err(Error::Graph(
                "IFCX graph changed during JSON readback".into(),
            ));
        }
        Ok((bytes, decoded))
    }

    fn encode(&self, file: &File, content: &IfcxContent) -> Result<Vec<u8>, Error> {
        if content.is_empty() {
            return Ok(serde_json::to_vec_pretty(file)?);
        }
        let mut out = serde_json::to_value(file)?;
        object(&mut out["header"], "header")?.extend(content.header.clone());
        let mut imports = content.imports.clone();
        imports.insert(
            self.import_index.min(imports.len()),
            file.imports[0].clone(),
        );
        out["imports"] = Value::Array(imports);
        out["schemas"] = Value::Object(content.schemas.clone());
        let data = out["data"].as_array_mut().unwrap();
        let mut positions: HashMap<_, _> = file
            .data
            .iter()
            .enumerate()
            .map(|(i, n)| (n.path.as_str(), i))
            .collect();
        for (path, extra) in &content.nodes {
            let assembled;
            let opinions = if let Some(history) = self.fragments.get(path) {
                assembled = history.assemble(extra, self.read_options.composition_policy);
                assembled.as_slice()
            } else {
                std::slice::from_ref(extra)
            };
            for opinion in opinions {
                let target = match positions.remove(path.as_str()) {
                    Some(i) => &mut data[i],
                    None => {
                        data.push(json!({"path":path}));
                        data.last_mut().unwrap()
                    }
                };
                join(target, path, opinion)?;
            }
        }
        Ok(serde_json::to_vec_pretty(&out)?)
    }
}

fn validate_schema(content: &IfcxContent, schema: &WeekSchema) -> Result<(), Error> {
    for import in &content.imports {
        if let Some(uri) = import["uri"].as_str() {
            if uri == schema.uri()
                || uri.starts_with("urn:openaec:schema:")
                || uri.starts_with(
                    "https://github.com/OpenAEC-Foundation/ifcx-schema/releases/download/",
                )
            {
                return Err(invalid(uri, "conflicting CAD schema import"));
            }
        }
    }
    if content.schemas.contains_key(OP) {
        return Err(invalid(OP, "cannot redeclare a CAD property"));
    }
    Ok(())
}

/// Content of an ordinary file names CAD objects by their native path. Written
/// as it is, it would no longer belong to the objects it was added to.
pub(super) fn require_uuid_paths(content: &IfcxContent, native: &Links) -> Result<(), Error> {
    let mut found = None;
    let mut check = |path: &str| {
        if native.contains_key(path) {
            found = Some(invalid(path, "additional content uses a native CAD path"));
        }
    };
    for (path, node) in &content.nodes {
        check(path);
        let links = node.children.values().chain(node.inherits.values());
        links.flatten().for_each(|target| check(target));
        for (name, value) in &node.attributes {
            if let Some(schema) = content.schemas.get(name) {
                references(&schema["value"], value, &mut check);
            }
        }
    }
    found.map_or(Ok(()), Err)
}

fn join(node: &mut Value, path: &str, opinion: &IfcxNode) -> Result<(), Error> {
    let node = object(node, path)?;
    let mut insert = |field: &str, key: &str, value: Value| {
        let target = node.entry(field).or_insert_with(|| json!({}));
        if object(target, path)?
            .insert(key.to_owned(), value)
            .is_some()
        {
            return Err(invalid(
                path,
                &format!("conflicting IFCX key {field}/{key}"),
            ));
        }
        Ok(())
    };
    for (field, links) in [
        ("children", &opinion.children),
        ("inherits", &opinion.inherits),
    ] {
        for (key, target) in links {
            insert(field, key, json!(target))?;
        }
    }
    for (name, value) in &opinion.attributes {
        insert("attributes", name, value.clone())?;
    }
    Ok(())
}

fn references(schema: &Value, value: &Value, visit: &mut impl FnMut(&str)) {
    match schema["dataType"].as_str() {
        Some("Reference") => {
            if let Some(path) = value.as_str() {
                visit(path);
            }
        }
        Some("Array") => {
            if let Some(items) = value.as_array() {
                for item in items {
                    references(&schema["arrayRestrictions"]["value"], item, visit);
                }
            }
        }
        Some("Object") => {
            if let Some(fields) = value.as_object() {
                for (key, field) in fields {
                    references(&schema["objectRestrictions"]["values"][key], field, visit);
                }
            }
        }
        _ => {}
    }
}

// Most paths need no history. Only hold original fragments across composition
// for repeated paths and explicit inheritance removals.
fn authored_fragments(raw: &Value) -> Result<HashMap<String, Vec<Value>>, Error> {
    let Some(nodes) = raw["data"].as_array() else {
        return Ok(HashMap::new());
    };
    let mut first = HashMap::new();
    let mut history = HashMap::new();
    for node in nodes {
        let Some(path) = node["path"].as_str() else {
            continue;
        };
        if path.is_empty() {
            return Err(invalid("data", "empty IFCX path"));
        }
        if let Some(previous) = first.insert(path, node) {
            history
                .entry(path.to_owned())
                .or_insert_with(|| vec![previous.clone()])
                .push(node.clone());
        } else if node["inherits"]
            .as_object()
            .is_some_and(|m| m.values().any(Value::is_null))
        {
            history.insert(path.to_owned(), vec![node.clone()]);
        }
    }
    Ok(history)
}
