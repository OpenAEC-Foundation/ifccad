#[path = "../examples/support/explorer_catalogue.rs"]
mod catalogue;
#[path = "../examples/support/ifccad_consistency.rs"]
mod consistency;
#[path = "../examples/support/explorer_drawing.rs"]
mod drawing;
#[path = "../examples/support/explorer_house.rs"]
mod house;

#[test]
fn catalogue_table_has_explicit_text_heights_in_millimetres() {
    use ifccad::{load_ifccad_bytes, IfccadEntityKind};
    let bytes = include_bytes!("../examples/ifccad/entities.ifcx");
    let loaded = load_ifccad_bytes(bytes, Default::default()).unwrap();
    let table = loaded
        .document()
        .model
        .entities
        .iter()
        .filter_map(ifccad::IfccadEntity::as_native)
        .find_map(|entity| match &entity.kind {
            IfccadEntityKind::Table(table) if table.grid.name.as_deref() == Some("Parts list") => {
                Some(table)
            }
            _ => None,
        })
        .expect("catalogue parts list");

    let heights: Vec<_> = table
        .grid
        .rows
        .iter()
        .map(|row| row.format.as_ref().and_then(|format| format.text_height))
        .collect();
    assert_eq!(heights, [Some(4.5), Some(3.5), Some(3.0), Some(3.0)]);
}

#[test]
fn automatic_catalogue_dimensions_do_not_invent_saved_text_positions() {
    use ifccad::*;
    let bytes = catalogue::build().unwrap();
    let loaded = load_ifccad_bytes(&bytes, Default::default()).unwrap();
    let mut count = 0;
    for entity in &loaded.document().model.entities {
        let Some(IfccadNativeEntity {
            kind: IfccadEntityKind::Dimension(d),
            ..
        }) = entity.as_native()
        else {
            continue;
        };
        assert!(matches!(
            d.text_placement,
            dimension::DimensionTextPlacement::StyleDriven
        ));
        assert!(!d.graphics.as_ref().unwrap().parts.is_empty());
        for c in &d.annotation.as_ref().unwrap().contexts {
            assert!(
                c.presentation.is_none(),
                "{:?}: automatic text has no authored presentation snapshot",
                d.definition.kind()
            );
        }
        count += 1;
    }
    assert_eq!(count, 9);
}

#[test]
fn catalogue_existing_samples_have_two_saved_annotation_contexts() {
    use ifccad::*;
    let bytes = catalogue::build().unwrap();
    let d = load_ifccad_bytes(&bytes, Default::default())
        .unwrap()
        .into_document();
    assert_eq!(d.annotation_scales.len(), 2);
    let mut counts = [0; 5];
    for e in &d.model.entities {
        let Some(e) = e.as_native() else { continue };
        let (slot, count) = match &e.kind {
            IfccadEntityKind::Text(t) if t.annotation.is_some() => {
                (0, t.annotation.as_ref().unwrap().contexts.len())
            }
            IfccadEntityKind::MText(t) => (1, t.annotation.as_ref().unwrap().contexts.len()),
            IfccadEntityKind::Hatch(t) => (2, t.annotation.as_ref().unwrap().contexts.len()),
            IfccadEntityKind::BlockInstance {
                annotation: Some(a),
                ..
            } => (3, a.contexts.len()),
            IfccadEntityKind::Dimension(t) => (4, t.annotation.as_ref().unwrap().contexts.len()),
            _ => continue,
        };
        assert_eq!(count, 2);
        counts[slot] += 1;
    }
    assert_eq!(counts, [2, 1, 3, 3, 9]);
}

#[test]
fn catalogue_primitive_samples_keep_their_base_at_zero_with_visible_thickness() {
    for (title, kind, count) in [
        ("Point", "point", 1),
        ("Line segment", "lineSegment", 1),
        ("Circle", "circle", 1),
        ("Arc", "arc", 2),
        ("Planar polyline", "planarPolyline", 2),
    ] {
        let mut d = drawing::Drawing::new("thick-catalogue-sample");
        let sample = catalogue::SAMPLES
            .iter()
            .find(|s| s.title == title)
            .unwrap();
        (sample.draw)(&mut d, 0., 0.);
        let key = format!("ifccad::geom::{kind}");
        let nodes: Vec<_> = d
            .nodes
            .iter()
            .filter(|n| n["attributes"].get(&key).is_some())
            .collect();
        assert_eq!(nodes.len(), count, "{title}");
        for node in nodes {
            let body = &node["attributes"][&key];
            assert_eq!(body["thickness"].as_f64().unwrap_or(0.), 15., "{title}");
            if kind == "lineSegment" {
                assert_eq!(body["start"][2], 0.);
                assert_eq!(body["end"][2], 0.);
            } else {
                assert_eq!(
                    node["attributes"]["ifccad::geom::placement"]["origin"][2]
                        .as_f64()
                        .unwrap_or(0.),
                    0.
                );
            }
        }
    }
}

