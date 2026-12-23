use super::*;
use ifccad::{IfccadColor, IfccadMode, IfccadPlotStyle, IfccadPlotStyleMode};

const MEMBER: &str = "ifccad::entity::layer";
const COLOR: &str = "ifccad::entity::color";
const WEIGHT: &str = "ifccad::entity::lineWeight";
const PATTERN: &str = "ifccad::entity::linePattern";
const VISIBLE: &str = "ifccad::entity::visible";
const NAME: &str = "ifccad::layer::name";
const LAYER_COLOR: &str = "ifccad::layer::color";
const LAYER_PATTERN: &str = "ifccad::layer::linePattern";
const LOCK: &str = "ifccad::layer::locked";

fn example() -> IfccadDocument {
    let mut doc = native(GALLERY);
    let mut layer = doc.layers[0].clone();
    layer.id = 2;
    layer.name = "Fundering".into();
    layer.appearance.color = IfccadColor::rgb(40, 100, 180);
    layer.appearance.line_weight = 0.25;
    layer.locked = true;
    doc.layers.push(layer);
    doc.id_counters.next_layer_id = 3;
    let line = doc
        .model
        .entities
        .iter_mut()
        .find(|e| e.id() == 19)
        .unwrap()
        .as_native_mut()
        .unwrap();
    line.layer_id = 2;
    line.appearance.line_weight = IfccadMode::Explicit(0.5);
    doc
}

fn overlay(g: &mut Value, path: &str, name: &str, value: Value) {
    g["data"].as_array_mut().unwrap().push(json!({
        "path":path,"attributes":{ (name):value }
    }));
}

fn compact(g: &Value) -> (Value, IfccadDocument) {
    let (mut current, doc) = load(g).unwrap();
    let bytes = current
        .encode_compact(&doc, CompactCompression::None)
        .unwrap();
    let (mut saved, restored) = UuidContext::load(&bytes, Default::default()).unwrap();
    assert_eq!(doc, restored);
    let out = serde_json::from_slice(&saved.encode(&restored).unwrap()).unwrap();
    (out, restored)
}

#[test]
fn layer_and_entity_edits_keep_geometry_refs_and_draw_order() {
    let doc = example();
    let (ids, mut g) = experiment(&doc);
    let layer = ids.layer(2).unwrap().to_string();
    let line = ids.entity(19).unwrap().to_string();
    let layout = ids.layout(1).unwrap().to_string();
    let before = node(&mut g, &layout).clone();
    let layer_node = node(&mut g, &layer).clone();
    let line_node = node(&mut g, &line).clone();
    assert_eq!(line_node["attributes"][MEMBER], layer);
    assert_eq!(layer_node["attributes"][NAME], "Fundering");
    assert_eq!(layer_node["attributes"][LOCK], true);
    assert!(line_node["attributes"].get(COLOR).is_none());
    for n in g["data"].as_array().unwrap() {
        for key in [
            "ifccad::entity",
            "ifccad::entity::appearance",
            "ifccad::layer",
        ] {
            assert!(n["attributes"].get(key).is_none());
        }
    }
    println!("Presentation example {}", json!([layer_node, line_node]));
    overlay(&mut g, &layer, LAYER_COLOR, json!({"rgb":[20,140,80]}));
    overlay(&mut g, &layer, LOCK, json!(false));
    overlay(
        &mut g,
        &line,
        WEIGHT,
        json!({"mode":"Explicit","value":0.7}),
    );
    overlay(
        &mut g,
        &line,
        COLOR,
        json!({"mode":"Explicit","value":{"rgb":[1,2,3]}}),
    );
    overlay(&mut g, &line, COLOR, json!({"mode":"ByLayer"}));
    let (mut out, restored) = compact(&g);
    let mut expected = doc;
    let l = expected.layers.iter_mut().find(|l| l.id == 2).unwrap();
    l.locked = false;
    l.appearance.color = IfccadColor::rgb(20, 140, 80);
    expected
        .model
        .entities
        .iter_mut()
        .find(|e| e.id() == 19)
        .unwrap()
        .as_native_mut()
        .unwrap()
        .appearance
        .line_weight = IfccadMode::Explicit(0.7);
    let expected = ids.clone().encode(&expected).unwrap();
    assert_eq!(
        UuidContext::load(&expected, Default::default()).unwrap().1,
        restored
    );
    assert_eq!(*node(&mut out, &layout), before);
    assert_eq!(node(&mut out, &line)["attributes"][MEMBER], layer);
}

