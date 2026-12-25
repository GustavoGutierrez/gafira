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
            let source = Source::of(page, *id, VectorOp::Union).expect("a shape");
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
    let was = Source::of(&page, A, VectorOp::Union).expect("a shape");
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

// Spec 170: letters as shapes.

fn letters(words: &str) -> TextNode {
    let style = gafira_doc::SpanStyle {
        font: "Inter".to_owned(),
        size: 60.0,
        color: blue(),
        bold: false,
        italic: false,
        gradient: None,
    };
    TextNode::plain(words, &style)
}

fn written(text: TextNode) -> History {
    let mut at = Placement::new(40.0, 50.0, 500.0, 90.0);
    at.rotation_deg = 30.0;
    history(vec![(A, at, NodeKind::Text(text))])
}

/// Converts A, checks that it is one step, and gives the page after it with
/// what is selected.
fn converted(history: &mut History) -> (Arc<Page>, NodeId) {
    let before = history.document().clone();
    let page = before.page(PAGE).expect("a page");
    let plan = plan(page, &[A], VectorOp::Letters).expect("a plan");
    let (command, chosen) = plan.command(page, before.next_id()).expect("a command");
    history.execute(command, Duration::ZERO).expect("it runs");
    let after = history.document().clone();
    assert_eq!(after.validate(), Ok(()));
    history.undo().expect("an undo");
    assert_eq!(**history.document(), *before, "one undo step");
    history.redo().expect("a redo");
    assert_eq!(chosen.len(), 1);
    (after.pages()[0].clone(), chosen[0])
}

/// The letters of `text` as the export draws them on the page.
fn drawn(text: &TextNode, at: &Placement) -> BezPath {
    let (path, _, _) =
        gafira_render::text_outline(text, (at.w, at.h), crate::canvas::text_fonts()).expect("ink");
    at.to_transform() * path
}

/// Whether both cover the same points.
fn same_ink(was: &BezPath, now: &BezPath, side: i32) {
    let bounds = was.bounding_box().inflate(1.0, 1.0);
    for i in 0..side {
        for j in 0..side {
            let p = Point::new(
                bounds.x0 + bounds.width() * f64::from(i) / f64::from(side - 1),
                bounds.y0 + bounds.height() * f64::from(j) / f64::from(side - 1),
            );
            // Not on the very edge, where either answer is right.
            let near = [(0.05, 0.0), (-0.05, 0.0), (0.0, 0.05), (0.0, -0.05)]
                .iter()
                .any(|d| (was.winding(p + *d) != 0) != (was.winding(p) != 0));
            if !near {
                assert_eq!(was.winding(p) != 0, now.winding(p) != 0, "{p:?}");
            }
        }
    }
}

fn shapes_of(page: &Page, id: NodeId) -> Vec<Source> {
    let node = page.node(id).expect("a node");
    let ids = if node.children.is_empty() {
        vec![id]
    } else {
        node.children.clone()
    };
    ids.iter()
        .map(|id| Source::of(page, *id, VectorOp::Union).expect("a shape"))
        .collect()
}

#[test]
fn s170_02_and_05_the_letters_stay_where_they_were_with_their_holes() {
    let text = letters("Boda");
    let mut history = written(text.clone());
    history = with(history, A, |node| node.base.opacity = 0.5);
    let at = history.document().pages()[0]
        .node(A)
        .unwrap()
        .base
        .placement;
    let was = drawn(&text, &at);
    let (page, id) = converted(&mut history);
    assert!(page.node(A).is_none());
    let node = page.node(id).unwrap();
    assert_eq!(node.base.name.as_deref(), Some("Boda"));
    assert_eq!(node.base.opacity, 0.5);
    assert_eq!(node.base.placement.rotation_deg, 30.0);
    let [made] = shapes_of(&page, id).try_into().expect("one shape");
    assert_eq!(made.shape.fill, Some(blue()));
    same_ink(&was, &made.path, 90);
}

