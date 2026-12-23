use super::*;

const HELLO: &[u8] = include_bytes!("../fixtures/ifccad/hello-cad.ifcx");

#[test]
fn line_children_are_links_even_with_numeric_keys_or_local_targets() {
    let (ids, mut graph) = experiment(&native(HELLO));
    let line = ids.entity(1).unwrap();
    let other = ids.entity(2).unwrap();
    let links = json!({"75":"external", "extra":other, "named":"offline", "removed":null});
    graph["data"]
        .as_array_mut()
        .unwrap()
        .push(json!({"path":line,"children":links}));
    let (mut current, doc) = load(&graph).unwrap();
    assert_eq!(current.child_slot(other), ids.child_slot(other));
    assert_eq!(json!(doc.ifcx.nodes[&line.to_string()].children), links);
    let bytes = current.encode(&doc).unwrap();
    let mut saved = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(node(&mut saved, &line.to_string())["children"], links);
    let (mut reopened, doc) = UuidContext::load(&bytes, Default::default()).unwrap();
    assert_eq!(reopened.encode(&doc).unwrap(), bytes);
}

#[test]
fn edit_reorder_and_reopen_preserve_the_whole_drawing_and_offline_contributors() {
    let mut doc = native(HELLO);
    // Keep two model lines in the same units. The second keeps its own CAD ID.
    doc.model.entities.truncate(2);
    let kind = doc.model.entities[0].as_native().unwrap().kind.clone();
    doc.model.entities[1].as_native_mut().unwrap().kind = kind;
    let (ids, mut graph) = experiment(&doc);
    let a = ids.entity(1).unwrap();
    let b = ids.entity(2).unwrap();
    let model = ids.layout(doc.model.id).unwrap().to_string();
    let checked = graph["imports"][0].clone();
    graph["imports"] =
        json!([{"uri":"urn:offline:project","revision":2},checked,{"uri":"urn:other"}]);
    graph["header"]["example"] = json!({"revision":9007199254740993_u64});
    graph["schemas"]["example::line"] = json!({"value":{"dataType":"Reference"}});
    graph["schemas"]["example::label"] = json!({"value":{"dataType":"String"}});
    for (id, role, sources) in [
        (a, "cut", json!(["wall", "column"])),
        (b, "outline", json!(["wall"])),
    ] {
        node(&mut graph, &id.to_string())["attributes"]["example::projection"] =
            json!({"view":"plan","role":role,"source":sources});
    }
    node(&mut graph, &model)["children"]["notes"] = json!("plan");
    graph["data"].as_array_mut().unwrap().extend([
        json!({"path":"plan","children":{"line":a,"empty":"empty"},"inherits":{"source":"offline/base"},
            "attributes":{"example::line":a,"example::label":a,"example::revision":17,
                "usd::xformop":{"unknown":"opaque"}}}),
        json!({"path":"empty"}),
    ]);
    let (mut current, mut edited) = load(&graph).unwrap();
    assert_ne!(edited.model.entities[0].id(), 1);
    let saved = edited.ifcx.clone();
    assert_eq!(saved.imports.len(), 2);
    assert!(saved.nodes["empty"].is_empty());
    assert_eq!(saved.nodes["plan"].children["line"], Some(a.to_string()));
    let ifccad::IfccadEntityKind::LineSegment { end, .. } =
        &mut edited.model.entities[0].as_native_mut().unwrap().kind
    else {
        panic!()
    };
    end[0] = 61.25;
    edited.model.entities.reverse();
    node(&mut graph, &a.to_string())["attributes"]["ifccad::geom::lineSegment"]["end"][0] =
        json!(61.25);
    node(&mut graph, &model)["attributes"][DRAW]
        .as_array_mut()
        .unwrap()
        .reverse();
    let bytes = current.encode(&edited).unwrap();
    week::assert_graph(&graph, &serde_json::from_slice(&bytes).unwrap());
    let (mut reopened, again) = UuidContext::load(&bytes, Default::default()).unwrap();
    assert_eq!(again.ifcx, saved);
    assert_eq!(reopened.entity(again.model.entities[0].id()), Some(b));
    assert_eq!(reopened.entity(again.model.entities[1].id()), Some(a));
    assert_eq!(reopened.child_slot(a), ids.child_slot(a));
    assert_eq!(reopened.child_slot(b), ids.child_slot(b));
    assert_eq!(reopened.encode(&again).unwrap(), bytes);
}

