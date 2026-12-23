use ifccad::{
    experimental::{CompactCompression, EntityReplacement, Error, Uuid, UuidContext},
    load_ifccad_bytes, IfccadCompositionPolicy, IfccadDocument, IfccadEntityKind,
    IfccadExternalSource, IfccadExternalSourceContent, IfccadExternalSourceLocation, IfccadImage,
    IfccadMesh, IfccadReadOptions,
};
use serde_json::{json, Value};

const NESTED: &[u8] = include_bytes!("fixtures/ifccad/hello-nested-blocks.ifcx");
const GALLERY: &[u8] = include_bytes!("../examples/ifccad/attributes.ifcx");
const DRAW: &str = "ifccad::drawOrder";
const ATTR: &str = "ifccad::attributeOrder";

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
fn additional_content_survives_native_saves_and_blocks_lossy_uuid_saves() {
    let mut doc = native(NESTED);
    let mut ids = UuidContext::default();
    let before = ids.encode(&doc).unwrap();
    let path = format!("/cad/d{}/e{}", doc.drawing_id, doc.model.entities[0].id());
    doc.ifcx
        .nodes
        .entry(path)
        .or_default()
        .attributes
        .insert("dwg::handles".into(), json!(["12", "13"]));
    let saved = ifccad::encode_ifccad_document(&doc).unwrap();
    assert_eq!(native(saved.bytes()).ifcx, doc.ifcx);
    let binary = ifccad::encode_ifccad_cbor_document(&doc).unwrap();
    let reopened = ifccad::load_ifccad_cbor_bytes(binary.bytes(), Default::default()).unwrap();
    assert_eq!(reopened.document().ifcx, doc.ifcx);
    let original = doc.clone();
    for attempt in [
        ids.encode(&doc).map(|_| ()),
        ids.encode_compact(&doc, CompactCompression::None)
            .map(|_| ()),
        ids.recompose(&mut doc),
    ] {
        assert!(matches!(attempt, Err(Error::Graph(s)) if s.contains("additional IFCX content")));
    }
    assert_eq!(doc, original);
    doc.ifcx = Default::default();
    assert_eq!(ids.encode(&doc).unwrap(), before);
}

#[test]
fn mesh_and_image_reopen_with_their_uuid_references() {
    for bytes in [
        include_bytes!("../conformance/next/ifccad/valid/mesh.ifcx").as_slice(),
        include_bytes!("../conformance/next/ifccad/valid/image.ifcx").as_slice(),
    ] {
        let doc = native(bytes);
        let (mut ids, file) = experiment(&doc);
        let (mut reopened, restored) = load(&file).unwrap();
        let saved: Value = serde_json::from_slice(&reopened.encode(&restored).unwrap()).unwrap();
        assert_eq!(saved, file);
        let compact = ids.encode_compact(&doc, CompactCompression::None).unwrap();
        let (_, other) = UuidContext::load(&compact, Default::default()).unwrap();
        assert_eq!(other, restored);
    }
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
        node(&mut file, &insert.to_string())["inherits"]["block"],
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
    let mut reversed = ids.inherited_members(insert).unwrap().to_vec();
    reversed.reverse();
    assert_eq!(current.inherited_members(insert).unwrap(), reversed);
    let reordered = current.clone();
    doc.model.entities.reverse();
    doc.blocks
        .iter_mut()
        .find(|b| b.id == 2)
        .unwrap()
        .entities
        .reverse();
    let expected = ids.clone().encode(&doc).unwrap();
    week::assert_graph(&file, &serde_json::from_slice(&expected).unwrap());
    week::assert_graph(
        &file,
        &serde_json::from_slice(&current.encode(&edited).unwrap()).unwrap(),
    );
    let mut extra = edited.model.entities.last().unwrap().clone();
    let id = edited.id_counters.allocate_entity_id().unwrap();
    extra.as_native_mut().unwrap().id = id;
    edited.model.entities.push(extra);
    let next = current.encode(&edited).unwrap();
    assert_eq!(current.entity(edited.model.entities[2].id()), Some(insert));
    let created = current.entity(id).unwrap();
    assert_eq!(created.get_version_num(), 8);
    assert_eq!(created.as_u128() & 0xffff_ffff, 1);
    assert_ne!(created.as_u128() >> 32, insert.as_u128() >> 32);
    let (mut reopened, again) = UuidContext::load(&next, Default::default()).unwrap();
    assert_eq!(
        reopened.entity(again.model.entities.last().unwrap().id()),
        Some(created)
    );
    assert_eq!(reopened.child_slot(created), current.child_slot(created));
    assert_eq!(reopened.encode(&again).unwrap(), next);
    edited.model.entities.pop();
    current.encode(&edited).unwrap();
    assert!(current.entity(id).is_none());
    assert_eq!(current, reordered);
}

