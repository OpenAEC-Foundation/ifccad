use super::*;
use ifccad::experimental::WeekSchema;
use std::collections::BTreeMap;

const HOUSE: &[u8] = include_bytes!("../fixtures/week/ifccad-huis.ifcx");
const ATTRIBUTES: &[u8] = include_bytes!("../fixtures/week/ifccad-blokattributen.ifcx");
const PIN: &[u8] = include_bytes!("../../schemas/drafts/ifccad-week.ifcx");

fn nodes(graph: &Value) -> BTreeMap<&str, &Value> {
    let data = graph["data"].as_array().unwrap();
    let result: BTreeMap<_, _> = data
        .iter()
        .map(|n| (n["path"].as_str().unwrap(), n))
        .collect();
    assert_eq!(result.len(), data.len());
    result
}

pub(super) fn assert_graph(original: &Value, actual: &Value) {
    for k in ["imports", "schemas", "header"] {
        assert_eq!(original[k], actual[k], "{k}");
    }
    let actual = nodes(actual);
    let original = nodes(original);
    assert_eq!(original.len(), actual.len());
    for (p, n) in original {
        assert_eq!(n, actual[p], "{p}");
    }
}

#[test]
fn shared_examples_load_without_a_sidecar_and_retain_the_whole_authored_graph() {
    for (bytes, count) in [(HOUSE, 166), (ATTRIBUTES, 84)] {
        let input: Value = serde_json::from_slice(bytes).unwrap();
        assert_eq!(nodes(&input).len(), count);
        let (mut c, d) = UuidContext::load(bytes, Default::default()).unwrap();
        let json = c.encode(&d).unwrap();
        assert_graph(&input, &serde_json::from_slice(&json).unwrap());
        let binary = c.encode_compact(&d, CompactCompression::None).unwrap();
        let (mut reopened, again) = UuidContext::load(&binary, Default::default()).unwrap();
        assert_eq!(again, d);
        assert_eq!(reopened, c);
        assert_eq!(reopened.encode(&again).unwrap(), json);
    }
}

fn release() -> Value {
    let mut schema: Value = serde_json::from_slice(PIN).unwrap();
    schema["header"]["dataVersion"] = json!("2026.52.2");
    schema["header"]["openaecSchema"] = json!("2026.52.2");
    schema["header"]["id"]=json!("https://github.com/OpenAEC-Foundation/ifcx-schema/releases/download/v2026.52.2/openaec.ifcx");
    schema
}

#[test]
fn numbered_import_requires_matching_declarations_and_survives_binary_saves() {
    let mut candidate = release();
    let pin = WeekSchema::from_ifcx(&serde_json::to_vec(&candidate).unwrap()).unwrap();
    let mut graph: Value = serde_json::from_slice(ATTRIBUTES).unwrap();
    graph["imports"][0]["uri"] = json!(pin.uri());
    let bytes = serde_json::to_vec(&graph).unwrap();
    assert!(UuidContext::load(&bytes, Default::default()).is_err());
    let (mut c, d) = UuidContext::load_with_schema(&bytes, Default::default(), &pin).unwrap();
    let snapshot = c.encode_compact(&d, CompactCompression::None).unwrap();
    assert!(UuidContext::load(&snapshot, Default::default()).is_err());
    let (mut c, d) = UuidContext::load_with_schema(&snapshot, Default::default(), &pin).unwrap();
    assert_eq!(c.schema(), &pin);
    assert_graph(
        &graph,
        &serde_json::from_slice(&c.encode(&d).unwrap()).unwrap(),
    );
    let new = UuidContext::with_schema(pin.clone())
        .encode(&native(NESTED))
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&new).unwrap()["imports"],
        graph["imports"]
    );
    candidate["schemas"]["ifccad::entity::layer"] = json!({});
    assert!(WeekSchema::from_ifcx(&serde_json::to_vec(&candidate).unwrap()).is_err());
    let mut wrong = release();
    wrong["header"]["id"] = json!("https://example.invalid/openaec.ifcx");
    assert!(WeekSchema::from_ifcx(&serde_json::to_vec(&wrong).unwrap()).is_err());
}

#[test]
fn rejects_stale_metadata_malformed_bindings_and_old_roundoff_tuples() {
    let src: Value = serde_json::from_slice(ATTRIBUTES).unwrap();
    for field in ["nextEntityId", "profileVersion"] {
        let mut bad = src.clone();
        bad["data"][0]["attributes"]["ifccad::drawing"][field] = json!(1);
        assert!(load(&bad).is_err());
    }
    for (k, v) in [
        (
            "ifccad::attribute::detachedIdentity",
            json!({"path":"broken"}),
        ),
        ("ifccad::transform::roundoff", json!([[0, 1.0, 1.0]])),
    ] {
        let mut bad = src.clone();
        let n = bad["data"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|n| n["attributes"].get(k).is_some())
            .unwrap();
        n["attributes"][k] = v;
        assert!(load(&bad).is_err());
    }
}

