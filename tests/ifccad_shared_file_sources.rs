use ifccad::*;
use serde_json::{json, Value};

fn files() -> Value {
    let mut graph: Value =
        serde_json::from_slice(include_bytes!("fixtures/ifccad/hello-cad.ifcx")).unwrap();
    let nodes = graph["data"].as_array_mut().unwrap();
    let drawing = nodes.iter_mut().find(|n| n["path"] == "/cad/d1").unwrap();
    drawing["attributes"]["ifccad::drawing"]["nextExternalSourceId"] = json!(6);
    for id in 1..=5 {
        drawing["children"][format!("externalSource{id}")] =
            json!(format!("/cad/d1/externalSource/{id}"));
    }
    for (id, name, location, source, spelling) in [
        (
            1,
            "Shapes",
            json!({"kind":"uriReference","uri":"../Fonts/shapes.shx"}),
            json!({"format":"shx"}),
            Some(r"..\Fonts\shapes.shx"),
        ),
        (
            2,
            "Font",
            json!({"kind":"uriReference","uri":"file:///C:/CAD%20Fonts/requested.ttf"}),
            json!({"format":"font"}),
            Some(r"C:\CAD Fonts\requested.ttf"),
        ),
        (
            3,
            "Colour table",
            json!({"kind":"searchFileName","fileName":"mono.ctb"}),
            json!({"format":"ctb","sha256":"00".repeat(32)}),
            None,
        ),
        (
            4,
            "Named table",
            json!({"kind":"uriReference","uri":"styles/named.stb"}),
            json!({"format":"stb"}),
            Some(r"styles\named.stb"),
        ),
        (
            5,
            "Stock",
            json!({"kind":"uriReference","uri":"tables/stock.xlsx"}),
            json!({"format":"dataFile"}),
            Some(r"tables\stock.xlsx"),
        ),
    ] {
        let mut value = json!({"name":name,"location":location,"source":source});
        if let Some(spelling) = spelling {
            value["cadPathSpelling"] = json!(spelling);
        }
        nodes.push(json!({"path":format!("/cad/d1/externalSource/{id}"),"attributes":{"ifccad::externalSource":value}}));
    }
    graph
}

fn load(value: &Value) -> IfccadDocument {
    load_ifccad_bytes(&serde_json::to_vec(value).unwrap(), Default::default())
        .unwrap()
        .into_document()
}

#[test]
fn multileader_default_text_checks_font_source_roles() {
    let mut drawing = load(&files());
    let id = drawing
        .id_counters
        .allocate_multi_leader_style_id()
        .unwrap();
    let mut style = IfccadMultiLeaderStyle::new(id, "Bound default");
    style.default_m_text.character_format.font = Some(ifccad::text::FontRequest {
        primary_source: Some(IfccadExternalSourceId(1)),
        ..Default::default()
    });
    drawing.multi_leader_styles.push(style);
    validate_ifccad_document(&drawing).unwrap();
    drawing.multi_leader_styles[0]
        .default_m_text
        .character_format
        .font
        .as_mut()
        .unwrap()
        .primary_source = Some(IfccadExternalSourceId(3));
    assert!(
        validate_ifccad_document(&drawing).is_err(),
        "plot table cannot be a default-text font"
    );
}

