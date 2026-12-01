//! Curves from points (spec 128): the handles of «Curva suave», a centripetal
//! Catmull–Rom through the chosen points, and the few cubics that follow a
//! freehand stroke, fitted by least squares with the parameter refined by
//! Newton's method and split where the error is largest.

use kurbo::{BezPath, CubicBez, ParamCurve, Point, Vec2};

use crate::pen::Knot;

/// The exponent of the knot intervals: 0.5 is the centripetal curve, which
/// makes no cusps or loops inside a segment.
const ALPHA: f64 = 0.5;

/// Below this a distance is none, in px.
const NONE: f64 = 1e-9;

/// The handles of the knots in `auto` set so the path runs smoothly through
/// every point (centripetal Catmull–Rom, as cubic handles); the others keep
/// theirs. An end of an open path points its handle at its neighbour; a
/// point on top of its neighbour is a corner.
pub(crate) fn smooth_handles(knots: &mut [Knot], closed: bool, auto: &[bool]) {
    let n = knots.len();
    if n < 2 {
        return;
    }
    let at: Vec<Point> = knots.iter().map(|k| k.at).collect();
    let prev = |i: usize| -> Option<Point> {
        if i > 0 {
            Some(at[i - 1])
        } else if closed {
            Some(at[n - 1])
        } else {
            None
        }
    };
    let next = |i: usize| -> Option<Point> {
        if i + 1 < n {
            Some(at[i + 1])
        } else if closed {
            Some(at[0])
        } else {
            None
        }
    };
    for i in 0..n {
        if !auto.get(i).copied().unwrap_or(false) {
            continue;
        }
        let p1 = at[i];
        let (inn, out) = match (prev(i), next(i)) {
            (Some(p0), Some(p2)) => {
                let t01 = (p1 - p0).hypot().powf(ALPHA);
                let t12 = (p2 - p1).hypot().powf(ALPHA);
                if t01 < NONE || t12 < NONE {
                    (Vec2::ZERO, Vec2::ZERO)
                } else {
                    // The derivative at p1 over the knot parameter, scaled to
                    // each segment's own interval.
                    let d = (p1 - p0) / t01 - (p2 - p0) / (t01 + t12) + (p2 - p1) / t12;
                    (-d * t01 / 3.0, d * t12 / 3.0)
                }
            }
            (None, Some(p2)) => (Vec2::ZERO, (p2 - p1) / 3.0),
            (Some(p0), None) => ((p0 - p1) / 3.0, Vec2::ZERO),
            (None, None) => (Vec2::ZERO, Vec2::ZERO),
        };
        knots[i].inn = inn;
        knots[i].out = out;
    }
    // An end next to a smooth neighbour aims along the curve, not straight.
    if !closed && n >= 3 && auto.len() >= n {
        for (end, near) in [(0, 1), (n - 1, n - 2)] {
            if !auto[end] || !auto[near] {
                continue;
            }
            // A third of the way to the neighbour's own handle.
            let handle = if end == 0 {
                knots[near].inn
            } else {
                knots[near].out
            };
            let d = (at[near] + handle - at[end]) / 3.0;
            if end == 0 {
                knots[end].out = d;
            } else {
                knots[end].inn = d;
            }
        }
    }
}

/// A smooth path through the freehand `points` (page px) within
/// `tolerance` px: corners sharper than about 60° are kept, a nearly
/// straight stroke becomes one line, and the curves between are as few
/// cubics as the error allows. `None` for fewer than two distinct points.
pub(crate) fn fit_freehand(points: &[Point], tolerance: f64) -> Option<BezPath> {
    let mut clean: Vec<Point> = Vec::with_capacity(points.len());
    for p in points {
        if clean.last().is_none_or(|q: &Point| (*q - *p).hypot() > 0.5) {
            clean.push(*p);
        }
    }
    if clean.len() < 2 {
        return None;
    }
    let tolerance = tolerance.max(0.1);
    let mut out = BezPath::new();
    out.move_to(clean[0]);
    // A stroke whose points all lie near its chord is a line.
    let (first, last) = (clean[0], clean[clean.len() - 1]);
    if clean
        .iter()
        .all(|p| distance_to_line(*p, first, last) <= tolerance)
    {
        out.line_to(last);
        return Some(out);
    }
    for run in split_at_corners(&clean) {
        if run.len() < 2 {
            continue;
        }
        let t1 = tangent(run[1] - run[0]);
        let t2 = tangent(run[run.len() - 2] - run[run.len() - 1]);
        fit_cubics(run, t1, t2, tolerance, 0, &mut out);
    }
    Some(out)
}

/// The runs of `points` between corners sharper than about 60°, each
/// sharing its end point with the next.
fn split_at_corners(points: &[Point]) -> Vec<&[Point]> {
    let mut runs = Vec::new();
    let mut start = 0;
    // Look a few samples either side, so jitter is no corner.
    let span = 3;
    for i in span..points.len().saturating_sub(span) {
        let a = points[i] - points[i - span];
        let b = points[i + span] - points[i];
        if a.hypot() < NONE || b.hypot() < NONE {
            continue;
        }
        let cos = a.dot(b) / (a.hypot() * b.hypot());
        if cos < 0.5 && i - start >= span {
            // The sharpest sample near here.
            runs.push(&points[start..=i]);
            start = i;
        }
    }
    runs.push(&points[start..]);
    runs
}