#[test]
fn presentation_handles_plot_styles_modes_and_references() {
    let mut doc = example();
    doc.plot_style_mode = IfccadPlotStyleMode::Named;
    doc.plot_styles
        .entity_assignments
        .insert(19, IfccadPlotStyle::ByBlock);
    doc.plot_styles.layer_assignments.insert(
        2,
        IfccadPlotStyle::Named {
            name: "Heavy".into(),
        },
    );
    let (ids, mut g) = experiment(&doc);
    let layer = ids.layer(2).unwrap().to_string();
    let line = ids.entity(19).unwrap().to_string();
    let pattern = node(&mut g, &layer)["attributes"][LAYER_PATTERN].clone();
    assert!(Uuid::parse_str(pattern.as_str().unwrap()).is_ok());
    for (field, v) in [
        ("visible", json!(false)),
        ("frozen", json!(true)),
        ("frozenInNewViewports", json!(true)),
        ("plottable", json!(false)),
        ("description", json!("Foundation lines")),
        ("opacity", json!(0.75)),
    ] {
        overlay(&mut g, &layer, &format!("ifccad::layer::{field}"), v);
    }
    overlay(
        &mut g,
        &line,
        PATTERN,
        json!({"mode":"Explicit","value":pattern}),
    );
    overlay(
        &mut g,
        &line,
        "ifccad::entity::opacity",
        json!({"mode":"ByBlock"}),
    );
    overlay(
        &mut g,
        &line,
        "ifccad::entity::linePatternScale",
        json!(0.5),
    );
    overlay(&mut g, &line, VISIBLE, json!(false));
    let (mut out, loaded) = compact(&g);
    let (fresh, original) =
        UuidContext::load(&ids.clone().encode(&doc).unwrap(), Default::default()).unwrap();
    let l = loaded
        .layers
        .iter()
        .find(|l| fresh.layer(l.id) == ids.layer(2))
        .unwrap();
    assert!(l.frozen && l.frozen_in_new_viewports && !l.visible && !l.plottable && l.locked);
    assert_eq!(l.description.as_deref(), Some("Foundation lines"));
    assert_eq!(l.appearance.opacity, 0.75);
    assert_eq!(loaded.plot_styles, original.plot_styles);
    let a = &node(&mut out, &line)["attributes"];
    assert_eq!(a[PATTERN]["value"], pattern);
    assert_eq!(a["ifccad::entity::opacity"]["mode"], "ByBlock");
    assert_eq!(a[VISIBLE], false);
    assert_eq!(a["ifccad::entity::linePatternScale"], 0.5);
}