#[test]
fn curated_files_match_their_strictly_read_back_recipes() {
    for (name, bytes) in [
        ("entities", catalogue::build().unwrap()),
        ("house", house::build().unwrap()),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("examples/ifccad/{name}.ifcx"));
        assert_eq!(
            bytes,
            std::fs::read(path).unwrap(),
            "regenerate {name} after recipe changes"
        );
    }
}

#[test]
fn adding_catalogue_samples_grows_the_grid_and_saved_views() {
    let samples: Vec<_> = catalogue::SAMPLES
        .iter()
        .chain(std::iter::repeat_n(&catalogue::SAMPLES[0], 5))
        .map(|s| catalogue::Sample {
            title: s.title,
            note: s.note,
            draw: s.draw,
        })
        .collect();
    let bytes = catalogue::build_with_samples(&samples).unwrap();
    let loaded = ifccad::load_ifccad_bytes(&bytes, Default::default()).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let nodes = json["data"].as_array().unwrap();
    for number in catalogue::SAMPLES.len() + 1..=samples.len() {
        assert!(String::from_utf8_lossy(&bytes).contains(&format!("{number:02}  Point")));
    }
    let viewport = nodes
        .iter()
        .find_map(|n| n["attributes"].get("ifccad::viewport"))
        .unwrap();
    assert_eq!(viewport["view"]["height"].as_f64(), Some(990.)); // Eight rows, grouped dimensions and sheet margin.
    assert_eq!(loaded.document().model_windows[0].view.height, 1110.);
}

// A new native kind requires an explicit catalogue coverage decision.
fn catalogue_family(kind: &ifccad::IfccadEntityKind) -> Option<&'static str> {
    use ifccad::IfccadEntityKind::*;
    Some(match kind {
        Xref(_) => "xref",
        Leader(_) => "leader",
        MultiLeader(_) => "multiLeader",
        Tolerance(_) => "tolerance",
        Spline(_) => "spline",
        Table(_) => "table",
        Solid(_) => "solid",
        Trace(_) => "trace",
        Dimension(_) => "dimension",
        Hatch(_) => "hatch",
        Text(_) => "text",
        MText(_) => "mtext",
        Viewport(_) => "viewport",
        Point { .. } => "point",
        Arc { .. } => "arc",
        Ellipse { .. } => "ellipse",
        EllipseArc { .. } => "ellipseArc",
        LineSegment { .. } => "line",
        PlanarPolyline { .. } => "planarPolyline",
        SpatialPolyline { .. } => "spatialPolyline",
        Circle { .. } => "circle",
        BlockInstance { .. } => "blockInstance",
        AttributeDefinition(_) => "attributeDefinition",
        Mesh(_) => "mesh",
        Image(_) => "image",
    })
}

#[test]
fn xref_gallery_has_authored_views_and_three_external_source_formats() {
    let loaded = ifccad::load_ifccad_bytes(
        include_bytes!("../examples/ifccad/xrefs.ifcx"),
        Default::default(),
    )
    .unwrap();
    let drawing = loaded.document();
    assert_eq!(drawing.external_sources.len(), 3);
    assert_eq!(drawing.model.entities.len(), 5);
    assert_eq!(
        drawing
            .external_sources
            .iter()
            .map(|source| source.source.format())
            .collect::<Vec<_>>(),
        vec![
            ifccad::IfccadExternalSourceFormat::Dwg,
            ifccad::IfccadExternalSourceFormat::Dxf,
            ifccad::IfccadExternalSourceFormat::Ifccad
        ]
    );
    assert_eq!(
        drawing
            .model
            .entities
            .iter()
            .filter(|e| matches!(
                e.as_native().map(|n| &n.kind),
                Some(ifccad::IfccadEntityKind::Xref(_))
            ))
            .count(),
        3
    );
    assert_eq!(drawing.paper_layouts.len(), 2);
    for name in ["LOCAL", "UNUSED"] {
        assert!(drawing.blocks.iter().any(|b| b.name == name));
    }
    assert!(drawing.model_view_state.is_some());
    assert!(drawing.model.bounds.is_none());
}

