use ifccad::{
    experimental::{CompactCompression, EntityReplacement, Error, Uuid, UuidContext},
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
    let mut all = std::collections::HashSet::new();
    for parent in graph["data"].as_array().unwrap() {
        let path = parent["path"].as_str().unwrap();
        assert_eq!(uuid::Uuid::try_parse(path).unwrap().get_version_num(), 8);
        let owner = Uuid::try_parse(path).unwrap();
        assert!(all.insert(owner));
        if let Some(children) = parent["children"].as_object() {
            for (key, value) in children {
                let key = Uuid::try_parse(key).unwrap();
                assert_eq!(key.get_version_num(), 8);
                assert!(all.insert(key));
                let child = Uuid::try_parse(value.as_str().unwrap()).unwrap();
                let slot = ids.child_slot(child).unwrap();
                assert_eq!((slot.parent, slot.key), (owner, key));
            }
        }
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
                .map(|e| ids.child_slot(ids.entity(e.id()).unwrap()).unwrap().key)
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
    let a = ids
        .child_slot(ids.entity(1).unwrap())
        .unwrap()
        .key
        .to_string();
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
    assert!(
        matches!(load(&file), Err(Error::Graph(message)) if message.contains("duplicate CAD ownership"))
    );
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

#[test]
fn replacing_a_member_preserves_its_address_only_on_explicit_request() {
    let mut doc = native(NESTED);
    let (mut original, mut before) = experiment(&doc);
    let previous = original.entity(6).unwrap();
    let slot = original.child_slot(previous).unwrap();
    assert_eq!(slot.parent, original.block(1).unwrap());
    assert_ne!(previous, slot.key);
    let new_id = doc.id_counters.allocate_entity_id().unwrap();
    let change = EntityReplacement {
        previous: 6,
        replacement: new_id,
    };
    let entity = doc.blocks.iter_mut().find(|b| b.id == 1).unwrap().entities[0]
        .as_native_mut()
        .unwrap();
    assert_eq!(entity.id, 6);
    entity.id = new_id;
    let mut automatic = original.clone();
    automatic.encode(&doc).unwrap();
    let fresh = automatic
        .child_slot(automatic.entity(new_id).unwrap())
        .unwrap();
    assert_eq!(fresh.parent, slot.parent);
    assert_ne!(fresh.key, slot.key);
    let mut other = original.clone();
    let raw = other
        .encode_compact_replacing(&doc, &[change], CompactCompression::None)
        .unwrap();
    let (binary, _) = UuidContext::load(&raw, Default::default()).unwrap();
    assert_eq!(binary, other);
    assert_eq!(
        binary.child_slot(binary.entity(new_id).unwrap()),
        Some(slot)
    );
    let bytes = original.encode_replacing(&doc, &[change]).unwrap();
    let (mut saved, reopened) = UuidContext::load(&bytes, Default::default()).unwrap();
    let target = saved.entity(new_id).unwrap();
    assert!(saved.entity(6).is_none());
    assert_ne!(target, previous);
    assert_eq!(saved.child_slot(target), Some(slot));
    let mut after = serde_json::from_slice(&bytes).unwrap();
    let parent = slot.parent.to_string();
    assert_eq!(
        node(&mut before, &parent)["attributes"][DRAW],
        node(&mut after, &parent)["attributes"][DRAW]
    );
    assert_eq!(
        node(&mut after, &parent)["children"][slot.key.to_string()],
        target.to_string()
    );
    assert_eq!(saved.encode(&reopened).unwrap(), bytes);
}

#[test]
fn moving_an_entity_changes_only_its_membership() {
    let mut doc = native(include_bytes!("fixtures/ifccad/hello-paper-layouts.ifcx"));
    let (mut ids, _) = experiment(&doc);
    let moved = doc.model.entities.remove(0);
    let id = moved.id();
    let target = ids.entity(id).unwrap();
    let old = ids.child_slot(target).unwrap();
    let paper = ids.layout(doc.paper_layouts[0].id).unwrap();
    doc.paper_layouts[0].entities.push(moved);
    let mut rejected = ids.clone();
    let mut other = doc.clone();
    let new_id = other.id_counters.allocate_entity_id().unwrap();
    other.paper_layouts[0]
        .entities
        .last_mut()
        .unwrap()
        .as_native_mut()
        .unwrap()
        .id = new_id;
    assert!(
        matches!(rejected.encode_replacing(&other,&[EntityReplacement{previous:id,replacement:new_id}]),Err(Error::Graph(message)) if message.contains("between parents"))
    );
    assert_eq!(ids, rejected);
    let bytes = ids.encode(&doc).unwrap();
    let (loaded, edited) = UuidContext::load(&bytes, Default::default()).unwrap();
    let new = loaded.child_slot(target).unwrap();
    assert_eq!(loaded.entity(id), Some(target));
    assert_ne!(old.key, new.key);
    assert_eq!(new.parent, paper);
    assert_eq!(edited.paper_layouts[0].entities.last().unwrap().id(), id);
}

#[test]
fn stronger_layer_retargets_slots_without_changing_draw_order() {
    let (ids, mut graph) = experiment(&native(NESTED));
    let a = ids.entity(1).unwrap();
    let b = ids.entity(2).unwrap();
    let left = ids.child_slot(a).unwrap();
    let right = ids.child_slot(b).unwrap();
    // Swap two targets so both remain owned by exactly one CAD parent.
    graph["data"].as_array_mut().unwrap().push(json!({
        "path":left.parent,
        "children":{(left.key.to_string()):b,(right.key.to_string()):a}
    }));
    let (mut saved, doc) = load(&graph).unwrap();
    assert_eq!(doc.model.entities[0].id(), 2);
    assert_eq!(doc.model.entities[1].id(), 1);
    assert_eq!(saved.child_slot(b), Some(left));
    assert_eq!(saved.child_slot(a), Some(right));
    let bytes = saved.encode(&doc).unwrap();
    assert_eq!(
        UuidContext::load(&bytes, Default::default()).unwrap().0,
        saved
    );
}

#[test]
fn all_child_keys_are_distinct_from_nodes_and_other_authored_slots() {
    let (ids, base) = experiment(&native(NESTED));
    let model = ids.layout(1).unwrap();
    let slot = ids.child_slot(model).unwrap();
    let other = ids.child_slot(ids.entity(1).unwrap()).unwrap();
    for invalid in [
        "model".to_string(),
        Uuid::nil().to_string(),
        model.to_string(),
        other.key.to_string(),
    ] {
        let mut graph = base.clone();
        let children = node(&mut graph, &slot.parent.to_string())["children"]
            .as_object_mut()
            .unwrap();
        let target = children.remove(&slot.key.to_string()).unwrap();
        children.insert(invalid, target);
        assert!(matches!(load(&graph), Err(Error::Graph(_))));
    }
}

fn compact_check(doc: &IfccadDocument, compression: CompactCompression) {
    let mut ids = UuidContext::default();
    let raw = ids.encode_compact(doc, compression).unwrap();
    let (mut again, restored) = UuidContext::load(&raw, Default::default()).unwrap();
    assert_eq!(again, ids);
    assert_eq!(again.encode_compact(&restored, compression).unwrap(), raw);
    let json = again.encode(&restored).unwrap();
    let (parsed, as_json) = UuidContext::load(&json, Default::default()).unwrap();
    assert_eq!(parsed, ids);
    assert_eq!(as_json, restored);
}

#[test]
fn compact_preserves_attributes_and_ordered_dimension_parts() {
    for input in [
        GALLERY,
        include_bytes!("../conformance/next/ifccad/valid/dimension-graphics.ifcx").as_slice(),
    ] {
        let doc = native(input);
        compact_check(&doc, CompactCompression::None);
        #[cfg(feature = "ifccad-cbor-zstd")]
        compact_check(&doc, CompactCompression::Zstd);
    }
}

#[test]
fn compact_crosses_restarts_reorders_and_keeps_mixed_prefixes() {
    let mut doc = native(NESTED);
    let (mut context, _) = experiment(&doc);
    let initial = context.clone();
    for _ in 0..260 {
        let mut entity = doc.model.entities[0].clone();
        entity.as_native_mut().unwrap().id = doc.id_counters.allocate_entity_id().unwrap();
        doc.model.entities.push(entity);
    }
    doc.model.entities.reverse();
    let raw = context
        .encode_compact(&doc, CompactCompression::None)
        .unwrap();
    let (mut reopened, mut restored) = UuidContext::load(&raw, Default::default()).unwrap();
    assert_eq!(restored, doc);
    assert_eq!(reopened, context);
    let first = initial.entity(1).unwrap();
    assert_eq!(reopened.child_slot(first), initial.child_slot(first));
    restored.model.entities.reverse();
    restored.model.entities.truncate(5);
    reopened
        .encode_compact(&restored, CompactCompression::None)
        .unwrap();
    assert_eq!(reopened, initial);
}

#[test]
fn compact_rejects_trailing_or_damaged_input() {
    let mut c = UuidContext::default();
    let doc = native(NESTED);
    let mut bytes = c.encode_compact(&doc, CompactCompression::None).unwrap();
    for n in [7, 8, 9, 10, 12, bytes.len() / 2, bytes.len() - 1] {
        assert!(UuidContext::load(&bytes[..n], Default::default()).is_err());
    }
    bytes.push(0);
    assert!(UuidContext::load(&bytes, Default::default()).is_err());
    bytes[8] = 42;
    assert!(UuidContext::load(&bytes, Default::default()).is_err());
    #[cfg(feature = "ifccad-cbor-zstd")]
    {
        let mut frame = c.encode_compact(&doc, CompactCompression::Zstd).unwrap();
        *frame.last_mut().unwrap() ^= 1;
        assert!(UuidContext::load(&frame, Default::default()).is_err());
    }
}

#[cfg(feature = "ifccad-cbor-zstd")]
#[test]
#[ignore = "requires the local Foundation 0.15 JSON input"]
fn compact_foundation_strict_readback() {
    let src = std::fs::read(std::env::var_os("IFCCAD_FOUNDATION_JSON").unwrap()).unwrap();
    let doc = native(&src);
    compact_check(&doc, CompactCompression::Zstd);
}
