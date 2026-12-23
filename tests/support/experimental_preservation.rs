use super::*;
use ifccad::{
    encode_ifccad_document, IfccadEntity, IfccadOpaqueEntity, IfccadPreservationRole,
    IfccadPreservationTarget,
};

const INLINE: &[u8] =
    include_bytes!("../../conformance/next/ifccad/valid/opaque-preservation.ifcx");
const SHARED: &[u8] =
    include_bytes!("../../conformance/next/ifccad/valid/preservation-shared.ifcx");
const POLY: &[u8] = include_bytes!("../../examples/support/fixtures/polyline2d-supplement.ifcx");
const CAD: &[u8] = include_bytes!("../fixtures/week/dwg-records-native.ifcx");
const GROUP: &str = "ifccad::preservation";
const RECORD: &str = "ifccad::preservationRecord";
const OPAQUE: &str = "ifccad::opaqueEntity";

fn mixed() -> IfccadDocument {
    let mut d = native(CAD);
    let mut p = native(INLINE).preservation.unwrap();
    let id = d.id_counters.allocate_entity_id().unwrap();
    let record = d.id_counters.allocate_preservation_record_id().unwrap();
    p.records[0].id = record;
    p.records[0].subject = Some(IfccadPreservationTarget::Entity(id));
    d.model
        .entities
        .push(IfccadEntity::Opaque(IfccadOpaqueEntity {
            id,
            preservation_record_id: record,
            layer_id: None,
            appearance: None,
            visible: true,
        }));
    d.preservation = Some(p);
    d
}

fn edited(d: &IfccadDocument) -> IfccadDocument {
    let mut f: Value = serde_json::from_slice(encode_ifccad_document(d).unwrap().bytes()).unwrap();
    for n in f["data"].as_array_mut().unwrap() {
        let a = &mut n["attributes"];
        if a["ifccad::geom::planarPolyline"].is_object() {
            a["ifccad::geom::planarPolyline"]["vertices"][1][0] = json!(18.25);
            break;
        } else if a["ifccad::geom::lineSegment"].is_object() {
            a["ifccad::geom::lineSegment"]["end"][0] = json!(6.25);
            break;
        }
    }
    let out = native(&serde_json::to_vec(&f).unwrap());
    assert_ne!(out.model, d.model);
    assert_eq!(out.preservation, d.preservation);
    assert_eq!(out.ifcx, d.ifcx);
    out
}

fn reopen(d: &IfccadDocument) -> (UuidContext, IfccadDocument, Value) {
    let (mut original, f) = experiment(d);
    let (mut ctx, mut opened) = load(&f).unwrap();
    let expected = d.preservation.as_ref().unwrap();
    let actual = opened.preservation.as_ref().unwrap();
    assert_eq!(expected.sources, actual.sources);
    assert_eq!(expected.records.len(), actual.records.len());
    for r in &expected.records {
        let saved = actual
            .records
            .iter()
            .find(|a| a.source_key == r.source_key)
            .unwrap();
        assert_eq!(saved.payload, r.payload);
        assert_eq!(saved.role, r.role);
        assert_eq!(saved.bindings.len(), r.bindings.len());
        assert_eq!(saved.conditions.len(), r.conditions.len());
        for (c, b) in saved.conditions.iter().zip(&r.conditions) {
            assert_eq!(c.baseline, b.baseline);
        }
    }
    assert_eq!(d.ifcx, opened.ifcx);
    assert_eq!(
        f["data"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|n| n["attributes"][GROUP].is_object())
            .count(),
        1
    );
    let json = ctx.encode(&opened).unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&json).unwrap(), f);
    ctx.recompose(&mut opened).unwrap();
    assert_eq!(ctx.encode(&opened).unwrap(), json);
    for mode in [
        CompactCompression::None,
        #[cfg(feature = "ifccad-cbor-zstd")]
        CompactCompression::Zstd,
    ] {
        let compact = original.encode_compact(d, mode).unwrap();
        let (mut c, other) = UuidContext::load(&compact, Default::default()).unwrap();
        assert_eq!(opened, other);
        assert_eq!(c.encode(&other).unwrap(), json);
    }
    (ctx, opened, f)
}

