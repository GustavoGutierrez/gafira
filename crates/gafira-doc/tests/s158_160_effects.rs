//! «Reflejo», «Pixelado» and «Fusión» in the model (specs 158 to 160).

use gafira_doc::{
    FinishProblem, FinishStack, FusionFinish, FusionKind, FusionStroke, ImageLook, ImagePixelate,
    ImageRecolor, ReflectionFinish,
};

fn stroke() -> FusionStroke {
    FusionStroke {
        points: vec![[0.1, 0.1], [0.9, 0.2]],
        size: 0.2,
        hardness: 0.5,
        strength: 1.0,
        restore: false,
    }
}

#[test]
fn s158_01_a_reflection_is_checked_and_additive() {
    let with = |r| FinishStack {
        reflection: Some(r),
        ..FinishStack::default()
    };
    let good = with(ReflectionFinish::default());
    assert!(!good.is_empty());
    assert_eq!(good.value_problem(), None);
    let json = serde_json::to_string(&good).expect("writes");
    assert_eq!(
        serde_json::from_str::<FinishStack>(&json).expect("reads"),
        good
    );
    let long = with(ReflectionFinish {
        length: 1.5,
        ..ReflectionFinish::default()
    });
    assert_eq!(long.value_problem(), Some(FinishProblem::OutOfRange));
    let bad = with(ReflectionFinish {
        gap: f64::NAN,
        ..ReflectionFinish::default()
    });
    assert_eq!(bad.value_problem(), Some(FinishProblem::NotFinite));
    let none = serde_json::to_string(&FinishStack::default()).expect("writes");
    assert_eq!(none, "{}");
    // A design made larger keeps the room and the softness in proportion.
    let mut larger = with(ReflectionFinish {
        gap: 10.0,
        blur: 8.0,
        ..ReflectionFinish::default()
    });
    larger.scale_lengths(2.0);
    let r = larger.reflection.expect("kept");
    assert_eq!((r.gap, r.blur, r.length), (20.0, 16.0, 0.5));
}

#[test]
fn s159_01_cells_are_checked_and_additive() {
    let with = |p| ImageLook {
        pixelate: Some(p),
        ..ImageLook::default()
    };
    let plain = ImagePixelate::default();
    let good = with(plain);
    assert!(good.is_valid() && !good.is_plain());
    let json = serde_json::to_string(&good).expect("writes");
    assert_eq!(
        serde_json::from_str::<ImageLook>(&json).expect("reads"),
        good
    );
    assert_eq!(
        serde_json::to_string(&ImageLook::default()).expect("w"),
        "{}"
    );
    for bad in [
        ImagePixelate { size: 0.0, ..plain },
        ImagePixelate {
            size: f64::NAN,
            ..plain
        },
        ImagePixelate { gap: 0.9, ..plain },
        ImagePixelate { colors: 1, ..plain },
        ImagePixelate {
            colors: 65,
            ..plain
        },
        ImagePixelate {
            dither: 2.0,
            ..plain
        },
        ImagePixelate {
            intensity: -1.0,
            ..plain
        },
    ] {
        assert!(!with(bad).is_valid(), "{bad:?}");
    }
}

#[test]
fn s160_01_a_fusion_is_checked_and_additive() {
    let with = |f| FinishStack {
        fusion: Some(f),
        ..FinishStack::default()
    };
    let good = with(FusionFinish {
        kind: FusionKind::Radial,
        strokes: vec![stroke()],
        ..FusionFinish::default()
    });
    assert!(!good.is_empty());
    assert_eq!(good.value_problem(), None);
    let json = serde_json::to_string(&good).expect("writes");
    assert_eq!(
        serde_json::from_str::<FinishStack>(&json).expect("reads"),
        good
    );
    let many = with(FusionFinish {
        strokes: vec![stroke(); FusionFinish::MAX_STROKES + 1],
        ..FusionFinish::default()
    });
    assert_eq!(many.value_problem(), Some(FinishProblem::TooLarge));
    let empty = with(FusionFinish {
        strokes: vec![FusionStroke {
            points: Vec::new(),
            ..stroke()
        }],
        ..FusionFinish::default()
    });
    assert_eq!(empty.value_problem(), Some(FinishProblem::TooLarge));
    let far = with(FusionFinish {
        to: [9.0, 0.0],
        ..FusionFinish::default()
    });
    assert_eq!(far.value_problem(), Some(FinishProblem::OutOfRange));
}

#[test]
fn s161_01_a_palette_is_checked_and_additive() {
    let with = |r| ImageLook {
        recolor: Some(r),
        ..ImageLook::default()
    };
    let plain = ImageRecolor::default();
    let good = with(plain.clone());
    assert!(good.is_valid() && !good.is_plain());
    let json = serde_json::to_string(&good).expect("writes");
    assert_eq!(
        serde_json::from_str::<ImageLook>(&json).expect("reads"),
        good
    );
    let many = vec![plain.colors[0]; ImageRecolor::MAX_COLORS + 1];
    for bad in [
        ImageRecolor {
            colors: Vec::new(),
            ..plain.clone()
        },
        ImageRecolor {
            colors: many,
            ..plain.clone()
        },
        ImageRecolor {
            depth: f64::NAN,
            ..plain.clone()
        },
        ImageRecolor {
            intensity: 101.0,
            ..plain
        },
    ] {
        assert!(!with(bad.clone()).is_valid(), "{bad:?}");
    }
}