#[test]
fn mixed_file_registry_keeps_locations_kinds_hash_and_cad_spelling() {
    let drawing = load(&files());
    validate_ifccad_document(&drawing).unwrap();
    assert_eq!(drawing.external_sources.len(), 5);
    let json = encode_ifccad_document(&drawing).unwrap();
    assert_eq!(
        load_ifccad_bytes(json.bytes(), Default::default())
            .unwrap()
            .document(),
        &drawing
    );
    let cbor = encode_ifccad_cbor_document(&drawing).unwrap();
    assert_eq!(
        load_ifccad_cbor_bytes(cbor.bytes(), Default::default())
            .unwrap()
            .document(),
        &drawing
    );
    let graph: Value = serde_json::from_slice(json.bytes()).unwrap();
    let first = graph["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["path"] == "/cad/d1/externalSource/1")
        .unwrap();
    assert_eq!(
        first["attributes"]["ifccad::externalSource"]["cadPathSpelling"],
        r"..\Fonts\shapes.shx"
    );
    for node in graph["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n["attributes"].get("ifccad::externalSource"))
    {
        assert!(
            node["source"].get("basePoint").is_none(),
            "file resources have no invented geometry"
        );
    }
}

fn font_graph() -> Value {
    let mut graph = files();
    let nodes = graph["data"].as_array_mut().unwrap();
    assert!(!nodes
        .iter()
        .any(|n| n["attributes"].get("ifccad::textStyle").is_some()));
    let drawing = nodes.iter_mut().find(|n| n["path"] == "/cad/d1").unwrap();
    drawing["attributes"]["ifccad::drawing"]["nextTextStyleId"] = json!(2);
    drawing["children"]["textStyle1"] = json!("/cad/d1/textStyle/1");
    nodes.push(
        json!({"path":"/cad/d1/textStyle/1","attributes":{"ifccad::textStyle":{
            "name":"Shared font", "font":{"cadFontName":"shapes.shx","bigFontName":"shapes.shx",
            "primarySource":"/cad/d1/externalSource/1","bigFontSource":"/cad/d1/externalSource/1"}
        }}}),
    );
    graph
}

#[test]
fn primary_and_big_font_share_a_file_without_becoming_the_same_role() {
    let drawing = load(&font_graph());
    let cbor = encode_ifccad_cbor_document(&drawing).unwrap();
    let read = load_ifccad_cbor_bytes(cbor.bytes(), Default::default()).unwrap();
    assert_eq!(read.document(), &drawing);
    let bytes = encode_ifccad_document(read.document()).unwrap();
    let graph: Value = serde_json::from_slice(bytes.bytes()).unwrap();
    let font = &graph["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["path"] == "/cad/d1/textStyle/1")
        .unwrap()["attributes"]["ifccad::textStyle"]["font"];
    assert_eq!(font["primarySource"], "/cad/d1/externalSource/1");
    assert_eq!(font["bigFontSource"], "/cad/d1/externalSource/1");
}

#[test]
fn file_only_font_request_uses_the_source_as_its_selector() {
    let mut graph = font_graph();
    let font = graph["data"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["path"] == "/cad/d1/textStyle/1")
        .unwrap()["attributes"]["ifccad::textStyle"]["font"]
        .as_object_mut()
        .unwrap();
    font.remove("cadFontName");
    font.remove("bigFontName");
    let document = load(&graph);
    assert!(document.text_styles[0]
        .properties
        .font
        .cad_font_name
        .is_none());
    let encoded = encode_ifccad_cbor_document(&document).unwrap();
    assert_eq!(
        load_ifccad_cbor_bytes(encoded.bytes(), Default::default())
            .unwrap()
            .document(),
        &document
    );
}

#[test]
fn font_bindings_reject_wrong_kind_missing_and_foreign_targets() {
    load(&font_graph());
    for (field, target) in [
        ("primarySource", "/cad/d1/externalSource/3"),
        ("bigFontSource", "/cad/d1/externalSource/2"),
        ("primarySource", "/cad/d1/externalSource/99"),
        ("primarySource", "/cad/d2/externalSource/1"),
    ] {
        let mut graph = font_graph();
        let font = graph["data"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|n| n["path"] == "/cad/d1/textStyle/1")
            .unwrap();
        font["attributes"]["ifccad::textStyle"]["font"][field] = json!(target);
        assert!(
            load_ifccad_bytes(&serde_json::to_vec(&graph).unwrap(), Default::default()).is_err(),
            "{field}: {target}"
        );
    }
}

#[test]
fn file_metadata_rejects_drawing_geometry_bad_hash_and_unusable_spelling() {
    load(&files());
    for (id, field, value) in [
        (1, "basePoint", json!([0, 0, 0])),
        (3, "sha256", json!("not-a-digest")),
        (4, "sha256", Value::Null),
    ] {
        let mut graph = files();
        let path = format!("/cad/d1/externalSource/{id}");
        let node = graph["data"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|n| n["path"] == path)
            .unwrap();
        node["attributes"]["ifccad::externalSource"]["source"][field] = value;
        assert!(
            load_ifccad_bytes(&serde_json::to_vec(&graph).unwrap(), Default::default()).is_err()
        );
    }
    for spelling in ["", "bad\0path"] {
        let mut graph = files();
        let node = graph["data"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|n| n["path"] == "/cad/d1/externalSource/1")
            .unwrap();
        node["attributes"]["ifccad::externalSource"]["cadPathSpelling"] = json!(spelling);
        assert!(
            load_ifccad_bytes(&serde_json::to_vec(&graph).unwrap(), Default::default()).is_err()
        );
    }
}

fn table_graph() -> Value {
    let mut graph = files();
    let nodes = graph["data"].as_array_mut().unwrap();
    let drawing = nodes.iter_mut().find(|n| n["path"] == "/cad/d1").unwrap();
    drawing["attributes"]["ifccad::drawing"]["nextTableDataLinkId"] = json!(4);
    for id in 1..=3 {
        drawing["children"][format!("tableDataLink{id}")] =
            json!(format!("/cad/d1/tableDataLink/{id}"));
    }
    for (id, source) in [
        (
            1,
            json!({"kind":"file","source":"/cad/d1/externalSource/5","selection":"Sheet1!A1:B2"}),
        ),
        (
            2,
            json!({"kind":"file","source":"/cad/d1/externalSource/5","selection":"Named range"}),
        ),
        (
            3,
            json!({"kind":"adapterConnection","connection":"vendor://database?q=one!two; mode='opaque'"}),
        ),
    ] {
        nodes.push(json!({"path":format!("/cad/d1/tableDataLink/{id}"),"attributes":{"ifccad::tableDataLink":{
            "name":format!("Link {id}"),"adapter":if id==3 {"Vendor.Adapter"} else {"AcExcel"},"source":source,
            "options":0,"updateOptions":0,"pathOption":2,"statusFlags":0,"flags":0,"customData":[],"customTargets":[]
        }}}));
    }
    graph
}

#[test]
fn table_file_links_share_a_file_keep_selections_and_preserve_opaque_connections() {
    let document = load(&table_graph());
    assert_eq!(document.table_data_links.len(), 3);
    assert_ne!(
        document.table_data_links[0].id,
        document.table_data_links[1].id
    );
    let cbor = encode_ifccad_cbor_document(&document).unwrap();
    let read = load_ifccad_cbor_bytes(cbor.bytes(), Default::default()).unwrap();
    assert_eq!(read.document(), &document);
    let encoded = encode_ifccad_document(read.document()).unwrap();
    let graph: Value = serde_json::from_slice(encoded.bytes()).unwrap();
    let sources: Vec<_> = graph["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n["attributes"].get("ifccad::tableDataLink"))
        .map(|v| v["source"].clone())
        .collect();
    assert_eq!(sources[0]["source"], "/cad/d1/externalSource/5");
    assert_eq!(sources[1]["source"], sources[0]["source"]);
    assert_eq!(sources[1]["selection"], "Named range");
    assert_eq!(
        sources[2]["connection"],
        "vendor://database?q=one!two; mode='opaque'"
    );
}

#[test]
fn table_file_links_require_same_drawing_data_file_sources() {
    load(&table_graph());
    for target in [
        "/cad/d1/externalSource/1",
        "/cad/d1/externalSource/99",
        "/cad/d2/externalSource/5",
    ] {
        let mut graph = table_graph();
        let node = graph["data"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|n| n["path"] == "/cad/d1/tableDataLink/1")
            .unwrap();
        node["attributes"]["ifccad::tableDataLink"]["source"]["source"] = json!(target);
        assert!(
            load_ifccad_bytes(&serde_json::to_vec(&graph).unwrap(), Default::default()).is_err(),
            "{target}"
        );
    }
}

fn symbol_plot_graph(named: bool) -> Value {
    let mut graph = font_graph();
    let nodes = graph["data"].as_array_mut().unwrap();
    let drawing = nodes.iter_mut().find(|n| n["path"] == "/cad/d1").unwrap();
    drawing["attributes"]["ifccad::drawing"]["nextLinePatternId"] = json!(8);
    drawing["attributes"]["ifccad::drawing"]["plotStyleMode"] =
        json!(if named { "named" } else { "colorDependent" });
    drawing["children"]["linePattern7"] = json!("/cad/d1/linePattern/7");
    let model = nodes
        .iter_mut()
        .find(|n| n["attributes"]["ifccad::layout"]["kind"] == "Model")
        .unwrap();
    model["attributes"]["ifccad::layout"]["plotStyleSource"] = json!(format!(
        "/cad/d1/externalSource/{}",
        if named { 4 } else { 3 }
    ));
    nodes.push(json!({"path":"/cad/d1/linePattern/7","attributes":{"ifccad::linePattern":{
        "name":"Shared SHX","pattern":[{"length":2.0,"marker":{"kind":"symbol","symbolSource":"/cad/d1/externalSource/1","shapeNumber":42}}]
    }}}));
    graph
}

#[test]
fn symbol_and_plot_bindings_use_the_shared_registry_without_extra_sources() {
    for named in [false, true] {
        let drawing = load(&symbol_plot_graph(named));
        assert_eq!(drawing.external_sources.len(), 5);
        let cbor = encode_ifccad_cbor_document(&drawing).unwrap();
        let read = load_ifccad_cbor_bytes(cbor.bytes(), Default::default()).unwrap();
        assert_eq!(read.document(), &drawing);
        let json = encode_ifccad_document(read.document()).unwrap();
        let graph: Value = serde_json::from_slice(json.bytes()).unwrap();
        let pattern = graph["data"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["path"] == "/cad/d1/linePattern/7")
            .unwrap();
        assert_eq!(
            pattern["attributes"]["ifccad::linePattern"]["pattern"][0]["marker"]["symbolSource"],
            "/cad/d1/externalSource/1"
        );
        assert!(!graph["data"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n["attributes"].get("ifccad::symbolSource").is_some()
                || n["attributes"].get("ifccad::plotStyleSource").is_some()));
    }
}

#[test]
fn symbol_and_plot_bindings_check_source_role_and_plot_mode() {
    load(&symbol_plot_graph(false));
    let mut graph = symbol_plot_graph(false);
    let pattern = graph["data"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["path"] == "/cad/d1/linePattern/7")
        .unwrap();
    pattern["attributes"]["ifccad::linePattern"]["pattern"][0]["marker"]["symbolSource"] =
        json!("/cad/d1/externalSource/2");
    assert!(load_ifccad_bytes(&serde_json::to_vec(&graph).unwrap(), Default::default()).is_err());
    let mut graph = symbol_plot_graph(false);
    let model = graph["data"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["attributes"]["ifccad::layout"]["kind"] == "Model")
        .unwrap();
    model["attributes"]["ifccad::layout"]["plotStyleSource"] = json!("/cad/d1/externalSource/4");
    assert!(load_ifccad_bytes(&serde_json::to_vec(&graph).unwrap(), Default::default()).is_err());
}
