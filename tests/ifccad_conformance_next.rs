use ifccad::{encode_ifccad_document, load_ifccad_bytes};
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