#[test]
fn s170_03_and_06_colours_apart_and_the_theme_goes_on() {
    let mut text = letters("Dos tonos");
    text.content.restyle(4..9, &|s| s.color = orange());
    let mut history = written(text);
    let link = gafira_doc::ColorLink {
        slot: gafira_doc::PaintSlot::Text,
        role: gafira_doc::ColorRole::Accent1,
        at: blue(),
    };
    history = with(history, A, |node| node.base.theme.colors = vec![link]);
    let (page, id) = converted(&mut history);
    assert!(group::is_group(&page, id));
    let made = shapes_of(&page, id);
    let fills: Vec<_> = made.iter().map(|s| s.shape.fill).collect();
    assert_eq!(fills, [Some(blue()), Some(orange())]);
    let links = &made[0].node.base.theme.colors;
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].slot, gafira_doc::PaintSlot::Fill);
    assert_eq!(links[0].slot.color(&made[0].node), Some(blue()));
    assert!(made[1].node.base.theme.is_empty());
}

#[test]
fn s170_02_a_gradient_paints_every_point_the_same() {
    let mut text = letters("Hola");
    text.gradient = Some(crate::colors::gradient(0x0018_243b, 0x00ff_6b57, 0.0));
    let mut history = written(text);
    let (page, id) = converted(&mut history);
    let [made] = shapes_of(&page, id).try_into().expect("one shape");
    let at = made.placement;
    let Some(GradientKind::Axis { from, to }) = made.shape.gradient.map(|g| g.kind) else {
        panic!("an axis")
    };
    // As long as the box of the text was, not as the letters.
    let long = ((to[0] - from[0]) * at.w).hypot((to[1] - from[1]) * at.h);
    assert!((long - 500.0).abs() < 1e-6, "{long}");
}

#[test]
fn s170_04_the_effects_are_shapes_or_a_shadow() {
    use gafira_doc::{FinishShadowKind, TextEffect, TextEffectKind as K};
    let of = |kind: K| {
        let mut text = letters("Hola");
        text.effects = vec![TextEffect::new(kind)];
        let mut history = written(text);
        let (page, id) = converted(&mut history);
        shapes_of(&page, id)
    };
    for (kind, count, shadow) in [
        (K::Drop, 1, Some(FinishShadowKind::Soft)),
        (K::Glow, 1, Some(FinishShadowKind::Glow)),
        (K::Neon, 1, Some(FinishShadowKind::Glow)),
        (K::Echo, 4, None),
        (K::Outline, 2, None),
        (K::Background, 2, None),
        (K::Offset, 2, None),
        (K::Hollow, 1, None),
        (K::Glitch, 3, None),
    ] {
        let made = of(kind);
        assert_eq!(made.len(), count, "{kind:?}");
        let has: Vec<_> = made
            .iter()
            .filter_map(|s| s.node.base.finish.shadow.as_ref().map(|s| s.kind))
            .collect();
        assert_eq!(has, shadow.into_iter().collect::<Vec<_>>(), "{kind:?}");
    }
}

#[test]
fn s170_07_a_connector_stays_on_the_letters() {
    let mut line = LineNode::new(
        LineEnd::new([0.0, 0.0], LineCap::None),
        LineEnd::new([1.0, 1.0], LineCap::None),
        orange(),
        4.0,
    );
    line.end.attached = Some(gafira_doc::Attachment::anchor(A, gafira_doc::Anchor::Left));
    let at = Placement::new(40.0, 50.0, 300.0, 90.0);
    let mut history = history(vec![
        (A, at, NodeKind::Text(letters("Hola"))),
        (
            B,
            Placement::new(0.0, 0.0, 30.0, 30.0),
            NodeKind::Line(line),
        ),
    ]);
    let (page, id) = converted(&mut history);
    let NodeKind::Line(line) = &page.node(B).expect("the line").kind else {
        panic!("a line")
    };
    assert_eq!(line.end.attached.map(|a| a.node), Some(id));
}

