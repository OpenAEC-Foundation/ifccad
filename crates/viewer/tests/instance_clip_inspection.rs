use ifccad::*;
use viewer::inspect_ifccad_bytes;

fn clip() -> Box<IfccadInstanceClip> {
    Box::new(IfccadInstanceClip {
        boundary: IfccadClipBoundary::Regular(IfccadClipOutline::Rectangle {
            corners: [[0., 0.], [1., 1.]],
        }),
        placement: IfccadClipPlacement::Rigid(IfccadPlacement {
            origin: [0.; 3],
            x_axis: [1., 0., 0.],
            y_axis: [0., 1., 0.],
        }),
        enabled: true,
        front_clip: None,
        back_clip: None,
    })
}

#[test]
fn clips_are_inspected_in_model_paper_and_unused_local_definitions() {
    let mut d = load_ifccad_bytes(
        include_bytes!("../../../tests/fixtures/ifccad/hello-nested-blocks.ifcx"),
        Default::default(),
    )
    .unwrap()
    .into_document();
    let mut unused = d.blocks.last().unwrap().clone();
    let instance = d
        .model
        .entities
        .iter()
        .find(|e| {
            e.as_native()
                .is_some_and(|e| matches!(e.kind, IfccadEntityKind::BlockInstance { .. }))
        })
        .unwrap()
        .clone();
    unused.entities = vec![instance.clone()];
    unused.bounds = None;
    unused.bounds_quality = None;
    unused.id = d.id_counters.allocate_block_id().unwrap();
    unused.name = "Unused clip definition".into();
    let unused_id = unused.id;
    for entity in &mut unused.entities {
        entity.as_native_mut().unwrap().id = d.id_counters.allocate_entity_id().unwrap();
    }
    d.blocks.push(unused);
    let mut paper = instance;
    paper.as_native_mut().unwrap().id = d.id_counters.allocate_entity_id().unwrap();
    let layout = d.id_counters.allocate_layout_id().unwrap();
    d.paper_layouts.push(IfccadPaperLayout {
        id: layout,
        name: "Clip paper".into(),
        tab_index: 1,
        annotation_state: None,
        canvas: None,
        bounds_quality: None,
        bounds: None,
        settings: Default::default(),
        entities: vec![paper],
    });
    for entity in d
        .model
        .entities
        .iter_mut()
        .chain(d.paper_layouts.iter_mut().flat_map(|p| &mut p.entities))
        .chain(d.blocks.iter_mut().flat_map(|b| &mut b.entities))
    {
        if let Some(entity) = entity.as_native_mut() {
            if let IfccadEntityKind::BlockInstance { clip: value, .. } = &mut entity.kind {
                *value = Some(clip());
            }
        }
    }
    recompute_ifccad_document_bounds(&mut d).unwrap();
    let bytes = encode_ifccad_document(&d).unwrap();
    let result = inspect_ifccad_bytes("clips.ifccad", bytes.bytes());
    assert_eq!(result["validation"]["strictAvailable"], true);
    let clips = &result["presentation"]["instanceClips"];
    assert_eq!(clips["frameMode"], "displayOnly");
    let rows = clips["instances"].as_array().unwrap();
    for owner in ["model", "paper", "block"] {
        assert!(
            rows.iter().any(|r| r["ownerKind"] == owner),
            "{owner}: {rows:?}"
        );
    }
    assert!(rows
        .iter()
        .any(|r| r["ownerPath"] == format!("/cad/d{}/block/{unused_id}", d.drawing_id)));
    assert!(rows
        .iter()
        .all(|r| r["clip"]["boundary"]["outline"]["type"] == "rectangle"));
}
