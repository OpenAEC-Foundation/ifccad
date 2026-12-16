use base64::{engine::general_purpose::STANDARD, Engine};
use opencaddocument::{
    entities::{Polyline2D, Vertex2D},
    Document, Dwg, Dxf, EntityType, Format, Ifccad, Vector3,
};

fn fixture(blocked: bool) -> Vec<u8> {
    let mut document = Document::new();
    let mut polyline = Polyline2D::new();
    polyline.vertices = [(0., 0.), (12., 0.), (12., 7.)]
        .into_iter()
        .enumerate()
        .map(|(i, (x, y))| {
            let mut vertex = Vertex2D::new(Vector3::new(x, y, 0.));
            vertex.id = [17, 0, 23][i];
            vertex
        })
        .collect();
    document
        .add_entity(EntityType::Polyline2D(polyline))
        .unwrap();
    let mut native = Ifccad.export_ifccad(&document).unwrap().drawing;
    if blocked {
        let ifccad::IfccadEntityKind::PlanarPolyline { vertices, .. } =
            &mut native.model.entities[0].as_native_mut().unwrap().kind
        else {
            panic!()
        };
        vertices.swap(0, 1);
    }
    ifccad::encode_ifccad_document(&native)
        .unwrap()
        .bytes()
        .to_vec()
}

#[test]
fn restored_supplement_exports_classic_polyline_with_current_vertex_ids() {
    let bytes = fixture(false);
    for (name, codec) in [("dwg", &Dwg as &dyn Format), ("dxf", &Dxf as &dyn Format)] {
        let result = viewer::document_export_ifccad("classic.ifcx", &bytes, name, "AC1032", "{}");
        assert!(result["failure"].is_null(), "{result}");
        let output = STANDARD
            .decode(result["export"]["download"]["base64"].as_str().unwrap())
            .unwrap();
        let (opened, _) = codec.read(&output).unwrap();
        let EntityType::Polyline2D(polyline) = opened.model_space_entities().next().unwrap() else {
            panic!("restored classic POLYLINE must retain its source form")
        };
        assert_eq!(
            polyline.vertices.iter().map(|v| v.id).collect::<Vec<_>>(),
            [17, 0, 23]
        );
    }
}

#[test]
fn blocked_supplement_refuses_cad_download_and_keeps_native_transport() {
    let bytes = fixture(true);
    let original = ifccad::load_ifccad_bytes(&bytes, Default::default()).unwrap();
    let preview = viewer::document_open_ifccad("blocked.ifcx", &bytes);
    assert!(preview["failure"].is_null(), "{preview}");
    assert!(preview["preview"]["failure"].is_null(), "{preview}");
    for format in ["dwg", "dxf"] {
        let result = viewer::document_export_ifccad("blocked.ifcx", &bytes, format, "AC1032", "{}");
        assert!(result["failure"].is_object(), "unsafe CAD export: {result}");
        assert!(result["export"]["download"].is_null(), "{result}");
    }
    let result = viewer::document_export_ifccad("blocked.ifcx", &bytes, "ifccad", "AC1032", "{}");
    assert!(result["failure"].is_null(), "{result}");
    let output = STANDARD
        .decode(result["export"]["download"]["base64"].as_str().unwrap())
        .unwrap();
    let reopened = ifccad::load_ifccad_bytes(&output, Default::default()).unwrap();
    assert_eq!(
        reopened.document().preservation,
        original.document().preservation
    );
    let result = viewer::export_ifccad_binary_bytes("blocked.ifcx", &bytes, "cbor");
    assert!(result["failure"].is_null(), "{result}");
    let output = STANDARD
        .decode(result["export"]["download"]["base64"].as_str().unwrap())
        .unwrap();
    let reopened = ifccad::load_ifccad_cbor_bytes(&output, Default::default()).unwrap();
    assert_eq!(
        reopened.document().preservation,
        original.document().preservation
    );
}

#[test]
fn catalogue_classic_polyline_keeps_current_shape_and_ids_through_both_cad_formats() {
    let input = include_bytes!("../../../examples/ifccad/entities.ifcx");
    let native = ifccad::load_ifccad_bytes(input, Default::default()).unwrap();
    let (opened, _) = Ifccad.import_ifccad_preserving(native.document()).unwrap();
    let curves: Vec<_> = opened
        .document
        .model_space_entities()
        .filter_map(|e| {
            if let EntityType::Polyline2D(p) = e {
                Some(p)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        curves.len(),
        1,
        "one classic source among the existing native polyline samples"
    );
    let expected = curves[0];
    assert_eq!(
        expected.vertices.iter().map(|v| v.id).collect::<Vec<_>>(),
        [17, 0, 23]
    );
    assert_eq!(expected.thickness, 15.);
    for (name, codec) in [("dwg", &Dwg as &dyn Format), ("dxf", &Dxf as &dyn Format)] {
        let output = viewer::document_export_ifccad("entities.ifccad", input, name, "AC1032", "{}");
        assert!(output["failure"].is_null(), "{output}");
        let bytes = STANDARD
            .decode(output["export"]["download"]["base64"].as_str().unwrap())
            .unwrap();
        let (cad, _) = codec.read(&bytes).unwrap();
        let curves: Vec<_> = cad
            .model_space_entities()
            .filter_map(|e| {
                if let EntityType::Polyline2D(p) = e {
                    Some(p)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(curves.len(), 1, "classic form survives {name}");
        let actual = curves[0];
        assert_eq!(
            actual.vertices.iter().map(|v| v.id).collect::<Vec<_>>(),
            [17, 0, 23]
        );
        assert_eq!(actual.thickness, 15.);
        assert_eq!(
            actual
                .vertices
                .iter()
                .map(|v| v.location)
                .collect::<Vec<_>>(),
            expected
                .vertices
                .iter()
                .map(|v| v.location)
                .collect::<Vec<_>>(),
            "current catalogue geometry survives {name}"
        );
    }
}
