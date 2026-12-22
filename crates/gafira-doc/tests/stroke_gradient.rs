//! A gradient on the outline of a shape or a line (spec 147).

use std::sync::Arc;

use gafira_color::{Color, Rgba};
use gafira_doc::{
    Document, Dpi, ElementBase, Gradient, GradientKind, GradientProblem, GradientStop, LineEnd,
    LineNode, Node, NodeId, NodeKind, Page, PageId, PageSize, Placement, ShapeGeometry, ShapeNode,
    ShapeStroke, ValidationError,
};
use gafira_geom::{Length, Unit};

const NODE: NodeId = NodeId::new(2);

fn red() -> Color {
    Color::Srgb(Rgba::new(1.0, 0.0, 0.0, 1.0))
}

fn red_blue() -> Gradient {
    Gradient {
        kind: GradientKind::Linear { angle_deg: 0.0 },
        stops: vec![
            GradientStop {
                offset: 0.0,
                color: red(),
            },
            GradientStop {
                offset: 1.0,
                color: Color::Srgb(Rgba::new(0.0, 0.0, 1.0, 1.0)),
            },
        ],
    }
}

fn document(kind: NodeKind) -> Result<Document, ValidationError> {
    let size = PageSize {
        width: Length::new(100.0, Unit::Px),
        height: Length::new(100.0, Unit::Px),
    };
    let mut page = Page::new(PageId::new(1), String::new(), size);
    let node = Node::new(
        ElementBase::new(NODE, Placement::new(0.0, 0.0, 50.0, 40.0)),
        kind,
    );
    page.nodes.insert(NODE, Arc::new(node));
    page.roots = vec![NODE];
    Document::from_parts(3, Dpi::new(96), vec![Arc::new(page)])
}

fn shape(gradient: Option<Gradient>) -> NodeKind {
    let mut shape = ShapeNode::new(ShapeGeometry::Rect);
    shape.stroke = Some(ShapeStroke::new(red(), 4.0));
    shape.stroke_gradient = gradient;
    NodeKind::Shape(shape)
}

fn line(gradient: Option<Gradient>) -> NodeKind {
    NodeKind::Line(LineNode {
        start: LineEnd::new([0.0, 0.0], gafira_doc::LineCap::None),
        end: LineEnd::new([1.0, 1.0], gafira_doc::LineCap::None),
        color: red(),
        width: 4.0,
        dash: gafira_doc::LineDash::default(),
        stroke_gradient: gradient,
        route: Default::default(),
        bends: Vec::new(),
        shifts: Vec::new(),
        label: None,
    })
}

// S147-01: a shape and a line with an outline gradient round-trip; without
// one no `stroke_gradient` is written, so the bytes stay as they were.
#[test]
fn s147_01_round_trip() {
    for kind in [shape(Some(red_blue())), line(Some(red_blue()))] {
        let doc = document(kind).expect("valid");
        let json = doc.to_json().expect("json");
        assert!(json.contains(r#""stroke_gradient":{"kind""#), "{json}");
        assert_eq!(Document::from_json(json.as_bytes()).expect("loads"), doc);
    }
    for kind in [shape(None), line(None)] {
        let json = document(kind).expect("valid").to_json().expect("json");
        assert!(!json.contains("stroke_gradient"), "{json}");
    }
}

// S147-02: an outline gradient is checked as a fill gradient is.
#[test]
fn s147_02_validation() {
    let mut one = red_blue();
    one.stops.truncate(1);
    for kind in [shape(Some(one.clone())), line(Some(one.clone()))] {
        assert_eq!(
            document(kind).expect_err("refused"),
            ValidationError::InvalidGradient {
                node: NODE,
                problem: GradientProblem::StopCount { count: 1 }
            }
        );
    }
}
