//! «Desenfoque» and «Vidrio líquido» in the stack of finishes (spec 129).

use gafira_doc::{BlurEdge, BlurFinish, BlurKind, FinishProblem, FinishStack, GlassFinish};

#[test]
fn s129_03_blur_and_glass_validate_and_round_trip() {
    let stack = FinishStack {
        blur: Some(BlurFinish {
            kind: BlurKind::Radial,
            edge: BlurEdge::Clip,
            invert: true,
            ..BlurFinish::default()
        }),
        glass: Some(GlassFinish::default()),
        ..FinishStack::default()
    };
    assert!(!stack.is_empty());
    assert_eq!(stack.value_problem(), None);
    let json = serde_json::to_string(&stack).expect("writes");
    assert_eq!(
        serde_json::from_str::<FinishStack>(&json).expect("reads"),
        stack
    );
}

#[test]
fn s129_03_out_of_range_values_are_refused() {
    let too_much = FinishStack {
        blur: Some(BlurFinish {
            kind: BlurKind::Spin,
            amount: 120.0,
            ..BlurFinish::default()
        }),
        ..FinishStack::default()
    };
    assert_eq!(too_much.value_problem(), Some(FinishProblem::OutOfRange));
    let bad = FinishStack {
        glass: Some(GlassFinish {
            distortion: f64::NAN,
            ..GlassFinish::default()
        }),
        ..FinishStack::default()
    };
    assert_eq!(bad.value_problem(), Some(FinishProblem::NotFinite));
}

#[test]
fn s129_03_a_stack_without_them_keeps_its_bytes() {
    let json = serde_json::to_string(&FinishStack::default()).expect("writes");
    assert!(!json.contains("blur") && !json.contains("glass"), "{json}");
}
