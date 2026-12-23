//! Spec 169, on a document: A is blue, 0..100, and B orange, 50..150, on
//! top of it.
use std::sync::Arc;
use std::time::Duration;

use gafira_color::{Color, Rgba};
use gafira_doc::{
    Document, Dpi, ElementBase, LineCap, LineEnd, LineNode, PageId, PageSize, ShapePattern,
    TextNode,
};
use gafira_edit::History;
use gafira_geom::{Length, Unit};

use super::*;

const PAGE: PageId = PageId::new(1);
const A: NodeId = NodeId::new(10);
const B: NodeId = NodeId::new(11);

fn blue() -> Color {
    Color::Srgb(Rgba::new(0.0, 0.0, 1.0, 1.0))
}

fn orange() -> Color {
    Color::Srgb(Rgba::new(1.0, 0.5, 0.0, 1.0))
}

fn rect(fill: Color) -> ShapeNode {
    let mut shape = ShapeNode::new(ShapeGeometry::Rect);
    shape.fill = Some(fill);
    shape
}

fn history(nodes: Vec<(NodeId, Placement, NodeKind)>) -> History {
    let px = |v| Length::new(v, Unit::Px);
    let size = PageSize {
        width: px(600.0),
        height: px(600.0),
    };
    let mut page = Page::new(PAGE, String::new(), size);
    let mut last = 1;
    for (id, at, kind) in nodes {
        page.roots.push(id);
        last = last.max(id.get());
        page.nodes
            .insert(id, Arc::new(Node::new(ElementBase::new(id, at), kind)));
    }
    let document = Document::from_parts(last + 1, Dpi::new(96), vec![Arc::new(page)]);
    History::new(document.expect("a document")).expect("a history")
}

fn two() -> History {
    history(vec![
        (
            A,
            Placement::new(0.0, 0.0, 100.0, 100.0),
            NodeKind::Shape(rect(blue())),
        ),
        (
            B,
            Placement::new(50.0, 0.0, 100.0, 100.0),
            NodeKind::Shape(rect(orange())),
        ),
    ])
}

/// Changes the shape `id` before anything is done.
fn with(mut history: History, id: NodeId, change: impl Fn(&mut Node)) -> History {
    let document = history.document().clone();
    let mut page = document.pages()[0].as_ref().clone();
    let mut node = page.node(id).expect("a node").clone();
    change(&mut node);
    page.nodes.insert(id, Arc::new(node));
    let next = document.next_id();
    let document = Document::from_parts(next, Dpi::new(96), vec![Arc::new(page)]);
    history = History::new(document.expect("a document")).expect("a history");
    history
}

fn shape(node: &mut Node) -> &mut ShapeNode {
    match &mut node.kind {
        NodeKind::Shape(shape) => shape,
        _ => panic!("a shape"),
    }
}

fn why(history: &History, nodes: &[NodeId], op: VectorOp) -> Reason {
    let before = history.document().clone();
    let page = before.page(PAGE).expect("a page");
    plan(page, nodes, op).expect_err("it cannot be done")
}

/// Does `op`, and what is left of the page, back to front: each element's
/// colour and outline.
fn done(history: &mut History, nodes: &[NodeId], op: VectorOp) -> Vec<(ShapeNode, BezPath)> {
    let before = history.document().clone();
    let page = before.page(PAGE).expect("a page");
    let mut back: Vec<NodeId> = nodes.to_vec();
    back.reverse();
    let plan_ = plan(page, nodes, op).expect("a plan");
    let turned = plan(page, &back, op).expect("a plan");
    assert_eq!(
        format!("{:?}", plan_.outlines()),
        format!("{:?}", turned.outlines()),
        "the order of the selection does not count"
    );
    let (command, chosen) = plan_.command(page, before.next_id()).expect("a command");
    history.execute(command, Duration::ZERO).expect("it runs");
    let after = history.document().clone();
    assert_eq!(after.validate(), Ok(()));
    history.undo().expect("an undo");
    assert_eq!(**history.document(), *before, "one undo step");
    history.redo().expect("a redo");
    assert_eq!(**history.document(), *after);
    let page = after.page(PAGE).expect("a page");
    assert!(chosen.iter().all(|id| page.node(*id).is_some()));
    assert_eq!(chosen.len(), plan_.outlines().len());
    page.roots
        .iter()
        .map(|id| {
            let source = Source::of(page, *id).expect("a shape");
            (source.shape, source.path)
        })
        .collect()
}

fn areas(made: &[(ShapeNode, BezPath)]) -> Vec<(Option<Color>, i64)> {
    made.iter()
        .map(|(shape, path)| (shape.fill, path.area().abs().round() as i64))
        .collect()
}

