//! The style of a shape's outline (spec 128): its ends, corners, dashes and
//! end marks, and the bytes of an outline saved before it.

use gafira_color::{Color, Rgba};
use gafira_doc::{LineCap, ShapeStroke, StrokeCap, StrokeDash, StrokeJoin};

fn black() -> Color {
    Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0))
}

#[test]
fn s128_01_an_outline_saved_before_keeps_its_bytes() {
    let plain = ShapeStroke::new(black(), 2.0);
    let json = serde_json::to_string(&plain).expect("writes");
    assert!(!json.contains("cap"), "{json}");
    assert!(!json.contains("join"), "{json}");
    assert!(!json.contains("dash"), "{json}");
    assert!(!json.contains("start"), "{json}");
    let read: ShapeStroke = serde_json::from_str(&json).expect("reads");
    assert_eq!(read, plain);
    assert_eq!(read.cap, StrokeCap::Butt);
    assert_eq!(read.join, StrokeJoin::Miter);
    assert_eq!(read.dash, StrokeDash::Solid);
    assert_eq!((read.start, read.end), (LineCap::None, LineCap::None));
}

#[test]
fn s128_01_a_styled_outline_round_trips() {
    let styled = ShapeStroke {
        cap: StrokeCap::Round,
        join: StrokeJoin::Bevel,
        dash: StrokeDash::DashDot,
        start: LineCap::CircleFilled,
        end: LineCap::Arrow,
        ..ShapeStroke::new(black(), 3.0)
    };
    let json = serde_json::to_string(&styled).expect("writes");
    for word in [
        "\"round\"",
        "\"bevel\"",
        "\"dash_dot\"",
        "\"circle_filled\"",
        "\"arrow\"",
    ] {
        assert!(json.contains(word), "{word} in {json}");
    }
    let read: ShapeStroke = serde_json::from_str(&json).expect("reads");
    assert_eq!(read, styled);
    // A new colour and width keep the style.
    let red = Color::Srgb(Rgba::new(1.0, 0.0, 0.0, 1.0));
    let recoloured = styled.with(red, 5.0);
    assert_eq!((recoloured.dash, recoloured.end), (styled.dash, styled.end));
    assert_eq!((recoloured.color, recoloured.width), (red, 5.0));
}

#[test]
fn s128_14_mark_size_and_fitted_dashes_keep_old_bytes() {
    let plain = ShapeStroke::new(black(), 2.0);
    assert_eq!(plain.mark_size, 1.0);
    assert!(!plain.fit_dashes);
    let json = serde_json::to_string(&plain).expect("writes");
    assert!(
        !json.contains("mark_size") && !json.contains("fit_dashes"),
        "{json}"
    );
    let sized = ShapeStroke {
        mark_size: 2.0,
        fit_dashes: true,
        ..plain
    };
    let json = serde_json::to_string(&sized).expect("writes");
    assert!(
        json.contains("\"mark_size\":2.0") && json.contains("\"fit_dashes\":true"),
        "{json}"
    );
    assert_eq!(
        serde_json::from_str::<ShapeStroke>(&json).expect("reads"),
        sized
    );
    assert!(ShapeStroke::MARK_SIZE.contains(&0.5) && !ShapeStroke::MARK_SIZE.contains(&5.0));
}
