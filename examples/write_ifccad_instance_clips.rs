//! Write one grouped XCLIP gallery and its matching external source.
use ifccad::*;
use std::{error::Error, fs, path::Path};

fn placement(origin: [f64; 3]) -> IfccadPlacement {
    IfccadPlacement {
        origin,
        x_axis: [1., 0., 0.],
        y_axis: [0., 1., 0.],
    }
}
fn transform(origin: [f64; 3]) -> IfccadBlockTransform {
    IfccadBlockTransform {
        placement: placement(origin),
        rotation: 0.,
        scale: [1.; 3],
    }
}
fn rectangle() -> IfccadInstanceClip {
    IfccadInstanceClip {
        boundary: IfccadClipBoundary::Regular(IfccadClipOutline::Rectangle {
            corners: [[0., 0.], [5., 5.]],
        }),
        placement: IfccadClipPlacement::Rigid(placement([0.; 3])),
        enabled: true,
        front_clip: None,
        back_clip: None,
    }
}
fn inverted() -> IfccadInstanceClip {
    let ring = vec![
        [2., 2.],
        [5., 2.],
        [5., 4.],
        [2., 4.],
        [-1., 4.],
        [-1., 7.],
        [11., 7.],
        [11., -1.],
        [-1., -1.],
        [-1., 3.999],
        [2., 3.999],
    ];
    let mut clip = rectangle();
    clip.boundary = IfccadClipBoundary::Inverted(IfccadInvertedClipBoundary {
        outline: IfccadClipOutline::Rectangle {
            corners: [[2., 2.], [5., 4.]],
        },
        cad_user_boundary: vec![[2., 2., 0.], [5., 4., 0.]],
        cad_comparison_boundary: ring.iter().map(|p| [p[0], p[1], 0.]).collect(),
        filter_ring: ring,
    });
    clip
}
fn entity(
    document: &mut IfccadDocument,
    template: &IfccadNativeEntity,
    kind: IfccadEntityKind,
) -> Result<IfccadEntity, Box<dyn Error>> {
    let mut e = template.clone();
    e.id = document.id_counters.allocate_entity_id()?;
    e.kind = kind;
    Ok(IfccadEntity::Native(e))
}
fn instance(
    document: &mut IfccadDocument,
    template: &IfccadNativeEntity,
    definition_id: u64,
    origin: [f64; 3],
    clip: Option<IfccadInstanceClip>,
) -> Result<IfccadEntity, Box<dyn Error>> {
    entity(
        document,
        template,
        IfccadEntityKind::BlockInstance {
            definition_id,
            transform: transform(origin),
            clip: clip.map(Box::new),
            annotation: None,
            attributes: vec![],
        },
    )
}
fn write(path: &Path, document: &mut IfccadDocument) -> Result<(), Box<dyn Error>> {
    recompute_ifccad_document_bounds(document)?;
    let bytes = encode_ifccad_document(document)?;
    let read = load_ifccad_bytes(bytes.bytes(), Default::default())?;
    validate_ifccad_document(read.document())?;
    assert_eq!(read.document(), document);
    fs::write(path, bytes.bytes())?;
    Ok(())
}
fn main() -> Result<(), Box<dyn Error>> {
    let output = std::env::args_os()
        .nth(1)
        .ok_or("usage: write_ifccad_instance_clips OUTPUT_DIRECTORY")?;
    let output = Path::new(&output);
    fs::create_dir_all(output.join("Refs"))?;
    let mut drawing = load_ifccad_bytes(
        include_bytes!("../tests/fixtures/ifccad/hello-cad.ifcx"),
        Default::default(),
    )?
    .into_document();
    let template = drawing.model.entities[0].as_native().unwrap().clone();
    drawing.header.id = "urn:example:ifccad:instance-clip-source".into();
    drawing.header.timestamp = "2026-12-02T00:00:00Z".into();
    drawing.length_unit = "mm".into();
    drawing.model.entities.clear();
    for x in 0..=10 {
        let line = entity(
            &mut drawing,
            &template,
            IfccadEntityKind::LineSegment {
                start: [x as f64, 0., 0.],
                end: [x as f64, 6., 0.],
                thickness: 0.,
                extrusion_direction: [0., 0., 1.],
            },
        )?;
        drawing.model.entities.push(line);
    }
    for y in 0..=6 {
        let line = entity(
            &mut drawing,
            &template,
            IfccadEntityKind::LineSegment {
                start: [0., y as f64, 0.],
                end: [10., y as f64, 0.],
                thickness: 0.,
                extrusion_direction: [0., 0., 1.],
            },
        )?;
        drawing.model.entities.push(line);
    }
    let circle = entity(
        &mut drawing,
        &template,
        IfccadEntityKind::Circle {
            radius: 2.,
            placement: placement([5., 3., 0.]),
            thickness: 0.,
        },
    )?;
    drawing.model.entities.push(circle);
    write(&output.join("Refs/Clip-source.ifccad"), &mut drawing)?;
    let source_entities = std::mem::take(&mut drawing.model.entities);
    drawing.header.id = "urn:example:ifccad:instance-clips".into();
    let tile = drawing.id_counters.allocate_block_id()?;
    drawing.blocks.push(IfccadBlockDefinition {
        id: tile,
        name: "Clip tile".into(),
        annotation: Default::default(),
        description: "Grid and circle for clipping review".into(),
        anonymous: false,
        explodable: true,
        uniform_scaling: false,
        base_point: [0.; 3],
        insertion_unit: "mm".into(),
        bounds: None,
        bounds_quality: None,
        entities: source_entities,
    });
    let mut polygon = rectangle();
    polygon.boundary = IfccadClipBoundary::Regular(IfccadClipOutline::Polygon {
        vertices: vec![[0., 0.], [8., 0.], [8., 2.], [4., 2.], [4., 5.], [0., 5.]],
    });
    let mut disabled = rectangle();
    disabled.enabled = false;
    let mut affine = rectangle();
    affine.placement = IfccadClipPlacement::Affine(IfccadAffinePlacement {
        factors: vec![IfccadAffineFactor {
            transform: IfccadAffineTransform {
                origin: [1., 0., 0.],
                u_axis: [1., 0., 0.],
                v_axis: [0.4, 1., 0.],
                w_axis: [0., 0., 1.],
            },
            operation: IfccadAffineOperation::Forward,
        }],
    });
    for (origin, clip) in [
        ([0., 0., 0.], None),
        ([20., 0., 0.], Some(rectangle())),
        ([40., 0., 0.], Some(polygon)),
        ([0., 15., 0.], Some(disabled)),
        ([20., 15., 0.], Some(inverted())),
        ([40., 15., 0.], Some(affine)),
    ] {
        let e = instance(&mut drawing, &template, tile, origin, clip)?;
        drawing.model.entities.push(e);
    }
    let source = drawing.id_counters.allocate_external_source_id()?;
    drawing.external_sources.push(IfccadExternalSource {
        id: source,
        name: "Clip source".into(),
        location: IfccadExternalSourceLocation::UriReference {
            uri: "Refs/Clip-source.ifccad".into(),
        },
        cad_path_spelling: None,
        source: IfccadExternalSourceContent::Ifccad {
            base_point: [0.; 3],
            insertion_unit: Some("mm".into()),
        },
    });
    for (origin, clip) in [([60., 0., 0.], rectangle()), ([60., 15., 0.], inverted())] {
        let e = entity(
            &mut drawing,
            &template,
            IfccadEntityKind::Xref(IfccadXref {
                target: IfccadXrefTarget::Drawing(source),
                reference_type: IfccadXrefReferenceType::Attach,
                transform: transform(origin),
                clip: Some(Box::new(clip)),
            }),
        )?;
        drawing.model.entities.push(e);
    }
    let wrapper = drawing.id_counters.allocate_block_id()?;
    let child = instance(&mut drawing, &template, tile, [0.; 3], Some(rectangle()))?;
    drawing.blocks.push(IfccadBlockDefinition {
        id: wrapper,
        name: "Nested clipped tile".into(),
        annotation: Default::default(),
        description: String::new(),
        anonymous: false,
        explodable: true,
        uniform_scaling: false,
        base_point: [0.; 3],
        insertion_unit: "mm".into(),
        bounds: None,
        bounds_quality: None,
        entities: vec![child],
    });
    let e = instance(&mut drawing, &template, wrapper, [80., 0., 0.], None)?;
    drawing.model.entities.push(e);
    let paper_entity = instance(&mut drawing, &template, tile, [0.; 3], Some(rectangle()))?;
    let layout_id = drawing.id_counters.allocate_layout_id()?;
    drawing.paper_layouts.push(IfccadPaperLayout {
        id: layout_id,
        name: "Clip in Paper".into(),
        tab_index: 1,
        annotation_state: None,
        canvas: None,
        bounds_quality: None,
        bounds: None,
        settings: Default::default(),
        entities: vec![paper_entity],
    });
    write(&output.join("Gallery.ifccad"), &mut drawing)?;
    fs::write(output.join("README.txt"),"Gallery.ifccad — all shapes are a 10x6 grid and a circle.\nBottom row, x=0/20/40/60/80: unclipped / rectangle / concave polygon / clipped XREF / nested clipped block.\nTop row, x=0/20/40/60: disabled / inverted / affine shear / inverted clip on the same XREF source.\nPaper tab: clipped ordinary block. Source: Refs/Clip-source.ifccad.\nEdit a clip or move an occurrence; undo/redo; save and reopen. Edit the source and refresh: each XREF must keep its own clip.\nSpatial depth is storage coverage, not a new 3D renderer claim.\n")?;
    println!("{}", output.join("Gallery.ifccad").display());
    Ok(())
}