#[test]
fn catalogue_covers_published_families_and_all_nine_dimension_kinds() {
    use std::collections::BTreeSet;
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/ifccad/entities.ifcx"
    ))
    .unwrap();
    let loaded = ifccad::load_ifccad_bytes(&bytes, Default::default()).unwrap();
    let d = loaded.document();
    let entities: Vec<_> = d
        .model
        .entities
        .iter()
        .chain(d.paper_layouts.iter().flat_map(|p| &p.entities))
        .chain(d.blocks.iter().flat_map(|b| &b.entities))
        .filter_map(ifccad::IfccadEntity::as_native)
        .collect();
    let actual: BTreeSet<_> = entities
        .iter()
        .filter_map(|e| catalogue_family(&e.kind))
        .collect();
    assert_eq!(
        actual,
        BTreeSet::from([
            "xref",
            "leader",
            "multiLeader",
            "tolerance",
            "dimension",
            "hatch",
            "text",
            "mtext",
            "viewport",
            "point",
            "arc",
            "ellipse",
            "ellipseArc",
            "line",
            "planarPolyline",
            "spatialPolyline",
            "circle",
            "blockInstance",
            "solid",
            "trace",
            "attributeDefinition",
            "spline",
            "table"
        ])
    );
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    for kind in [
        "linear",
        "aligned",
        "radius",
        "diameter",
        "angularTwoLines",
        "angularThreePoints",
        "ordinate",
        "arcLength",
        "joggedRadius",
    ] {
        assert!(json["data"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n["attributes"]["ifccad::dimension"]["definition"]["kind"] == kind));
    }
    assert_eq!(entities.iter().filter(|e| matches!(&e.kind, ifccad::IfccadEntityKind::Dimension(d) if d.graphics.is_some())).count(), 9);
    for kind in ["solid", "linePattern", "gradient"] {
        assert!(json["data"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n["attributes"]["ifccad::hatch"]["fill"]["kind"] == kind));
    }
}

#[test]
fn examples_use_native_dimensions_without_duplicate_text_stand_ins() {
    for name in ["entities", "house"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("examples/ifccad/{name}.ifcx"));
        let value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        for node in value["data"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|n| n["attributes"].get("ifccad::entity").is_some())
        {
            if let Some(runs) = node["attributes"]["ifccad::text"]["content"].as_array() {
                for run in runs {
                    assert!(
                        !["58", "56.92 mm", "10000", "12000", "6100", "3900"]
                            .contains(&run["text"].as_str().unwrap_or_default()),
                        "{name} duplicates a native measurement in ordinary Text"
                    );
                }
            }
        }
        let style = value["data"]
            .as_array()
            .unwrap()
            .iter()
            .find_map(|n| n["attributes"].get("ifccad::dimensionStyle"))
            .unwrap();
        let numbers = &style["settings"]["numbers"]["primary"];
        assert_eq!(numbers["measurementFactor"].as_f64(), Some(1.));
        assert_eq!(
            numbers["precision"].as_u64(),
            Some(if name == "house" { 0 } else { 2 })
        );
        assert_eq!(numbers["suffix"], "");
        assert_eq!(numbers["zeroSuppression"]["trailing"], true);
    }
}

