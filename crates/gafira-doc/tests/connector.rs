//! Connectors (spec 152): how a line runs between its ends (straight,
//! curved or in elbows), the points it bends at, its moved elbow segments
//! and its words.

use std::sync::Arc;

use gafira_color::{Color, Rgba};
use gafira_doc::{
    Anchor, Attachment, Document, Dpi, ElementBase, LineCap, LineEnd, LineNode, LineRoute, Node,
    NodeField, NodeId, NodeKind, Page, PageId, PageSize, Placement, SegmentShift, ShapeGeometry,
    ShapeNode, ShapeText, SpanStyle, ValidationError, elbow_route,
};
use gafira_geom::{Length, Point, Rect, Unit, Vec2};
use proptest::prelude::*;

const A: NodeId = NodeId::new(2);
const B: NodeId = NodeId::new(3);
const LINE: NodeId = NodeId::new(4);

fn black() -> Color {
    Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0))
}

fn plain(start: Option<Attachment>, end: Option<Attachment>) -> LineNode {
    let mut line = LineNode::new(
        LineEnd::new([0.0, 0.0], LineCap::None),
        LineEnd::new([1.0, 1.0], LineCap::Arrow),
        black(),
        2.0,
    );
    line.start.attached = start;
    line.end.attached = end;
    line
}

/// Shape A at (0, 0) 200 × 200, shape B at (350, 50) 100 × 100 and `line`
/// with its box at (10, 10)–(60, 40).
fn page(line: LineNode) -> Page {
    let size = PageSize {
        width: Length::new(800.0, Unit::Px),
        height: Length::new(800.0, Unit::Px),
    };
    let mut page = Page::new(PageId::new(1), String::new(), size);
    for (id, at) in [
        (A, Placement::new(0.0, 0.0, 200.0, 200.0)),
        (B, Placement::new(350.0, 50.0, 100.0, 100.0)),
    ] {
        let shape = Node::new(
            ElementBase::new(id, at),
            NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect)),
        );
        page.nodes.insert(id, Arc::new(shape));
    }
    let line = Node::new(
        ElementBase::new(LINE, Placement::new(10.0, 10.0, 50.0, 30.0)),
        NodeKind::Line(line),
    );
    page.nodes.insert(LINE, Arc::new(line));
    page.roots = vec![A, B, LINE];
    page
}

fn line_box() -> Placement {
    Placement::new(10.0, 10.0, 50.0, 30.0)
}

fn near(a: Point, b: Point) -> bool {
    (a - b).hypot() < 1e-6
}

fn same(got: &[Point], want: &[(f64, f64)]) -> bool {
    got.len() == want.len()
        && got
            .iter()
            .zip(want)
            .all(|(g, w)| near(*g, Point::new(w.0, w.1)))
}

fn label() -> ShapeText {
    ShapeText::plain(
        "Sí",
        &SpanStyle {
            font: "Inter".into(),
            size: 18.0,
            color: black(),
            bold: false,
            italic: false,
            gradient: None,
        },
    )
}

// S152-03: a connector with its route, bends, moved segments and words
// round-trips; a straight line without them writes the JSON it wrote
// before (no new keys).
#[test]
fn s152_03_connector_round_trips() {
    let mut line = plain(
        Some(Attachment::anchor(A, Anchor::Right)),
        Some(Attachment::anchor(B, Anchor::Left)),
    );
    line.route = LineRoute::Elbow;
    line.bends = vec![[0.5, 0.25]];
    line.shifts = vec![SegmentShift {
        segment: 1,
        of: 3,
        by: 30.0,
    }];
    line.label = Some(label());
    let json = serde_json::to_value(&line).expect("json");
    assert_eq!(json["route"], "elbow");
    assert_eq!(json["shifts"][0]["by"], 30.0);
    assert_eq!(
        json["label"]["content"]["paragraphs"][0]["spans"][0]["text"],
        "Sí"
    );
    let back: LineNode = serde_json::from_value(json).expect("read");
    assert_eq!(back, line);

    let straight = serde_json::to_value(plain(None, None)).expect("json");
    for key in ["route", "bends", "shifts", "label"] {
        assert!(straight.get(key).is_none(), "{key}: {straight}");
    }
    let read: LineNode = serde_json::from_value(straight).expect("read");
    assert_eq!(read.route, LineRoute::Straight);
    assert!(read.bends.is_empty() && read.shifts.is_empty() && read.label.is_none());
}

