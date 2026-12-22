//! Exercise the real Document adapter directly. Includes in-memory physical AC1032 files, without UI.
use ifccad::{experimental::UuidContext, load_ifccad_bytes, IfccadDocument, IfccadEntity};
use opencaddocument::{entities::Line, EntityType, Ifccad, Vector3};

const INPUT: &[u8] = include_bytes!("../../../tests/fixtures/ifccad/hello-nested-blocks.ifcx");

fn ids(entities: &[IfccadEntity]) -> Vec<u64> {
    entities.iter().map(IfccadEntity::id).collect()
}

fn save_and_reopen(identity: &mut UuidContext, drawing: &IfccadDocument) -> IfccadDocument {
    let json = identity.encode(drawing).unwrap();
    let from_json = UuidContext::load(&json, Default::default()).unwrap();
    let bytes = identity
        .encode_compact(drawing, ifccad::experimental::CompactCompression::None)
        .unwrap();
    let (fresh, doc) = UuidContext::load(&bytes, Default::default()).unwrap();
    assert_eq!(from_json, (fresh.clone(), doc.clone()));
    assert_eq!(*identity, fresh);
    *identity = fresh;
    doc
}

#[test]
fn preserving_session_links_document_handles_to_the_original_uuids() {
    let original = load_ifccad_bytes(INPUT, Default::default())
        .unwrap()
        .into_document();
    let mut identity = UuidContext::default();
    let drawing = save_and_reopen(&mut identity, &original);
    let initial = identity.clone();
    let (mut opened, mut context) = Ifccad.import_ifccad_preserving(&drawing).unwrap();
    let existing = opened.entity_handles;
    assert_eq!(existing.len(), 8);
    let first = Ifccad
        .export_ifccad_preserving(&opened.document, &mut context)
        .unwrap();
    let unchanged = save_and_reopen(&mut identity, &first.drawing);
    assert_eq!(ids(&unchanged.model.entities), ids(&drawing.model.entities));
    for block in &drawing.blocks {
        let saved = unchanged.blocks.iter().find(|b| b.id == block.id).unwrap();
        assert_eq!(ids(&saved.entities), ids(&block.entities));
        assert_eq!(identity.block(block.id), initial.block(block.id));
    }
    for (id, handle) in &existing {
        assert_eq!(first.entity_ids[handle], *id);
        let target = initial.entity(*id).unwrap();
        assert_eq!(identity.entity(*id), Some(target));
        assert_eq!(
            identity.child_slot(target).unwrap(),
            initial.child_slot(target).unwrap()
        );
    }

    let Some(EntityType::Line(line)) = opened.document.get_entity_mut(existing[&1]) else {
        panic!("lost model line");
    };
    line.start.y = 17.;
    let created = opened
        .document
        .add_entity(EntityType::Line(Line::from_points(
            Vector3::ZERO,
            Vector3::new(1., 2., 0.),
        )))
        .unwrap();
    let second = Ifccad
        .export_ifccad_preserving(&opened.document, &mut context)
        .unwrap();
    let new_id = second.entity_ids[&created];
    assert!(new_id >= drawing.id_counters.next_entity_id);
    let changed = save_and_reopen(&mut identity, &second.drawing);
    let new_path = identity.entity(new_id).unwrap();
    let added_slot = identity.child_slot(new_path).unwrap();
    assert_ne!(added_slot.key, new_path);
    assert_eq!(
        added_slot.parent,
        identity.layout(changed.model.id).unwrap()
    );
    assert_ne!(
        new_path.as_u128() >> 32,
        initial.entity(1).unwrap().as_u128() >> 32
    );
    let mut expected = ids(&drawing.model.entities);
    expected.push(new_id);
    assert_eq!(ids(&changed.model.entities), expected);
    for (id, handle) in &existing {
        assert_eq!(second.entity_ids[handle], *id);
        let target = initial.entity(*id).unwrap();
        assert_eq!(identity.entity(*id), Some(target));
        assert_eq!(
            identity.child_slot(target).unwrap(),
            initial.child_slot(target).unwrap()
        );
    }
    let third = Ifccad
        .export_ifccad_preserving(&opened.document, &mut context)
        .unwrap();
    assert_eq!(third.entity_ids[&created], new_id);
    let latest = save_and_reopen(&mut identity, &third.drawing);
    assert_eq!(identity.entity(new_id), Some(new_path));
    assert_eq!(identity.child_slot(new_path), Some(added_slot));

    // Rebuild both contexts as after closing and reopening the editor.
    let (reopened, mut next) = Ifccad.import_ifccad_preserving(&latest).unwrap();
    let Some(EntityType::Line(edited)) = reopened.document.get_entity(reopened.entity_handles[&1])
    else {
        panic!("lost edited line");
    };
    assert_eq!(edited.start.y, 17.);
    let fourth = Ifccad
        .export_ifccad_preserving(&reopened.document, &mut next)
        .unwrap();
    let again = save_and_reopen(&mut identity, &fourth.drawing);
    assert_eq!(ids(&again.model.entities), expected);
    assert_eq!(identity.entity(new_id), Some(new_path));
    assert_eq!(identity.child_slot(new_path), Some(added_slot));
    for id in existing.keys() {
        let target = initial.entity(*id).unwrap();
        assert_eq!(identity.entity(*id), Some(target));
        assert_eq!(
            identity.child_slot(target).unwrap(),
            initial.child_slot(target).unwrap()
        );
    }
}

#[test]
fn physical_import_retains_detached_attributes_without_guessing_an_attdef() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use ifccad::IfccadEntityKind;
    fn bytes(result: serde_json::Value) -> Vec<u8> {
        assert!(result["failure"].is_null(), "{}", result["failure"]);
        STANDARD
            .decode(result["export"]["download"]["base64"].as_str().unwrap())
            .unwrap()
    }
    fn counts(d: &IfccadDocument) -> (usize, usize, usize, usize) {
        let mut result = (0, 0, 0, 0);
        for e in d
            .model
            .entities
            .iter()
            .chain(d.paper_layouts.iter().flat_map(|p| &p.entities))
            .chain(d.blocks.iter().flat_map(|b| &b.entities))
            .filter_map(|e| e.as_native())
        {
            match &e.kind {
                IfccadEntityKind::AttributeDefinition(_) => result.0 += 1,
                IfccadEntityKind::BlockInstance { attributes, .. } => {
                    for attr in attributes {
                        result.1 += 1;
                        result.2 += usize::from(attr.value.m_text.is_some());
                        result.3 += usize::from(attr.value.definition_id.is_some());
                    }
                }
                _ => {}
            }
        }
        result
    }
    let gallery = include_bytes!("../../../examples/ifccad/attributes.ifcx");
    let expected = counts(
        load_ifccad_bytes(gallery, Default::default())
            .unwrap()
            .document(),
    );
    assert_eq!(expected, (9, 32, 8, 32));
    for format in ["dwg", "dxf"] {
        let source = bytes(viewer::document_export_ifccad(
            "attributes.ifcx",
            gallery,
            format,
            "AC1032",
            "{}",
        ));
        let native = bytes(viewer::document_cad_to_ifccad(
            &format!("attributes.{format}"),
            format,
            &source,
            "2026-12-22T08:00:00Z",
            "{}",
        ));
        let drawing = load_ifccad_bytes(&native, Default::default())
            .unwrap()
            .into_document();
        assert_eq!(counts(&drawing), (9, 32, 8, 0), "{format}");
        let mut c = UuidContext::default();
        let restored = save_and_reopen(&mut c, &drawing);
        assert_eq!(counts(&restored), counts(&drawing));
    }
}