#[test]
fn block_placement_and_override_keep_their_own_extras_across_recomposition() {
    let (ids, mut graph) = experiment(&native(GALLERY));
    let instance = ids.entity(10).unwrap().to_string();
    let path = ids.attribute_path(ids.entity(12).unwrap()).unwrap();
    let insert = node(&mut graph, &instance);
    insert["inherits"]["material"] = json!("external");
    insert["attributes"]["example::source"] = json!({"source":"model"});
    node(&mut graph, path)["attributes"]["example::value"] = json!({"view":"offline"});
    let (mut current, mut doc) = load(&graph).unwrap();
    let extra = doc.ifcx.clone();
    assert!(!extra.nodes[&instance].attributes.contains_key(OP));
    assert!(!extra.nodes[&instance].inherits.contains_key("block"));
    current.recompose(&mut doc).unwrap();
    assert_eq!(doc.ifcx, extra);
    let result = current.encode(&doc).unwrap();
    week::assert_graph(&graph, &serde_json::from_slice(&result).unwrap());
}

#[test]
fn preserve_authored_fragment_opinions_even_when_composition_removes_inheritance() {
    let (ids, mut graph) = experiment(&native(HELLO));
    let path = ids.entity(1).unwrap().to_string();
    let first = node(&mut graph, &path);
    first["inherits"]["source"] = json!("base");
    first["attributes"]["example::a"] = json!(1);
    let last = json!({"path":path,"inherits":{"source":null},"attributes":{"example::a":null}});
    graph["data"].as_array_mut().unwrap().push(last.clone());
    let (mut current, doc) = load(&graph).unwrap();
    assert!(doc.ifcx.nodes[&path].inherits.is_empty());
    let bytes = current.encode(&doc).unwrap();
    let saved: Value = serde_json::from_slice(&bytes).unwrap();
    let records: Vec<_> = saved["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["path"] == path)
        .collect();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0]["inherits"]["source"], "base");
    assert_eq!(records[0]["attributes"]["example::a"], 1);
    assert_eq!(records[1], &last);
    assert!(UuidContext::load(
        &bytes,
        IfccadReadOptions {
            composition_policy: IfccadCompositionPolicy::RejectConflicts
        }
    )
    .is_err());
    let (mut reopened, again) = UuidContext::load(&bytes, Default::default()).unwrap();
    assert_eq!(reopened.encode(&again).unwrap(), bytes);
}

