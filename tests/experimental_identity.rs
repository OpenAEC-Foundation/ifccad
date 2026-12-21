use ifccad::{
    experimental::{Error, UuidContext},
    load_ifccad_bytes, IfccadCompositionPolicy, IfccadDocument, IfccadReadOptions,
};
use serde_json::{json, Value};

const NESTED: &[u8] = include_bytes!("fixtures/ifccad/hello-nested-blocks.ifcx");
const GALLERY: &[u8] = include_bytes!("../examples/ifccad/attributes.ifcx");
const DRAW: &str = "ifccad::experiment::drawOrder";
const ATTR: &str = "ifccad::experiment::attributeOrder";

fn native(bytes: &[u8]) -> IfccadDocument {
    load_ifccad_bytes(bytes, Default::default())
        .unwrap()
        .into_document()
}

fn experiment(doc: &IfccadDocument) -> (UuidContext, Value) {
    let mut ids = UuidContext::default();
    let bytes = ids.encode(doc).unwrap();
    assert!(load_ifccad_bytes(&bytes, Default::default()).is_err());
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    (ids, json)
}

fn node<'a>(file: &'a mut Value, path: &str) -> &'a mut Value {
    file["data"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["path"] == path)
        .unwrap()
}

fn load(file: &Value) -> Result<(UuidContext, IfccadDocument), Error> {
    UuidContext::load(&serde_json::to_vec(file).unwrap(), Default::default())
}

#[test]
fn paths_survive_reordering_reopening_and_another_session() {
    let mut doc = native(NESTED);
    doc.layers[0].description = Some("/cad/d1/e1".into());
    let (ids, mut file) = experiment(&doc);
    let insert = ids.entity(3).unwrap();
    let target = ids.block(2).unwrap();
    let layout = ids.layout(doc.model.id).unwrap().to_string();
    assert_ne!(ids.entity(1), ids.block(1));
    assert_ne!(ids.entity(1), ids.layout(1));
    assert_eq!(
        node(&mut file, &insert.to_string())["attributes"]["ifccad::blockInstance"]["definition"],
        target.to_string()
    );
    let order = node(&mut file, &layout)["attributes"][DRAW]
        .as_array_mut()
        .unwrap();
    order.reverse();
    node(&mut file, &target.to_string())["attributes"][DRAW]
        .as_array_mut()
        .unwrap()
        .reverse();
    file["data"].as_array_mut().unwrap().reverse();
    let (mut current, mut edited) = load(&file).unwrap();
    assert_eq!(current, ids);
    doc.model.entities.reverse();
    doc.blocks
        .iter_mut()
        .find(|b| b.id == 2)
        .unwrap()
        .entities
        .reverse();
    assert_eq!(edited, doc);
    let mut extra = edited.model.entities.last().unwrap().clone();
    let id = edited.id_counters.allocate_entity_id().unwrap();
    extra.as_native_mut().unwrap().id = id;
    edited.model.entities.push(extra);
    let next = current.encode(&edited).unwrap();
    assert_eq!(current.entity(3), Some(insert));
    let created = current.entity(id).unwrap();
    assert_eq!(created.get_version_num(), 8);
    assert_eq!(created.as_u128() & 0xffff_ffff, 1);
    assert_ne!(created.as_u128() >> 32, insert.as_u128() >> 32);
    let (mut reopened, again) = UuidContext::load(&next, Default::default()).unwrap();
    assert_eq!(reopened, current);
    assert_eq!(again, edited);
    assert_eq!(reopened.encode(&again).unwrap(), next);
    edited.model.entities.pop();
    current.encode(&edited).unwrap();
    assert!(current.entity(id).is_none());
    assert_eq!(current, ids);
}

