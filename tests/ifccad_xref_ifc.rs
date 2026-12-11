use base64::{engine::general_purpose::STANDARD, Engine};
use ifccad::*;
use serde_json::{json, Value};

const V3_PACKET: &[u8] = include_bytes!("fixtures/ifc_xref/ocs-saved-v3-packet.json");

fn ifc_xref_graph() -> Value {
    let mut graph: Value = serde_json::from_slice(include_bytes!(
        "../conformance/next/ifccad/valid-xref-relative.ifcx"
    ))
    .unwrap();
    let data = graph["data"].as_array_mut().unwrap();
    let root = &mut data[0];
    root["children"]["ifcView1"] = json!("/cad/d1/ifcView/1");
    root["children"]["ifcXrefDefinition1"] = json!("/cad/d1/ifcXrefDefinition/1");
    root["attributes"]["ifccad::drawing"]["nextIfcViewId"] = json!(2);
    root["attributes"]["ifccad::drawing"]["nextIfcXrefDefinitionId"] = json!(2);
    let source = data
        .iter_mut()
        .find_map(|node| node["attributes"].get_mut("ifccad::externalSource"))
        .unwrap();
    source["location"]["uri"] = json!("../Referenties/building.ifc");
    source["source"] = json!({"format": "ifc", "projectGlobalId": "0000000000000000000001"});
    let xref = data
        .iter_mut()
        .find_map(|node| node["attributes"].get_mut("ifccad::xref"))
        .unwrap();
    xref.as_object_mut().unwrap().remove("source");
    xref["ifcDefinition"] = json!("/cad/d1/ifcXrefDefinition/1");
    data.extend([
        json!({
            "path": "/cad/d1/ifcView/1",
            "attributes": {"ifccad::ifcView": {
                "source": "/cad/d1/externalSource/1",
                "kind": "downwardPlan",
                "storeyGlobalId": "0000000000000000000003",
                "cutOffsetM": 1.2,
                "depthM": 1.5
            }}
        }),
        json!({
            "path": "/cad/d1/ifcXrefDefinition/1",
            "attributes": {"ifccad::ifcXrefDefinition": {
                "view": "/cad/d1/ifcView/1",
                "method": "tracked",
                "reloadChoice": "current",
                "continuity": {
                    "format": "ocs",
                    "generation": 3,
                    "token": "013dd6e09d5d7cf66db54db8e53c4820",
                    "bytes": STANDARD.encode(V3_PACKET)
                }
            }}
        }),
    ]);
    graph
}

fn read_graph(graph: &Value) -> Result<IfccadDocument, IfccadReadError> {
    load_ifccad_bytes(&serde_json::to_vec(graph).unwrap(), Default::default())
        .map(|package| package.into_document())
}

#[test]
fn v3_comparison_packet_survives_native_offline_roundtrip() {
    let drawing = read_graph(&ifc_xref_graph()).unwrap();
    validate_ifccad_document(&drawing).unwrap();
    let cbor = encode_ifccad_cbor_document(&drawing).unwrap();
    let decoded = load_ifccad_cbor_bytes(cbor.bytes(), Default::default()).unwrap();
    let json = encode_ifccad_document(decoded.document()).unwrap();
    let actual: Value = serde_json::from_slice(json.bytes()).unwrap();
    for (attribute, label) in [
        ("ifccad::ifcView", "view recipe"),
        ("ifccad::ifcXrefDefinition", "comparison packet"),
    ] {
        let value = |graph: &Value| {
            graph["data"]
                .as_array()
                .unwrap()
                .iter()
                .find_map(|node| node["attributes"].get(attribute))
                .cloned()
                .unwrap()
        };
        assert_eq!(value(&actual), value(&ifc_xref_graph()), "{label}");
    }
    let reread = read_graph(&actual).unwrap();
    assert_eq!(reread.model.entities, drawing.model.entities);
    assert_eq!(reread.external_sources, drawing.external_sources);
}

#[test]
fn ifc_xref_rejects_an_ordinary_source_alongside_its_definition() {
    let mut graph = ifc_xref_graph();
    let xref = graph["data"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find_map(|node| node["attributes"].get_mut("ifccad::xref"))
        .unwrap();
    xref["source"] = json!("/cad/d1/externalSource/1");
    assert!(read_graph(&graph).is_err());
}

#[test]
fn ifc_xref_requires_direct_model_ownership_and_a_local_definition() {
    let node = |graph: &mut Value, path: &str| {
        graph["data"]
            .as_array()
            .unwrap()
            .iter()
            .position(|node| node["path"] == path)
            .unwrap()
    };
    let mut paper = ifc_xref_graph();
    let model_index = node(&mut paper, "/cad/d1/layout/1");
    let paper_index = node(&mut paper, "/cad/d1/layout/42");
    paper["data"][model_index]["children"] = json!({});
    paper["data"][paper_index]["children"]["2"] = json!("/cad/d1/e1000");
    assert!(read_graph(&paper)
        .unwrap_err()
        .to_string()
        .contains("directly by Model"));
    let mut bad_definition = ifc_xref_graph();
    let xref_index = node(&mut bad_definition, "/cad/d1/e1000");
    bad_definition["data"][xref_index]["attributes"]["ifccad::xref"]["ifcDefinition"] =
        json!("/cad/d1/ifcXrefDefinition/999");
    assert!(read_graph(&bad_definition).is_err());
}

#[test]
fn native_save_accepts_resource_order_from_a_cad_editing_context() {
    let mut drawing = read_graph(&ifc_xref_graph()).unwrap();

    let mut source = drawing.external_sources[0].clone();
    source.id = drawing.id_counters.allocate_external_source_id().unwrap();
    source.name = "second source".into();
    drawing.external_sources.insert(0, source);

    let mut view = drawing.ifc_views[0].clone();
    view.id = drawing.id_counters.allocate_ifc_view_id().unwrap();
    view.cut_offset_m = -0.0;
    drawing.ifc_views.insert(0, view.clone());

    let id = drawing
        .id_counters
        .allocate_ifc_xref_definition_id()
        .unwrap();
    drawing.ifc_xref_definitions.insert(
        0,
        IfccadIfcXrefDefinition {
            id,
            view_id: view.id,
            method: IfccadIfcXrefMethod::LegacyV2,
            reload_choice: None,
            continuity: None,
        },
    );

    let encoded = encode_ifccad_document(&drawing).unwrap();
    let decoded = load_ifccad_bytes(encoded.bytes(), Default::default()).unwrap();
    assert_eq!(decoded.document().ifc_xref_definitions[1].id, id);
    assert_eq!(
        decoded.document().ifc_views[1].cut_offset_m.to_bits(),
        (-0.0_f64).to_bits()
    );
}