#[test]
fn catalogue_reference_geometry_and_names_are_independent_of_dimension_pictures() {
    use ifccad::{dimension::DimensionDefinition, IfccadEntity, IfccadEntityKind};
    let bytes = catalogue::build().unwrap();
    let loaded = ifccad::load_ifccad_bytes(&bytes, Default::default()).unwrap();
    let d = loaded.document();
    let linear = d
        .model
        .entities
        .iter()
        .filter_map(IfccadEntity::as_native)
        .find_map(|e| match &e.kind {
            IfccadEntityKind::Dimension(v)
                if matches!(v.definition, DimensionDefinition::Linear { .. }) =>
            {
                Some(v)
            }
            _ => None,
        })
        .unwrap();
    let DimensionDefinition::Linear {
        first_point,
        second_point,
        direction_angle,
        ..
    } = &linear.definition
    else {
        unreachable!()
    };
    assert_eq!(*direction_angle, 0.);
    assert_eq!(second_point[0] - first_point[0], 18.);
    assert_ne!(
        second_point[1], first_point[1],
        "linear must visibly project an oblique reference"
    );
    for title in [
        "Linear",
        "Aligned",
        "Radius",
        "Diameter",
        "Two-line angle",
        "Three-point angle",
        "Ordinate",
        "Arc length",
        "Jogged radius",
    ] {
        assert!(d.model.entities.iter().filter_map(IfccadEntity::as_native).any(|e| matches!(&e.kind, IfccadEntityKind::Text(t) if t.content.iter().any(|r| r.text==title))), "ordinary example title missing: {title}");
    }
    for entity in &d.model.entities {
        let Some(e) = entity.as_native() else {
            continue;
        };
        if let IfccadEntityKind::Dimension(v) = &e.kind {
            assert!(
                v.associations.len() >= 2,
                "each sample retains native source roles"
            );
            assert_eq!(
                v.graphics
                    .as_ref()
                    .unwrap()
                    .parts
                    .iter()
                    .filter(|p| matches!(p.kind, ifccad::IfccadDimensionGraphicsKind::Text(_)))
                    .count(),
                1,
                "picture stores the measurement, not its example caption"
            );
        }
    }
    let relations: Vec<_> = d
        .model
        .entities
        .iter()
        .filter_map(IfccadEntity::as_native)
        .filter_map(|e| match &e.kind {
            IfccadEntityKind::Dimension(v) => Some(v.associations.clone()),
            _ => None,
        })
        .collect();
    let mut edited = loaded.into_document();
    for entity in &mut edited.model.entities {
        if let Some(e) = entity.as_native_mut() {
            if let IfccadEntityKind::Dimension(v) = &mut e.kind {
                v.graphics = None;
            }
        }
    }
    ifccad::recompute_ifccad_document_bounds(&mut edited).unwrap();
    let cbor = ifccad::encode_ifccad_cbor_document(&edited).unwrap();
    let read = ifccad::load_ifccad_cbor_bytes(cbor.bytes(), Default::default()).unwrap();
    let after: Vec<_> = read
        .document()
        .model
        .entities
        .iter()
        .filter_map(IfccadEntity::as_native)
        .filter_map(|e| match &e.kind {
            IfccadEntityKind::Dimension(v) => Some(v.associations.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        after, relations,
        "native source roles survive picture removal and CBOR"
    );
    assert!(read.document().model.entities.iter().filter_map(IfccadEntity::as_native).any(|e| matches!(&e.kind, IfccadEntityKind::Text(t) if t.content.iter().any(|r| r.text=="Two-line angle"))));
}

#[test]
fn house_is_in_millimetres_and_has_a_scaled_a3_sheet_and_reused_blocks() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/ifccad/house.ifcx"
    ))
    .unwrap();
    let loaded = ifccad::load_ifccad_bytes(&bytes, Default::default()).unwrap();
    let d = loaded.document();
    let canvas = d.paper_layouts[0]
        .canvas
        .as_ref()
        .expect("A3 sheet needs a saved initial view");
    assert_eq!(canvas.view.center.x(), 210.);
    assert_eq!(canvas.view.center.y(), 148.5);
    assert!(canvas.view.height >= 340.);
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let nodes = json["data"].as_array().unwrap();
    assert!(nodes
        .iter()
        .any(|n| n["attributes"]["ifccad::drawing"]["lengthUnit"] == "mm"));
    assert!(nodes
        .iter()
        .any(|n| n["attributes"]["ifccad::layout"]["media"]["width"].as_f64() == Some(420.)));
    let viewport = nodes
        .iter()
        .find_map(|n| n["attributes"].get("ifccad::viewport"))
        .unwrap();
    assert_eq!(
        viewport["view"]["height"].as_f64().unwrap()
            / viewport["frame"]["height"].as_f64().unwrap(),
        100.0
    );
    assert!(
        d.model
            .entities
            .iter()
            .filter_map(ifccad::IfccadEntity::as_native)
            .filter(|e| catalogue_family(&e.kind) == Some("blockInstance"))
            .count()
            >= 8
    );
    for room in ["Living room", "Kitchen", "Hall", "WC"] {
        assert!(String::from_utf8_lossy(&bytes).contains(room));
    }
}

