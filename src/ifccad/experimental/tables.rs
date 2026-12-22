//! Drawing references in native table records are integers, including in
//! nested cell formats and field caches. Cell style and field record IDs
//! are scoped to their containing object and must remain local.
use super::{bridge, Error, Links, Value};

fn visit(
    attr: &str,
    value: &mut Value,
    map: &impl Fn(&str, &mut Value) -> Result<(), Error>,
) -> Result<(), Error> {
    match value {
        Value::Array(values) => {
            for v in values {
                visit(attr, v, map)?;
            }
        }
        Value::Object(obj) => {
            let object = obj.get("kind").is_some_and(|k| k == "object");
            for (k, v) in obj {
                let role = match k.as_str() {
                    "styleId" if matches!(attr, "ifccad::table" | "template") => "tableStyle",
                    "definitionId" if attr == "block" => "block",
                    "definitionId" if attr == "attributes" => "entity",
                    "textStyleId" => "textStyle",
                    "value" if attr == "linePattern" => "linePattern",
                    "linkId" => "tableDataLink",
                    "entityId" | "objectId" | "tableId" => "entity",
                    "value" if object => "entity",
                    "objectTargets" => {
                        for item in v
                            .as_array_mut()
                            .ok_or_else(|| Error::Graph("invalid table object targets".into()))?
                        {
                            map("entity", item)?;
                        }
                        continue;
                    }
                    _ => {
                        visit(k, v, map)?;
                        continue;
                    }
                };
                map(role, v)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn table(name: &str) -> bool {
    matches!(
        name,
        "ifccad::table" | "ifccad::tableStyle" | "ifccad::tableDataLink" | "ifccad::dataTable"
    )
}

pub(super) fn write(
    name: &str,
    value: &mut Value,
    links: &Links,
    drawing: u64,
) -> Result<(), Error> {
    if !table(name) {
        return Ok(());
    }
    visit(name, value, &|role, v| {
        let id = v
            .as_u64()
            .ok_or_else(|| Error::Graph(format!("invalid native table reference to {role}")))?;
        let path = format!("{}{id}", bridge::stem(drawing, role));
        *v = Value::String(bridge::resolve(links, &path)?);
        Ok(())
    })
}

pub(super) fn read(
    name: &str,
    value: &mut Value,
    links: &Links,
    drawing: u64,
) -> Result<(), Error> {
    if !table(name) {
        return Ok(());
    }
    visit(name, value, &|role, v| {
        let id = v
            .as_str()
            .and_then(|path| links.get(path))
            .and_then(|path| path.strip_prefix(&bridge::stem(drawing, role)))
            .and_then(|id| id.parse::<u64>().ok())
            .ok_or_else(|| Error::Graph(format!("invalid table reference to {role} {v}")))?;
        *v = Value::from(id);
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn typed_references_never_rewrite_local_or_literal_values() {
        let mut out = Links::new();
        let mut back = Links::new();
        for (i, role) in [
            "entity",
            "block",
            "linePattern",
            "textStyle",
            "tableStyle",
            "tableDataLink",
        ]
        .iter()
        .enumerate()
        {
            let id = uuid::Uuid::from_u128((i + 1) as u128).to_string();
            let native = format!("{}17", bridge::stem(2, role));
            out.insert(native.clone(), id.clone());
            back.insert(id, native);
        }
        let entity = &out["/cad/d2/e17"];
        let mut value = json!({
            "styleId":17, "format":{"textStyleId":17,"topBorder":{"linePattern":{"mode":"Explicit","value":17}}},
            "dataLinks":[{"linkId":17}], "cells":[{"styleId":17}],
            "block":{"definitionId":17,"attributes":[{"definitionId":17,"value":"17"}]},
            "records":[{"objectTargets":[17],"code":[{"kind":"child","value":17},{"kind":"object","value":17},{"kind":"cells","value":{"tableId":17}}]}],
            "customTargets":[{"objectId":17}],"owner":{"entityId":17}
        });
        let original = value.clone();
        write("ifccad::table", &mut value, &out, 2).unwrap();
        assert_eq!(value["styleId"], out["/cad/d2/tableStyle/17"]);
        assert_eq!(value["cells"][0]["styleId"], 17);
        assert_eq!(value["format"]["textStyleId"], out["/cad/d2/textStyle/17"]);
        assert_eq!(
            value["format"]["topBorder"]["linePattern"]["value"],
            out["/cad/d2/linePattern/17"]
        );
        assert_eq!(value["block"]["definitionId"], out["/cad/d2/block/17"]);
        assert_eq!(
            value["dataLinks"][0]["linkId"],
            out["/cad/d2/tableDataLink/17"]
        );
        assert_eq!(value["block"]["attributes"][0]["value"], "17");
        assert_eq!(value["records"][0]["code"][0]["value"], 17);
        for path in [
            "/block/attributes/0/definitionId",
            "/owner/entityId",
            "/records/0/objectTargets/0",
            "/records/0/code/1/value",
            "/records/0/code/2/value/tableId",
            "/customTargets/0/objectId",
        ] {
            assert_eq!(value.pointer(path).unwrap().as_str(), Some(entity.as_str()));
        }
        read("ifccad::table", &mut value, &back, 2).unwrap();
        assert_eq!(value, original);
    }
}