// S152-03: bends and moved segments must be finite; the words of a line
// are checked like the words of a shape.
#[test]
fn s152_03_connector_validation() {
    let document =
        |line: LineNode| Document::from_parts(5, Dpi::new(96), vec![Arc::new(page(line))]);
    let mut bent = plain(None, None);
    bent.bends = vec![[0.5, f64::NAN]];
    assert_eq!(
        document(bent).expect_err("refused"),
        ValidationError::NonFinite {
            node: LINE,
            field: NodeField::LineBend
        }
    );
    let mut shifted = plain(None, None);
    shifted.shifts = vec![SegmentShift {
        segment: 1,
        of: 3,
        by: f64::INFINITY,
    }];
    assert_eq!(
        document(shifted).expect_err("refused"),
        ValidationError::NonFinite {
            node: LINE,
            field: NodeField::LineBend
        }
    );
    let mut worded = plain(None, None);
    let mut words = label();
    words.content = gafira_doc::RichText::plain(
        "x",
        &SpanStyle {
            size: f64::NAN,
            ..label().content.first_style().expect("style").clone()
        },
    );
    worded.label = Some(words);
    assert!(document(worded).is_err());
    let mut fine = plain(None, None);
    fine.bends = vec![[0.5, -0.4], [2.0, 3.0]];
    fine.label = Some(label());
    assert!(document(fine).is_ok());
}

// S152-04: a bend is kept relative to the ends, so it follows them: it
// lies at `t` along the line and `n` across it, in lengths of the line.
#[test]
fn s152_04_bends_follow_the_ends() {
    let ends = [Point::new(0.0, 0.0), Point::new(100.0, 0.0)];
    let p = gafira_doc::bend_point(ends, [0.5, 0.2]);
    assert!(near(p, Point::new(50.0, 20.0)), "{p:?}");
    let back = gafira_doc::bend_of(ends, Point::new(25.0, -10.0));
    assert!(
        (back[0] - 0.25).abs() < 1e-9 && (back[1] + 0.1).abs() < 1e-9,
        "{back:?}"
    );
    // Turned and stretched with its ends, the bend keeps its place.
    let moved = [Point::new(0.0, 0.0), Point::new(0.0, 200.0)];
    let q = gafira_doc::bend_point(moved, [0.5, 0.2]);
    assert!(near(q, Point::new(-40.0, 100.0)), "{q:?}");
    // Ends on one point: the bend sits on it.
    let flat = [Point::new(5.0, 5.0); 2];
    assert_eq!(gafira_doc::bend_of(flat, Point::new(9.0, 9.0)), [0.0, 0.0]);
}

// S152-04: a straight line runs through its bends; a curved one passes
// through every one of them; the middle of the route is half way along it.
#[test]
fn s152_04_straight_and_curved_routes() {
    let mut line = plain(None, None);
    line.bends = vec![[0.5, 0.5]];
    let page = page(line.clone());
    let route = line.route(&page, &line_box());
    // Ends (10, 10) and (60, 40); the bend half way, half a length across.
    let mid = gafira_doc::bend_point([Point::new(10.0, 10.0), Point::new(60.0, 40.0)], [0.5, 0.5]);
    assert!(same(
        &route.points,
        &[(10.0, 10.0), (mid.x, mid.y), (60.0, 40.0)]
    ));
    assert!(!route.curved);
    assert_eq!(route.handles().len(), 2, "one per segment");

    line.route = LineRoute::Curved;
    let curved = line.route(&page, &line_box());
    assert!(curved.curved);
    let flat = curved.polyline();
    assert!(near(flat[0], Point::new(10.0, 10.0)));
    assert!(near(*flat.last().expect("end"), Point::new(60.0, 40.0)));
    assert!(flat.iter().any(|p| near(*p, mid)), "through its bend");
    // Without bends a curved line is straight.
    line.bends.clear();
    let unbent = line.route(&page, &line_box());
    assert!(same(&unbent.points, &[(10.0, 10.0), (60.0, 40.0)]));
    assert!(near(unbent.middle(), Point::new(35.0, 25.0)));
}