#[test]
fn complete_orders_include_empty_layouts_and_separate_attributes() {
    let doc = native(GALLERY);
    let (ids, mut graph) = experiment(&doc);
    let mut counts = (0, 0);
    let mut all = std::collections::HashSet::new();
    for parent in graph["data"].as_array().unwrap() {
        let path = parent["path"].as_str().unwrap();
        if path.contains('/') {
            continue;
        }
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
        assert!(attrs.get("ifccad::blockInstance").is_none());
        if parent["inherits"]["block"].is_string() {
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
    let (mut reopened, loaded) = load(&graph).unwrap();
    week::assert_graph(
        &graph,
        &serde_json::from_slice(&reopened.encode(&loaded).unwrap()).unwrap(),
    );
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
    let (loaded, reordered) = load(&file).unwrap();
    assert_eq!(
        loaded.entity(reordered.model.entities[0].id()),
        ids.entity(5)
    );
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
        ["ifccad::bridge::nativeId"] = json!(2);
    assert!(
        matches!(load(&duplicate),Err(Error::Graph(message)) if message.contains("undeclared CAD property"))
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
    let target = other.entity(new_id).unwrap();
    assert_eq!(binary.child_slot(target), Some(slot));
    let bytes = original.encode_replacing(&doc, &[change]).unwrap();
    let (mut saved, reopened) = UuidContext::load(&bytes, Default::default()).unwrap();
    // Independent edits issue independent UUIDs, both retaining the requested slot.
    let target = original.entity(new_id).unwrap();
    assert!(saved.child_slot(previous).is_none());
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
    // The fixture also tests native-only metadata. Check that the adapter
    // refuses it, then use just the CAD entities for the membership test.
    let mut context = UuidContext::default();
    assert!(matches!(context.encode(&doc), Err(Error::Graph(message))
        if message.contains("additional IFCX content")));
    let note = doc.ifcx.nodes.remove("/cad/d1/layout/3").unwrap();
    assert_eq!(note.attributes["example::note"], "retained");
    assert!(doc.ifcx.is_empty());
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
    assert_eq!(
        loaded.entity(edited.paper_layouts[0].entities.last().unwrap().id()),
        Some(target)
    );
    assert_ne!(old.key, new.key);
    assert_eq!(new.parent, paper);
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
    assert_eq!(saved.entity(doc.model.entities[0].id()), Some(b));
    assert_eq!(saved.entity(doc.model.entities[1].id()), Some(a));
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
    assert_eq!(again.encode_compact(&restored, compression).unwrap(), raw);
    let json = again.encode(&restored).unwrap();
    let (parsed, as_json) = UuidContext::load(&json, Default::default()).unwrap();
    assert_eq!(parsed, again);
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
    let (mut context, original) = experiment(&doc);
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
    assert_eq!(
        reopened
            .encode_compact(&restored, CompactCompression::None)
            .unwrap(),
        raw
    );
    for (a, b) in doc.model.entities.iter().zip(&restored.model.entities) {
        assert_eq!(context.entity(a.id()), reopened.entity(b.id()));
    }
    let first = initial.entity(1).unwrap();
    assert_eq!(reopened.child_slot(first), initial.child_slot(first));
    restored.model.entities.reverse();
    restored.model.entities.truncate(5);
    reopened
        .encode_compact(&restored, CompactCompression::None)
        .unwrap();
    week::assert_graph(
        &original,
        &serde_json::from_slice(&reopened.encode(&restored).unwrap()).unwrap(),
    );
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

const OP: &str = "usd::xformop";
const HEIGHT: &str = "ifccad::text::height";
const TAG: &str = "ifccad::attribute::tag";

// Fixture numbers belong to the origin session. A fresh projection resolves
// those same objects through their persistent UUIDs, including INSERT attributes.
fn rebound(source: &UuidContext, fresh: &UuidContext, doc: &IfccadDocument, original: u64) -> u64 {
    let path = source.entity(original).unwrap();
    (0..doc.id_counters.next_entity_id)
        .find(|id| fresh.entity(*id) == Some(path))
        .unwrap()
}

fn value(doc: &IfccadDocument, id: u64) -> &ifccad::IfccadAttributeValue {
    doc.model
        .entities
        .iter()
        .filter_map(|e| match &e.as_native()?.kind {
            ifccad::IfccadEntityKind::BlockInstance { attributes, .. } => {
                attributes.iter().find(|x| x.id == id).map(|x| &x.value)
            }
            _ => None,
        })
        .next()
        .unwrap()
}

#[test]
fn direct_definition_has_no_wrapper_or_repeated_geometry() {
    let (ids, mut g) = experiment(&native(GALLERY));
    let instance = ids.entity(1).unwrap();
    let template = ids.entity(44).unwrap();
    let slot = ids.child_slot(template).unwrap().key;
    let address = format!("{instance}/{slot}");
    assert_eq!(
        ids.attribute_path(ids.entity(2).unwrap()),
        Some(address.as_str())
    );
    assert_eq!(ids.block_definition(instance), ids.block(1));
    assert_eq!(ids.inherited_members(instance).unwrap()[0], template);
    let n = node(&mut g, &instance.to_string());
    assert!(n.get("children").is_none());
    assert!(n["attributes"].get(OP).is_none());
    assert_eq!(n["attributes"][ATTR][0], slot.to_string());
    let s = g.to_string();
    for forbidden in [
        "ifccad::geom::placement",
        "ifccad::blockInstance",
        "BlockPrototype",
        "/Body/",
    ] {
        assert!(!s.contains(forbidden));
    }
    let mirrored = ids.entity(10).unwrap().to_string();
    let op = &node(&mut g, &mirrored)["attributes"][OP]["transform"];
    assert_eq!(op[3][0], 130.);
    assert!(op[0][0].as_f64().unwrap() < 0.);
    let path = ids.attribute_path(ids.entity(12).unwrap()).unwrap();
    let local = &node(&mut g, path)["attributes"][OP]["transform"];
    assert!(local[3][0].as_f64().unwrap().abs() > 1.);
    let (mut reopened, projection) = load(&g).unwrap();
    week::assert_graph(
        &g,
        &serde_json::from_slice(&reopened.encode(&projection).unwrap()).unwrap(),
    );
    for target in [template, instance, Uuid::nil()] {
        let mut copy = g.clone();
        node(&mut copy, &mirrored)["inherits"]["block"] = json!(target);
        assert!(load(&copy).is_err());
    }
    node(&mut g, &address)["path"] = json!(format!(
        "{instance}/{}",
        ids.child_slot(ids.entity(46).unwrap()).unwrap().key
    ));
    assert!(load(&g).is_err());
}

#[test]
fn sparse_properties_survive_compact_saves_and_explicit_sync_exceptions() {
    let (ids, mut g) = experiment(&native(GALLERY));
    let path = ids.attribute_path(ids.entity(2).unwrap()).unwrap();
    let attrs = node(&mut g, path)["attributes"].as_object_mut().unwrap();
    attrs.remove(TAG);
    attrs.remove(HEIGHT);
    let def = ids.entity(44).unwrap().to_string();
    node(&mut g, &def)["attributes"][TAG] = json!("AFTER");
    node(&mut g, &def)["attributes"][HEIGHT] = json!(4.);
    let (mut current, doc) = load(&g).unwrap();
    let code = rebound(&ids, &current, &doc, 2);
    let sibling = rebound(&ids, &current, &doc, 11);
    assert_eq!(value(&doc, code).tag, "AFTER");
    assert_eq!(value(&doc, sibling).tag, value(&native(GALLERY), 11).tag);
    assert_eq!(
        value(&doc, code).text.content,
        value(&native(GALLERY), 2).text.content
    );
    let raw = current
        .encode_compact(&doc, CompactCompression::None)
        .unwrap();
    let (mut saved, doc) = UuidContext::load(&raw, Default::default()).unwrap();
    let mut round: Value = serde_json::from_slice(&saved.encode(&doc).unwrap()).unwrap();
    let attrs = &node(&mut round, path)["attributes"];
    assert!(attrs.get(TAG).is_none() && attrs.get(HEIGHT).is_none());
    node(&mut round, &def)["attributes"][TAG] = json!("TWICE");
    assert_eq!(value(&load(&round).unwrap().1, code).tag, "TWICE");
    let mut edited = doc;
    let definition = edited
        .blocks
        .iter_mut()
        .flat_map(|b| &mut b.entities)
        .find(|e| saved.entity(e.id()) == ids.entity(44))
        .unwrap();
    let ifccad::IfccadEntityKind::AttributeDefinition(def) =
        &mut definition.as_native_mut().unwrap().kind
    else {
        panic!()
    };
    def.tag = "EDIT".into();
    saved.recompose(&mut edited).unwrap();
    assert_eq!(value(&edited, code).tag, "EDIT");
    assert_eq!(value(&edited, sibling).tag, value(&native(GALLERY), 11).tag);
    let bytes = saved.encode(&edited).unwrap();
    assert_eq!(
        UuidContext::load(&bytes, Default::default()).unwrap().1,
        edited
    );
    let ifccad::IfccadEntityKind::BlockInstance { attributes, .. } = &mut edited
        .model
        .entities
        .iter_mut()
        .find(|e| saved.entity(e.id()) == ids.entity(1))
        .unwrap()
        .as_native_mut()
        .unwrap()
        .kind
    else {
        panic!()
    };
    attributes[0].value.tag = "OVERRIDE".into();
    saved.recompose(&mut edited).unwrap();
    let mut graph: Value = serde_json::from_slice(&saved.encode(&edited).unwrap()).unwrap();
    assert_eq!(node(&mut graph, path)["attributes"][TAG], "OVERRIDE");
}

#[test]
fn planar_reset_preserves_mirror_and_rejects_non_rigid_multiline() {
    let (ids, mut g) = experiment(&native(GALLERY));
    let path = ids.attribute_path(ids.entity(11).unwrap()).unwrap();
    node(&mut g, path)["attributes"]
        .as_object_mut()
        .unwrap()
        .remove(OP);
    let (mut c, doc) = load(&g).unwrap();
    let t = &value(&doc, rebound(&ids, &c, &doc, 11)).text;
    assert!(t.backward);
    assert!((t.rotation - 0.15).abs() < 1e-12);
    let mut again: Value = serde_json::from_slice(&c.encode(&doc).unwrap()).unwrap();
    assert!(node(&mut again, path)["attributes"].get(OP).is_none());
    let room = ids.attribute_path(ids.entity(12).unwrap()).unwrap();
    node(&mut g, room)["attributes"]
        .as_object_mut()
        .unwrap()
        .remove(OP);
    assert!(matches!(load(&g),Err(Error::Graph(s)) if s.contains("MText")));
}

#[test]
fn no_binding_is_inferred_from_matching_or_duplicate_tags() {
    let mut raw: Value = serde_json::from_slice(GALLERY).unwrap();
    for id in [2, 3] {
        let a =
            &mut node(&mut raw, &format!("/cad/d1/e{id}"))["attributes"]["ifccad::blockAttribute"];
        a.as_object_mut().unwrap().remove("definition");
        a["tag"] = json!("CODE");
    }
    let doc = native(&serde_json::to_vec(&raw).unwrap());
    let (ids, mut g) = experiment(&doc);
    let n = node(&mut g, &ids.entity(1).unwrap().to_string());
    assert_eq!(n["children"].as_object().unwrap().len(), 2);
    for id in [2, 3] {
        assert_eq!(ids.attribute_path(ids.entity(id).unwrap()), None);
    }
    let (mut current, restored) = load(&g).unwrap();
    week::assert_graph(
        &g,
        &serde_json::from_slice(&current.encode(&restored).unwrap()).unwrap(),
    );
    compact_check(&doc, CompactCompression::None);
}

#[test]
fn ambiguous_explicit_links_never_select_a_winner_by_order() {
    let mut raw: Value = serde_json::from_slice(GALLERY).unwrap();
    node(&mut raw, "/cad/d1/e4")["attributes"]["ifccad::blockAttribute"]["definition"] =
        json!("/cad/d1/e44");
    let mut doc = native(&serde_json::to_vec(&raw).unwrap());
    let (mut ids, _) = experiment(&doc);
    let before = ids.clone();
    let ifccad::IfccadEntityKind::BlockInstance { attributes, .. } = &mut doc
        .model
        .entities
        .iter_mut()
        .find(|e| e.id() == 1)
        .unwrap()
        .as_native_mut()
        .unwrap()
        .kind
    else {
        panic!()
    };
    attributes.reverse();
    let bytes = ids.encode_compact(&doc, CompactCompression::None).unwrap();
    let (saved, again) = UuidContext::load(&bytes, Default::default()).unwrap();
    let expected = ids.encode(&doc).unwrap();
    week::assert_graph(
        &serde_json::from_slice(&expected).unwrap(),
        &serde_json::from_slice(&saved.clone().encode(&again).unwrap()).unwrap(),
    );
    for id in [2, 4] {
        let uid = ids.entity(id).unwrap();
        assert_eq!(before.attribute_path(uid), None);
        assert_eq!(saved.attribute_path(uid), None);
        let attr = value(&again, rebound(&ids, &saved, &again, id));
        assert_eq!(saved.entity(attr.definition_id.unwrap()), ids.entity(44));
    }
}

#[test]
fn reject_bad_matrices_and_disagreeing_signed_factors() {
    let (ids, g) = experiment(&native(GALLERY));
    let path = ids.entity(10).unwrap().to_string();
    for (row, col, x) in [(0, 3, 1.), (3, 3, 0.), (0, 0, 2.), (2, 2, 0.)] {
        let mut copy = g.clone();
        node(&mut copy, &path)["attributes"][OP]["transform"][row as usize][col as usize] =
            json!(x);
        assert!(load(&copy).is_err());
    }
}

const OLD_PLACED: &str = "ifccad::experiment::placed";
const PLACEMENT: &str = "ifccad::geom::placement";

#[test]
fn payload_recovers_identity_without_a_marker() {
    let mut raw: Value = serde_json::from_slice(NESTED).unwrap();
    let identity = json!({"origin":[0.,0.,0.],"xAxis":[1.,0.,0.],"yAxis":[0.,1.,0.]});
    for id in [2, 4] {
        node(&mut raw, &format!("/cad/d1/e{id}"))["attributes"][PLACEMENT] = identity.clone();
    }
    let a = node(&mut raw, "/cad/d1/e1")["attributes"]
        .as_object_mut()
        .unwrap();
    a.remove("ifccad::geom::lineSegment");
    a.insert(
        "ifccad::geom::ellipse".into(),
        json!({"semiMajorRadius":20.,"semiMinorRadius":10.}),
    );
    a.insert(PLACEMENT.into(), identity);
    let doc = native(&serde_json::to_vec(&raw).unwrap());
    let (mut ids, mut g) = experiment(&doc);
    assert!(!g.to_string().contains(OLD_PLACED));
    assert_eq!(
        g["schemas"]
            .as_object()
            .unwrap()
            .keys()
            .filter(|k| k.starts_with("ifccad::experiment::"))
            .count(),
        0
    );
    for id in [1, 2, 4] {
        let attrs = &node(&mut g, &ids.entity(id).unwrap().to_string())["attributes"];
        assert!(attrs.get(OP).is_none());
    }
    let bytes = ids.encode_compact(&doc, CompactCompression::None).unwrap();
    assert!(!bytes
        .windows(OLD_PLACED.len())
        .any(|w| w == OLD_PLACED.as_bytes()));
    let (mut current, reopened) = UuidContext::load(&bytes, Default::default()).unwrap();
    week::assert_graph(
        &g,
        &serde_json::from_slice(&current.encode(&reopened).unwrap()).unwrap(),
    );
    let p = ids.entity(1).unwrap().to_string();
    node(&mut g, &p)["attributes"][OP] =
        json!({"transform":[[0.,1.,0.,0.],[-1.,0.,0.,0.],[0.,0.,1.,0.],[7.,5.,0.,1.]]});
    let (mut c, rotated) = load(&g).unwrap();
    let mut again: Value = serde_json::from_slice(&c.encode(&rotated).unwrap()).unwrap();
    assert_eq!(
        node(&mut again, &p)["attributes"][OP],
        node(&mut g, &p)["attributes"][OP]
    );
    node(&mut g, &p)["attributes"][OLD_PLACED] = json!(true);
    assert!(load(&g).is_err());
}

#[test]
fn block_base_translation_is_not_a_native_line_placement() {
    let (ids, mut g) = experiment(&native(NESTED));
    let p = ids.entity(6).unwrap().to_string();
    let attrs = &mut node(&mut g, &p)["attributes"];
    assert_eq!(attrs[OP]["transform"][3], json!([-2., 0., 0., 1.]));
    assert!(attrs.get(OLD_PLACED).is_none());
    attrs[OP]["transform"][3][0] = json!(-3.);
    assert!(load(&g).is_err());
    node(&mut g, &p)["attributes"]
        .as_object_mut()
        .unwrap()
        .remove(OP);
    assert!(load(&g).is_err());
}

#[test]
fn rigid_clip_keeps_its_own_implicit_frame() {
    let doc = native(include_bytes!(
        "../conformance/next/ifccad/valid/instance-clips-rectangle.ifcx"
    ));
    let (ids, mut g) = experiment(&doc);
    assert!(!g.to_string().contains(OLD_PLACED));
    let a = &node(&mut g, &ids.entity(1000).unwrap().to_string())["attributes"];
    assert_eq!(
        a["ifccad::instanceClip"]["placement"]["placement"],
        json!({})
    );
    assert!(a[OP].is_object());
    compact_check(&doc, CompactCompression::None);
}

#[path = "support/experimental_shared_text.rs"]
mod shared_text;

#[path = "support/experimental_presentation.rs"]
mod presentation;

#[path = "support/experimental_week.rs"]
mod week;

/// The ordinary format keeps content of other IFCX schemas. This adapter has
/// no place for it, so it refuses the drawing instead of leaving that out.
#[test]
fn content_of_other_schemas_is_refused_on_save() {
    let source: Value = serde_json::from_slice(NESTED).unwrap();
    let refused = |change: &dyn Fn(&mut Value)| {
        let mut file = source.clone();
        change(&mut file);
        let doc = native(&serde_json::to_vec(&file).unwrap());
        UuidContext::default().encode(&doc).is_err()
    };
    let entity = source["data"]
        .as_array()
        .unwrap()
        .iter()
        .position(|n| n["attributes"].get("ifccad::entity").is_some())
        .unwrap();
    assert!(!refused(&|_| {}));
    assert!(refused(&|file| {
        let nodes = file["data"].as_array_mut().unwrap();
        nodes.push(json!({"path": "road", "attributes": {"other::name": "A1"}}));
    }));
    assert!(refused(&|file| {
        file["data"][entity]["attributes"]["other::name"] = json!("A1");
    }));
    assert!(refused(&|file| {
        let imports = file["imports"].as_array_mut().unwrap();
        imports.push(json!({"uri": "https://example.org/other.ifcx"}));
    }));
    assert!(refused(&|file| {
        file["schemas"]["other::name"] = json!({"value": {"dataType": "String"}});
    }));
}

#[test]
fn meshes_and_images_return_from_json_and_compact_saves() {
    let mut doc = native(NESTED);
    let source_id = doc.id_counters.allocate_external_source_id().unwrap();
    doc.external_sources.push(IfccadExternalSource {
        id: source_id,
        name: "aerial".into(),
        location: IfccadExternalSourceLocation::UriReference {
            uri: "aerial.png".into(),
        },
        cad_path_spelling: None,
        source: IfccadExternalSourceContent::Image {},
    });
    let kinds = [
        IfccadEntityKind::Mesh(Box::new(IfccadMesh {
            vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.5]],
            faces: vec![vec![0, 1, 2]],
            subdivision_level: 1,
            creases: Vec::new(),
        })),
        IfccadEntityKind::Image(Box::new(IfccadImage {
            source_id,
            origin: [10.0, 20.0, 0.0],
            pixel_x: [0.25, 0.0, 0.0],
            pixel_y: [0.0, 0.25, 0.0],
            size: [640.0, 480.0],
            clip: None,
            brightness: 60,
            contrast: IfccadImage::DEFAULT_CONTRAST,
            fade: 10,
            shown: true,
            shown_unaligned: true,
            transparent: false,
        })),
    ];
    for kind in kinds {
        let mut entity = doc.model.entities[0].clone();
        let native = entity.as_native_mut().unwrap();
        native.id = doc.id_counters.allocate_entity_id().unwrap();
        native.kind = kind;
        doc.model.entities.push(entity);
    }
    for compression in [None, Some(CompactCompression::None)] {
        let mut context = UuidContext::default();
        let bytes = match compression {
            Some(mode) => context.encode_compact(&doc, mode).unwrap(),
            None => context.encode(&doc).unwrap(),
        };
        let (_, reopened) = UuidContext::load(&bytes, Default::default()).unwrap();
        let [.., mesh, image] = reopened.model.entities.as_slice() else {
            panic!("the last two entities are gone");
        };
        let [.., old_mesh, old_image] = doc.model.entities.as_slice() else {
            unreachable!()
        };
        let kind = |e: &ifccad::IfccadEntity| e.as_native().unwrap().kind.clone();
        assert_eq!(kind(mesh), kind(old_mesh));
        let IfccadEntityKind::Image(mut image) = kind(image) else {
            panic!("the image became another kind");
        };
        // Opening gives every resource a new number.
        assert_eq!(image.source_id, reopened.external_sources[0].id);
        image.source_id = source_id;
        assert_eq!(IfccadEntityKind::Image(image), kind(old_image));
    }
}

#[path = "support/experimental_dwg.rs"]
mod dwg;

#[path = "support/experimental_preservation.rs"]
mod preservation;
