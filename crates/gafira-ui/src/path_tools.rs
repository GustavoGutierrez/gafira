//! The geometry of the drawing tools of Formas (spec 142): the arc of
//! «Arco» through three points and the spiral of «Espiral», as paths in
//! page px.

use kurbo::{BezPath, Point, Vec2};
use std::f64::consts::TAU;

/// The fewest and most turns of «Espiral» (S142-05).
pub(crate) const TURNS: std::ops::RangeInclusive<u32> = 1..=10;

/// The arc of the circle through `start`, `end` and `through`, from `start`
/// to `end` the way that passes `through` (S142-04). Three points on one
/// line (or two of them at one place) give the line from `start` to `end`.
pub(crate) fn arc_through(start: Point, end: Point, through: Point) -> BezPath {
    let mut path = BezPath::new();
    path.move_to(start);
    let (ab, ac) = (end - start, through - start);
    let cross = ab.cross(ac);
    // Nearly in line: less than a hundredth of a px of bow per px.
    if cross.abs() <= 1e-2 * ab.hypot().max(ac.hypot()).max(1e-9) {
        path.line_to(end);
        return path;
    }
    // The centre: where the perpendicular bisectors meet.
    let d = 2.0 * cross;
    let (b2, c2) = (ab.hypot2(), ac.hypot2());
    let centre = start + Vec2::new((ac.y * b2 - ab.y * c2) / d, (ab.x * c2 - ac.x * b2) / d);
    let radius = (start - centre).hypot();
    let angle = |p: Point| (p - centre).atan2();
    let around = |from: f64, to: f64| (to - from).rem_euclid(TAU);
    let (a0, a1, a2) = (angle(start), angle(end), angle(through));
    // Turning by increasing angle from the start, the end comes after the
    // point it passes, or the arc goes the other way.
    let forward = around(a0, a1);
    let sweep = if around(a0, a2) < forward {
        forward
    } else {
        forward - TAU
    };
    let arc = kurbo::Arc::new(centre, Vec2::new(radius, radius), a0, sweep, 0.0);
    arc.to_cubic_beziers(0.05, |p1, p2, p3| path.curve_to(p1, p2, p3));
    // Closes exactly on the end the person clicked.
    if let Some(kurbo::PathEl::CurveTo(_, _, last)) = path.elements_mut().last_mut() {
        *last = end;
    }
    path
}

/// The Archimedean spiral of `turns` (kept to [`TURNS`]) about `centre`,
/// from the centre out to `end`, where it ends (S142-05).
pub(crate) fn spiral(centre: Point, end: Point, turns: u32) -> BezPath {
    let turns = f64::from(turns.clamp(*TURNS.start(), *TURNS.end()));
    let reach = end - centre;
    let (radius, last) = (reach.hypot(), reach.atan2());
    let steps = (turns * 96.0) as usize;
    let points: Vec<Point> = (0..=steps)
        .map(|k| {
            let t = k as f64 / steps as f64;
            let a = last - TAU * turns * (1.0 - t);
            centre + Vec2::from_angle(a) * (radius * t)
        })
        .collect();
    let tolerance = (radius * 2e-3).max(0.05);
    let mut path = crate::pen_fit::fit_freehand(&points, tolerance).unwrap_or_default();
    if let Some(kurbo::PathEl::CurveTo(_, _, p) | kurbo::PathEl::LineTo(p)) =
        path.elements_mut().last_mut()
    {
        *p = end;
    }
    path
}

/// What «Dibujo inteligente» saw in a stroke (S142-08), in page px.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Recognized {
    /// A straight line from its start to its end.
    Line(Point, Point),
    /// An upright ellipse; a circle has both radii equal.
    Ellipse { centre: Point, rx: f64, ry: f64 },
    /// An upright rectangle.
    Rect(kurbo::Rect),
    /// A closed figure of three or four corners.
    Polygon(Vec<Point>),
}

