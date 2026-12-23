use ifccad::{encode_ifccad_document, load_ifccad_bytes};
use serde_json::Value;
use std::collections::BTreeSet;

#[test]
fn candidate_ifccad_viewport_contract_uses_production_reader() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance/next/ifccad");
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../conformance/next/ifccad/cases.json")).unwrap();
    let mut mismatches = Vec::new();
    for case in cases {
        let name = case["file"].as_str().unwrap();
        let bytes = std::fs::read(root.join(name)).unwrap();
        let result = load_ifccad_bytes(&bytes, Default::default());
        if result.is_ok() != case["valid"].as_bool().unwrap() {
            mismatches.push(match &result {
                Ok(_) => format!("{name}: unexpectedly accepted"),
                Err(error) => format!("{name}: {error}"),
            });
            continue;
        }
        if let Ok(valid) = result {
            let encoded = encode_ifccad_document(valid.document()).unwrap();
            assert_eq!(
                load_ifccad_bytes(encoded.bytes(), Default::default())
                    .unwrap()
                    .document(),
                valid.document()
            );
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

/// What an ordinary IFCX reader finds wrong with a value, by the declaration
/// alone. IFCX has no closed objects, so other members are allowed.
fn misfits(value: &Value, declared: &Value, at: &str, out: &mut BTreeSet<String>) {
    let fits = match declared["dataType"].as_str() {
        Some("Real") => value.is_number(),
        Some("Integer") => value.is_i64() || value.is_u64(),
        Some("Boolean") => value.is_boolean(),
        Some("String" | "Reference") => value.is_string(),
        Some("Enum") => declared["enumRestrictions"]["options"]
            .as_array()
            .is_some_and(|options| options.contains(value)),
        Some("Array") => value.is_array(),
        Some("Object") => value.is_object(),
        _ => false,
    };
    if !fits {
        out.insert(format!("{at}: {value} is not a {}", declared["dataType"]));
    } else if let Some(items) = value.as_array() {
        let limits = &declared["arrayRestrictions"];
        let count = items.len() as u64;
        if limits["min"].as_u64().is_some_and(|min| count < min)
            || limits["max"].as_u64().is_some_and(|max| count > max)
        {
            out.insert(format!("{at}: {count} items"));
        }
        if let Some(declared) = limits.get("value") {
            for item in items {
                misfits(item, declared, &format!("{at}[]"), out);
            }
        }
    } else if let Some(fields) = declared["objectRestrictions"]["values"].as_object() {
        for (name, declared) in fields {
            match value.get(name) {
                Some(value) => misfits(value, declared, &format!("{at}.{name}"), out),
                None if declared["optional"] == true => {}
                None => {
                    out.insert(format!("{at}.{name}: missing"));
                }
            }
        }
    }
}

#[test]
fn stored_and_written_values_fit_the_ordinary_ifcx_declarations() {
    let profile: Value =
        serde_json::from_str(include_str!("../schemas/ifccad/ifccad-profile-0.16.0.ifcx")).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../conformance/next/ifccad/cases.json")).unwrap();
    let files = cases
        .iter()
        .filter(|case| case["valid"] == true)
        .map(|case| {
            root.join("conformance/next/ifccad")
                .join(case["file"].as_str().unwrap())
        })
        .chain(
            [
                "attributes",
                "dimensions",
                "entities",
                "hatches",
                "house",
                "text",
                "xrefs",
            ]
            .map(|name| root.join(format!("examples/ifccad/{name}.ifcx"))),
        );
    let mut out = BTreeSet::new();
    for file in files {
        let stored = std::fs::read(&file).unwrap();
        let loaded = load_ifccad_bytes(&stored, Default::default())
            .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
        let written = encode_ifccad_document(loaded.document()).unwrap();
        for bytes in [&stored[..], written.bytes()] {
            let graph: Value = serde_json::from_slice(bytes).unwrap();
            for node in graph["data"].as_array().unwrap() {
                for (name, value) in node["attributes"].as_object().into_iter().flatten() {
                    if name.starts_with("ifccad::") {
                        misfits(value, &profile["schemas"][name]["value"], name, &mut out);
                    }
                }
            }
        }
    }
    assert!(out.is_empty(), "{out:#?}");
}
