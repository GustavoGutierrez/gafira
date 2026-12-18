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
}
