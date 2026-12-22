//! Files saved with an earlier profile stay readable. The files under
//! `fixtures/profile-0.15` are as version 2026.51 wrote them and never change.
use ifccad::*;

#[test]
fn a_json_file_of_profile_0_15_opens_and_saves_as_the_current_one() {
    let stored = include_bytes!("fixtures/profile-0.15/overview.ifcx");
    let drawing = load_ifccad_bytes(stored, Default::default())
        .unwrap()
        .into_document();
    assert!(!drawing.model.entities.is_empty());
    let saved = encode_ifccad_document(&drawing).unwrap();
    let reopened = load_ifccad_bytes(saved.as_bytes(), Default::default()).unwrap();
    assert_eq!(reopened.document(), &drawing);
}

#[test]
fn a_cbor_file_of_profile_0_15_opens_and_saves_as_the_current_one() {
    let stored = include_bytes!("fixtures/profile-0.15/filled-float-bits-uint64.ifccad.cbor");
    let drawing = load_ifccad_cbor_bytes(stored, Default::default())
        .unwrap()
        .into_document();
    assert!(!drawing.model.entities.is_empty());
    let saved = encode_ifccad_cbor_document(&drawing).unwrap();
    let reopened = load_ifccad_cbor_bytes(saved.as_bytes(), Default::default()).unwrap();
    assert_eq!(reopened.document(), &drawing);
}