#[test]
fn compact_examples_recover_sparse_ids_without_changing_content_or_fragments() {
    use serde_json::{json, Value};
    use std::collections::BTreeMap;
    let original: Value = serde_json::from_slice(include_bytes!(
        "../tests/fixtures/ifccad/blocks-and-fragments.ifcx"
    ))
    .unwrap();
    let canonical = consistency::normalize(&original).unwrap();
    assert_eq!(
        canonical,
        consistency::normalize(&serde_json::from_slice(&canonical).unwrap()).unwrap()
    );
    let mut mapping = BTreeMap::new();
    for node in original["data"].as_array().unwrap() {
        let path = node["path"].as_str().unwrap();
        let split = if let Some(id) = path.strip_prefix("/cad/d1/e") {
            Some(("/cad/d1/e", id))
        } else {
            path.rsplit_once('/')
                .filter(|(prefix, _)| prefix.starts_with("/cad/d1/"))
        };
        if let Some((prefix, id)) = split {
            if let Ok(id) = id.parse::<u64>() {
                if id > 0 {
                    mapping.insert(
                        path.to_owned(),
                        format!(
                            "{prefix}{}{mapped}",
                            if prefix.ends_with("/e") { "" } else { "/" },
                            mapped = id * 17 + 101
                        ),
                    );
                }
            }
        }
    }
    fn sparse(value: &mut Value, mapping: &BTreeMap<String, String>) {
        match value {
            Value::String(text) => {
                if let Some(new) = mapping.get(text) {
                    *text = new.clone();
                }
            }
            Value::Array(values) => values.iter_mut().for_each(|v| sparse(v, mapping)),
            Value::Object(values) => values.values_mut().for_each(|v| sparse(v, mapping)),
            _ => {}
        }
    }
    let mut modified = original.clone();
    sparse(&mut modified, &mapping);
    for node in modified["data"].as_array_mut().unwrap() {
        if let Some(drawing) = node["attributes"].get_mut("ifccad::drawing") {
            for field in [
                "nextEntityId",
                "nextLayerId",
                "nextLayoutId",
                "nextBlockId",
                "nextLinePatternId",
            ] {
                drawing[field] = json!(10000);
            }
        }
    }
    let recovered: Value =
        serde_json::from_slice(&consistency::normalize(&modified).unwrap()).unwrap();
    assert_eq!(recovered, original);
    let fragments: Vec<_> = recovered["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["path"] == "/cad/d1/e1")
        .collect();
    assert_eq!(fragments.len(), 2);
    assert!(fragments[0]["attributes"]
        .get("ifccad::geom::lineSegment")
        .is_none());
    assert!(fragments[1]["attributes"]
        .get("ifccad::geom::lineSegment")
        .is_some());
    let foreign = recovered["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["path"] == "/reference/design-intent")
        .unwrap();
    assert_eq!(foreign["children"]["line"], "/cad/d1/e1");
    assert_eq!(foreign["inherits"]["reference"], "/reference/shared-note");
}

#[test]
fn every_ifccad_example_uses_compact_ids_and_writer_node_order() {
    use serde::de::{IgnoredAny, MapAccess, Visitor};
    use serde::{Deserialize, Deserializer};
    use std::fmt;
    struct NodeKeys(Vec<String>);
    impl<'de> Deserialize<'de> for NodeKeys {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct Keys;
            impl<'de> Visitor<'de> for Keys {
                type Value = NodeKeys;
                fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                    f.write_str("an IFCX node")
                }
                fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<NodeKeys, M::Error> {
                    let mut keys = Vec::new();
                    while let Some(key) = map.next_key()? {
                        keys.push(key);
                        map.next_value::<IgnoredAny>()?;
                    }
                    Ok(NodeKeys(keys))
                }
            }
            deserializer.deserialize_map(Keys)
        }
    }
    #[derive(Deserialize)]
    struct FileKeys {
        data: Vec<NodeKeys>,
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/ifccad");
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "ifcx") {
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        let loaded = ifccad::load_ifccad_bytes(&bytes, Default::default()).unwrap();
        let d = loaded.document();
        let mut papers: Vec<_> = d.paper_layouts.iter().collect();
        papers.sort_by_key(|p| p.tab_index);
        let ids: Vec<_> = d
            .model
            .entities
            .iter()
            .chain(papers.iter().flat_map(|p| &p.entities))
            .chain(d.blocks.iter().flat_map(|b| &b.entities))
            .flat_map(|e| {
                let mut ids = vec![e.id()];
                if let Some(ifccad::IfccadNativeEntity {
                    kind: ifccad::IfccadEntityKind::BlockInstance { attributes, .. },
                    ..
                }) = e.as_native()
                {
                    ids.extend(attributes.iter().map(|a| a.id));
                }
                ids
            })
            .collect();
        assert_eq!(
            ids,
            (1..=ids.len() as u64).collect::<Vec<_>>(),
            "{}",
            path.display()
        );
        assert_eq!(d.id_counters.next_entity_id, ids.len() as u64 + 1);
        for (mut ids, next, allow_zero) in [
            (
                std::iter::once(d.model.id)
                    .chain(papers.iter().map(|p| p.id))
                    .collect::<Vec<_>>(),
                d.id_counters.next_layout_id,
                false,
            ),
            (
                d.layers.iter().map(|l| l.id).collect(),
                d.id_counters.next_layer_id,
                true,
            ),
            (
                d.line_patterns.iter().map(|p| p.id.0).collect(),
                d.id_counters.next_line_pattern_id,
                true,
            ),
            (
                d.blocks.iter().map(|b| b.id).collect(),
                d.id_counters.next_block_id,
                false,
            ),
            (
                d.external_sources
                    .iter()
                    .map(|source| source.id.0)
                    .collect(),
                d.id_counters.next_external_source_id,
                false,
            ),
        ] {
            ids.sort();
            let first = if allow_zero && ids.first() == Some(&0) {
                0
            } else {
                1
            };
            assert_eq!(
                ids,
                (first..first + ids.len() as u64).collect::<Vec<_>>(),
                "{}",
                path.display()
            );
            assert_eq!(next, first + ids.len() as u64);
        }
        let keys: FileKeys = serde_json::from_slice(&bytes).unwrap();
        for NodeKeys(keys) in keys.data {
            assert_eq!(keys.first().map(String::as_str), Some("path"));
            let core: Vec<_> = keys
                .iter()
                .map(String::as_str)
                .filter(|k| ["path", "children", "attributes"].contains(k))
                .collect();
            assert_eq!(
                core,
                if core.contains(&"children") {
                    vec!["path", "children", "attributes"]
                } else {
                    vec!["path", "attributes"]
                }
            );
        }
    }
}