fn tangent(v: Vec2) -> Vec2 {
    let length = v.hypot();
    if length < NONE {
        Vec2::ZERO
    } else {
        v / length
    }
}

fn distance_to_line(p: Point, a: Point, b: Point) -> f64 {
    let d = b - a;
    let length = d.hypot();
    if length < NONE {
        return (p - a).hypot();
    }
    ((p - a).cross(d) / length).abs()
}

/// Fits `points` with cubics leaving along `t1` and arriving along `t2`,
/// splitting where the error is largest until each piece is within
/// `tolerance`; appends them to `out`.
fn fit_cubics(points: &[Point], t1: Vec2, t2: Vec2, tolerance: f64, depth: u32, out: &mut BezPath) {
    let n = points.len();
    if n == 2 {
        let d = (points[1] - points[0]).hypot() / 3.0;
        out.curve_to(points[0] + t1 * d, points[1] + t2 * d, points[1]);
        return;
    }
    let mut u = chord_lengths(points);
    let mut curve = least_squares(points, &u, t1, t2);
    let (mut error, mut split) = max_error(points, &curve, &u);
    if error <= tolerance {
        out.curve_to(curve.p1, curve.p2, curve.p3);
        return;
    }
    // Close enough: refine the parameters and try again.
    if error <= tolerance * 4.0 {
        for _ in 0..4 {
            u = reparameterize(points, &u, &curve);
            curve = least_squares(points, &u, t1, t2);
            (error, split) = max_error(points, &curve, &u);
            if error <= tolerance {
                out.curve_to(curve.p1, curve.p2, curve.p3);
                return;
            }
        }
    }
    if depth > 24 {
        out.curve_to(curve.p1, curve.p2, curve.p3);
        return;
    }
    let split = split.clamp(1, n - 2);
    let middle = tangent(points[split - 1] - points[split + 1]);
    fit_cubics(&points[..=split], t1, middle, tolerance, depth + 1, out);
    fit_cubics(&points[split..], -middle, t2, tolerance, depth + 1, out);
}

/// The parameter of each point by its share of the length along them.
fn chord_lengths(points: &[Point]) -> Vec<f64> {
    let mut u = vec![0.0];
    for w in points.windows(2) {
        u.push(u.last().copied().unwrap_or(0.0) + (w[1] - w[0]).hypot());
    }
    let total = u.last().copied().unwrap_or(0.0);
    if total > NONE {
        for v in &mut u {
            *v /= total;
        }
    }
    u
}

/// The cubic from the first to the last point, its handles along `t1` and
/// `t2`, whose lengths best fit the points at `u` (least squares).
fn least_squares(points: &[Point], u: &[f64], t1: Vec2, t2: Vec2) -> CubicBez {
    let (p0, p3) = (points[0], points[points.len() - 1]);
    let mut c = [[0.0; 2]; 2];
    let mut x = [0.0; 2];
    for (p, &t) in points.iter().zip(u) {
        let s = 1.0 - t;
        let (b0, b1, b2, b3) = (s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t);
        let a1 = t1 * b1;
        let a2 = t2 * b2;
        c[0][0] += a1.dot(a1);
        c[0][1] += a1.dot(a2);
        c[1][1] += a2.dot(a2);
        let rest = p.to_vec2() - p0.to_vec2() * (b0 + b1) - p3.to_vec2() * (b2 + b3);
        x[0] += a1.dot(rest);
        x[1] += a2.dot(rest);
    }
    c[1][0] = c[0][1];
    let det = c[0][0] * c[1][1] - c[0][1] * c[1][0];
    let chord = (p3 - p0).hypot();
    let (mut a, mut b) = if det.abs() > 1e-12 {
        (
            (x[0] * c[1][1] - x[1] * c[0][1]) / det,
            (c[0][0] * x[1] - c[1][0] * x[0]) / det,
        )
    } else {
        (chord / 3.0, chord / 3.0)
    };
    // A handle backwards or vanishing is replaced by a third of the chord.
    let least = chord * 1e-6;
    if a < least || b < least {
        a = chord / 3.0;
        b = chord / 3.0;
    }
    CubicBez::new(p0, p0 + t1 * a, p3 + t2 * b, p3)
}

/// The largest distance from a point to the curve at its parameter, and
/// the index of that point.
fn max_error(points: &[Point], curve: &CubicBez, u: &[f64]) -> (f64, usize) {
    let mut worst = (0.0, points.len() / 2);
    for (i, (p, &t)) in points.iter().zip(u).enumerate() {
        let d = (curve.eval(t) - *p).hypot();
        if d > worst.0 {
            worst = (d, i);
        }
    }
    worst
}