#[test]
fn fragment_history_uses_document_edits_and_never_resurrects_deleted_values() {
    let (ids, mut graph) = experiment(&native(HELLO));
    let path = ids.entity(1).unwrap().to_string();
    graph["data"].as_array_mut().unwrap().extend([
        json!({"path":path, "attributes":{"ex::tag":"early","ex::remove":1},
            "children":{"drawing":"old","removed":"early"},"inherits":{"source":"base"}}),
        json!({"path":path, "attributes":{"ex::tag":"late","ex::remove":2},
            "children":{"drawing":"late","removed":"late"},"inherits":{"source":null}}),
    ]);
    let (mut context, mut doc) = load(&graph).unwrap();
    let extra = doc.ifcx.nodes.get_mut(&path).unwrap();
    extra.attributes.insert("ex::tag".into(), json!("edited"));
    extra.attributes.remove("ex::remove");
    extra.children.insert("drawing".into(), Some("new".into()));
    extra.children.remove("removed");
    let bytes = context.encode(&doc).unwrap();
    let file: Value = serde_json::from_slice(&bytes).unwrap();
    let opinions: Vec<_> = file["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["path"] == path)
        .collect();
    assert_eq!(opinions.len(), 2);
    assert_eq!(opinions[0]["attributes"]["ex::tag"], "early");
    assert_eq!(opinions[1]["attributes"]["ex::tag"], "edited");
    assert_eq!(opinions[0]["children"]["drawing"], "old");
    assert_eq!(opinions[1]["children"]["drawing"], "new");
    assert_eq!(opinions[1]["inherits"], json!({"source":null}));
    for opinion in opinions {
        assert!(opinion["attributes"].get("ex::remove").is_none());
        assert!(opinion["children"].get("removed").is_none());
    }
    let (mut reopened, again) = UuidContext::load(&bytes, Default::default()).unwrap();
    assert_eq!(again.ifcx, doc.ifcx);
    assert_eq!(reopened.encode(&again).unwrap(), bytes);
}

#[test]
fn strict_readback_retains_an_explicit_null_inheritance_opinion() {
    let (ids, mut graph) = experiment(&native(HELLO));
    let path = ids.entity(1).unwrap().to_string();
    node(&mut graph, &path)["inherits"] = json!({"removed":null});
    let strict = IfccadReadOptions {
        composition_policy: IfccadCompositionPolicy::RejectConflicts,
    };
    let (mut current, doc) =
        UuidContext::load(&serde_json::to_vec(&graph).unwrap(), strict).unwrap();
    let bytes = current.encode(&doc).unwrap();
    week::assert_graph(&graph, &serde_json::from_slice(&bytes).unwrap());
    let (mut reopened, doc) = UuidContext::load(&bytes, Default::default()).unwrap();
    week::assert_graph(
        &graph,
        &serde_json::from_slice(&reopened.encode(&doc).unwrap()).unwrap(),
    );
}

#[test]
fn document_owns_extra_content_and_is_the_only_source_for_saves() {
    let (ids, mut graph) = experiment(&native(HELLO));
    let line = ids.entity(1).unwrap().to_string();
    node(&mut graph, &line)["attributes"]["example::role"] = json!("cut");
    graph["imports"]
        .as_array_mut()
        .unwrap()
        .insert(0, json!({"uri":"urn:offline"}));
    let (mut current, original) = load(&graph).unwrap();
    let mut edited = original.clone();
    edited.ifcx.nodes.get_mut(&line).unwrap().attributes["example::role"] = json!("outline");
    edited
        .ifcx
        .nodes
        .entry("index".into())
        .or_default()
        .children
        .insert("target".into(), Some(line.clone()));
    edited.ifcx.imports.clear();
    edited.ifcx.header.insert("revision".into(), json!(2));
    assert_eq!(
        original.ifcx.nodes[&line].attributes["example::role"],
        "cut"
    );
    assert!(UuidContext::default().encode(&edited).is_err());
    current.recompose(&mut edited).unwrap();
    let bytes = current.encode(&edited).unwrap();
    let (_, reopened) = UuidContext::load(&bytes, Default::default()).unwrap();
    assert_eq!(reopened.ifcx, edited.ifcx);
    assert_eq!(
        reopened.ifcx.nodes[&line].attributes["example::role"],
        "outline"
    );
    assert_eq!(
        reopened.ifcx.nodes["index"].children["target"],
        Some(line.clone())
    );
    let bytes = current.encode(&original).unwrap();
    let (_, restored) = UuidContext::load(&bytes, Default::default()).unwrap();
    assert_eq!(restored.ifcx, original.ifcx);
    edited.ifcx = Default::default();
    let bytes = current.encode(&edited).unwrap();
    assert!(UuidContext::load(&bytes, Default::default())
        .unwrap()
        .1
        .ifcx
        .is_empty());
    current
        .encode_compact(&edited, CompactCompression::None)
        .unwrap();
}

#[test]
fn direct_content_edits_are_validated_and_writers_keep_or_refuse_them() {
    let mut doc = native(HELLO);
    assert!(doc.ifcx.is_empty());
    let (mut context, _) = experiment(&doc);
    doc.ifcx.nodes.entry("external".into()).or_default();
    let json = ifccad::encode_ifccad_document(&doc).unwrap();
    assert_eq!(native(json.bytes()).ifcx, doc.ifcx);
    let cbor = ifccad::encode_ifccad_cbor_document(&doc).unwrap();
    let cbor = ifccad::load_ifccad_cbor_bytes(cbor.bytes(), Default::default()).unwrap();
    assert_eq!(cbor.document().ifcx, doc.ifcx);
    assert!(context
        .encode_compact(&doc, CompactCompression::None)
        .is_err());
    let bytes = context.encode(&doc).unwrap();
    let (_, bound) = UuidContext::load(&bytes, Default::default()).unwrap();
    assert_eq!(bound.ifcx, doc.ifcx);
    // Its paths are UUIDs, which the ordinary formats do not write.
    assert!(ifccad::encode_ifccad_document(&bound).is_err());
    assert!(ifccad::encode_ifccad_cbor_document(&bound).is_err());
    #[cfg(feature = "ifccad-cbor-zstd")]
    assert!(ifccad::encode_ifccad_cbor_zstd_document(&bound, Default::default()).is_err());
    let before = context.clone();
    doc.ifcx.header.insert("id".into(), json!("shadow"));
    assert!(ifccad::validate_ifccad_document(&doc).is_err());
    assert!(context.encode(&doc).is_err());
    doc.ifcx.header.clear();
    doc.ifcx
        .nodes
        .get_mut("external")
        .unwrap()
        .attributes
        .insert("ifccad::unknown".into(), json!(1));
    assert!(context.encode(&doc).is_err());
    assert_eq!(context, before);
}

#[test]
fn compact_and_unresolved_local_edits_fail_without_advancing_the_context() {
    let (ids, original) = experiment(&native(HELLO));
    let path = ids.entity(1).unwrap().to_string();
    for extra in [
        json!({"path":path,"attributes":{"example::role":"cut"}}),
        json!({"path":"track","children":{"line":path}}),
        json!({"path":"track","inherits":{"line":path}}),
        json!({"path":"track","attributes":{"example::source":{"lines":[path]}}}),
    ] {
        let mut graph = original.clone();
        graph["schemas"]["example::source"] = json!({"value":{"dataType":"Object",
            "objectRestrictions":{"values":{"lines":{"dataType":"Array","arrayRestrictions":{"value":{"dataType":"Reference"}}}}}}});
        graph["data"].as_array_mut().unwrap().push(extra);
        let (mut current, doc) = load(&graph).unwrap();
        let before = current.clone();
        assert!(matches!(
            current.encode_compact(&doc, CompactCompression::None),
            Err(Error::Compact(_))
        ));
        let mut deleted = doc.clone();
        let old = deleted.model.entities.remove(0).id();
        assert!(
            matches!(current.encode(&deleted),Err(Error::Graph(reason)) if reason.contains(&path))
        );
        assert!(current.recompose(&mut deleted).is_err());
        let mut replaced = doc.clone();
        let new = replaced.id_counters.allocate_entity_id().unwrap();
        replaced.model.entities[0].as_native_mut().unwrap().id = new;
        assert!(current
            .encode_replacing(
                &replaced,
                &[EntityReplacement {
                    previous: old,
                    replacement: new
                }]
            )
            .is_err());
        assert_eq!(current, before);
        current.encode(&doc).unwrap();
    }
    let mut graph = original;
    graph["schemas"]["example::label"] = json!({"value":{"dataType":"String"}});
    graph["data"]
        .as_array_mut()
        .unwrap()
        .push(json!({"path":"track","attributes":{"example::label":path}}));
    let (mut current, mut doc) = load(&graph).unwrap();
    doc.model.entities.remove(0);
    let bytes = current.encode(&doc).unwrap();
    let mut saved = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        node(&mut saved, "track")["attributes"]["example::label"],
        path
    );
}

