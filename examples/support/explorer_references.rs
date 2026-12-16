//! Small reference cards, using existing native authoring and retained producer data.
use super::super::drawing::{plane, Drawing, Result, MODEL};
use serde_json::{json, Value};

pub fn drawing(d: &mut Drawing, x: f64, y: f64) {
    let source = "/cad/d1/externalSource/2";
    d.nodes[0]["children"]["externalSource2"] = json!(source);
    d.nodes[0]["attributes"]["ifccad::drawing"]["nextExternalSourceId"] = json!(3);
    d.nodes.push(json!({"path":source,"attributes":{"ifccad::externalSource":{
        "name":"Catalogue floor plan", "location":{"kind":"searchFileName","fileName":"catalogue-source.dwg"},
        "source":{"format":"dwg","insertionUnit":"mm","basePoint":[0.,0.,0.],"fingerprintGuid":"ddbd4278-9b9d-41cc-bf2c-860e45b157e0"}
    }}}));
    d.entity(
        MODEL,
        1,
        json!({"ifccad::xref":{"source":source,"transform":{"placement":plane(x+11.,y+6.)}}}),
    );
}

pub fn ifc(d: &mut Drawing, x: f64, y: f64) {
    let fixture: Value = serde_json::from_slice(include_bytes!("fixtures/ifc-xref-two-walls.ifcx"))
        .expect("qualified IFC fixture");
    for (key, role, path) in [
        (
            "ifccad::externalSource",
            "externalSource3",
            "/cad/d1/externalSource/3",
        ),
        ("ifccad::ifcView", "ifcView1", "/cad/d1/ifcView/1"),
        (
            "ifccad::ifcXrefDefinition",
            "ifcXrefDefinition1",
            "/cad/d1/ifcXrefDefinition/1",
        ),
    ] {
        let mut node = fixture["data"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["attributes"].get(key).is_some())
            .unwrap()
            .clone();
        node["path"] = json!(path);
        if key == "ifccad::ifcView" {
            node["attributes"][key]["source"] = json!("/cad/d1/externalSource/3");
        }
        if key == "ifccad::externalSource" {
            node["attributes"][key]["name"] = json!("Two IFC walls");
        }
        d.nodes[0]["children"][role] = json!(path);
        d.nodes.push(node);
    }
    let root = &mut d.nodes[0]["attributes"]["ifccad::drawing"];
    root["nextExternalSourceId"] = json!(4);
    root["nextIfcViewId"] = json!(2);
    root["nextIfcXrefDefinitionId"] = json!(2);
    // The existing producer snapshot uses millimetre picture coordinates.
    // Its two 4 m walls, 6 m apart, fit this 82x42 mm card at 1:125.
    d.entity(MODEL,1,json!({"ifccad::xref":{"ifcDefinition":"/cad/d1/ifcXrefDefinition/1","transform":{"placement":plane(x+16.,y+21.),"scale":[0.008,0.008,0.008]}}}));
}

pub fn classic_polyline(document: &mut ifccad::IfccadDocument) -> Result<()> {
    use ifccad::*;
    // Keep both original planar-polyline shapes. Only the open three-vertex
    // illustration receives a real classic-source supplement. Uniform translation
    // is an approved restoration case; provider bytes/baseline are never rewritten.
    let Some(target)=document.model.entities.iter().filter_map(IfccadEntity::as_native).find(|e|matches!(&e.kind,IfccadEntityKind::PlanarPolyline{vertices,closed:false,thickness,..} if vertices.len()==3 && *thickness==15.)).map(|e|e.id) else{return Ok(())};
    let seed = load_ifccad_bytes(
        include_bytes!("fixtures/polyline2d-supplement.ifcx"),
        Default::default(),
    )?
    .into_document();
    let source = seed.model.entities[0].id();
    let mut preservation = seed
        .preservation
        .ok_or("missing classic source supplement")?;
    for record in &mut preservation.records {
        for binding in &mut record.bindings {
            assert_eq!(binding.target, IfccadPreservationTarget::Entity(source));
            binding.target = IfccadPreservationTarget::Entity(target);
        }
        for condition in &mut record.conditions {
            assert_eq!(condition.target, IfccadPreservationTarget::Entity(source));
            condition.target = IfccadPreservationTarget::Entity(target);
        }
    }
    assert!(document.preservation.is_none());
    document.id_counters.next_preservation_record_id = 2;
    document.preservation = Some(preservation);
    Ok(())
}
