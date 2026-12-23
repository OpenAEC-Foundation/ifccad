use super::*;
const CONTENT: &str = "ifccad::text::content";
const PARAGRAPHS: &str = "ifccad::mText::content";
const ROTATION: &str = "ifccad::text::rotation";
const BACKWARD: &str = "ifccad::text::backward";
const UPSIDE_DOWN: &str = "ifccad::text::upsideDown";
const OBLIQUE: &str = "ifccad::text::obliqueAngle";
const THICKNESS: &str = "ifccad::text::thickness";
const TEXT: &str = "ifccad::text";
const MTEXT: &str = "ifccad::mText";
const STYLE: &str = "ifccad::text::style";

fn with_matching_labels() -> IfccadDocument {
    let mut raw: Value = serde_json::from_slice(GALLERY).unwrap();
    let outer =
        node(&mut raw, "/cad/d1/e2")["attributes"]["ifccad::blockAttribute"]["text"].clone();
    let inner = node(&mut raw, "/cad/d1/e3")["attributes"]["ifccad::blockAttribute"]["mText"]
        ["text"]
        .clone();
    node(&mut raw, "/cad/d1/e20")["attributes"][TEXT] = outer;
    let label = node(&mut raw, "/cad/d1/e21")["attributes"]
        .as_object_mut()
        .unwrap();
    label.remove(TEXT);
    label.insert(MTEXT.to_owned(), inner);
    native(&serde_json::to_vec(&raw).unwrap())
}

