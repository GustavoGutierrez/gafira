//! The pieces of a gauge (spec 154).

use std::sync::Arc;

use gafira_doc::{
    Document, Dpi, ElementBase, Flip, GaugePart, GaugeRole, Node, NodeId, NodeKind, Page, PageId,
    PageSize, Placement, ShapeGeometry, ShapeNode, ValidationError,
};
use gafira_geom::{Length, Point, Unit};

const NODE: NodeId = NodeId::new(2);

/// A piece of a half dial, 200 px of radius around (300, 300).
fn piece(role: GaugeRole, value: f64) -> (Placement, ShapeNode) {
    let seed = GaugePart {
        role,
        dial: 0,
        center: [0.5, 0.5],
        radius: [0.5, 0.5],
        inner: 0.7,
        from: 180.0,
        to: 360.0,
        value: 0.0,
        range: [0.0, 200.0],
    };
    let (placement, path, part) = seed
        .at_value(&Placement::new(100.0, 100.0, 400.0, 400.0), value)
        .expect("a piece");
    let mut shape = ShapeNode::new(ShapeGeometry::Path(path));
    shape.gauge = Some(Box::new(part));
    (placement, shape)
}

fn document(placement: Placement, shape: ShapeNode) -> Result<Document, ValidationError> {
    let size = PageSize {
        width: Length::new(600.0, Unit::Px),
        height: Length::new(600.0, Unit::Px),
    };
    let mut page = Page::new(PageId::new(1), String::new(), size);
    let node = Node::new(ElementBase::new(NODE, placement), NodeKind::Shape(shape));
    page.nodes.insert(NODE, Arc::new(node));
    page.roots = vec![NODE];
    Document::from_parts(3, Dpi::new(96), vec![Arc::new(page)])
}

/// The middle of the dial and a point on its right, on the page.
fn dial(placement: &Placement, part: &GaugePart) -> [Point; 2] {
    [0.0, 1.0].map(|r| {
        placement.to_transform()
            * Point::new(
                (part.center[0] + part.radius[0] * r) * placement.w,
                part.center[1] * placement.h,
            )
    })
}

fn near(a: Point, b: Point) -> bool {
    (a - b).hypot() < 1e-6
}

// S154-01: a piece is saved and loaded as it is, and a shape that is none
// writes nothing of it.
#[test]
fn s154_01_round_trip() {
    let (placement, shape) = piece(GaugeRole::Needle, 0.64);
    assert!((shape.gauge.as_ref().expect("a piece").shown() - 128.0).abs() < 1e-9);
    let made = document(placement, shape).expect("valid");
    let json = made.to_json().expect("json");
    assert_eq!(Document::from_json(json.as_ref()).expect("reads"), made);
    let plain = document(placement, ShapeNode::new(ShapeGeometry::Rect)).expect("valid");
    assert!(!plain.to_json().expect("json").contains("gauge"));
}

// S154-01: a dial without a radius, without a turn or with a value past its
// ends is not valid.
#[test]
fn s154_01_a_broken_dial_is_refused() {
    let edits: [fn(&mut GaugePart); 7] = [
        |p| p.radius[0] = 0.0,
        |p| p.center[1] = f64::NAN,
        |p| p.to = p.from,
        |p| p.to = p.from + 361.0,
        |p| p.value = 1.5,
        |p| p.inner = 1.0,
        |p| p.range = [5.0, 5.0],
    ];
    for edit in edits {
        let (placement, mut shape) = piece(GaugeRole::Filled, 0.5);
        edit(shape.gauge.as_mut().expect("a piece"));
        assert_eq!(
            document(placement, shape),
            Err(ValidationError::InvalidGauge { node: NODE })
        );
    }
}

// S154-01: another value keeps the dial where it is on the page, however the
// piece was moved, stretched, turned or flipped, and going back gives the
// same piece.
#[test]
fn s154_01_the_dial_stays_and_the_value_comes_back() {
    for role in [GaugeRole::Needle, GaugeRole::Filled, GaugeRole::Rest] {
        for (rotation, skew, flip) in [
            (0.0, 0.0, false),
            (35.0, 0.0, false),
            (200.0, 0.0, true),
            (15.0, 10.0, false),
        ] {
            let (mut placement, shape) = piece(role, 0.4);
            placement.x += 70.0;
            placement.w *= 1.5;
            placement.rotation_deg = rotation;
            placement.skew = skew;
            placement.flip = Flip { x: flip, y: false };
            let part = *shape.gauge.expect("a piece");
            let ShapeGeometry::Path(path) = shape.geometry else {
                panic!("a path")
            };
            let before = dial(&placement, &part);
            for value in [0.0, 0.13, 0.5, 0.92, 1.0] {
                let (at, _, next) = part.at_value(&placement, value).expect("a piece");
                let after = dial(&at, &next);
                let what = format!("{role:?} {rotation} {value}");
                assert!(
                    near(before[0], after[0]) && near(before[1], after[1]),
                    "{what}"
                );
                assert_eq!(next.value.to_bits(), value.to_bits());
                assert!(
                    document(at, {
                        let mut s = ShapeNode::new(ShapeGeometry::Rect);
                        s.gauge = Some(Box::new(next));
                        s
                    })
                    .is_ok()
                );
                let (back, same, _) = next.at_value(&at, 0.4).expect("a piece");
                assert!((back.x - placement.x).abs() < 1e-6, "{what}");
                assert!((back.w - placement.w).abs() < 1e-6, "{what}");
                for (a, b) in same.commands.iter().zip(&path.commands) {
                    for (a, b) in a.points().iter().zip(b.points()) {
                        assert!((a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6);
                    }
                }
            }
        }
    }
}

// S154-01: the needle points up at half of a half dial, and the outline of
// every piece fills its box.
#[test]
fn s154_01_the_needle_points_at_the_value() {
    let (placement, shape) = piece(GaugeRole::Needle, 0.5);
    let ShapeGeometry::Path(path) = &shape.geometry else {
        panic!("a path")
    };
    let tip = path.commands[0].points()[0];
    assert!((placement.x + tip[0] * placement.w - 300.0).abs() < 1e-6);
    assert!((placement.y + tip[1] * placement.h - 160.0).abs() < 1e-6);
    for role in [GaugeRole::Needle, GaugeRole::Filled, GaugeRole::Rest] {
        for value in [0.0, 0.3, 0.77, 1.0] {
            let (_, shape) = piece(role, value);
            let ShapeGeometry::Path(path) = &shape.geometry else {
                panic!("a path")
            };
            let ends = path
                .commands
                .iter()
                .filter_map(|c| c.points().last().copied());
            assert!(
                ends.flatten().all(|v| (-1e-9..=1.0 + 1e-9).contains(&v)),
                "{role:?} {value}"
            );
        }
    }
}