/// The figure a hand stroke looks like (S142-08): a nearly straight open
/// stroke is a line; a closed one (ending near its start) is an ellipse
/// when it keeps close to the ellipse of its box, or else a triangle or a
/// four-sided figure by its corners, upright rectangles squared. `None`
/// when it is none of them.
pub(crate) fn recognize(points: &[Point]) -> Option<Recognized> {
    let mut clean: Vec<Point> = Vec::with_capacity(points.len());
    for p in points {
        if clean.last().is_none_or(|q: &Point| (*q - *p).hypot() > 0.5) {
            clean.push(*p);
        }
    }
    if clean.len() < 5 {
        return None;
    }
    let bounds = clean
        .iter()
        .fold(kurbo::Rect::from_points(clean[0], clean[0]), |r, p| {
            r.union_pt(*p)
        });
    let diagonal = (bounds.width().powi(2) + bounds.height().powi(2)).sqrt();
    if diagonal < 4.0 {
        return None;
    }
    let (first, last) = (clean[0], clean[clean.len() - 1]);
    if (last - first).hypot() > 0.22 * diagonal {
        // Open: a line when every point keeps near the chord.
        let chord = (last - first).hypot();
        let off = clean
            .iter()
            .map(|p| distance_to_segment(*p, first, last))
            .fold(0.0, f64::max);
        return (off <= (0.05 * chord).max(2.0)).then_some(Recognized::Line(first, last));
    }
    // Closed: an ellipse when the points keep to the one of its box.
    let centre = bounds.center();
    let (rx, ry) = (bounds.width() / 2.0, bounds.height() / 2.0);
    if rx > 1.0 && ry > 1.0 {
        let error = clean
            .iter()
            .map(|p| {
                let (u, v) = ((p.x - centre.x) / rx, (p.y - centre.y) / ry);
                ((u * u + v * v).sqrt() - 1.0).abs()
            })
            .sum::<f64>()
            / clean.len() as f64;
        if error < 0.08 {
            let (rx, ry) = if (rx - ry).abs() <= 0.1 * rx.max(ry) {
                let r = (rx + ry) / 2.0;
                (r, r)
            } else {
                (rx, ry)
            };
            return Some(Recognized::Ellipse { centre, rx, ry });
        }
    }
    let corners = corners_of(&clean, 0.05 * diagonal);
    match corners.len() {
        3 => Some(Recognized::Polygon(corners)),
        4 => {
            let upright = (0..4).all(|k| {
                let d = corners[(k + 1) % 4] - corners[k];
                let lean = d.y.abs().atan2(d.x.abs());
                !(0.21..=std::f64::consts::FRAC_PI_2 - 0.21).contains(&lean)
            });
            if upright {
                let r = corners
                    .iter()
                    .fold(kurbo::Rect::from_points(corners[0], corners[0]), |r, p| {
                        r.union_pt(*p)
                    });
                Some(Recognized::Rect(r))
            } else {
                Some(Recognized::Polygon(corners))
            }
        }
        _ => None,
    }
}

fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let ab = b - a;
    let length = ab.hypot2();
    if length < 1e-12 {
        return (p - a).hypot();
    }
    let t = ((p - a).dot(ab) / length).clamp(0.0, 1.0);
    (p - (a + ab * t)).hypot()
}

/// The points of `points` kept by Ramer–Douglas–Peucker within `epsilon`.
fn simplify(points: &[Point], epsilon: f64, out: &mut Vec<Point>) {
    let (Some(&a), Some(&b)) = (points.first(), points.last()) else {
        return;
    };
    let far = points
        .iter()
        .enumerate()
        .map(|(i, p)| (i, distance_to_segment(*p, a, b)))
        .fold((0, 0.0), |m, x| if x.1 > m.1 { x } else { m });
    if far.1 > epsilon && far.0 > 0 && far.0 < points.len() - 1 {
        simplify(&points[..=far.0], epsilon, out);
        out.pop();
        simplify(&points[far.0..], epsilon, out);
    } else {
        out.push(a);
        out.push(b);
    }
}

/// The corners of a closed stroke: its simplified outline without the
/// points that are nearly straight on or nearly on top of another.
fn corners_of(points: &[Point], epsilon: f64) -> Vec<Point> {
    // Split at the point furthest from the start, which is a corner or on
    // the far side, so each half simplifies as an open line.
    let start = points[0];
    let far = points
        .iter()
        .enumerate()
        .map(|(i, p)| (i, (*p - start).hypot()))
        .fold((0, 0.0), |m, x| if x.1 > m.1 { x } else { m })
        .0;
    let mut out = Vec::new();
    simplify(&points[..=far], epsilon, &mut out);
    out.pop();
    simplify(&points[far..], epsilon, &mut out);
    // The ring of corners, the closing point (at the start) dropped.
    let mut ring: Vec<Point> = Vec::new();
    for p in out {
        if ring
            .last()
            .is_none_or(|q: &Point| (*q - p).hypot() > 2.0 * epsilon)
        {
            ring.push(p);
        }
    }
    while ring.len() > 1 && (ring[0] - ring[ring.len() - 1]).hypot() <= 2.0 * epsilon {
        ring.pop();
    }
    // Drop corners where the outline goes on nearly straight.
    loop {
        let n = ring.len();
        if n < 3 {
            break;
        }
        let straight = (0..n).find(|&k| {
            let (a, p, b) = (ring[(k + n - 1) % n], ring[k], ring[(k + 1) % n]);
            let (u, v) = (p - a, b - p);
            let turn = u.cross(v).abs().atan2(u.dot(v));
            turn < 0.35
        });
        match straight {
            Some(k) => {
                ring.remove(k);
            }
            None => break,
        }
    }
    ring
}

