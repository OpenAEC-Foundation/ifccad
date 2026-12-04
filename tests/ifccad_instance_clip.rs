use ifccad::*;

fn translation(x: f64, y: f64) -> IfccadAffineTransform {
    IfccadAffineTransform {
        origin: [x, y, 0.],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
        w_axis: [0., 0., 1.],
    }
}

#[test]
fn clip_factor_order_preserves_translation_witness() {
    let placement = IfccadClipPlacement::Affine(IfccadAffinePlacement {
        factors: vec![
            IfccadAffineFactor {
                transform: translation(0., 0.),
                operation: IfccadAffineOperation::Inverse,
            },
            IfccadAffineFactor {
                transform: translation(-200., -150.),
                operation: IfccadAffineOperation::Forward,
            },
        ],
    });
    assert_eq!(
        placement.transform_point([210., 160., 0.]).unwrap(),
        [10., 10., 0.]
    );
}

#[test]
fn inverse_factor_preserves_shear_and_nonuniform_scale() {
    let placement = IfccadClipPlacement::Affine(IfccadAffinePlacement {
        factors: vec![IfccadAffineFactor {
            transform: IfccadAffineTransform {
                origin: [11., 13., 17.],
                u_axis: [2., 0., 0.],
                v_axis: [1., 4., 0.],
                w_axis: [0., 0., -2.],
            },
            operation: IfccadAffineOperation::Inverse,
        }],
    });
    assert_eq!(
        placement.transform_point([18., 25., 7.]).unwrap(),
        [2., 3., 5.]
    );
}

#[test]
fn singular_factor_is_rejected_without_fallback() {
    let mut transform = translation(0., 0.);
    transform.w_axis = [0.; 3];
    let placement = IfccadClipPlacement::Affine(IfccadAffinePlacement {
        factors: vec![IfccadAffineFactor {
            transform,
            operation: IfccadAffineOperation::Inverse,
        }],
    });
    assert!(placement.transform_point([1., 2., 3.]).is_err());
}

#[test]
fn tiny_nonzero_scale_is_not_singular() {
    let mut transform = translation(0., 0.);
    transform.u_axis = [1e-100, 0., 0.];
    let placement = IfccadClipPlacement::Affine(IfccadAffinePlacement {
        factors: vec![IfccadAffineFactor {
            transform,
            operation: IfccadAffineOperation::Inverse,
        }],
    });
    assert_eq!(
        placement.transform_point([1e-100, 2., 3.]).unwrap(),
        [1., 2., 3.]
    );
}

fn rectangle_clip() -> IfccadInstanceClip {
    IfccadInstanceClip {
        boundary: IfccadClipBoundary::Regular(IfccadClipOutline::Rectangle {
            corners: [[0., 0.], [2., 1.]],
        }),
        placement: IfccadClipPlacement::Rigid(IfccadPlacement {
            origin: [0.; 3],
            x_axis: [1., 0., 0.],
            y_axis: [0., 1., 0.],
        }),
        enabled: true,
        front_clip: None,
        back_clip: None,
    }
}

#[test]
fn signed_depths_allow_equal_planes_and_reject_reversal() {
    let mut clip = rectangle_clip();
    clip.front_clip = Some(-2.);
    clip.back_clip = Some(-2.);
    assert!(clip.validate().is_ok());
    clip.back_clip = Some(0.);
    assert!(clip.validate().is_err());
}

#[test]
fn disabled_clip_retains_definition_and_validates_geometry() {
    let mut clip = rectangle_clip();
    clip.enabled = false;
    assert!(clip.validate().is_ok());
    assert!(!clip.is_inverted());
    clip.boundary = IfccadClipBoundary::Regular(IfccadClipOutline::Rectangle {
        corners: [[0., 0.], [0., 1.]],
    });
    assert!(clip.validate().is_err());
}

#[test]
fn self_crossing_polygon_is_rejected_but_concavity_is_allowed() {
    let mut clip = rectangle_clip();
    clip.boundary = IfccadClipBoundary::Regular(IfccadClipOutline::Polygon {
        vertices: vec![[0., 0.], [2., 0.], [1., 1.], [2., 2.], [0., 2.], [0., 0.]],
    });
    assert!(clip.validate().is_ok());
    clip.boundary = IfccadClipBoundary::Regular(IfccadClipOutline::Polygon {
        vertices: vec![[0., 0.], [2., 2.], [0., 2.], [2., 0.]],
    });
    assert!(clip.validate().is_err());
}

#[test]
fn xref_clip_survives_strict_json_and_cbor() {
    let mut document = load_ifccad_bytes(
        include_bytes!("fixtures/ifccad/xref-source-formats.ifcx"),
        Default::default(),
    )
    .unwrap()
    .into_document();
    let mut found = false;
    for entity in &mut document.model.entities {
        let Some(native) = entity.as_native_mut() else {
            continue;
        };
        if let IfccadEntityKind::Xref(xref) = &mut native.kind {
            xref.clip = Some(Box::new(rectangle_clip()));
            found = true;
        }
    }
    assert!(found);
    validate_ifccad_document(&document).unwrap();
    #[cfg(feature = "ifccad-cbor-zstd")]
    {
        let encoded = encode_ifccad_cbor_zstd_document(&document, Default::default()).unwrap();
        let loaded = load_ifccad_cbor_zstd_bytes(encoded.bytes(), Default::default()).unwrap();
        validate_ifccad_document(loaded.document()).unwrap();
        assert_eq!(loaded.document(), &document);
    }
    let json = encode_ifccad_document(&document).unwrap();
    assert_eq!(
        load_ifccad_bytes(json.bytes(), Default::default())
            .unwrap()
            .document(),
        &document
    );
    let cbor = encode_ifccad_cbor_document(&document).unwrap();
    assert_eq!(
        load_ifccad_cbor_bytes(cbor.bytes(), Default::default())
            .unwrap()
            .document(),
        &document
    );
}

