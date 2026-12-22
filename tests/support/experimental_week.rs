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
    assert_eq!(again.id_counters.next_entity_id, 9);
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
