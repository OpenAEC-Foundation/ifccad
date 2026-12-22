use super::Error;
use serde_json::{Map, Value};
use std::collections::HashSet;

pub(super) const DRAW: &str = "ifccad::experiment::drawOrder";
pub(super) const ATTRIBUTES: &str = "ifccad::experiment::attributeOrder";

pub(super) fn field(attrs: &Map<String, Value>) -> Option<&'static str> {
    if attrs.contains_key("ifccad::layout")
        || attrs.contains_key("ifccad::blockDefinition")
        || attrs.contains_key("ifccad::dimensionGraphics")
    {
        Some(DRAW)
    } else if attrs.contains_key("ifccad::blockInstance") {
        Some(ATTRIBUTES)
    } else {
        None
    }
}

// The same exact permutation rule applies to each ordered collection after composition.
pub(super) fn validate<'a>(
    owner: &str,
    name: &str,
    children: &'a Map<String, Value>,
    order: Option<&Value>,
) -> Result<Vec<&'a str>, Error> {
    let fail = |detail: String| Error::Order {
        owner: owner.to_string(),
        field: name.to_string(),
        detail,
    };
    let order = order
        .and_then(Value::as_array)
        .ok_or_else(|| fail("expected a complete array".into()))?;
    let mut seen = HashSet::with_capacity(order.len());
    let mut targets = Vec::with_capacity(order.len());
    for (index, entry) in order.iter().enumerate() {
        let key = entry
            .as_str()
            .ok_or_else(|| fail(format!("non-string key at {index}")))?;
        if !seen.insert(key) {
            return Err(fail(format!("duplicate child {key}")));
        }
        let target = children
            .get(key)
            .and_then(Value::as_str)
            .ok_or_else(|| fail(format!("unknown or invalid child key {key}")))?;
        targets.push(target);
    }
    if let Some(key) = children.keys().find(|k| !seen.contains(k.as_str())) {
        return Err(fail(format!("missing child {key}")));
    }
    Ok(targets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn exact_permutation_including_empty() {
        let children = json!({"a":"second","b":"first"});
        let children = children.as_object().unwrap();
        assert_eq!(
            validate("parent", DRAW, children, Some(&json!(["b", "a"]))).unwrap(),
            ["first", "second"]
        );
        for bad in [
            json!([]),
            json!(["a", "a"]),
            json!(["a", "c"]),
            json!(["a", null]),
            json!("a"),
        ] {
            assert!(validate("parent", DRAW, children, Some(&bad)).is_err());
        }
        assert!(validate("parent", DRAW, &Map::new(), None).is_err());
        validate("parent", DRAW, &Map::new(), Some(&json!([]))).unwrap();
        assert_eq!(
            field(json!({"ifccad::blockInstance":{}}).as_object().unwrap()),
            Some(ATTRIBUTES)
        );
    }
}