#[test]
fn v01_to_v08_the_two_rectangles() {
    let (b, o) = (Some(blue()), Some(orange()));
    for (op, wanted) in [
        (VectorOp::Union, vec![(b, 15_000)]),
        (VectorOp::Difference, vec![(b, 5_000)]),
        (VectorOp::Intersection, vec![(b, 5_000)]),
        (VectorOp::Exclusion, vec![(b, 10_000)]),
        (VectorOp::Division, vec![(b, 5_000), (b, 5_000)]),
        (VectorOp::Fracture, vec![(b, 5_000), (o, 5_000), (o, 5_000)]),
        (VectorOp::Flatten, vec![(b, 5_000), (o, 10_000)]),
        (VectorOp::Combine, vec![(b, 20_000)]),
    ] {
        let made = done(&mut two(), &[A, B], op);
        assert_eq!(areas(&made), wanted, "{op:?}");
    }
    let made = done(&mut two(), &[A, B], VectorOp::Combine);
    assert_eq!(subpaths(&made[0].1).len(), 2);
}

#[test]
fn v09_a_line_cuts_a_circle_into_open_arcs_that_show() {
    let line = LineNode::new(
        LineEnd::new([0.0, 0.5], LineCap::None),
        LineEnd::new([1.0, 0.5], LineCap::None),
        orange(),
        4.0,
    );
    let mut round = ShapeNode::new(ShapeGeometry::Ellipse);
    round.fill = Some(blue());
    let scene = || {
        history(vec![
            (
                A,
                Placement::new(0.0, 0.0, 100.0, 100.0),
                NodeKind::Shape(round.clone()),
            ),
            (
                B,
                Placement::new(-20.0, 40.0, 140.0, 20.0),
                NodeKind::Line(line.clone()),
            ),
        ])
    };
    let made = done(&mut scene(), &[A, B], VectorOp::Cut);
    assert_eq!(made.len(), 2);
    for (shape, path) in &made {
        assert!(!is_closed(path), "no side closes it");
        assert_eq!(shape.fill, None);
        let stroke = shape.stroke.expect("a line that shows");
        assert_eq!(stroke.color, blue());
        assert!(stroke.width > 0.0);
    }
    let made = done(&mut scene(), &[A, B], VectorOp::Division);
    assert_eq!(areas(&made).len(), 2);
    assert!(
        made.iter()
            .all(|(s, p)| s.fill == Some(blue()) && is_closed(p))
    );
    // A line that ends inside parts nothing.
    let short = with(scene(), B, |node| {
        node.base.placement = Placement::new(20.0, 40.0, 30.0, 20.0)
    });
    assert_eq!(why(&short, &[A, B], VectorOp::Division), Reason::NoCut);
}

#[test]
fn v10_v11_uncombine_and_split_a_ring_and_a_dot() {
    let ring = |r: f64| kurbo::Circle::new((100.0, 100.0), r).to_path(0.01);
    let mut path = ring(80.0);
    path.extend(ring(40.0).reverse_subpaths());
    path.extend(kurbo::Circle::new((250.0, 100.0), 20.0).to_path(0.01));
    let ((x, y, w, h), geometry) = pen::to_shape(&path).expect("a shape");
    let mut shape = ShapeNode::new(ShapeGeometry::Path(geometry));
    shape.fill = Some(blue());
    let scene = || {
        history(vec![(
            A,
            Placement::new(x, y, w, h),
            NodeKind::Shape(shape.clone()),
        )])
    };
    assert_eq!(done(&mut scene(), &[A], VectorOp::Uncombine).len(), 3);
    let parts = done(&mut scene(), &[A], VectorOp::Split);
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].1.winding(Point::new(100.0, 100.0)), 0, "its hole");
    // Taken apart and combined, it is the ring again.
    let mut again = scene();
    done(&mut again, &[A], VectorOp::Uncombine);
    let ids = again.document().page(PAGE).expect("a page").roots.clone();
    let made = done(&mut again, &ids, VectorOp::Combine);
    assert_eq!(made[0].1.winding(Point::new(100.0, 100.0)), 0);
}

