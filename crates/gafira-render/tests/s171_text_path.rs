//! Spec 171: a text on a path as it is drawn.

use gafira_color::{Color, Rgba};
use gafira_doc::{
    PathCommand as C, ShapePath, ShapeStroke, SpanStyle, TextAlign, TextNode, TextPath,
};
use gafira_render::{FontBook, TextPiece, text_outline, text_pieces};
use kurbo::{BezPath, Rect, Shape as _};

const BOX: (f64, f64) = (600.0, 400.0);

fn fonts() -> FontBook {
    FontBook::new().with("Inter", gafira_testkit::fonts::INTER.bytes)
}

fn text(words: &str, path: Vec<C>) -> TextNode {
    let style = SpanStyle {
        font: "Inter".into(),
        size: 40.0,
        color: Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0)),
        bold: false,
        italic: false,
        gradient: None,
    };
    let mut text = TextNode::plain(words, &style);
    text.path = Some(Box::new(TextPath::new(ShapePath::new(path))));
    text
}

fn ink(text: &TextNode) -> Rect {
    drawn(text).bounding_box()
}

fn drawn(text: &TextNode) -> BezPath {
    text_outline(text, BOX, &fonts()).expect("drawn").0
}

fn level() -> Vec<C> {
    vec![C::MoveTo([0.0, 0.5]), C::LineTo([1.0, 0.5])]
}

/// Round the middle of the box, from the left, over the top.
fn round() -> Vec<C> {
    let k = 0.276_142;
    vec![
        C::MoveTo([0.0, 0.5]),
        C::CubicTo([0.0, 0.5 - k], [0.5 - k, 0.0], [0.5, 0.0]),
        C::CubicTo([0.5 + k, 0.0], [1.0, 0.5 - k], [1.0, 0.5]),
        C::CubicTo([1.0, 0.5 + k], [0.5 + k, 1.0], [0.5, 1.0]),
        C::CubicTo([0.5 - k, 1.0], [0.0, 0.5 + k], [0.0, 0.5]),
        C::Close,
    ]
}

#[test]
fn s171_04_the_letters_stand_on_the_line() {
    let flat = text("HHH", level());
    assert!(flat.styled());
    let on = ink(&flat);
    assert!((on.y1 - 200.0).abs() < 0.5, "{on:?}");
    assert!(on.x0 >= 0.0 && on.height() > 20.0);
    // The other way round they hang under it, from the other end.
    let mut other = flat.clone();
    other.path.as_mut().expect("a path").flip = true;
    let under = ink(&other);
    assert!(
        (under.y0 - 200.0).abs() < 0.5 && under.x1 > 560.0,
        "{under:?}"
    );
}

#[test]
fn s171_04_round_a_closed_path_they_are_outside() {
    let mut ring = text("Texto alrededor", round());
    ring.align = TextAlign::Justify;
    let ink = ink(&ring);
    assert!(ink.x0 < -15.0 && ink.y0 < -15.0, "{ink:?}");
    assert!(ink.x1 > BOX.0 + 15.0 && ink.y1 > BOX.1 + 15.0, "{ink:?}");
}

#[test]
fn s171_06_size_lift_and_shift_move_them() {
    let base = text("HHH", level());
    let change = |act: &dyn Fn(&mut TextPath)| {
        let mut text = base.clone();
        act(text.path.as_mut().expect("a path"));
        ink(&text)
    };
    let was = ink(&base);
    let up = change(&|p| p.lift = 50.0);
    assert!((was.y1 - up.y1 - 20.0).abs() < 0.5, "half of 40 px");
    let on = change(&|p| p.shift = 0.25);
    assert!((on.x0 - was.x0 - 150.0).abs() < 0.5);
}

#[test]
fn s171_03_the_line_is_drawn_only_when_shown() {
    let mut text = text("HHH", level());
    let count = |text: &TextNode| text_pieces(text, BOX, &fonts(), 1.0).expect("pieces");
    let ink_was = ink(&text);
    let red = Color::Srgb(Rgba::new(1.0, 0.0, 0.0, 1.0));
    text.path.as_mut().expect("a path").line = Some(ShapeStroke::new(red, 6.0));
    assert_eq!(count(&text).len(), 1);
    text.path.as_mut().expect("a path").line_shown = true;
    let pieces = count(&text);
    let [TextPiece::Fill { path, color }, TextPiece::Letters(None)] = pieces.as_slice() else {
        panic!("{pieces:?}")
    };
    assert_eq!(*color, red);
    assert!((path.bounding_box().height() - 6.0).abs() < 1e-6);
    // They stand on its edge.
    assert!((ink_was.y1 - ink(&text).y1 - 3.0).abs() < 0.1);
}