#[test]
fn complete_orders_include_empty_layouts_and_separate_attributes() {
    let doc = native(GALLERY);
    let (ids, mut graph) = experiment(&doc);
    let mut counts = (0, 0);
    for parent in graph["data"].as_array().unwrap() {
        let path = parent["path"].as_str().unwrap();
        assert_eq!(uuid::Uuid::try_parse(path).unwrap().get_version_num(), 8);
        let attrs = &parent["attributes"];
        if attrs.get("ifccad::blockInstance").is_some() {
            assert!(attrs.get(DRAW).is_none());
            assert!(attrs[ATTR].is_array());
            counts.0 += 1;
        }
    }
    for paper in &doc.paper_layouts {
        let owner = ids.layout(paper.id).unwrap().to_string();
        let order = &node(&mut graph, &owner)["attributes"][DRAW];
        assert_eq!(
            order,
            &json!(paper
                .entities
                .iter()
                .map(|e| ids.entity(e.id()).unwrap())
                .collect::<Vec<_>>())
        );
        if paper.entities.is_empty() || paper.entities.len() > 10 {
            counts.1 += 1;
        }
    }
    assert!(counts.0 > 0);
    assert_eq!(counts.1, 2);
    assert_eq!(load(&graph).unwrap().0, ids);
    let parent = graph["data"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["attributes"][ATTR].is_array())
        .unwrap();
    parent["attributes"][ATTR] = json!([ids.entity(1).unwrap()]);
    assert!(matches!(load(&graph), Err(Error::Order { .. })));
}

#[test]
fn invalid_membership_and_missing_or_stale_orders_are_rejected_after_composition() {
    let doc = native(NESTED);
    let (ids, graph) = experiment(&doc);
    let parent = ids.layout(doc.model.id).unwrap().to_string();
    let a = ids.entity(1).unwrap().to_string();
    let b = ids.entity(2).unwrap().to_string();
    for invalid in [
        json!([a, a]),
        json!([a]),
        json!([a, ids.entity(6).unwrap()]),
        json!(null),
    ] {
        let mut file = graph.clone();
        file["data"]
            .as_array_mut()
            .unwrap()
            .push(json!({"path":parent,"attributes":{(DRAW):invalid}}));
        assert!(matches!(load(&file), Err(Error::Order { .. })));
    }
    let mut file = graph.clone();
    node(&mut file, &parent)["attributes"]
        .as_object_mut()
        .unwrap()
        .remove(DRAW);
    assert!(matches!(load(&file), Err(Error::Order { .. })));
    let mut file = graph.clone();
    node(&mut file, &parent)["children"][&a] = json!(b);
    assert!(matches!(load(&file), Err(Error::Order { .. })));
    let mut file = graph;
    let mut order = node(&mut file, &parent)["attributes"][DRAW].clone();
    order.as_array_mut().unwrap().reverse();
    file["data"]
        .as_array_mut()
        .unwrap()
        .push(json!({"path":parent,"attributes":{(DRAW):order}}));
    assert_eq!(load(&file).unwrap().1.model.entities[0].id(), 5);
    assert!(UuidContext::load(
        &serde_json::to_vec(&file).unwrap(),
        IfccadReadOptions {
            composition_policy: IfccadCompositionPolicy::RejectConflicts
        }
    )
    .is_err());
}

#[test]
fn failed_save_preserves_the_previous_bindings() {
    let mut doc = native(NESTED);
    let (mut ids, mut graph) = experiment(&doc);
    let before = ids.clone();
    let mut other = doc.clone();
    other.header.id.push_str("-other");
    assert!(ids.encode(&other).is_err());
    let mut duplicate = graph.clone();
    node(&mut duplicate, &ids.entity(1).unwrap().to_string())["attributes"]
        ["ifccad::experiment::nativeId"] = json!(2);
    assert!(
        matches!(load(&duplicate),Err(Error::Graph(message)) if message.contains("duplicate native identity"))
    );
    doc.model.entities.push(doc.model.entities[0].clone());
    assert!(ids.encode(&doc).is_err());
    assert_eq!(ids, before);
    let one = ids.entity(1).unwrap().to_string();
    node(&mut graph, &one)["path"] = json!(format!("{one}/child"));
    assert!(load(&graph).is_err());
}