#[test]
fn ordinary_text_and_attribute_text_share_the_same_components() {
    let doc = with_matching_labels();
    let (mut ids, mut g) = experiment(&doc);
    assert!(!g.to_string().contains("ifccad::experiment::"));
    assert_eq!(g["schemas"], json!({}));
    assert_eq!(
        g["imports"],
        json!([{"uri":"urn:openaec:schema:ontwikkeling"}])
    );
    let code = ids.attribute_path(ids.entity(2).unwrap()).unwrap();
    let room = ids.attribute_path(ids.entity(3).unwrap()).unwrap();
    let template = node(&mut g, &ids.entity(45).unwrap().to_string());
    let slot = template["children"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap();
    let embedded = format!("{room}/{slot}");
    for (id, path, fields) in [
        (
            20,
            code,
            vec![
                TEXT,
                STYLE,
                HEIGHT,
                "ifccad::text::horizontal",
                "ifccad::text::vertical",
                "ifccad::text::widthFactor",
                CONTENT,
                ROTATION,
                BACKWARD,
                UPSIDE_DOWN,
                THICKNESS,
                OBLIQUE,
            ],
        ),
        (
            21,
            embedded.as_str(),
            vec![
                MTEXT,
                PARAGRAPHS,
                ROTATION,
                BACKWARD,
                UPSIDE_DOWN,
                STYLE,
                HEIGHT,
                "ifccad::mText::attachment",
                "ifccad::mText::wrapping",
            ],
        ),
    ] {
        let label = node(&mut g, &ids.entity(id).unwrap().to_string())["attributes"].clone();
        let value = &node(&mut g, path)["attributes"];
        for k in fields {
            assert!(label.get(k).is_some(), "{k}");
            assert_eq!(label[k], value[k], "{k}");
        }
    }
    for path in [code, room] {
        let attrs = &node(&mut g, path)["attributes"];
        assert!(attrs["ifccad::blockAttribute"].get("text").is_none());
        assert!(attrs["ifccad::blockAttribute"].get("mText").is_none());
        assert!(attrs[TEXT].get("style").is_none());
        assert!(attrs[TEXT]["layout"].get("height").is_none());
    }
    let bytes = ids.encode_compact(&doc, CompactCompression::None).unwrap();
    let old = b"ifccad::experiment::";
    assert!(!bytes.windows(old.len()).any(|w| w == old));
    let (mut c, saved) = UuidContext::load(&bytes, Default::default()).unwrap();
    assert_eq!(saved, load(&g).unwrap().1);
    assert_eq!(
        serde_json::from_slice::<Value>(&c.encode(&saved).unwrap()).unwrap(),
        g
    );
}

#[test]
fn embedded_height_follows_its_template_independently_of_runs_and_outer_text() {
    let doc = with_matching_labels();
    let (ids, mut g) = experiment(&doc);
    let (fresh, doc) = load(&g).unwrap();
    let room_id = rebound(&ids, &fresh, &doc, 3);
    let other_id = rebound(&ids, &fresh, &doc, 12);
    let room = ids.attribute_path(ids.entity(3).unwrap()).unwrap();
    let definition = node(&mut g, &ids.entity(45).unwrap().to_string());
    let (slot, target) = definition["children"]
        .as_object()
        .unwrap()
        .iter()
        .next()
        .unwrap();
    let path = format!("{room}/{slot}");
    let target = target.as_str().unwrap().to_owned();
    node(&mut g, &path)["attributes"]
        .as_object_mut()
        .unwrap()
        .remove(HEIGHT);
    node(&mut g, &target)["attributes"][HEIGHT] = json!(6.0);
    let (mut c, changed) = load(&g).unwrap();
    let attr = value(&changed, room_id);
    let inner = &attr.m_text.as_ref().unwrap().text;
    assert_eq!(inner.height, 6.);
    assert_eq!(
        inner.content,
        value(&doc, room_id).m_text.as_ref().unwrap().text.content
    );
    assert_eq!(attr.text, value(&doc, room_id).text);
    assert_eq!(value(&changed, other_id), value(&doc, other_id));
    let bytes = c
        .encode_compact(&changed, CompactCompression::None)
        .unwrap();
    let (mut c, again) = UuidContext::load(&bytes, Default::default()).unwrap();
    let mut saved: Value = serde_json::from_slice(&c.encode(&again).unwrap()).unwrap();
    assert!(node(&mut saved, &path)["attributes"].get(HEIGHT).is_none());
}

#[test]
fn reject_obsolete_or_duplicated_opinions() {
    let (ids, g) = experiment(&native(GALLERY));
    let p = ids.attribute_path(ids.entity(2).unwrap()).unwrap();
    for k in [
        "ifccad::experiment::height",
        "ifccad::text::effects",
        PARAGRAPHS,
        "ifccad::mText::wrapping",
        MTEXT,
    ] {
        let mut bad = g.clone();
        node(&mut bad, p)["attributes"][k] = json!({});
        assert!(load(&bad).is_err(), "{k}");
    }
    let mut bad = g.clone();
    node(&mut bad, p)["attributes"][TEXT]["layout"]["height"] = json!(2.5);
    assert!(load(&bad).is_err());
    for key in [
        "content",
        "rotation",
        "obliqueAngle",
        "backward",
        "thickness",
        "upsideDown",
    ] {
        let mut bad = g.clone();
        node(&mut bad, p)["attributes"][TEXT][key] = json!(false);
        assert!(load(&bad).is_err());
    }
    let mut bad = g.clone();
    node(&mut bad, p)["attributes"]
        .as_object_mut()
        .unwrap()
        .remove(CONTENT);
    assert!(load(&bad).is_err());
    let mut bad = g;
    node(&mut bad, p)["attributes"]["ifccad::blockAttribute"]["text"] = json!({});
    assert!(load(&bad).is_err());
}

fn overlay(graph: &mut Value, path: &str, name: &str, value: Value) {
    graph["data"].as_array_mut().unwrap().push(json!({
        "path":path, "attributes":{ (name):value }
    }));
}

#[test]
fn later_fragments_edit_text_without_replacing_layout_or_placement() {
    let (ids, mut g) = experiment(&with_matching_labels());
    let path = ids.entity(20).unwrap().to_string();
    let mut expected = node(&mut g, &path)["attributes"].clone();
    let mut content = expected[CONTENT].clone();
    content[0]["text"] = json!("B-12");
    for (name, v) in [
        (HEIGHT, json!(3.5)),
        (ROTATION, json!(0.25)),
        (BACKWARD, json!(true)),
        (CONTENT, content),
        (ROTATION, json!(0.5)),
        (OBLIQUE, json!(0.1)),
        (THICKNESS, json!(0.75)),
    ] {
        expected[name] = v.clone();
        overlay(&mut g, &path, name, v);
    }
    let (mut current, doc) = load(&g).unwrap();
    let bytes = current
        .encode_compact(&doc, CompactCompression::None)
        .unwrap();
    let (mut saved, doc) = UuidContext::load(&bytes, Default::default()).unwrap();
    let mut out: Value = serde_json::from_slice(&saved.encode(&doc).unwrap()).unwrap();
    assert_eq!(node(&mut out, &path)["attributes"], expected);
}

#[test]
fn pinned_false_and_zero_override_template_while_other_properties_follow() {
    let (ids, mut g) = experiment(&native(GALLERY));
    let path = ids.attribute_path(ids.entity(2).unwrap()).unwrap();
    let def = ids.entity(44).unwrap().to_string();
    let attrs = node(&mut g, path)["attributes"].as_object_mut().unwrap();
    attrs.remove(UPSIDE_DOWN);
    attrs.remove(OBLIQUE);
    for (name, v) in [
        (BACKWARD, json!(true)),
        (UPSIDE_DOWN, json!(true)),
        (ROTATION, json!(0.4)),
        (OBLIQUE, json!(0.2)),
    ] {
        overlay(&mut g, &def, name, v);
    }
    let (mut current, doc) = load(&g).unwrap();
    let code = rebound(&ids, &current, &doc, 2);
    let t = &value(&doc, code).text;
    assert!(!t.backward && t.upside_down);
    assert_eq!(t.rotation, 0.);
    assert_eq!(t.oblique_angle, 0.2);
    let bytes = current
        .encode_compact(&doc, CompactCompression::None)
        .unwrap();
    let (mut saved, doc) = UuidContext::load(&bytes, Default::default()).unwrap();
    let mut out: Value = serde_json::from_slice(&saved.encode(&doc).unwrap()).unwrap();
    let a = &node(&mut out, path)["attributes"];
    assert_eq!(a[BACKWARD], false);
    assert_eq!(a[ROTATION], 0.);
    assert!(a.get(UPSIDE_DOWN).is_none() && a.get(OBLIQUE).is_none());
    overlay(&mut out, &def, UPSIDE_DOWN, json!(false));
    overlay(&mut out, path, ROTATION, json!(0.1));
    let (_, changed) = load(&out).unwrap();
    let t = &value(&changed, code).text;
    assert!(!t.backward && !t.upside_down);
    assert_eq!(t.rotation, 0.1);
    assert_eq!(t.oblique_angle, 0.2);
}

#[test]
fn multiline_content_and_orientation_have_independent_overlays() {
    let (ids, mut g) = experiment(&native(GALLERY));
    let (fresh, original) = load(&g).unwrap();
    let room_id = rebound(&ids, &fresh, &original, 3);
    let outer = ids.attribute_path(ids.entity(3).unwrap()).unwrap();
    let def = ids.entity(45).unwrap().to_string();
    let (key, target) = node(&mut g, &def)["children"]
        .as_object()
        .unwrap()
        .iter()
        .next()
        .unwrap();
    let path = format!("{outer}/{key}");
    let target = target.as_str().unwrap().to_owned();
    let a = node(&mut g, &path)["attributes"].as_object_mut().unwrap();
    a.remove(ROTATION);
    let mut content = a[PARAGRAPHS].clone();
    content[0]["inlines"][0]["text"] = json!("Revised");
    overlay(&mut g, &target, ROTATION, json!(0.3));
    overlay(&mut g, &path, PARAGRAPHS, content.clone());
    overlay(&mut g, &path, BACKWARD, json!(true));
    let (mut current, doc) = load(&g).unwrap();
    let t = &value(&doc, room_id).m_text.as_ref().unwrap().text;
    assert_eq!(t.rotation, 0.3);
    assert!(t.backward);
    assert_eq!(value(&doc, room_id).text, value(&original, room_id).text);
    let mut out: Value = serde_json::from_slice(&current.encode(&doc).unwrap()).unwrap();
    let a = &node(&mut out, &path)["attributes"];
    assert_eq!(a[PARAGRAPHS], content);
    assert!(a.get(ROTATION).is_none());
    assert_eq!(a[BACKWARD], true);
}