#[test]
fn attribute_inherits_only_unpinned_presentation_properties() {
    let (ids, mut g) = experiment(&native(GALLERY));
    let path = ids.attribute_path(ids.entity(2).unwrap()).unwrap();
    let def = ids.entity(44).unwrap().to_string();
    let a = node(&mut g, path)["attributes"].as_object_mut().unwrap();
    a.remove(COLOR);
    a.insert(WEIGHT.into(), json!({"mode":"Explicit","value":0.5}));
    overlay(
        &mut g,
        &def,
        COLOR,
        json!({"mode":"Explicit","value":{"rgb":[40,100,180]}}),
    );
    overlay(
        &mut g,
        &def,
        WEIGHT,
        json!({"mode":"Explicit","value":0.25}),
    );
    overlay(&mut g, &def, VISIBLE, json!(false));
    let (mut out, doc) = compact(&g);
    let a = &node(&mut out, path)["attributes"];
    assert!(a.get(COLOR).is_none());
    assert_eq!(a[VISIBLE], true);
    assert_eq!(a[WEIGHT]["value"], 0.5);
    let (fresh, _) = load(&out).unwrap();
    let code = rebound(&ids, &fresh, &doc, 2);
    let attr = |doc: &IfccadDocument| {
        let block = doc
            .model
            .entities
            .iter()
            .find(|e| fresh.entity(e.id()) == ids.entity(1))
            .unwrap();
        let ifccad::IfccadEntityKind::BlockInstance { attributes, .. } =
            &block.as_native().unwrap().kind
        else {
            panic!()
        };
        attributes.iter().find(|a| a.id == code).unwrap().clone()
    };
    assert_eq!(
        attr(&doc).appearance.color,
        IfccadMode::Explicit(IfccadColor::rgb(40, 100, 180))
    );
    assert!(attr(&doc).visible);
    overlay(&mut out, &def, COLOR, json!({"mode":"ByBlock"}));
    let (_, changed) = load(&out).unwrap();
    assert_eq!(attr(&changed).appearance.color, IfccadMode::ByBlock);
    assert_eq!(
        attr(&changed).appearance.line_weight,
        IfccadMode::Explicit(0.5)
    );
    overlay(&mut out, path, COLOR, json!({"mode":"ByLayer"}));
    let (_, pinned) = compact(&out);
    assert_eq!(attr(&pinned).appearance.color, IfccadMode::ByLayer);
}

#[test]
fn embedded_presentation_follows_its_own_template() {
    let (ids, mut g) = experiment(&native(GALLERY));
    let outer = ids.attribute_path(ids.entity(3).unwrap()).unwrap();
    let template = ids.entity(45).unwrap().to_string();
    let (slot, target) = node(&mut g, &template)["children"]
        .as_object()
        .unwrap()
        .iter()
        .next()
        .unwrap();
    let path = format!("{outer}/{slot}");
    let target = target.as_str().unwrap().to_owned();
    node(&mut g, &path)["attributes"]
        .as_object_mut()
        .unwrap()
        .remove(VISIBLE);
    overlay(&mut g, &target, VISIBLE, json!(false));
    overlay(&mut g, &target, COLOR, json!({"mode":"ByBlock"}));
    let (mut out, doc) = compact(&g);
    let (fresh, _) = load(&out).unwrap();
    let embedded = value(&doc, rebound(&ids, &fresh, &doc, 3))
        .m_text
        .as_ref()
        .unwrap();
    assert!(!embedded.visible);
    assert_eq!(embedded.appearance.color, IfccadMode::ByLayer);
    assert!(node(&mut out, &path)["attributes"].get(VISIBLE).is_none());
    assert_eq!(node(&mut out, outer)["attributes"][VISIBLE], true);
}

#[test]
fn reject_obsolete_conflicting_or_mistyped_properties() {
    let (ids, g) = experiment(&example());
    let layer = ids.layer(2).unwrap().to_string();
    let line = ids.entity(19).unwrap().to_string();
    for (path, k, v) in [
        (&line, "ifccad::entity", json!({})),
        (&layer, "ifccad::layer", json!({})),
        (&line, "ifccad::entity::appearance", json!({})),
        (&line, LOCK, json!(true)),
        (&layer, COLOR, json!({"mode":"ByLayer"})),
        (&line, MEMBER, json!(line)),
        (&layer, LAYER_PATTERN, json!(line)),
        (&line, VISIBLE, Value::Null),
        (
            &line,
            COLOR,
            json!({"mode":"ByLayer","value":{"rgb":[1,2,3]}}),
        ),
        (&line, PATTERN, json!({"mode":"Explicit"})),
        (&layer, LOCK, json!(1)),
        (
            &layer,
            LAYER_COLOR,
            json!({"kind":"Foreground","rgb":[1,2,3]}),
        ),
    ] {
        let mut bad = g.clone();
        overlay(&mut bad, path, k, v);
        assert!(load(&bad).is_err(), "accepted {k}");
    }
}
