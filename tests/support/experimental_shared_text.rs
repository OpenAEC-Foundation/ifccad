use super::*;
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
    let draft: Value =
        serde_json::from_str(include_str!("../../schemas/drafts/ifccad-blocks.ifcx")).unwrap();
    assert_eq!(g["schemas"], draft["schemas"]);
    assert_eq!(g["imports"][0]["uri"], draft["header"]["id"]);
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
                "ifccad::text::effects",
            ],
        ),
        (
            21,
            embedded.as_str(),
            vec![
                MTEXT,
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
    assert_eq!(saved, doc);
    assert_eq!(
        serde_json::from_slice::<Value>(&c.encode(&saved).unwrap()).unwrap(),
        g
    );
}

#[test]
fn embedded_height_follows_its_template_independently_of_runs_and_outer_text() {
    let doc = with_matching_labels();
    let (ids, mut g) = experiment(&doc);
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
    let attr = value(&changed, 3);
    let inner = &attr.m_text.as_ref().unwrap().text;
    assert_eq!(inner.height, 6.);
    assert_eq!(
        inner.content,
        value(&doc, 3).m_text.as_ref().unwrap().text.content
    );
    assert_eq!(attr.text, value(&doc, 3).text);
    assert_eq!(value(&changed, 12), value(&doc, 12));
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
    let mut bad = g;
    node(&mut bad, p)["attributes"]["ifccad::blockAttribute"]["text"] = json!({});
    assert!(load(&bad).is_err());
}