// S152-04: an elbow facing its other end makes a Z: out of the right side
// of A, half way across, into the left side of B.
#[test]
fn s152_04_elbow_z() {
    let route = elbow_route(
        (Point::new(0.0, 0.0), Some(Vec2::new(1.0, 0.0))),
        (Point::new(200.0, 100.0), Some(Vec2::new(-1.0, 0.0))),
        [None, None],
    );
    assert!(
        same(
            &route,
            &[(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (200.0, 100.0)]
        ),
        "{route:?}"
    );
}

// S152-04: out of a side towards the top of a shape below: an L.
#[test]
fn s152_04_elbow_l() {
    let route = elbow_route(
        (Point::new(0.0, 0.0), Some(Vec2::new(1.0, 0.0))),
        (Point::new(200.0, 100.0), Some(Vec2::new(0.0, -1.0))),
        [None, None],
    );
    assert!(
        same(&route, &[(0.0, 0.0), (200.0, 0.0), (200.0, 100.0)]),
        "{route:?}"
    );
}

// S152-04: two shapes closer than two stubs still join by the short way:
// straight when they face each other, a Z when they are off, an L when the
// sides are square to each other.
#[test]
fn s152_04_elbow_between_close_shapes() {
    for gap in [3.0, 12.0, 39.0] {
        let above = Rect::new(0.0, 0.0, 200.0, 80.0);
        let below = |x: f64| Rect::new(x, 80.0 + gap, x + 200.0, 200.0 + gap);
        let down = Vec2::new(0.0, 1.0);
        let from = (Point::new(100.0, 80.0), Some(down));
        let to = |x: f64| (Point::new(x + 100.0, 80.0 + gap), Some(-down));
        let route = elbow_route(from, to(0.0), [Some(above), Some(below(0.0))]);
        assert!(
            same(&route, &[(100.0, 80.0), (100.0, 80.0 + gap)]),
            "{route:?}"
        );
        let route = elbow_route(from, to(60.0), [Some(above), Some(below(60.0))]);
        let half = 80.0 + gap / 2.0;
        let z = [
            (100.0, 80.0),
            (100.0, half),
            (160.0, half),
            (160.0, 80.0 + gap),
        ];
        assert!(same(&route, &z), "{route:?}");
        let side = Rect::new(100.0 + gap, 90.0, 300.0, 200.0);
        let into = (Point::new(100.0 + gap, 145.0), Some(Vec2::new(-1.0, 0.0)));
        let route = elbow_route(from, into, [Some(above), Some(side)]);
        let l = [(100.0, 80.0), (100.0, 145.0), (100.0 + gap, 145.0)];
        assert!(same(&route, &l), "{route:?}");
    }
}

// S152-04: from the bottom of A to the bottom of B (the owner's example):
// down, across under both and up, a U, never through a shape.
#[test]
fn s152_04_elbow_u_between_two_bottoms() {
    let mut line = plain(
        Some(Attachment::anchor(A, Anchor::Bottom)),
        Some(Attachment::anchor(B, Anchor::Bottom)),
    );
    line.route = LineRoute::Elbow;
    let page = page(line.clone());
    let route = line.route(&page, &line_box());
    let low = 200.0 + gafira_doc::ELBOW_STUB;
    assert!(
        same(
            &route.points,
            &[(100.0, 200.0), (100.0, low), (400.0, low), (400.0, 150.0)]
        ),
        "{:?}",
        route.points
    );
    assert!(route.elbow);
}

// S152-04: an end stuck to the centre of a shape leaves it by the side that
// faces the other end.
#[test]
fn s152_04_elbow_from_a_centre_leaves_by_the_facing_side() {
    let mut line = plain(
        Some(Attachment::anchor(A, Anchor::Center)),
        Some(Attachment::anchor(B, Anchor::Left)),
    );
    line.route = LineRoute::Elbow;
    let page = page(line.clone());
    let route = line.route(&page, &line_box());
    assert!(
        near(route.points[0], Point::new(200.0, 100.0)),
        "{:?}",
        route.points
    );
    assert!(near(
        *route.points.last().expect("end"),
        Point::new(350.0, 100.0)
    ));
    assert_eq!(route.points.len(), 2, "straight across: {:?}", route.points);
}

// S152-04: a moved middle segment of an elbow keeps its shift while the
// route has the same segments; with another count it is dropped.
#[test]
fn s152_04_shifted_elbow_segment() {
    let mut line = plain(
        Some(Attachment::anchor(A, Anchor::Right)),
        Some(Attachment::anchor(B, Anchor::Left)),
    );
    line.route = LineRoute::Elbow;
    // Lower B so the route is a Z: (200, 100) → (275, 100) → (275, 150) →
    // (350, 150).
    let mut page = page(line.clone());
    let mut b = (**page.nodes.get(&B).expect("B")).clone();
    b.base.placement.y = 100.0;
    page.nodes.insert(B, Arc::new(b));
    let auto = line.route(&page, &line_box());
    assert!(
        same(
            &auto.points,
            &[
                (200.0, 100.0),
                (275.0, 100.0),
                (275.0, 150.0),
                (350.0, 150.0)
            ]
        ),
        "{:?}",
        auto.points
    );
    line.shifts = vec![SegmentShift {
        segment: 1,
        of: 3,
        by: 30.0,
    }];
    let moved = line.route(&page, &line_box());
    assert!(
        same(
            &moved.points,
            &[
                (200.0, 100.0),
                (305.0, 100.0),
                (305.0, 150.0),
                (350.0, 150.0)
            ]
        ),
        "{:?}",
        moved.points
    );
    line.shifts[0].of = 4;
    assert_eq!(line.route(&page, &line_box()).points, auto.points, "stale");
    // The first and last segments never move: they hold the ends.
    line.shifts = vec![SegmentShift {
        segment: 0,
        of: 3,
        by: 30.0,
    }];
    assert_eq!(line.route(&page, &line_box()).points, auto.points);
}

fn side(k: u8) -> (Vec2, [f64; 2]) {
    match k % 4 {
        0 => (Vec2::new(0.0, -1.0), [0.5, 0.0]),
        1 => (Vec2::new(1.0, 0.0), [1.0, 0.5]),
        2 => (Vec2::new(0.0, 1.0), [0.5, 1.0]),
        _ => (Vec2::new(-1.0, 0.0), [0.0, 0.5]),
    }
}

fn crosses(a: Point, b: Point, r: Rect) -> bool {
    let r = r.inset(-0.5);
    let (x0, x1) = (a.x.min(b.x), a.x.max(b.x));
    let (y0, y1) = (a.y.min(b.y), a.y.max(b.y));
    x1 > r.x0 && x0 < r.x1 && y1 > r.y0 && y0 < r.y1
}

proptest! {
    // S152-04: between two shapes apart, from any side to any side, an
    // elbow runs only across and down, leaves each shape straight out of
    // its side, and never crosses either shape.
    #[test]
    fn s152_04_elbows_are_orthogonal_and_avoid_their_shapes(
        bx in -600.0f64..600.0, by in -600.0f64..600.0,
        aw in 40.0f64..300.0, ah in 40.0f64..300.0,
        bw in 40.0f64..300.0, bh in 40.0f64..300.0,
        sa in 0u8..4, sb in 0u8..4,
    ) {
        let ra = Rect::new(0.0, 0.0, aw, ah);
        let rb = Rect::new(bx, by, bx + bw, by + bh);
        // Apart by more than two stubs on one axis at least.
        let gap = 2.0 * gafira_doc::ELBOW_STUB + 1.0;
        prop_assume!(
            rb.x0 > ra.x1 + gap || ra.x0 > rb.x1 + gap || rb.y0 > ra.y1 + gap || ra.y0 > rb.y1 + gap
        );
        let (da, ua) = side(sa);
        let (db, ub) = side(sb);
        let pa = Point::new(ra.x0 + ua[0] * ra.width(), ra.y0 + ua[1] * ra.height());
        let pb = Point::new(rb.x0 + ub[0] * rb.width(), rb.y0 + ub[1] * rb.height());
        let route = elbow_route((pa, Some(da)), (pb, Some(db)), [Some(ra), Some(rb)]);
        prop_assert!(near(route[0], pa));
        prop_assert!(near(*route.last().unwrap(), pb));
        for pair in route.windows(2) {
            let d = pair[1] - pair[0];
            prop_assert!(d.x.abs() < 1e-9 || d.y.abs() < 1e-9, "orthogonal: {route:?}");
            prop_assert!(d.hypot() > 1e-9, "no empty segment: {route:?}");
            prop_assert!(!crosses(pair[0], pair[1], ra), "through A: {route:?}");
            prop_assert!(!crosses(pair[0], pair[1], rb), "through B: {route:?}");
        }
        let first = (route[1] - route[0]).normalize();
        let n = route.len();
        let last = (route[n - 1] - route[n - 2]).normalize();
        prop_assert!((first - da).hypot() < 1e-9, "out of A's side: {route:?}");
        prop_assert!((last + db).hypot() < 1e-9, "into B's side: {route:?}");
        prop_assert!(n <= 7, "few turns: {route:?}");
    }
}

// S152-05: the words of a line leave a gap in it: the pieces of a route
// outside a box, each cut where it meets the box.
#[test]
fn s152_05_a_route_is_cut_around_its_words() {
    let route = [
        Point::new(0.0, 0.0),
        Point::new(100.0, 0.0),
        Point::new(100.0, 100.0),
    ];
    let hole = Rect::new(40.0, -10.0, 60.0, 10.0);
    let pieces = gafira_doc::outside(&route, hole);
    assert_eq!(pieces.len(), 2, "{pieces:?}");
    assert!(same(&pieces[0], &[(0.0, 0.0), (40.0, 0.0)]), "{pieces:?}");
    assert!(
        same(&pieces[1], &[(60.0, 0.0), (100.0, 0.0), (100.0, 100.0)]),
        "{pieces:?}"
    );
    // A box off the route cuts nothing; one over all of it leaves nothing.
    assert_eq!(
        gafira_doc::outside(&route, Rect::new(200.0, 200.0, 210.0, 210.0)).len(),
        1
    );
    assert!(gafira_doc::outside(&route, Rect::new(-1.0, -1.0, 101.0, 101.0)).is_empty());
}

// S152-05: an elbow is drawn with its corners rounded, through points
// that start and end where the route does.
#[test]
fn s152_05_rounded_elbow_outline() {
    let path = gafira_doc::LinePath {
        points: vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 0.0),
            Point::new(100.0, 100.0),
        ],
        curved: false,
        elbow: true,
    };
    let flat = path.outline(10.0);
    assert!(near(flat[0], Point::new(0.0, 0.0)));
    assert!(near(*flat.last().expect("end"), Point::new(100.0, 100.0)));
    assert!(
        !flat.iter().any(|p| near(*p, Point::new(100.0, 0.0))),
        "the corner is cut"
    );
    assert!(flat.iter().any(|p| near(*p, Point::new(90.0, 0.0))));
    assert!(flat.iter().any(|p| near(*p, Point::new(100.0, 10.0))));
}