#[test]
fn representative_native_examples_strict_read_and_cover_entity_families() {
    for bytes in [
        include_bytes!("../examples/ifccad/overview.ifcx").as_slice(),
        include_bytes!("../tests/fixtures/ifccad/layouts-viewports.ifcx").as_slice(),
        include_bytes!("../tests/fixtures/ifccad/blocks-and-fragments.ifcx").as_slice(),
    ] {
        ifccad::load_ifccad_bytes(bytes, Default::default()).unwrap();
    }
}

#[test]
fn curated_overviews_include_complex_patterns_without_expanding_the_chooser() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let ifccad = ifccad::load_ifccad_bytes(
        &std::fs::read(root.join("examples/ifccad/overview.ifcx")).unwrap(),
        Default::default(),
    )
    .unwrap();
    let symbols: std::collections::BTreeSet<_> = ifccad
        .document()
        .line_patterns
        .iter()
        .flat_map(|pattern| &pattern.pattern)
        .filter_map(|element| match &element.marker {
            Some(ifccad::IfccadLinePatternMarker::Symbol {
                symbol_source_id, ..
            }) => Some(*symbol_source_id),
            _ => None,
        })
        .collect();
    assert_eq!(symbols.len(), 2);
    let sources: Vec<_> = ifccad
        .document()
        .external_sources
        .iter()
        .filter(|s| matches!(s.source, ifccad::IfccadExternalSourceContent::Shx {}))
        .collect();
    assert_eq!(sources.len(), 3);
    assert_eq!(
        sources.iter().filter(|s| !symbols.contains(&s.id)).count(),
        1
    );
    assert!(ifccad
        .document()
        .line_patterns
        .iter()
        .any(|p| p.name == "Mixed" && p.pattern.iter().any(|e| e.marker.is_some())));
}