#[test]
fn allocation_watermarks_are_local_and_never_part_of_a_drawing() {
    let mut d = native(NESTED);
    d.id_counters.next_entity_id = 1_000_000;
    let (mut c, g) = experiment(&d);
    let s = g.to_string();
    for k in [
        "ifccad::bridge::",
        "ifccad::experiment::",
        "nextEntityId",
        "profileVersion",
        "/cad/",
    ] {
        assert!(!s.contains(k));
    }
    c.recompose(&mut d).unwrap();
    assert_eq!(d.id_counters.next_entity_id, 1_000_000);
    let (mut fresh, mut again) = load(&g).unwrap();
    assert_eq!(
        again.id_counters.next_entity_id,
        16 + g["data"].as_array().unwrap().len() as u64 - 1
    );
    assert_graph(
        &g,
        &serde_json::from_slice(&fresh.encode(&again).unwrap()).unwrap(),
    );
    let id = again.id_counters.allocate_entity_id().unwrap();
    assert!(fresh.entity(id).is_none());
}

#[test]
fn table_references_follow_objects_while_cell_style_ids_remain_local() {
    let mut raw: Value = serde_json::from_slice(GALLERY).unwrap();
    let root = node(&mut raw, "/cad/d1");
    root["children"]["tableStyle35"] = json!("/cad/d1/tableStyle/35");
    root["attributes"]["ifccad::drawing"]["nextTableStyleId"] = json!(36);
    raw["data"].as_array_mut().unwrap().push(json!({
        "path":"/cad/d1/tableStyle/35",
        "attributes":{"ifccad::tableStyle":{"name":"Schedule","flowDirection":"topToBottom",
         "cellStyles":[{"id":35,"name":"Note","format":{"textStyleId":1,"textHeight":2.5}}]}}
    }));
    let a = node(&mut raw, "/cad/d1/e19")["attributes"]
        .as_object_mut()
        .unwrap();
    a.retain(|name, _| name == "ifccad::entity");
    a.insert(
        PLACEMENT.into(),
        json!({"origin":[0.,0.,0.],"xAxis":[1.,0.,0.],"yAxis":[0.,1.,0.]}),
    );
    a.insert(
        "ifccad::table".into(),
        json!({
            "styleId":35,"columns":[{"width":10.}],
            "rows":[{"height":5.,"cells":[{"styleId":35,"contents":[
              {"kind":"value","value":{"kind":"object","value":20}},
              {"kind":"value","value":{"kind":"integer","value":20}}
            ]}]}]
        }),
    );
    let doc = native(&serde_json::to_vec(&raw).unwrap());
    let (mut ids, mut g) = experiment(&doc);
    let mut reordered = g.clone();
    reordered["data"].as_array_mut().unwrap().reverse();
    let (mut reopened, again) = load(&reordered).unwrap();
    assert_graph(
        &g,
        &serde_json::from_slice(&reopened.encode(&again).unwrap()).unwrap(),
    );
    let raw = ids.encode_compact(&doc, CompactCompression::None).unwrap();
    assert_eq!(
        UuidContext::load(&raw, Default::default()).unwrap().1,
        again
    );
    let path = ids.entity(19).unwrap().to_string();
    let table = &node(&mut g, &path)["attributes"]["ifccad::table"];
    let style = table["styleId"].as_str().unwrap().to_owned();
    assert_eq!(
        table["rows"][0]["cells"][0]["contents"][0]["value"]["value"],
        json!(ids.entity(20).unwrap())
    );
    assert_eq!(table["rows"][0]["cells"][0]["styleId"], 35);
    assert_eq!(
        table["rows"][0]["cells"][0]["contents"][1]["value"]["value"],
        20
    );
    let text_style = node(&mut g, &style)["attributes"]["ifccad::tableStyle"]["cellStyles"][0]
        ["format"]["textStyleId"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(node(&mut g, &text_style)["attributes"]["ifccad::textStyle"].is_object());
    node(&mut g, &path)["attributes"]["ifccad::table"]["styleId"] = json!(text_style);
    assert!(load(&g).is_err());
    node(&mut g, &path)["attributes"]["ifccad::table"]["styleId"] = json!(1);
    assert!(load(&g).is_err());
}

#[test]
fn fresh_sessions_share_handles_across_cad_domains_and_new_objects() {
    use ifccad::IfccadIdAllocation;
    let (mut context, mut doc) = UuidContext::load(ATTRIBUTES, Default::default()).unwrap();
    let mut handles = std::collections::BTreeSet::new();
    let mut check = |id| {
        assert!(
            id >= 16 && handles.insert(id),
            "reserved or repeated handle {id}"
        );
    };
    check(doc.model.id);
    for item in &doc.paper_layouts {
        check(item.id);
    }
    for item in &doc.layers {
        check(item.id);
    }
    for item in &doc.blocks {
        check(item.id);
    }
    for item in &doc.line_patterns {
        check(item.id.0);
    }
    for item in &doc.text_styles {
        check(item.id.0);
    }
    for item in &doc.dimension_styles {
        check(item.id.0);
    }
    for item in &doc.model_windows {
        check(item.id.0);
    }
    for item in &doc.annotation_scales {
        check(item.id.0);
    }
    let mut attributes = 0;
    for entity in doc
        .model
        .entities
        .iter()
        .chain(doc.blocks.iter().flat_map(|b| &b.entities))
        .chain(doc.paper_layouts.iter().flat_map(|p| &p.entities))
    {
        check(entity.id());
        if let Some(ifccad::IfccadEntityKind::BlockInstance {
            attributes: values, ..
        }) = entity.as_native().map(|n| &n.kind)
        {
            for a in values {
                check(a.id);
                attributes += 1;
            }
        }
    }
    assert_eq!(attributes, 32);
    let next = doc.id_counters.next_entity_id;
    assert_eq!(handles, (16..next).collect());
    let mut layer = doc.layers[0].clone();
    layer.name = "Another layer".into();
    layer.id = doc.id_counters.allocate_layer_id().unwrap();
    assert_eq!(layer.id, next);
    doc.layers.push(layer);
    let mut text = doc.text_styles[0].clone();
    text.id = doc.id_counters.allocate_text_style_id().unwrap();
    text.name = "Another style".into();
    assert_eq!(text.id.0, next + 1);
    doc.text_styles.push(text);
    context.recompose(&mut doc).unwrap();
    assert_eq!(doc.id_counters.allocation, IfccadIdAllocation::DrawingWide);
    assert_eq!(doc.id_counters.allocate_entity_id().unwrap(), next + 2);
    let json = context.encode(&doc).unwrap();
    let compact = context
        .encode_compact(&doc, CompactCompression::None)
        .unwrap();
    assert_eq!(
        UuidContext::load(&json, Default::default()).unwrap(),
        UuidContext::load(&compact, Default::default()).unwrap()
    );
    assert_eq!(doc.id_counters.allocate_block_id().unwrap(), next + 3);
    let native_json = ifccad::encode_ifccad_document(&doc).unwrap();
    assert_eq!(
        native(native_json.bytes()).id_counters.allocation,
        IfccadIdAllocation::PerDomain
    );
    ifccad::encode_ifccad_cbor_document(&doc).unwrap();
}

#[test]
fn shared_allocation_observes_reservations_and_exhaustion_is_atomic() {
    let (_, mut doc) = UuidContext::load(HOUSE, Default::default()).unwrap();
    let ids = &mut doc.id_counters;
    ids.next_annotation_scale_id = 1000;
    assert_eq!(ids.allocate_block_id().unwrap(), 1000);
    assert_eq!(ids.allocate_layout_id().unwrap(), 1001);
    ids.next_table_style_id = u64::MAX;
    let before = *ids;
    assert!(ids.allocate_entity_id().is_err());
    assert_eq!(*ids, before);
}

#[test]
fn remapping_lexical_layer_numbers_does_not_reorder_snapshot_records() {
    // Native 0.15 reloads layers by the lexical order of their numeric paths.
    // 1, 10, 2 can become 16, 18, 17 in the shared handle range.
    let mut doc = native(NESTED);
    let mut layer = doc.layers[1].clone();
    layer.id = 10;
    layer.name = "Layer 10".into();
    doc.layers.insert(2, layer);
    doc.id_counters.next_layer_id = 11;
    let (mut original, graph) = experiment(&doc);
    let raw = original
        .encode_compact(&doc, CompactCompression::None)
        .unwrap();
    let (mut fresh, again) = load(&graph).unwrap();
    let round: Value = serde_json::from_slice(&fresh.encode(&again).unwrap()).unwrap();
    assert_graph(&graph, &round);
    let paths = |g: &Value| {
        g["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n["path"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(paths(&graph), paths(&round));
    assert_eq!(
        raw,
        fresh
            .encode_compact(&again, CompactCompression::None)
            .unwrap()
    );
}

#[test]
fn manually_reusing_a_handle_across_domains_fails_before_commit() {
    let (mut c, mut doc) = UuidContext::load(HOUSE, Default::default()).unwrap();
    let before = c.clone();
    let mut layer = doc.layers[0].clone();
    layer.name = "Duplicate handle".into();
    for invalid in [doc.model.id, 15] {
        layer.id = invalid;
        doc.layers.push(layer.clone());
        assert!(matches!(c.encode(&doc),Err(Error::Graph(s)) if s.contains("CAD handle")));
        assert_eq!(before, c);
        doc.layers.pop();
    }
}