#[test]
fn s170_08_a_long_text_is_a_group_of_whole_letters() {
    let words = "Sobre gustos no hay nada escrito. ".repeat(40);
    let mut text = letters(&words);
    text.content.restyle(0..words.len(), &|s| s.size = 12.0);
    let mut history = written(text.clone());
    let at = history.document().pages()[0]
        .node(A)
        .unwrap()
        .base
        .placement;
    let was = drawn(&text, &at);
    let (page, id) = converted(&mut history);
    let made = shapes_of(&page, id);
    assert!(made.len() > 1);
    let mut now = BezPath::new();
    for part in &made {
        now.extend(part.path.elements().iter().copied());
    }
    same_ink(&was, &now, 24);
}

#[test]
fn s170_10_what_cannot_be_converted_says_why() {
    let empty = written(letters("  "));
    assert_eq!(why(&empty, &[A], VectorOp::Letters), Reason::NoWords);
    let locked = with(written(letters("Hola")), A, |n| n.base.locked = true);
    assert_eq!(why(&locked, &[A], VectorOp::Letters), Reason::Locked);
    assert_eq!(why(&two(), &[A, B], VectorOp::Letters), Reason::NeedsText);
}

#[test]
fn s170_11_the_letters_split_and_join() {
    let mut history = written(letters("Boda"));
    let (page, id) = converted(&mut history);
    let split = plan(&page, &[id], VectorOp::Split).expect("a plan");
    assert_eq!(split.outlines().len(), 4);
}

// Beside a text, a shape is left alone.
#[test]
fn s170_only_the_texts_of_the_selection_change() {
    let mut nodes = history(vec![
        (
            A,
            Placement::new(0.0, 0.0, 300.0, 90.0),
            NodeKind::Text(letters("Hola")),
        ),
        (
            B,
            Placement::new(50.0, 0.0, 100.0, 100.0),
            NodeKind::Shape(rect(orange())),
        ),
    ]);
    let before = nodes.document().clone();
    let page = &before.pages()[0];
    let (command, chosen) = plan(page, &[B, A], VectorOp::Letters)
        .expect("a plan")
        .command(page, before.next_id())
        .expect("a command");
    nodes.execute(command, Duration::ZERO).expect("it runs");
    let after = nodes.document().pages()[0].clone();
    assert_eq!(after.roots, [chosen[0], B]);
    assert_eq!(after.node(B), page.node(B));
}

/// A curve drawn from the right to the left, or an ellipse with a fill.
fn drawn_curve() -> ShapeNode {
    let path = gafira_doc::ShapePath::new(vec![
        gafira_doc::PathCommand::MoveTo([1.0, 1.0]),
        gafira_doc::PathCommand::QuadTo([0.5, -1.0], [0.0, 1.0]),
    ]);
    let mut shape = ShapeNode::new(ShapeGeometry::Path(path));
    shape.stroke = Some(ShapeStroke::new(orange(), 4.0));
    shape
}

fn style() -> gafira_doc::SpanStyle {
    letters("a").content.first_style().expect("a style").clone()
}

fn run(history: &mut History, command: Box<dyn Command>) -> Arc<Page> {
    history.execute(command, Duration::ZERO).expect("done");
    Arc::clone(&history.document().pages()[0])
}

fn attached(history: &mut History, nodes: &[NodeId]) -> (Arc<Page>, NodeId, bool) {
    let document = history.document().clone();
    let page = &document.pages()[0];
    assert!(on_path::can_attach(page, nodes));
    let words = ("Texto en curva", &style());
    let (command, id, new) =
        on_path::attach(page, nodes, document.next_id(), words).expect("attached");
    (run(history, command), id, new)
}

fn text_at(page: &Page, id: NodeId) -> (Placement, TextNode) {
    let node = page.node(id).expect("the text");
    let NodeKind::Text(text) = &node.kind else {
        panic!("a text")
    };
    (node.base.placement, text.clone())
}

