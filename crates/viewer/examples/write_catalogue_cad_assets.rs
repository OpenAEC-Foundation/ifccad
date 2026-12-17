//! Reproduce the catalogue's small DWG source and classic-polyline supplement seed.
//! CAD runtime stays in the viewer adapter; the native catalogue recipe only
//! transports the production-written supplement and its typed bindings.
use opencaddocument::{
    entities::{Line, Polyline2D, Vertex2D},
    Document, Dwg, EntityType, Format, Ifccad, Vector3,
};
use std::{fs, path::PathBuf};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn main() -> Result<()> {
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("usage: write_catalogue_cad_assets NEW_DIRECTORY")?,
    );
    if output.exists() && output.read_dir()?.next().is_some() {
        return Err("output directory must be empty".into());
    }
    fs::create_dir_all(&output)?;
    let mut source = Document::new();
    source.header.insertion_units = 4;
    source.header.model_space_insertion_base = Vector3::ZERO;
    source.header.fingerprint_guid = "{DDBD4278-9B9D-41CC-BF2C-860E45B157E0}".into();
    for (a, b) in [
        ([0., 0.], [24., 0.]),
        ([36., 0.], [60., 0.]),
        ([60., 0.], [60., 30.]),
        ([60., 30.], [0., 30.]),
        ([0., 30.], [0., 0.]),
        ([24., 0.], [24., 12.]),
        ([42., 18.], [54., 18.]),
        ([54., 18.], [54., 26.]),
        ([54., 26.], [42., 26.]),
        ([42., 26.], [42., 18.]),
    ] {
        source.add_entity(EntityType::Line(Line::from_coords(
            a[0], a[1], 0., b[0], b[1], 0.,
        )))?;
    }
    let (bytes, losses) = Dwg.write(&source)?;
    assert!(losses.is_empty());
    let (read, _) = Dwg.read(&bytes)?;
    assert_eq!(read.model_space_entities().count(), 10);
    assert_eq!(read.header.insertion_units, 4);
    fs::write(output.join("catalogue-source.dwg"), bytes)?;
    let mut source = Document::new();
    source.header.insertion_units = 4;
    let mut polyline = Polyline2D::new();
    polyline.thickness = 15.;
    polyline.vertices = [(0., 0.), (14., 29.), (26., 3.)]
        .into_iter()
        .enumerate()
        .map(|(i, (x, y))| {
            let mut vertex = Vertex2D::new(Vector3::new(x, y, 0.));
            vertex.id = [17, 0, 23][i];
            vertex
        })
        .collect();
    source.add_entity(EntityType::Polyline2D(polyline))?;
    let native = Ifccad.export_ifccad(&source)?.drawing;
    let bytes = ifccad::encode_ifccad_document(&native)?;
    let strict = ifccad::load_ifccad_bytes(bytes.bytes(), Default::default())?;
    let (restored, _) = Ifccad.import_ifccad_preserving(strict.document())?;
    let EntityType::Polyline2D(polyline) = restored.document.model_space_entities().next().unwrap()
    else {
        panic!("classic source form");
    };
    assert_eq!(
        polyline.vertices.iter().map(|v| v.id).collect::<Vec<_>>(),
        [17, 0, 23]
    );
    assert_eq!(polyline.thickness, 15.);
    fs::write(output.join("polyline2d-supplement.ifcx"), bytes.bytes())?;
    println!("catalogue CAD assets strictly verified: small DWG plan and one restorable classic Polyline2D");
    Ok(())
}