#[test]
fn block_clip_survives_strict_json_and_cbor() {
    let mut document = load_ifccad_bytes(
        include_bytes!("fixtures/ifccad/hello-nested-blocks.ifcx"),
        Default::default(),
    )
    .unwrap()
    .into_document();
    let mut found = false;
    for entity in &mut document.model.entities {
        let Some(native) = entity.as_native_mut() else {
            continue;
        };
        if let IfccadEntityKind::BlockInstance { clip, .. } = &mut native.kind {
            *clip = Some(Box::new(rectangle_clip()));
            found = true;
        }
    }
    assert!(found);
    validate_ifccad_document(&document).unwrap();
    let json = encode_ifccad_document(&document).unwrap();
    assert_eq!(
        load_ifccad_bytes(json.bytes(), Default::default())
            .unwrap()
            .document(),
        &document
    );
    let cbor = encode_ifccad_cbor_document(&document).unwrap();
    assert_eq!(
        load_ifccad_cbor_bytes(cbor.bytes(), Default::default())
            .unwrap()
            .document(),
        &document
    );
}

#[test]
fn drawing_clip_frame_policy_survives_both_encodings() {
    let mut document = load_ifccad_bytes(
        include_bytes!("fixtures/ifccad/hello-cad.ifcx"),
        Default::default(),
    )
    .unwrap()
    .into_document();
    assert_eq!(
        document.instance_clip_frame,
        IfccadClipFrameMode::DisplayOnly
    );
    for mode in [
        IfccadClipFrameMode::Hidden,
        IfccadClipFrameMode::DisplayAndPlot,
        IfccadClipFrameMode::DisplayOnly,
    ] {
        document.instance_clip_frame = mode;
        let json = encode_ifccad_document(&document).unwrap();
        assert_eq!(
            load_ifccad_bytes(json.bytes(), Default::default())
                .unwrap()
                .document(),
            &document
        );
        let cbor = encode_ifccad_cbor_document(&document).unwrap();
        assert_eq!(
            load_ifccad_cbor_bytes(cbor.bytes(), Default::default())
                .unwrap()
                .document(),
            &document
        );
    }
}

#[test]
fn inverted_comparison_record_must_match_operative_ring() {
    let mut clip = rectangle_clip();
    let ring = vec![[0., 0.], [8., 0.], [8., 9.], [0., 9.]];
    clip.boundary = IfccadClipBoundary::Inverted(IfccadInvertedClipBoundary {
        outline: IfccadClipOutline::Rectangle {
            corners: [[0., 0.], [2., 1.]],
        },
        cad_user_boundary: vec![[0., 0., 3.], [2., 1., 3.]],
        cad_comparison_boundary: ring.iter().map(|p| [p[0], p[1], 3.]).collect(),
        filter_ring: ring,
    });
    assert!(clip.validate().is_ok());
    assert!(clip.is_inverted());
    let IfccadClipBoundary::Inverted(boundary) = &mut clip.boundary else {
        unreachable!()
    };
    boundary.cad_comparison_boundary[0][0] = 42.;
    assert!(clip.validate().is_err());
}

#[test]
fn clip_attribute_is_rejected_on_resource_nodes() {
    let mut value: serde_json::Value =
        serde_json::from_slice(include_bytes!("fixtures/ifccad/hello-cad.ifcx")).unwrap();
    let layer = value["data"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|node| node["attributes"].get("ifccad::layer").is_some())
        .unwrap();
    layer["attributes"]["ifccad::instanceClip"] = serde_json::json!({"boundary":{"type":"regular","outline":{"type":"rectangle","corners":[[0,0],[1,1]]}},"placement":{"type":"rigid","placement":{"origin":[0,0,0],"xAxis":[1,0,0],"yAxis":[0,1,0]}}});
    assert!(load_ifccad_bytes(&serde_json::to_vec(&value).unwrap(), Default::default()).is_err());
}

#[test]
fn invalid_factor_counts_nonfinite_values_and_unrepresentable_results_are_rejected() {
    let factor = IfccadAffineFactor {
        transform: translation(0., 0.),
        operation: IfccadAffineOperation::Forward,
    };
    for count in [0, 5] {
        let placement = IfccadClipPlacement::Affine(IfccadAffinePlacement {
            factors: vec![factor.clone(); count],
        });
        assert!(placement.transform_point([0.; 3]).is_err());
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut bad = factor.clone();
        bad.transform.origin[0] = value;
        let mut clip = rectangle_clip();
        clip.placement = IfccadClipPlacement::Affine(IfccadAffinePlacement { factors: vec![bad] });
        assert!(clip.validate().is_err());
    }
    for (scale, input) in [(f64::MAX, 2.), (f64::MIN_POSITIVE, f64::MIN_POSITIVE)] {
        let mut extreme = factor.clone();
        extreme.transform.u_axis[0] = scale;
        let mut clip = rectangle_clip();
        clip.placement = IfccadClipPlacement::Affine(IfccadAffinePlacement {
            factors: vec![extreme],
        });
        assert!(
            clip.validate().is_ok(),
            "a finite nonsingular stored factor remains valid"
        );
        assert!(clip.placement.transform_point([input, 0., 0.]).is_err());
    }
}