/// The path of a text on the page, and its letters.
fn path_and_ink(at: &Placement, text: &TextNode) -> (BezPath, BezPath) {
    let follows = text.path.as_deref().expect("a path");
    let to_page: Affine = at.to_transform();
    let (ink, ..) = gafira_render::text_outline(text, (at.w, at.h), crate::canvas::text_fonts())
        .expect("letters");
    (to_page * pen::local_path(&follows.path, at), to_page * ink)
}

#[test]
fn s171_03_and_04_a_drawn_line_becomes_the_path() {
    let at = Placement::new(100.0, 200.0, 400.0, 100.0);
    let mut history = history(vec![(A, at, NodeKind::Shape(drawn_curve()))]);
    let (page, id, new) = attached(&mut history, &[A]);
    assert!(new && page.node(A).is_none());
    let (box_, text) = text_at(&page, id);
    let follows = text.path.as_deref().expect("a path");
    assert_eq!(follows.line.map(|l| l.color), Some(orange()));
    assert!(follows.shown().is_none());
    let (path, ink) = path_and_ink(&box_, &text);
    // Where it was, and run from the left.
    let around = path.bounding_box();
    assert!((around.x0 - 100.0).abs() < 0.1 && (around.x1 - 500.0).abs() < 0.1);
    let start = path
        .segments()
        .next()
        .map(|s| kurbo::ParamCurve::eval(&s, 0.0));
    assert!(start.expect("a start").distance(Point::new(100.0, 300.0)) < 0.1);
    // The box takes both in.
    let whole = kurbo::Rect::new(box_.x, box_.y, box_.x + box_.w, box_.y + box_.h);
    let both = around.union(ink.bounding_box());
    for (a, b) in [
        (whole.x0, both.x0),
        (whole.y0, both.y0),
        (whole.x1, both.x1),
        (whole.y1, both.y1),
    ] {
        assert!((a - b).abs() < 1.0, "{whole:?} {both:?}");
    }
    assert!(on_path::fitted(&text, &box_).is_none(), "it fits already");
}

#[test]
fn s171_03_a_filled_shape_stays_with_the_text_round_its_top() {
    let mut shape = rect(blue());
    shape.geometry = ShapeGeometry::Ellipse;
    let at = Placement::new(200.0, 200.0, 200.0, 200.0);
    let mut history = history(vec![(A, at, NodeKind::Shape(shape))]);
    let (page, id, _) = attached(&mut history, &[A]);
    assert_eq!(page.roots, [A, id], "over the shape");
    let (box_, text) = text_at(&page, id);
    let ink = path_and_ink(&box_, &text).1.bounding_box();
    assert!((ink.center().x - 300.0).abs() < 6.0, "{ink:?}");
    assert!(ink.y0 < 195.0 && ink.y1 < 320.0, "{ink:?}");
    assert!(text.path.expect("a path").line.is_none());
}

#[test]
fn s171_02_a_text_goes_to_the_line_as_it_is() {
    let mut text = letters("Mi título");
    text.effects = vec![gafira_doc::TextEffect::new(
        gafira_doc::TextEffectKind::Drop,
    )];
    text.curve = 30.0;
    text.letter_spacing = 50.0;
    let mut history = history(vec![
        (
            A,
            Placement::new(20.0, 20.0, 300.0, 90.0),
            NodeKind::Text(text.clone()),
        ),
        (
            B,
            Placement::new(100.0, 300.0, 400.0, 100.0),
            NodeKind::Shape(drawn_curve()),
        ),
    ]);
    let (page, id, new) = attached(&mut history, &[B, A]);
    assert_eq!((id, new), (A, false));
    assert!(page.node(B).is_none());
    let (_, made) = text_at(&page, A);
    assert_eq!(made.content, text.content);
    assert_eq!(made.effects, text.effects);
    assert_eq!((made.letter_spacing, made.curve), (50.0, 0.0));
}