#[test]
fn v13_v14_what_cannot_be_done_says_why() {
    let same = with(two(), B, |n| {
        n.base.placement = Placement::new(0.0, 0.0, 100.0, 100.0)
    });
    assert_eq!(why(&same, &[A, B], VectorOp::Exclusion), Reason::AllGone);
    assert_eq!(why(&same, &[A, B], VectorOp::Difference), Reason::AllGone);
    let apart = with(two(), B, |n| {
        n.base.placement = Placement::new(100.0, 0.0, 100.0, 100.0)
    });
    assert_eq!(
        why(&apart, &[A, B], VectorOp::Intersection),
        Reason::NoCommon
    );
    assert_eq!(
        why(&apart, &[A, B], VectorOp::Difference),
        Reason::NoOverlap
    );
    assert_eq!(why(&apart, &[A, B], VectorOp::Fracture), Reason::NoOverlap);
    assert_eq!(why(&apart, &[A, B], VectorOp::Flatten), Reason::NoOverlap);
    assert_eq!(why(&apart, &[A, B], VectorOp::Division), Reason::NoCut);
    let locked = with(two(), B, |n| n.base.locked = true);
    assert_eq!(why(&locked, &[A, B], VectorOp::Union), Reason::Locked);
    let faint = with(two(), A, |n| n.base.opacity = 0.5);
    assert_eq!(why(&faint, &[A, B], VectorOp::Flatten), Reason::Look);
    assert_eq!(why(&two(), &[A], VectorOp::Union), Reason::NeedsTwo);
    assert_eq!(why(&two(), &[A], VectorOp::Split), Reason::Simple);
    assert_eq!(why(&two(), &[A], VectorOp::Outline), Reason::NoStroke);
    let words = gafira_doc::SpanStyle {
        font: "Inter".to_owned(),
        size: 20.0,
        color: blue(),
        bold: false,
        italic: false,
        gradient: None,
    };
    let text = history(vec![
        (
            A,
            Placement::new(0.0, 0.0, 100.0, 100.0),
            NodeKind::Shape(rect(blue())),
        ),
        (
            B,
            Placement::new(0.0, 0.0, 100.0, 100.0),
            NodeKind::Text(TextNode::plain("Hola", &words)),
        ),
    ]);
    assert_eq!(why(&text, &[A, B], VectorOp::Union), Reason::Text);
}

/// The colour of `gradient` of a shape at a point of the page, by where it
/// falls along its axis.
fn along(shape: &ShapeNode, placement: &Placement, p: Point) -> f64 {
    let own = placement.to_transform().inverse() * p;
    let gradient = shape.gradient.as_ref().expect("a gradient");
    gradient_edit::along(gradient, (placement.w, placement.h), own).0
}

#[test]
fn v15_v16_turned_pieces_keep_their_paint_in_place() {
    let gradient = Gradient {
        kind: GradientKind::Linear { angle_deg: 30.0 },
        ..gradient_edit::fade(blue())
    };
    let scene = with(two(), A, |node| {
        node.base.placement.rotation_deg = 25.0;
        node.base.placement.skew = 10.0;
        node.base.placement.flip.x = true;
        shape(node).gradient = Some(gradient.clone());
        shape(node).pattern = Some(Box::new(ShapePattern::new(
            gafira_doc::PatternKind::Dots,
            orange(),
        )));
    });
    let page = scene.document().page(PAGE).expect("a page").clone();
    let was = Source::of(&page, A).expect("a shape");
    let plan = plan(&page, &[A, B], VectorOp::Division).expect("a plan");
    let Fate::Becomes(pieces) = &plan.fates[0] else {
        panic!("pieces")
    };
    assert_eq!(pieces.len(), 2);
    for piece in pieces {
        // The outline drawn from the shape is the one worked out.
        let drawn = piece.placement.to_transform() * local(&piece.shape, &piece.placement);
        for (a, b) in drawn.elements().iter().zip(piece.path.elements()) {
            if let (Some(a), Some(b)) = (a.end_point(), b.end_point()) {
                assert!(a.distance(b) < 1e-6, "{a:?} {b:?}");
            }
        }
        for p in [Point::new(30.0, 40.0), Point::new(70.0, 55.0)] {
            let now = along(&piece.shape, &piece.placement, p);
            assert!((now - along(&was.shape, &was.placement, p)).abs() < 1e-6);
            let own = piece.placement.to_transform().inverse() * p;
            let first = was.placement.to_transform().inverse() * p;
            let [x, y, w, h] = piece
                .shape
                .pattern
                .as_ref()
                .and_then(|p| p.over)
                .expect("over");
            assert!((own.x - x - first.x).abs() < 1e-6 && (own.y - y - first.y).abs() < 1e-6);
            assert_eq!((w, h), (100.0, 100.0));
        }
    }
}

/// A stroke of the brush `brush` through `points`.
fn stroke(brush: usize, points: &[[f64; 2]]) -> (Placement, NodeKind) {
    let brush = crate::draw::BRUSHES[brush];
    let outline = crate::draw::outline(points, 14.0, brush.cap, &brush.style);
    let ((x, y, w, h), path) = crate::draw::to_path(&outline).expect("a path");
    let mut shape = ShapeNode::new(ShapeGeometry::Path(path));
    shape.fill = Some(blue());
    shape.drawn_with = Some(brush.id.to_owned());
    (Placement::new(x, y, w, h), NodeKind::Shape(shape))
}