#[test]
fn catalogue_marker_instances_own_distinct_text_and_mtext_attributes() {
    use ifccad::*;
    let bytes = catalogue::build().unwrap();
    let d = load_ifccad_bytes(&bytes, Default::default()).unwrap();
    let d = d.document();
    let marker = d
        .blocks
        .iter()
        .find(|b| b.name == "Catalogue marker")
        .unwrap();
    assert_eq!(
        marker
            .entities
            .iter()
            .filter_map(|e| e.as_native())
            .filter(|e| matches!(e.kind, IfccadEntityKind::AttributeDefinition(_)))
            .count(),
        2
    );
    let mut codes = std::collections::BTreeSet::new();
    let mut count = 0;
    for e in d.model.entities.iter().filter_map(|e| e.as_native()) {
        if let IfccadEntityKind::BlockInstance {
            definition_id,
            attributes,
            ..
        } = &e.kind
        {
            if *definition_id != marker.id {
                continue;
            }
            count += 1;
            assert_eq!(attributes.len(), 2);
            for a in attributes {
                let id = a
                    .value
                    .definition_id
                    .expect("reliable native definition reference");
                assert!(marker.entities.iter().any(|e| e.id() == id));
            }
            let code = attributes.iter().find(|a| a.value.tag == "CODE").unwrap();
            codes.insert(code.value.text.content[0].text.clone());
            assert!(attributes
                .iter()
                .find(|a| a.value.tag == "NOTE")
                .unwrap()
                .value
                .m_text
                .is_some());
        }
    }
    assert_eq!(count, 3);
    assert_eq!(codes.len(), 3);
}

#[test]
fn catalogue_groups_both_reference_types_and_a_classic_polyline_supplement() {
    use ifccad::*;
    let loaded = load_ifccad_bytes(&catalogue::build().unwrap(), Default::default()).unwrap();
    let document = loaded.document();
    let refs: Vec<_> = document
        .model
        .entities
        .iter()
        .filter_map(IfccadEntity::as_native)
        .filter_map(|e| {
            if let IfccadEntityKind::Xref(x) = &e.kind {
                Some(x)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        refs.len(),
        2,
        "one simple drawing XREF and one IFC XREF in the catalogue"
    );
    assert!(refs
        .iter()
        .any(|x| matches!(x.target, IfccadXrefTarget::Drawing(_))));
    assert!(refs
        .iter()
        .any(|x| matches!(x.target, IfccadXrefTarget::IfcView(_))));
    assert_eq!(document.ifc_views.len(), 1);
    assert_eq!(document.ifc_xref_definitions.len(), 1);
    let seed = load_ifccad_bytes(
        include_bytes!("../examples/support/fixtures/ifc-xref-two-walls.ifcx"),
        Default::default(),
    )
    .unwrap();
    assert_eq!(
        document.ifc_xref_definitions[0].continuity,
        seed.document().ifc_xref_definitions[0].continuity,
        "producer snapshot remains verbatim"
    );
    let preservation = document
        .preservation
        .as_ref()
        .expect("classic polyline source form");
    assert_eq!(preservation.records.len(), 1);
    let record = &preservation.records[0];
    assert_eq!(record.role, IfccadPreservationRole::Supplement);
    let IfccadPreservationTarget::Entity(id) = record.bindings[0].target else {
        panic!()
    };
    let native = document
        .model
        .entities
        .iter()
        .find(|e| e.id() == id)
        .unwrap()
        .as_native()
        .unwrap();
    let IfccadEntityKind::PlanarPolyline {
        vertices,
        thickness,
        ..
    } = &native.kind
    else {
        panic!()
    };
    assert_eq!(vertices.len(), 3);
    assert_eq!(*thickness, 15.);
    let seed = load_ifccad_bytes(
        include_bytes!("../examples/support/fixtures/polyline2d-supplement.ifcx"),
        Default::default(),
    )
    .unwrap();
    let original = &seed.document().preservation.as_ref().unwrap().records[0];
    assert_eq!(
        record.payload, original.payload,
        "native catalogue does not rewrite provider bytes"
    );
    assert_eq!(
        record.conditions[0].baseline,
        original.conditions[0].baseline
    );
}