#[test]
fn s171_08_fitting_the_box_moves_nothing_on_a_turned_text() {
    let at = Placement::new(100.0, 200.0, 400.0, 100.0);
    let mut history = history(vec![(A, at, NodeKind::Shape(drawn_curve()))]);
    let (page, id, _) = attached(&mut history, &[A]);
    let (mut box_, mut text) = text_at(&page, id);
    box_.rotation_deg = 40.0;
    text.content =
        gafira_doc::RichText::plain("Un texto mucho más largo que el trazo que sigue", &style());
    let was = path_and_ink(&box_, &text);
    let (now, follows) = on_path::fitted(&text, &box_).expect("a larger box");
    text.path = Some(Box::new(follows));
    let is = path_and_ink(&now, &text);
    assert_eq!(now.rotation_deg, 40.0);
    for (a, b) in [(&was.0, &is.0), (&was.1, &is.1)] {
        let (a, b) = (a.bounding_box(), b.bounding_box());
        for (a, b) in [(a.x0, b.x0), (a.y0, b.y0), (a.x1, b.x1), (a.y1, b.y1)] {
            assert!((a - b).abs() < 0.05, "{a} {b}");
        }
    }
}

#[test]
fn s171_10_off_the_path_it_is_straight_and_the_line_is_back() {
    let at = Placement::new(100.0, 200.0, 400.0, 100.0);
    let mut history = history(vec![(A, at, NodeKind::Shape(drawn_curve()))]);
    let (page, id, _) = attached(&mut history, &[A]);
    let command = on_path::detach(&page, page.node(id).unwrap()).expect("detached");
    let page = run(&mut history, command);
    let (_, text) = text_at(&page, id);
    assert!(text.path.is_none());
    assert_eq!(page.roots.len(), 2);
    let line = page.node(page.roots[0]).expect("the line");
    let NodeKind::Shape(shape) = &line.kind else {
        panic!("a shape")
    };
    assert_eq!(shape.stroke.map(|s| s.color), Some(orange()));
    let p = line.base.placement;
    assert!(
        (p.x - 100.0).abs() < 0.5 && (p.w - 400.0).abs() < 0.5,
        "{p:?}"
    );
}

#[test]
fn s171_11_and_13_its_letters_become_shapes_in_place() {
    let at = Placement::new(100.0, 200.0, 400.0, 100.0);
    let mut history = history(vec![(A, at, NodeKind::Shape(drawn_curve()))]);
    let (page, id, _) = attached(&mut history, &[A]);
    let (box_, text) = text_at(&page, id);
    let ink = path_and_ink(&box_, &text).1.bounding_box();
    let document = history.document().clone();
    let out = on_path::as_shapes(&document).expect("shapes");
    let page = &out.pages()[0];
    assert!(
        page.nodes
            .values()
            .all(|n| !matches!(n.kind, NodeKind::Text(_)))
    );
    let p = page
        .node(page.roots[0])
        .expect("the letters")
        .base
        .placement;
    assert!((p.x - ink.x0).abs() < 0.5 && (p.y - ink.y0).abs() < 0.5);
    assert!((p.w - ink.width()).abs() < 0.5 && (p.h - ink.height()).abs() < 0.5);
    assert!(on_path::as_shapes(&out).is_none(), "nothing left to do");
}

#[test]
fn s171_01_only_one_line_or_shape_takes_a_text() {
    let at = Placement::new(0.0, 0.0, 100.0, 100.0);
    let history = history(vec![
        (A, at, NodeKind::Text(letters("Hola"))),
        (B, at, NodeKind::Shape(rect(blue()))),
        (NodeId::new(12), at, NodeKind::Shape(rect(blue()))),
    ]);
    let page = &history.document().pages()[0];
    let can = |nodes: &[u64]| {
        let nodes: Vec<NodeId> = nodes.iter().map(|n| NodeId::new(*n)).collect();
        on_path::can_attach(page, &nodes)
    };
    assert!(can(&[11]) && can(&[10, 11]) && can(&[11, 10]));
    assert!(!can(&[10]) && !can(&[11, 12]) && !can(&[]) && !can(&[10, 11, 12]));
}