// Owner request: what Dibujo draws takes every operation, with every brush.
#[test]
fn strokes_of_every_brush_are_shapes_like_any_other() {
    let across: Vec<[f64; 2]> = (0..60)
        .map(|k| {
            [
                f64::from(k) * 5.0,
                100.0 + 12.0 * (f64::from(k) / 6.0).sin(),
            ]
        })
        .collect();
    let down: Vec<[f64; 2]> = (0..40).map(|k| [150.0, f64::from(k) * 5.0]).collect();
    for brush in 0..crate::draw::BRUSHES.len() {
        let (a, b) = (stroke(brush, &across), stroke(brush, &down));
        let scene = || history(vec![(A, a.0, a.1.clone()), (B, b.0, b.1.clone())]);
        for op in [
            VectorOp::Union,
            VectorOp::Difference,
            VectorOp::Intersection,
            VectorOp::Exclusion,
            VectorOp::Division,
            VectorOp::Cut,
            VectorOp::Combine,
            VectorOp::Fracture,
            VectorOp::Flatten,
        ] {
            let made = done(&mut scene(), &[A, B], op);
            assert!(!made.is_empty(), "{brush} {op:?}");
            assert!(
                made.iter().all(|(s, _)| s.drawn_with.is_some()),
                "still a drawing"
            );
        }
        // With a shape it stops being one the eraser takes whole.
        let mixed = with(scene(), B, |n| shape(n).drawn_with = None);
        let mut mixed = mixed;
        let made = done(&mut mixed, &[A, B], VectorOp::Union);
        assert_eq!(made[0].0.drawn_with, None);
    }
}

// The curves, arcs and spirals of Dibujo and the lines are open: they join
// once their stroke is a shape.
#[test]
fn an_open_stroke_becomes_a_shape_that_joins() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.curve_to((40.0, 120.0), (80.0, -80.0), (120.0, 60.0));
    let ((x, y, w, h), geometry) = pen::to_shape(&path).expect("a shape");
    let mut curve = ShapeNode::new(ShapeGeometry::Path(geometry));
    curve.stroke = Some(ShapeStroke::new(orange(), 12.0));
    let line = LineNode::new(
        LineEnd::new([0.0, 0.0], LineCap::None),
        LineEnd::new([1.0, 1.0], LineCap::None),
        blue(),
        6.0,
    );
    let line = NodeKind::Line(line);
    let (at, box_) = (
        Placement::new(x, y, w, h),
        Placement::new(0.0, 0.0, 120.0, 60.0),
    );
    // Joined as they are: what counts is the stroke that is seen.
    let mut joined = history(vec![
        (A, at, NodeKind::Shape(curve.clone())),
        (B, box_, line.clone()),
    ]);
    let one = done(&mut joined, &[A, B], VectorOp::Union);
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].0.fill, Some(orange()));
    assert!(one[0].0.stroke.is_none() && is_closed(&one[0].1));
    let mut flat = history(vec![
        (A, at, NodeKind::Shape(curve.clone())),
        (B, box_, line.clone()),
    ]);
    let flat = done(&mut flat, &[A, B], VectorOp::Fracture);
    assert!(flat.len() > 2, "the line parts the curve in pieces");
    assert!(flat.iter().any(|(s, _)| s.fill == Some(orange())));
    // With a fill besides, what to take is for the person to say.
    let mut filled = curve.clone();
    filled.fill = Some(blue());
    let filled = history(vec![
        (A, at, NodeKind::Shape(filled)),
        (B, box_, line.clone()),
    ]);
    assert_eq!(why(&filled, &[A, B], VectorOp::Union), Reason::Open);
    let mut scene = history(vec![(A, at, NodeKind::Shape(curve)), (B, box_, line)]);
    let made = done(&mut scene, &[A, B], VectorOp::Outline);
    assert_eq!(made.len(), 2);
    assert_eq!(made[0].0.fill, Some(orange()));
    assert!(made.iter().all(|(s, p)| s.stroke.is_none() && is_closed(p)));
    let wanted = path.perimeter(1e-6) * 12.0;
    assert!((made[0].1.area().abs() - wanted).abs() < wanted * 0.01);
    let ids = scene.document().page(PAGE).expect("a page").roots.clone();
    assert_eq!(done(&mut scene, &ids, VectorOp::Union).len(), 1);
}

#[test]
fn a_shape_with_fill_and_outline_parts_in_two() {
    let mut scene = with(two(), A, |n| {
        shape(n).stroke = Some(ShapeStroke::new(orange(), 10.0));
    });
    let made = done(&mut scene, &[A], VectorOp::Outline);
    assert_eq!(made.len(), 3);
    assert_eq!(areas(&made)[0], (Some(blue()), 10_000));
    assert_eq!(areas(&made)[1], (Some(orange()), 4_000));
}
