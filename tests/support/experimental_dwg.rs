use super::*;

const CAPTURE: &[u8] = include_bytes!("../fixtures/week/dwg-records-native.ifcx");
const DWG: &str = "ifccad::preservation::dwg";
const XDATA: &str = "ifccad::preservation::dwg::xdata";
const REACTORS: &str = "ifccad::preservation::dwg::reactors";
const HANDLE: &str = "ifccad::preservation::dwg::handle";
const META: &str = "ifccad::preservationRecord";
const IMAGE: &str = "ifccad::image";
const OP: &str = "usd::xformop";

fn attrs<'a>(file: &'a mut Value, field: &str) -> &'a mut Value {
    &mut file["data"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["attributes"].get(field).is_some())
        .unwrap()["attributes"]
}

#[test]
fn image_uses_only_usd_and_mesh_keeps_its_faces() {
    let (_, mut graph) = experiment(&native(CAPTURE));
    let image = attrs(&mut graph, IMAGE);
    for f in ["origin", "pixelX", "pixelY"] {
        assert!(image[IMAGE].get(f).is_none())
    }
    assert_eq!(
        image[OP]["transform"],
        json!([
            [-0.25, 0., 0., 0.],
            [0.125, 0.5, 0., 0.],
            [0., 0., -1., 0.],
            [155000.01, 463000.013, 1., 1.]
        ])
    );
    assert!(attrs(&mut graph, "ifccad::geom::mesh")["ifccad::geom::mesh"]["faces"].is_array());
    for name in ["origin", "pixelX", "pixelY"] {
        let mut bad = graph.clone();
        attrs(&mut bad, IMAGE)[IMAGE][name] = json!([0, 0, 0]);
        assert!(load(&bad).is_err());
    }
    let mut bad = graph.clone();
    attrs(&mut bad, IMAGE)[OP]["transform"][2][2] = json!(1.);
    assert!(load(&bad).is_err());
    attrs(&mut graph, IMAGE).as_object_mut().unwrap().remove(OP);
    let (mut ctx, doc) = load(&graph).unwrap();
    let mut next: Value = serde_json::from_slice(&ctx.encode(&doc).unwrap()).unwrap();
    assert!(attrs(&mut next, IMAGE).get(OP).is_none());
}

#[test]
fn dictionary_and_xdata_survive_fresh_sessions_and_edits() {
    let src = native(CAPTURE);
    let (mut ids, mut graph) = experiment(&src);
    let line = ids.entity(50).unwrap().to_string();
    assert!(node(&mut graph, &line).get("children").is_none());
    assert_eq!(graph["schemas"], json!({}));
    let data = graph["data"].as_array().unwrap();
    assert!(data.iter().all(|n| n["attributes"]
        .as_object()
        .unwrap()
        .keys()
        .all(|k| !k.starts_with("dwg::"))));
    let record = data
        .iter()
        .find(|n| n["attributes"][XDATA].is_array())
        .unwrap();
    assert_eq!(
        record["attributes"][META]["bindings"][1]["target"]["path"],
        line
    );
    assert_eq!(record["attributes"][XDATA][3], "B-017");
    let bytes = ids.encode_compact(&src, CompactCompression::None).unwrap();
    let (mut context, mut doc) = load(&graph).unwrap();
    assert_eq!(doc.line_patterns[0].id.0, 0x11);
    assert_eq!(doc.ifcx, src.ifcx);
    assert!(doc.id_counters.next_entity_id > 57);
    assert_eq!(
        UuidContext::load(&bytes, Default::default()).unwrap().1,
        doc
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&context.encode(&doc).unwrap()).unwrap(),
        graph
    );
    node(&mut graph, &line)["attributes"]["ifccad::geom::lineSegment"]["end"][0] = json!(6.25);
    (context, doc) = load(&graph).unwrap();
    context.recompose(&mut doc).unwrap();
    assert_eq!(doc.ifcx, src.ifcx);
    assert_eq!(
        serde_json::from_slice::<Value>(&context.encode(&doc).unwrap()).unwrap(),
        graph
    );
}

