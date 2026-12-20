//! Shapes filled with a pattern (spec 149).

use std::sync::Arc;

use gafira_color::{Color, Rgba};
use gafira_doc::{
    Document, Dpi, ElementBase, Gradient, GradientKind, GradientStop, Node, NodeId, NodeKind, Page,
    PageId, PageSize, PatternKind, Placement, ShapeGeometry, ShapeNode, ShapePattern,
    ValidationError,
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

fn document(pattern: Option<ShapePattern>) -> Result<Document, ValidationError> {
    let size = PageSize {
        width: Length::new(100.0, Unit::Px),
        height: Length::new(100.0, Unit::Px),
    };
    let mut page = Page::new(PageId::new(1), String::new(), size);
    let mut shape = ShapeNode::new(ShapeGeometry::Ellipse);
    shape.fill = Some(Color::Srgb(Rgba::new(1.0, 1.0, 1.0, 1.0)));
    shape.pattern = pattern.map(Box::new);
    let node = Node::new(
        ElementBase::new(NODE, Placement::new(0.0, 0.0, 50.0, 40.0)),
        NodeKind::Shape(shape),
    );
    page.nodes.insert(NODE, Arc::new(node));
    page.roots = vec![NODE];
    Document::from_parts(3, Dpi::new(96), vec![Arc::new(page)])
}

// S149-01: a shape with a pattern, solid or with a gradient, round-trips;
// without one no `pattern` is written.
#[test]
fn s149_01_round_trip() {
    let mut painted = ShapePattern::new(PatternKind::Hexagons, red());
    painted.gradient = Some(red_blue());
    painted.cell = 12.0;
    for pattern in [ShapePattern::new(PatternKind::Dots, red()), painted] {
        let doc = document(Some(pattern)).expect("valid");
        let json = doc.to_json().expect("json");
        assert!(json.contains(r#""pattern":{"kind""#), "{json}");
        assert_eq!(Document::from_json(json.as_bytes()).expect("loads"), doc);
    }
    let json = document(None).expect("valid").to_json().expect("json");
    assert!(!json.contains("pattern"), "{json}");
}

// S149-01: a pattern written without its cell takes 32 px.
#[test]
fn s149_01_the_cell_defaults_to_32() {
    let json = serde_json::to_value(ShapePattern::new(PatternKind::Stripes, red())).expect("json");
    let mut map = json.as_object().expect("an object").clone();
    map.remove("cell");
    let pattern: ShapePattern =
        serde_json::from_value(serde_json::Value::Object(map)).expect("reads");
    assert_eq!(pattern.cell, ShapePattern::DEFAULT_CELL);
    assert_eq!(ShapePattern::DEFAULT_CELL, 32.0);
}

// S149-02: a finite colour, a valid gradient and a cell in its range.
#[test]
fn s149_02_validation() {
    let refused = |pattern: ShapePattern| {
        assert!(
            matches!(
                document(Some(pattern.clone())),
                Err(ValidationError::InvalidPattern { node: NODE })
            ),
            "{pattern:?}"
        );
    };
    let base = ShapePattern::new(PatternKind::Grid, red());
    for cell in [0.0, 3.9, 256.1, f64::NAN] {
        refused(ShapePattern {
            cell,
            ..base.clone()
        });
    }
    refused(ShapePattern {
        color: Color::Srgb(Rgba::new(f32::NAN, 0.0, 0.0, 1.0)),
        ..base.clone()
    });
    let mut one = red_blue();
    one.stops.truncate(1);
    refused(ShapePattern {
        gradient: Some(one),
        ..base.clone()
    });
    for cell in [ShapePattern::MIN_CELL, ShapePattern::MAX_CELL] {
        assert!(
            document(Some(ShapePattern {
                cell,
                ..base.clone()
            }))
            .is_ok()
        );
    }
}

// S149-04: the cell drawn keeps a shape under 4096 cells; a small one is
// drawn as it is.
#[test]
fn s149_04_the_cell_drawn_is_capped() {
    let pattern = ShapePattern::new(PatternKind::Dots, red());
    assert_eq!(pattern.drawn_cell(100.0, 100.0), 32.0);
    let big = pattern.drawn_cell(4000.0, 4000.0);
    let cells = (4000.0 / big) * (4000.0 / big);
    assert!(cells <= ShapePattern::MAX_CELLS as f64 + 1e-6, "{cells}");
    assert!(big > 32.0);
}