/// One Newton step per point toward the parameter of the nearest point of
/// `curve`.
fn reparameterize(points: &[Point], u: &[f64], curve: &CubicBez) -> Vec<f64> {
    use kurbo::ParamCurveDeriv;
    let d1 = curve.deriv();
    let d2 = d1.deriv();
    points
        .iter()
        .zip(u)
        .map(|(p, &t)| {
            let q = curve.eval(t) - *p;
            let q1 = d1.eval(t).to_vec2();
            let q2 = d2.eval(t).to_vec2();
            let den = q1.dot(q1) + q.dot(q2);
            if den.abs() < 1e-12 {
                t
            } else {
                (t - q.dot(q1) / den).clamp(0.0, 1.0)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use kurbo::{ParamCurveNearest, PathEl};

    fn arc(n: usize) -> Vec<Point> {
        (0..=n)
            .map(|i| {
                let a = std::f64::consts::PI * i as f64 / n as f64;
                Point::new(200.0 + 100.0 * a.cos(), 200.0 - 100.0 * a.sin())
            })
            .collect()
    }

    /// The largest distance from a sample to the path.
    fn error(path: &BezPath, points: &[Point]) -> f64 {
        points
            .iter()
            .map(|p| {
                path.segments()
                    .map(|s| s.nearest(*p, 1e-6).distance_sq.sqrt())
                    .fold(f64::MAX, f64::min)
            })
            .fold(0.0, f64::max)
    }

    #[test]
    fn s128_11_a_freehand_arc_becomes_few_curves_within_tolerance() {
        let points = arc(200);
        let path = fit_freehand(&points, 1.0).expect("a path");
        let curves = path
            .elements()
            .iter()
            .filter(|e| matches!(e, PathEl::CurveTo(..)))
            .count();
        assert!((1..=4).contains(&curves), "{curves} curves");
        assert!(error(&path, &points) <= 1.5, "{}", error(&path, &points));
        // Ends exactly where the hand started and stopped.
        assert_eq!(path.elements()[0], PathEl::MoveTo(points[0]));
    }

    #[test]
    fn s128_11_a_nearly_straight_stroke_is_one_line() {
        let points: Vec<Point> = (0..50)
            .map(|i| {
                Point::new(
                    f64::from(i) * 4.0,
                    10.0 + if i % 2 == 0 { 0.4 } else { -0.4 },
                )
            })
            .collect();
        let path = fit_freehand(&points, 1.0).expect("a path");
        assert_eq!(path.elements().len(), 2);
        assert!(matches!(path.elements()[1], PathEl::LineTo(_)));
    }

    #[test]
    fn s128_11_a_sharp_corner_stays_sharp() {
        let mut points: Vec<Point> = (0..=40)
            .map(|i| Point::new(f64::from(i) * 5.0, 0.0))
            .collect();
        points.extend((1..=40).map(|i| Point::new(200.0, f64::from(i) * 5.0)));
        let path = fit_freehand(&points, 1.0).expect("a path");
        // A knot sits on the corner.
        let on_corner = path
            .elements()
            .iter()
            .filter_map(|e| e.end_point())
            .any(|p| (p - Point::new(200.0, 0.0)).hypot() < 1e-9);
        assert!(on_corner, "{:?}", path.elements());
        assert!(error(&path, &points) <= 1.5);
    }

    #[test]
    fn s128_11_too_few_points_make_nothing() {
        assert!(fit_freehand(&[Point::new(1.0, 1.0)], 1.0).is_none());
        assert!(fit_freehand(&[Point::new(1.0, 1.0), Point::new(1.2, 1.1)], 1.0).is_none());
    }

    #[test]
    fn s128_12_smooth_handles_run_through_the_points_without_kinks() {
        let mut knots: Vec<Knot> = [(0.0, 0.0), (100.0, 80.0), (200.0, 0.0), (300.0, 80.0)]
            .into_iter()
            .map(|(x, y)| Knot::corner(Point::new(x, y)))
            .collect();
        smooth_handles(&mut knots, false, &[true; 4]);
        for knot in &knots[1..3] {
            assert!(knot.smooth(), "{knot:?}");
        }
        // The curve keeps the chosen points.
        assert_eq!(knots[2].at, Point::new(200.0, 0.0));
        // A peak's handles are level.
        assert!(knots[1].out.y.abs() < 1e-9, "{:?}", knots[1].out);
    }

    #[test]
    fn s128_12_a_corner_point_keeps_its_handles_and_a_repeat_is_a_corner() {
        let mut knots: Vec<Knot> = [(0.0, 0.0), (100.0, 80.0), (100.0, 80.0), (300.0, 80.0)]
            .into_iter()
            .map(|(x, y)| Knot::corner(Point::new(x, y)))
            .collect();
        smooth_handles(&mut knots, false, &[true, false, true, true]);
        assert_eq!(knots[1], Knot::corner(Point::new(100.0, 80.0)));
        assert_eq!(knots[2].inn, Vec2::ZERO, "on top of its neighbour");
    }
}