#[test]
fn extra_content_cannot_override_the_pin_or_bypass_ownership_checks() {
    let (ids, graph) = experiment(&native(HELLO));
    for name in ["ifccad::unknown", "ifccad::entity", OP] {
        let mut bad = graph.clone();
        bad["schemas"][name] = json!({"value":{"dataType":"String"}});
        assert!(load(&bad).is_err());
    }
    for import in [
        graph["imports"][0].clone(),
        json!({"uri":"urn:example:ifccad:0.15.0"}),
        json!({}),
    ] {
        let mut bad = graph.clone();
        bad["imports"].as_array_mut().unwrap().push(import);
        assert!(load(&bad).is_err());
    }
    let line = ids.entity(1).unwrap();
    let slot = ids.child_slot(line).unwrap();
    let mut bad = graph.clone();
    node(&mut bad, &slot.parent.to_string())["children"][slot.key.to_string()] = json!("external");
    assert!(load(&bad).is_err());
    for extra in [
        json!({"path":"external","attributes":{"ifccad::unknown":true}}),
        json!({"path":"external","children":{"bad":42}}),
        json!({"path":"external","other":"unsupported"}),
        json!({"path":line,"children":{"bad":[]}}),
        json!({"path":""}),
    ] {
        let mut bad = graph.clone();
        bad["data"].as_array_mut().unwrap().push(extra);
        assert!(load(&bad).is_err());
    }
}