#[test]
fn reject_ambiguous_stale_or_malformed_records() {
    let (_, graph) = experiment(&native(CAPTURE));
    for case in 0..7 {
        let mut bad = graph.clone();
        let data = bad["data"].as_array_mut().unwrap();
        let a = &mut data
            .iter_mut()
            .find(|n| n["attributes"][XDATA].is_array())
            .unwrap()["attributes"];
        match case {
            0 => a[META]["storageBacking"] = a[META]["bindings"][1]["target"]["path"].clone(),
            1 => {
                a[META]["bindings"][0]["target"]["path"] =
                    a[META]["bindings"][1]["target"]["path"].clone()
            }
            2 => a[XDATA] = json!(["1001"]),
            3 => a[DWG]["unknown"] = json!(true),
            4 => a[META]["bindings"][1]["target"]["role"] = json!("layer"),
            5 => a[DWG]["record"] = json!({"version":"AC1032","data":"AA==","handleBits":9}),
            _ => {
                let mut handles = data
                    .iter_mut()
                    .filter_map(|n| n["attributes"].get_mut(HANDLE));
                let first = handles.next().unwrap().clone();
                *handles.next().unwrap() = first;
            }
        }
        assert!(load(&bad).is_err(), "case {case}");
    }
}

#[test]
fn xdata_alone_follows_a_renumbered_subject_without_a_handle_table() {
    let mut doc = native(CAPTURE);
    doc.ifcx.nodes.retain(|p, _| p == "/cad/d1/e50");
    doc.ifcx
        .nodes
        .get_mut("/cad/d1/e50")
        .unwrap()
        .children
        .clear();
    doc.ifcx.schemas.retain(|k, _| k == "dwg::xdata");
    let (first, file) = experiment(&doc);
    let id = first.entity(50).unwrap();
    let (mut second, loaded) = load(&file).unwrap();
    let current = loaded.model.entities[0].id();
    assert_ne!(current, 50);
    assert_eq!(second.entity(current), Some(id));
    assert_eq!(
        loaded.ifcx.nodes[&format!("/cad/d1/e{current}")],
        doc.ifcx.nodes["/cad/d1/e50"]
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&second.encode(&loaded).unwrap()).unwrap(),
        file
    );
}

#[test]
fn image_roundtrips_in_a_block_with_nonzero_base() {
    let mut src: Value = serde_json::from_slice(NESTED).unwrap();
    let block = src["data"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["attributes"]["ifccad::blockDefinition"].is_object())
        .unwrap();
    block["attributes"]["ifccad::blockDefinition"]["basePoint"] = json!([11., 12., 13.]);
    let mut doc = native(&serde_json::to_vec(&src).unwrap());
    let image = native(CAPTURE);
    doc.external_sources = image.external_sources.clone();
    doc.id_counters.next_external_source_id = image.id_counters.next_external_source_id;
    let mut raster = image.model.entities.last().unwrap().clone();
    let e = raster.as_native_mut().unwrap();
    e.id = doc.id_counters.allocate_entity_id().unwrap();
    e.layer_id = doc.layers[0].id;
    let id = e.id;
    let block = doc
        .blocks
        .iter_mut()
        .find(|b| b.base_point == [11., 12., 13.])
        .unwrap();
    block.entities.push(raster);
    let (ids, mut graph) = experiment(&doc);
    let obj = node(&mut graph, &ids.entity(id).unwrap().to_string());
    assert_eq!(
        obj["attributes"][OP]["transform"][3],
        json!([155000.01 - 11., 463000.013 - 12., -12., 1.])
    );
    let (mut loaded, doc) = load(&graph).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&loaded.encode(&doc).unwrap()).unwrap(),
        graph
    );
}

#[test]
fn local_handles_and_independent_overrides() {
    let (_, mut graph) = experiment(&native(CAPTURE));
    let line = attrs(&mut graph, "ifccad::geom::lineSegment");
    assert_eq!(line[HANDLE], json!({"sourceId":"s1","value":"32"}));
    assert!(!graph.to_string().contains("cadHandles"));
    let data = graph["data"].as_array_mut().unwrap();
    let id = data
        .iter()
        .find(|n| n["attributes"][XDATA].is_array())
        .unwrap()["path"]
        .clone();
    let xdata = json!(["1001", "SITE", "1000", "B-019", "1070", "29", "1005", "35"]);
    data.push(json!({"path":id,"attributes":{(XDATA):xdata}}));
    data.push(json!({"path":id,"attributes":{(REACTORS):["23"]}}));
    let (mut ctx, mut d) = load(&graph).unwrap();
    let a = &d.ifcx.nodes["/cad/d1/e50"].attributes;
    assert_eq!(a["dwg::xdata"], xdata);
    assert_eq!(a["dwg::reactors"], json!(["23"]));
    d.model.entities.retain(|e| e.id() != 53);
    assert!(ctx.encode(&d).unwrap_err().to_string().contains("1005"));
    d.ifcx
        .nodes
        .get_mut("/cad/d1/e50")
        .unwrap()
        .attributes
        .get_mut("dwg::xdata")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .truncate(6);
    let fresh = ctx.encode(&d).unwrap();
    UuidContext::load(&fresh, Default::default()).unwrap();
}