fn check_edit(d: IfccadDocument) {
    let (mut ctx, opened, original) = reopen(&d);
    let mut change = edited(&opened);
    change.id_counters.allocation = opened.id_counters.allocation;
    let after = ctx.encode(&change).unwrap();
    let (mut again, reloaded) = UuidContext::load(&after, Default::default()).unwrap();
    assert_eq!(reloaded, change);
    let saved: Value = serde_json::from_slice(&again.encode(&reloaded).unwrap()).unwrap();
    let records = |f: &Value| {
        f["data"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|n| n["attributes"][RECORD].is_object() || n["attributes"][GROUP].is_object())
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(records(&saved), records(&original));
    reopen(&edited(&d));
}

#[test]
fn unknown_inline_payload_and_native_appearance() {
    check_edit(native(INLINE));
    let mut d = native(INLINE);
    let layer = d.layers[0].id;
    let IfccadEntity::Opaque(e) = d.model.entities.last_mut().unwrap() else {
        panic!()
    };
    e.layer_id = Some(layer);
    e.appearance = Some(ifccad::IfccadOpaqueAppearance {
        appearance: ifccad::IfccadEntityAppearance {
            color: ifccad::IfccadMode::ByLayer,
            opacity: ifccad::IfccadMode::ByLayer,
            line_pattern: ifccad::IfccadMode::Explicit(d.line_patterns[0].id),
            line_weight: ifccad::IfccadMode::ByLayer,
        },
        line_pattern_scale: 1.0,
    });
    let (_, doc, mut graph) = reopen(&d);
    let opaque = doc
        .model
        .entities
        .iter()
        .find_map(|e| e.as_opaque())
        .unwrap();
    assert_eq!(opaque.layer_id, Some(doc.layers[0].id));
    assert_eq!(
        opaque.appearance.as_ref().unwrap().appearance.line_pattern,
        ifccad::IfccadMode::Explicit(doc.line_patterns[0].id)
    );
    let attr = graph["data"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["attributes"][OPAQUE].is_object())
        .unwrap();
    attr["attributes"][OPAQUE]["preservationRecord"] = attr["path"].clone();
    assert!(load(&graph).is_err());
}

#[test]
fn shared_storage_and_absent_dependency_survive_delete() {
    check_edit(native(SHARED));
    let (mut ctx, mut d, graph) = reopen(&native(SHARED));
    let first = d
        .model
        .entities
        .iter()
        .find_map(|e| e.as_opaque())
        .unwrap()
        .clone();
    let retired = ctx.entity(first.id).unwrap().to_string();
    d.model
        .entities
        .retain(|e| e.as_opaque().is_none_or(|o| o.id != first.id));
    let before = ctx.clone();
    assert!(ctx.encode(&d).is_err());
    assert_eq!(ctx, before);
    d.preservation
        .as_mut()
        .unwrap()
        .records
        .retain(|r| r.id != first.preservation_record_id);
    let bytes = ctx.encode(&d).unwrap();
    let (mut again, restored) = UuidContext::load(&bytes, Default::default()).unwrap();
    assert_eq!(
        restored
            .model
            .entities
            .iter()
            .filter_map(|e| e.as_opaque())
            .count(),
        1
    );
    assert_eq!(restored.preservation.as_ref().unwrap().records.len(), 2);
    assert_eq!(again.encode(&restored).unwrap(), bytes);
    let file: Value = serde_json::from_slice(&bytes).unwrap();
    assert!(file["data"]
        .as_array()
        .unwrap()
        .iter()
        .all(|n| n["path"] != retired));
    let soft = |f: &Value| {
        f["data"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["attributes"][RECORD]["role"] == "shared")
            .unwrap()["attributes"][RECORD]["bindings"]
            .clone()
    };
    assert_eq!(soft(&file), soft(&graph));
    let p = d.preservation.as_mut().unwrap();
    p.records
        .retain(|r| r.role != IfccadPreservationRole::Shared);
    assert!(ctx.encode(&d).is_err());
}

#[test]
fn polyline_supplement_and_condition() {
    check_edit(native(POLY));
}

#[test]
fn one_collection_with_native_and_structured_records() {
    check_edit(mixed());
    let mut d = mixed();
    let p = d.preservation.as_mut().unwrap();
    p.sources[0].id = "s1".into();
    p.records[0].source_id = "s1".into();
    let (_, _, f) = reopen(&d);
    let group = f["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["attributes"][GROUP].is_object())
        .unwrap();
    assert_eq!(group["attributes"][GROUP]["sources"][1]["id"], "s2");
}

#[test]
fn deleted_polyline_binding_cannot_bind_to_a_replacement() {
    let (mut ctx, mut d, graph) = reopen(&native(POLY));
    let old = d.model.entities[0].id();
    let target = ctx.entity(old).unwrap();
    let slot = ctx.child_slot(target).unwrap();
    let replacement = d.id_counters.allocate_entity_id().unwrap();
    d.model.entities[0].as_native_mut().unwrap().id = replacement;
    let bytes = ctx
        .encode_replacing(
            &d,
            &[EntityReplacement {
                previous: old,
                replacement,
            }],
        )
        .unwrap();
    let file: Value = serde_json::from_slice(&bytes).unwrap();
    let meta = |v: &Value| {
        v["data"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["attributes"][RECORD].is_object())
            .unwrap()["attributes"][RECORD]
            .clone()
    };
    assert_eq!(meta(&graph), meta(&file));
    assert_eq!(
        meta(&file)["bindings"][0]["target"]["path"],
        target.to_string()
    );
    let (mut again, mut doc) = UuidContext::load(&bytes, Default::default()).unwrap();
    let new = again.entity(doc.model.entities[0].id()).unwrap();
    assert_ne!(new, target);
    assert_eq!(again.child_slot(new), Some(slot));
    let binding = doc.preservation.as_ref().unwrap().records[0].bindings[0].target;
    let IfccadPreservationTarget::Entity(missing) = binding else {
        panic!()
    };
    assert_ne!(missing, doc.model.entities[0].id());
    assert!(doc.id_counters.next_entity_id > missing);
    assert_eq!(again.encode(&doc).unwrap(), bytes);
    doc.model.entities[0].as_native_mut().unwrap().id = missing;
    assert!(again.encode(&doc).is_err());
}