/// The outline of a stroke of «Pincel vectorial» (S142-09) along `points`
/// (page px): `width` wide, like a broad nib held at 45° (thinner where the
/// stroke runs along the nib), tapering to a point at both ends. A closed
/// path to fill; `None` for a stroke of no length.
pub(crate) fn brush_outline(points: &[Point], width: f64) -> Option<BezPath> {
    // The hand's line sampled evenly, then eased so its corners turn
    // round (a broad stroke whose corners stay sharp folds over itself).
    let step = (width / 4.0).max(1.0);
    let mut line: Vec<Point> = Vec::new();
    for &p in points {
        let Some(&from) = line.last() else {
            line.push(p);
            continue;
        };
        let gap = (p - from).hypot();
        if gap < step {
            continue;
        }
        let n = (gap / step).floor() as usize;
        for k in 1..=n {
            line.push(from.lerp(p, k as f64 * step / gap));
        }
    }
    if let (Some(&end), Some(&last)) = (points.last(), line.last())
        && (end - last).hypot() > 1e-9
    {
        line.push(end);
    }
    let reach = ((width * 0.6 / step).round() as usize).clamp(1, 12);
    for _ in 0..3 {
        let before = line.clone();
        let n = before.len();
        for (k, p) in line
            .iter_mut()
            .enumerate()
            .take(n.saturating_sub(1))
            .skip(1)
        {
            let r = reach.min(k).min(n - 1 - k);
            let sum = before[k - r..=k + r]
                .iter()
                .fold(Vec2::ZERO, |acc, q| acc + q.to_vec2());
            *p = (sum / (2 * r + 1) as f64).to_point();
        }
    }
    let length: f64 = line.windows(2).map(|w| (w[1] - w[0]).hypot()).sum();
    if line.len() < 2 || length < 1.0 {
        return None;
    }
    let taper = (2.0 * width).min(length / 2.0);
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let mut along = 0.0;
    for k in 0..line.len() {
        if k > 0 {
            along += (line[k] - line[k - 1]).hypot();
        }
        let (a, b) = (line[k.saturating_sub(1)], line[(k + 1).min(line.len() - 1)]);
        let tangent = b - a;
        if tangent.hypot() < 1e-9 {
            continue;
        }
        let angle = tangent.atan2();
        let nib = 0.65 + 0.35 * (angle - std::f64::consts::FRAC_PI_4).sin().abs();
        let ends = (along.min(length - along) / taper).clamp(0.0, 1.0).sqrt();
        let half = width * nib * ends / 2.0;
        let normal = tangent.normalize().turn_90();
        left.push(line[k] + normal * half);
        right.push(line[k] - normal * half);
    }
    right.reverse();
    let side = |points: &[Point]| crate::pen_fit::fit_freehand(points, 0.25);
    let (Some(one), Some(other)) = (side(&left), side(&right)) else {
        return None;
    };
    let mut out = one;
    for el in other.elements().iter().skip(1) {
        out.push(*el);
    }
    // The tip at the start joins the right side back to the left.
    if let (Some(&from), Some(&to)) = (right.last(), left.first())
        && (from - to).hypot() > 1e-9
    {
        out.line_to(to);
    }
    out.close_path();
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kurbo::{ParamCurve, ParamCurveNearest, Shape};

    fn distance_to(path: &BezPath, p: Point) -> f64 {
        path.segments()
            .map(|s| s.nearest(p, 1e-6).distance_sq.sqrt())
            .fold(f64::INFINITY, f64::min)
    }

    // CA-03: the arc through (0,0), (100,0) and (50,50) is the half circle
    // of radius 50 about (50,0) on the side of (50,50); it starts and ends
    // on the first two points.
    #[test]
    fn s142_04_the_arc_through_three_points() {
        let (a, b, c) = (
            Point::new(0.0, 0.0),
            Point::new(100.0, 0.0),
            Point::new(50.0, 50.0),
        );
        let path = arc_through(a, b, c);
        let segs: Vec<_> = path.segments().collect();
        assert!((segs[0].start() - a).hypot() < 1e-6);
        assert!((segs[segs.len() - 1].end() - b).hypot() < 1e-6);
        assert!(distance_to(&path, c) < 0.1);
        // Every point of it lies on the circle, on the side of c.
        for seg in &segs {
            for k in 0..=10 {
                let p = seg.eval(f64::from(k) / 10.0);
                assert!(
                    ((p - Point::new(50.0, 0.0)).hypot() - 50.0).abs() < 0.1,
                    "{p:?}"
                );
                assert!(p.y >= -1e-6, "{p:?}");
            }
        }
        // The other way round, through (50,-50), it is the other half.
        let other = arc_through(a, b, Point::new(50.0, -50.0));
        assert!(distance_to(&other, Point::new(50.0, -50.0)) < 0.1);
        // Its nearest points to (50,50) are its ends, 70.7 px away.
        assert!(distance_to(&other, c) > 70.0);
        // A third point past the end gives the long way round.
        let long = arc_through(a, b, Point::new(110.0, 30.0));
        assert!(long.perimeter(0.01) > std::f64::consts::PI * 50.0);
    }

    // CA-03: three points on one line give the straight line from the start
    // to the end.
    #[test]
    fn s142_04_three_points_in_line_give_a_line() {
        let path = arc_through(
            Point::new(0.0, 0.0),
            Point::new(100.0, 100.0),
            Point::new(50.0, 50.0),
        );
        let segs: Vec<_> = path.segments().collect();
        assert_eq!(segs.len(), 1);
        assert!(matches!(segs[0], kurbo::PathSeg::Line(_)));
    }

    // CA-04: a spiral of 3 turns starts at the centre, ends at the point
    // dragged to, 100 px away, and winds three times about the centre.
    #[test]
    fn s142_05_a_spiral_winds_its_turns() {
        let centre = Point::new(200.0, 200.0);
        let end = Point::new(300.0, 200.0);
        let path = spiral(centre, end, 3);
        let segs: Vec<_> = path.segments().collect();
        assert!((segs[0].start() - centre).hypot() < 1e-6);
        assert!((segs[segs.len() - 1].end() - end).hypot() < 1e-6);
        // The winding: the angle about the centre, summed along the path.
        let mut turned = 0.0;
        let mut last: Option<f64> = None;
        for seg in &segs {
            for k in 0..=20 {
                let p = seg.eval(f64::from(k) / 20.0);
                if (p - centre).hypot() < 1.0 {
                    continue;
                }
                let angle = (p - centre).atan2();
                if let Some(before) = last {
                    let mut d = angle - before;
                    while d > std::f64::consts::PI {
                        d -= std::f64::consts::TAU;
                    }
                    while d < -std::f64::consts::PI {
                        d += std::f64::consts::TAU;
                    }
                    turned += d;
                }
                last = Some(angle);
            }
        }
        assert!(
            (turned.abs() / std::f64::consts::TAU - 3.0).abs() < 0.1,
            "{turned}"
        );
        // Never further out than its end.
        for seg in &segs {
            for k in 0..=10 {
                let p = seg.eval(f64::from(k) / 10.0);
                assert!((p - centre).hypot() <= 100.5, "{p:?}");
            }
        }
        // Turns are kept between 1 and 10.
        assert_eq!(spiral(centre, end, 0), spiral(centre, end, 1));
        assert_eq!(spiral(centre, end, 40), spiral(centre, end, 10));
    }

    /// A hand stroke along `points`, with a little wobble.
    fn wobbly(points: &[(f64, f64)], per_side: usize) -> Vec<Point> {
        let mut out = Vec::new();
        for pair in points.windows(2) {
            let (a, b) = (
                Point::new(pair[0].0, pair[0].1),
                Point::new(pair[1].0, pair[1].1),
            );
            for k in 0..per_side {
                let t = k as f64 / per_side as f64;
                let wobble = (k as f64 * 1.7).sin() * 1.5;
                let n = (b - a).normalize().turn_90();
                out.push(a.lerp(b, t) + n * wobble);
            }
        }
        let last = points[points.len() - 1];
        out.push(Point::new(last.0, last.1));
        out
    }

    fn ring(centre: (f64, f64), rx: f64, ry: f64, n: usize) -> Vec<Point> {
        (0..=n)
            .map(|k| {
                let a = TAU * k as f64 / n as f64;
                let wobble = 1.0 + 0.02 * (a * 5.0).sin();
                Point::new(
                    centre.0 + rx * wobble * a.cos(),
                    centre.1 + ry * wobble * a.sin(),
                )
            })
            .collect()
    }

    // S142-08: a nearly straight stroke becomes a line from its start to
    // its end.
    #[test]
    fn s142_08_a_straight_stroke_is_a_line() {
        let stroke = wobbly(&[(10.0, 10.0), (210.0, 60.0)], 60);
        match recognize(&stroke) {
            Some(Recognized::Line(a, b)) => {
                assert!((a - Point::new(10.0, 10.0)).hypot() < 3.0);
                assert!((b - Point::new(210.0, 60.0)).hypot() < 3.0);
            }
            other => panic!("{other:?}"),
        }
    }

    // S142-08: a closed round stroke becomes an ellipse, or a circle when
    // its two radii are within a tenth of each other.
    #[test]
    fn s142_08_round_strokes_are_ellipses_and_circles() {
        match recognize(&ring((100.0, 100.0), 80.0, 40.0, 90)) {
            Some(Recognized::Ellipse { centre, rx, ry }) => {
                assert!((centre - Point::new(100.0, 100.0)).hypot() < 4.0);
                assert!(
                    (rx - 80.0).abs() < 5.0 && (ry - 40.0).abs() < 5.0,
                    "{rx} {ry}"
                );
            }
            other => panic!("{other:?}"),
        }
        match recognize(&ring((0.0, 0.0), 50.0, 47.0, 90)) {
            Some(Recognized::Ellipse { rx, ry, .. }) => assert!((rx - ry).abs() < 1e-9),
            other => panic!("{other:?}"),
        }
    }

    // S142-08: a closed stroke of three corners is a triangle through them;
    // of four with right angles, a rectangle; a stroke of no figure is not
    // recognised.
    #[test]
    fn s142_08_corners_make_triangles_and_rectangles() {
        let triangle = wobbly(
            &[(100.0, 0.0), (200.0, 170.0), (0.0, 170.0), (100.0, 2.0)],
            40,
        );
        match recognize(&triangle) {
            Some(Recognized::Polygon(corners)) => {
                assert_eq!(corners.len(), 3);
                for want in [(100.0, 0.0), (200.0, 170.0), (0.0, 170.0)] {
                    let want = Point::new(want.0, want.1);
                    assert!(
                        corners.iter().any(|c| (*c - want).hypot() < 8.0),
                        "{corners:?}"
                    );
                }
            }
            other => panic!("{other:?}"),
        }
        let rect = wobbly(
            &[
                (0.0, 0.0),
                (240.0, 0.0),
                (240.0, 120.0),
                (0.0, 120.0),
                (0.0, 3.0),
            ],
            40,
        );
        match recognize(&rect) {
            Some(Recognized::Rect(r)) => {
                assert!(
                    (r.width() - 240.0).abs() < 6.0 && (r.height() - 120.0).abs() < 6.0,
                    "{r:?}"
                );
            }
            other => panic!("{other:?}"),
        }
        // A scribble is left as it is.
        let scribble = wobbly(
            &[
                (0.0, 0.0),
                (80.0, 120.0),
                (30.0, 10.0),
                (150.0, 90.0),
                (60.0, 160.0),
            ],
            30,
        );
        assert_eq!(recognize(&scribble), None);
    }

    // S142-09: a brush stroke is a closed outline as wide as the brush in
    // its middle and thin at both ends.
    #[test]
    fn s142_09_a_brush_stroke_tapers_at_its_ends() {
        let stroke: Vec<Point> = (0..=100)
            .map(|k| Point::new(f64::from(k) * 3.0, 50.0))
            .collect();
        let outline = brush_outline(&stroke, 20.0).expect("an outline");
        assert!(matches!(
            outline.elements().last(),
            Some(kurbo::PathEl::ClosePath)
        ));
        // How much of the line x = `x` lies inside the outline.
        let width_at = |x: f64| {
            (0..=400)
                .filter(|k| outline.contains(Point::new(x, f64::from(*k) * 0.25)))
                .count() as f64
                * 0.25
        };
        let middle = width_at(150.0);
        assert!((middle - 20.0).abs() < 4.0, "{middle}");
        assert!(width_at(1.0) < 8.0 && width_at(299.0) < 8.0);
        assert!(brush_outline(&stroke[..1], 20.0).is_none());
    }
}
