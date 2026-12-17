use ifccad::*;

const SOURCE: &[u8] = include_bytes!("fixtures/ifccad/hello-cad.ifcx");

#[test]
fn drawing_storage_roundtrips_and_reports_its_actual_choices() {
    let source = load_ifccad_drawing(SOURCE).unwrap();
    for encoding in [IfccadEncoding::Json, IfccadEncoding::Cbor] {
        for compressed in [false, true] {
            let storage = IfccadStorage {
                encoding,
                compressed,
            };
            let encoded = storage.encode(source.document());
            if compressed && !cfg!(feature = "ifccad-cbor-zstd") {
                assert!(matches!(
                    encoded,
                    Err(IfccadDrawingError::CompressionUnavailable)
                ));
                continue;
            }
            let bytes = encoded.unwrap();
            let loaded = load_ifccad_drawing(&bytes).unwrap();
            assert_eq!(loaded.storage(), storage);
            assert_eq!(loaded.document(), source.document());
        }
    }
}

#[test]
fn dispatch_never_accepts_a_signature_alone() {
    for invalid in [&b"  {}"[..], &[0xa3, 0], &[0x28, 0xb5, 0x2f, 0xfd]] {
        assert!(load_ifccad_drawing(invalid).is_err());
    }
}

#[cfg(feature = "ifccad-cbor-zstd")]
#[test]
fn json_frame_is_bounded_and_distinct_from_cbor_transport_one() {
    use std::io::Write;
    let wrap = |data: &[u8]| {
        let mut writer = zstd::Encoder::new(Vec::new(), 3).unwrap();
        writer.include_checksum(true).unwrap();
        writer.write_all(data).unwrap();
        writer.finish().unwrap()
    };
    let frame = wrap(SOURCE);
    assert_eq!(
        load_ifccad_drawing(&frame).unwrap().storage().encoding,
        IfccadEncoding::Json
    );
    assert!(load_ifccad_cbor_zstd_bytes(&frame, Default::default()).is_err());
    let mut broken = frame.clone();
    *broken.last_mut().unwrap() ^= 1;
    for invalid in [
        broken,
        wrap(&frame),
        [frame.as_slice(), &frame].concat(),
        frame[..frame.len() - 1].to_vec(),
        wrap(b"{}"),
        zstd::encode_all(SOURCE, 3).unwrap(),
        vec![0x28, 0xb5, 0x2f, 0xfd, 0xa4, 0xff, 0xff, 0xff, 0x7f],
    ] {
        assert!(load_ifccad_drawing(&invalid).is_err());
    }
}
