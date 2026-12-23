//! Spec 169: the vector operations on areas and outlines, on the shapes of
//! its acceptance cases. A is blue, 0..100; B is orange, 50..150, on top.
#![allow(clippy::unwrap_used)]

use gafira_pathops::vector::{components, cut, divide, flatten, fold, fracture, subpaths};
use gafira_pathops::{BezPath, BooleanOp, FillRule, Path, Point};
use kurbo::{Affine, Circle, Rect, Shape};

fn path(bez: BezPath) -> Path {
    Path::new(bez, FillRule::NonZero).close_subpaths()
}

fn open(points: &[(f64, f64)]) -> Path {
    let mut bez = BezPath::new();
    bez.move_to(points[0]);
    for p in &points[1..] {
        bez.line_to(*p);
    }
    Path::new(bez, FillRule::NonZero)
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Path {
    path(Rect::new(x0, y0, x1, y1).to_path(0.1))
}

fn circle(x: f64, y: f64, r: f64) -> BezPath {
    Circle::new((x, y), r).to_path(1e-4)
}

fn a() -> Path {
    rect(0.0, 0.0, 100.0, 100.0)
}

fn b() -> Path {
    rect(50.0, 0.0, 150.0, 100.0)
}

fn area(path: &Path) -> f64 {
    path.as_bez_path().area().abs()
}

fn close(value: f64, wanted: f64) {
    assert!((value - wanted).abs() < 0.01, "{value} is not {wanted}");
}

fn covers(path: &Path, x: f64, y: f64) -> bool {
    path.as_bez_path().winding(Point::new(x, y)) != 0
}

/// A ring and a dot beside it.
fn ring_and_dot() -> BezPath {
    let mut all = circle(100.0, 100.0, 80.0);
    all.close_path();
    let mut hole = circle(100.0, 100.0, 40.0);
    hole.close_path();
    all.extend(hole.reverse_subpaths());
    all.extend(circle(300.0, 100.0, 20.0));
    all.close_path();
    all
}

#[test]
fn v01_union_has_no_line_inside() {
    let made = fold(&[a(), b()], BooleanOp::Union).unwrap();
    close(area(&made), 15_000.0);
    assert_eq!(made.subpath_count(), 1);
    for el in made.as_bez_path().elements() {
        if let Some(p) = el.end_point() {
            assert!(p.x < 1e-6 || p.x > 150.0 - 1e-6 || p.y < 1e-6 || p.y > 100.0 - 1e-6);
        }
    }
}

#[test]
fn v02_v03_v04_the_areas_of_the_others() {
    close(
        area(&fold(&[a(), b()], BooleanOp::Difference).unwrap()),
        5_000.0,
    );
    let other = fold(&[b(), a()], BooleanOp::Difference).unwrap();
    assert!(covers(&other, 125.0, 50.0) && !covers(&other, 75.0, 50.0));
    let common = fold(&[a(), b()], BooleanOp::Intersection).unwrap();
    close(area(&common), 5_000.0);
    assert!(covers(&common, 75.0, 50.0));
    let odd = fold(&[a(), b()], BooleanOp::Xor).unwrap();
    close(area(&odd), 10_000.0);
    assert_eq!(components(&odd).unwrap().len(), 2);
    assert!(!covers(&odd, 75.0, 50.0));
}

#[test]
fn v05_division_keeps_only_the_base() {
    let made = divide(&a(), &b()).unwrap();
    assert_eq!(made.len(), 2);
    for piece in &made {
        close(area(piece), 5_000.0);
        assert!(piece.as_bez_path().bounding_box().x1 < 100.0 + 1e-6);
    }
}

#[test]
fn v05_an_open_line_divides_only_when_it_goes_through() {
    let round = path(circle(0.0, 0.0, 50.0));
    let halves = divide(&round, &open(&[(-80.0, 0.0), (80.0, 0.0)])).unwrap();
    assert_eq!(halves.len(), 2);
    close(area(&halves[0]) + area(&halves[1]), area(&round));
    close(area(&halves[0]), area(&halves[1]));
    // Two lines that cross make four; one that ends inside, one.
    let mut cross = open(&[(-80.0, 0.0), (80.0, 0.0)]).as_bez_path().clone();
    cross.extend(open(&[(0.0, -80.0), (0.0, 80.0)]).as_bez_path().iter());
    let four = divide(&round, &Path::new(cross, FillRule::NonZero)).unwrap();
    assert_eq!(four.len(), 4);
    let one = divide(&round, &open(&[(-80.0, 0.0), (10.0, 0.0)])).unwrap();
    assert_eq!(one.len(), 1);
    // A line whose ends sit on the edge, as the magnet leaves them.
    let edge = divide(&a(), &open(&[(0.0, 50.0), (100.0, 50.0)])).unwrap();
    assert_eq!(edge.len(), 2);
}

#[test]
fn v05_a_ring_cut_across_keeps_its_hole() {
    let mut ring = circle(0.0, 0.0, 80.0);
    ring.close_path();
    let mut hole = circle(0.0, 0.0, 40.0);
    hole.close_path();
    ring.extend(hole.reverse_subpaths());
    let ring = path(ring);
    let halves = divide(&ring, &open(&[(-100.0, 0.0), (100.0, 0.0)])).unwrap();
    assert_eq!(halves.len(), 2);
    close(area(&halves[0]) + area(&halves[1]), area(&ring));
    // Beside the hole, the piece that has it keeps it.
    let sides = divide(&ring, &open(&[(-100.0, 60.0), (100.0, 60.0)])).unwrap();
    assert_eq!(sides.len(), 2);
    assert!(sides.iter().all(|p| !covers(p, 0.0, 0.0)));
    close(area(&sides[0]) + area(&sides[1]), area(&ring));
}

#[test]
fn v06_fracture_makes_every_region_once() {
    let made = fracture(&[a(), b()]).unwrap();
    assert_eq!(made.len(), 3);
    assert!(
        made.iter()
            .all(|(_, piece)| (area(piece) - 5_000.0).abs() < 0.01)
    );
    let of = |x: f64| made.iter().find(|(_, p)| covers(p, x, 50.0)).unwrap().0;
    assert_eq!([of(25.0), of(75.0), of(125.0)], [0, 1, 1]);
    // Three circles that overlap in pairs and all together: seven.
    let three = [(0.0, 0.0), (40.0, 0.0), (20.0, 35.0)].map(|(x, y)| path(circle(x, y, 40.0)));
    assert_eq!(fracture(&three).unwrap().len(), 7);
}

#[test]
fn v07_flatten_leaves_what_shows() {
    let made = flatten(&[a(), b()]).unwrap();
    close(area(&made[0]), 5_000.0);
    assert_eq!(made[1], b(), "the one on top as it was");
    let hidden = flatten(&[rect(10.0, 10.0, 20.0, 20.0), a()]).unwrap();
    assert!(hidden[0].is_empty());
}

#[test]
fn v09_a_line_cuts_a_circle_into_two_open_arcs() {
    let round = path(circle(0.0, 0.0, 50.0));
    let arcs = cut(&round, &open(&[(-80.0, 10.0), (80.0, 10.0)])).unwrap();
    assert_eq!(arcs.len(), 2);
    let whole = round.as_bez_path().perimeter(1e-6);
    close(arcs.iter().map(|arc| arc.perimeter(1e-6)).sum(), whole);
    for arc in &arcs {
        assert!(!arc.elements().contains(&kurbo::PathEl::ClosePath));
    }
    // Two circles, curve against curve.
    let arcs = cut(&round, &path(circle(60.0, 0.0, 50.0))).unwrap();
    assert_eq!(arcs.len(), 2);
    close(arcs.iter().map(|arc| arc.perimeter(1e-6)).sum(), whole);
    // The two rectangles of the cases, whose sides run together.
    assert_eq!(cut(&a(), &b()).unwrap().len(), 2);
}

#[test]
fn v14_a_touch_is_not_a_cut() {
    let round = path(circle(0.0, 0.0, 50.0));
    assert!(
        cut(&round, &open(&[(-80.0, 50.0), (80.0, 50.0)]))
            .unwrap()
            .is_empty()
    );
    assert!(
        cut(&round, &path(circle(100.0, 0.0, 50.0)))
            .unwrap()
            .is_empty()
    );
    assert!(
        cut(&round, &open(&[(70.0, 0.0), (80.0, 0.0)]))
            .unwrap()
            .is_empty()
    );
    // The corner of a square that only reaches the edge.
    let corner = path({
        let mut bez = BezPath::new();
        bez.move_to((100.0, 50.0));
        bez.line_to((150.0, 0.0));
        bez.line_to((150.0, 100.0));
        bez
    });
    assert!(cut(&a(), &corner).unwrap().is_empty());
    let touching = fold(
        &[a(), rect(100.0, 0.0, 200.0, 100.0)],
        BooleanOp::Intersection,
    )
    .unwrap();
    assert!(touching.is_empty(), "no slivers where two sides meet");
}

#[test]
fn v10_v11_apart_by_outline_or_by_part() {
    let all = path(ring_and_dot());
    assert_eq!(subpaths(all.as_bez_path()).len(), 3);
    let parts = components(&all).unwrap();
    assert_eq!(parts.len(), 2);
    let ring = parts.iter().find(|p| covers(p, 40.0, 100.0)).unwrap();
    assert!(!covers(ring, 100.0, 100.0), "the ring keeps its hole");
    // An island in the hole is a part of its own, whatever the order.
    let mut island = circle(100.0, 100.0, 10.0);
    island.close_path();
    island.extend(ring_and_dot());
    assert_eq!(components(&path(island)).unwrap().len(), 3);
}

#[test]
fn v12_two_apart_stay_apart_in_one() {
    let made = fold(&[a(), rect(200.0, 0.0, 300.0, 100.0)], BooleanOp::Union).unwrap();
    assert_eq!(made.subpath_count(), 2);
    close(area(&made), 20_000.0);
}

#[test]
fn v13_exclusion_counts_every_shape() {
    let three = fold(&[a(), a(), a()], BooleanOp::Xor).unwrap();
    close(area(&three), 10_000.0);
    assert!(fold(&[a(), a()], BooleanOp::Xor).unwrap().is_empty());
}

#[test]
fn v15_turned_and_mirrored_curves_keep_their_holes() {
    let to = Affine::translate((300.0, 80.0))
        * Affine::rotate(0.7)
        * Affine::scale_non_uniform(-1.4, 0.6);
    let made = path(to * ring_and_dot());
    let whole = fold(
        &[made.clone(), path(to * circle(100.0, 20.0, 30.0))],
        BooleanOp::Union,
    )
    .unwrap();
    let centre = to * Point::new(100.0, 100.0);
    assert!(!covers(&whole, centre.x, centre.y));
    assert_eq!(components(&made).unwrap().len(), 2);
}

#[test]
fn curves_that_are_not_cut_keep_few_points() {
    let made = fold(
        &[path(circle(0.0, 0.0, 50.0)), path(circle(60.0, 0.0, 50.0))],
        BooleanOp::Union,
    );
    let made = made.unwrap();
    let points = made.as_bez_path().elements().len();
    assert!(points <= 20, "{points} orders for two circles");
}

#[test]
fn a_hand_stroke_that_loops_is_one_piece_until_it_is_cut() {
    // The outline of a brush that draws an «α»: down one side and back up
    // the other, over itself where the hand crossed.
    let hand = |t: f64| Point::new(100.0 * (2.0 * t).cos(), 60.0 * (3.0 * t).sin());
    let side = |k: i32, off: f64| {
        let t = 0.2 + f64::from(k) * 0.02;
        let along = hand(t + 1e-3) - hand(t);
        hand(t) + kurbo::Vec2::new(-along.y, along.x) / along.hypot() * off
    };
    let mut bez = BezPath::new();
    bez.move_to(side(0, 5.0));
    (1..120).for_each(|k| bez.line_to(side(k, 5.0)));
    (0..120).rev().for_each(|k| bez.line_to(side(k, -5.0)));
    let loop_ = path(bez);
    let beside = divide(&loop_, &open(&[(-20.0, 200.0), (200.0, 200.0)])).unwrap();
    assert_eq!(beside.len(), 1, "its own crossing is not a cut");
    let cut = divide(&loop_, &open(&[(-200.0, 0.0), (200.0, 0.0)])).unwrap();
    assert!(cut.len() > 1, "{}", cut.len());
    let whole = fold(&[loop_.clone(), loop_], BooleanOp::Union).unwrap();
    close(cut.iter().map(area).sum(), area(&whole));
}

#[test]
fn long_strokes_work_with_many_crossings() {
    let wave = |y: f64| {
        let mut bez = BezPath::new();
        let top = (0..1500).map(|k| (f64::from(k), y + 20.0 * (f64::from(k) / 9.0).sin()));
        let low = (0..1500)
            .rev()
            .map(|k| (f64::from(k), y + 12.0 + 20.0 * (f64::from(k) / 9.0).sin()));
        for (i, p) in top.chain(low).enumerate() {
            if i == 0 {
                bez.move_to(p)
            } else {
                bez.line_to(p)
            }
        }
        path(bez)
    };
    assert!(
        !fold(&[wave(0.0), wave(15.0)], BooleanOp::Union)
            .unwrap()
            .is_empty()
    );
    divide(&wave(0.0), &open(&[(0.0, 5.0), (1500.0, 5.0)])).unwrap();
    cut(&wave(0.0), &wave(15.0)).unwrap();
}
