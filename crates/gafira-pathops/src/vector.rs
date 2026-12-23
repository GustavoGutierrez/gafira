//! The vector operations of spec 169 that a boolean operation alone does
//! not give: many operands at once, the parts of a path, the regions of a
//! stack of shapes, a surface divided by a line and an outline cut open.
//!
//! Everything runs in page px at [`DEFAULT_TOLERANCE`], whatever the zoom.
//! Segments that no other one crosses are kept as they were.

use std::collections::BTreeMap;

use kurbo::{
    BezPath, CubicBez, Line, ParamCurve, ParamCurveArclen, ParamCurveDeriv, PathEl, PathSeg, Point,
    Rect, Shape, Vec2,
};

use crate::{BooleanOp, DEFAULT_TOLERANCE, FillRule, Path, PathOpError};

/// Two points closer than this, in px, are the same one.
const SAME: f64 = 1e-5;
/// A contour thinner than this on average is what rounding leaves where two
/// sides meet, not a detail.
const THIN: f64 = 1e-6;
/// How far along a segment its direction at an end is measured.
const STEP: f64 = 1e-4;
/// The most pairs of pieces tried to find where two curves meet; two that
/// run together would never end.
const MOST_PAIRS: usize = 4_000;

/// The subpaths of `path`, each a path of its own with its curves, its
/// direction and whether it is closed.
#[must_use]
pub fn subpaths(path: &BezPath) -> Vec<BezPath> {
    let mut out: Vec<BezPath> = Vec::new();
    let mut start = Point::ORIGIN;
    let mut ended = true;
    for el in path.elements() {
        if let PathEl::MoveTo(p) = el {
            start = *p;
            out.push(BezPath::new());
        } else if ended {
            // Drawing on after a close starts again where it started.
            out.push(BezPath::new());
            if let Some(last) = out.last_mut() {
                last.move_to(start);
            }
        }
        ended = matches!(el, PathEl::ClosePath);
        if let Some(last) = out.last_mut() {
            last.push(*el);
        }
    }
    out.retain(|sub| sub.segments().next().is_some());
    out
}

/// Whether the subpath `path` ends where it starts.
#[must_use]
pub fn is_closed(path: &BezPath) -> bool {
    let first = path.elements().first().and_then(PathEl::end_point);
    let last = path.elements().last().and_then(PathEl::end_point);
    path.elements().contains(&PathEl::ClosePath)
        || matches!((first, last), (Some(a), Some(b)) if a.distance(b) <= SAME)
}

fn joined<'a>(parts: impl IntoIterator<Item = &'a BezPath>) -> BezPath {
    let mut out = BezPath::new();
    for part in parts {
        out.extend(part.elements().iter().copied());
    }
    out
}

fn filled(bez: BezPath) -> Path {
    Path::new(bez, FillRule::NonZero)
}

/// `path` without the contours that rounding leaves along shared sides.
fn tidy(path: &Path) -> Path {
    let kept: Vec<BezPath> = subpaths(path.as_bez_path())
        .into_iter()
        .filter(|sub| sub.area().abs() > THIN * sub.perimeter(0.1))
        .collect();
    Path::new(joined(&kept), path.fill_rule())
}

fn apply(a: &Path, b: &Path, op: BooleanOp) -> Result<Path, PathOpError> {
    let apart = {
        let (a, b) = (a.as_bez_path(), b.as_bez_path());
        !a.is_empty() && !b.is_empty() && !near(a.bounding_box(), b.bounding_box())
    };
    // Boxes apart need no sweep, and their points stay as they were.
    if apart {
        return Ok(match op {
            BooleanOp::Intersection => filled(BezPath::new()),
            BooleanOp::Difference => a.clone(),
            BooleanOp::Union | BooleanOp::Xor if a.fill_rule() == b.fill_rule() => {
                Path::new(joined([a.as_bez_path(), b.as_bez_path()]), a.fill_rule())
            }
            BooleanOp::Union | BooleanOp::Xor => a.boolean_op(b, op, DEFAULT_TOLERANCE)?,
        });
    }
    Ok(tidy(&a.boolean_op(b, op, DEFAULT_TOLERANCE)?))
}

/// `op` over all of `paths`, from the first to the last: the union of all,
/// the first without the rest, what all share, or what an odd number of
/// them covers.
///
/// # Errors
/// Those of [`Path::boolean_op`].
pub fn fold(paths: &[Path], op: BooleanOp) -> Result<Path, PathOpError> {
    let Some((first, rest)) = paths.split_first() else {
        return Ok(filled(BezPath::new()));
    };
    let mut out = first.clone();
    for path in rest {
        out = apply(&out, path, op)?;
    }
    Ok(out)
}

/// The parts of `path` that do not touch each other's area, each with the
/// holes in it. A closed contour belongs by where it is and by the fill
/// rule, not by its order; an open one is a part of its own.
///
/// # Errors
/// Those of [`Path::boolean_op`], when contours that cross have to be
/// joined first.
pub fn components(path: &Path) -> Result<Vec<Path>, PathOpError> {
    let all = subpaths(path.as_bez_path());
    let (closed, open): (Vec<BezPath>, Vec<BezPath>) = all.into_iter().partition(is_closed);
    let crossing = closed
        .iter()
        .enumerate()
        .any(|(i, a)| closed[i + 1..].iter().any(|b| !cuts(a, b).is_empty()));
    let closed = if crossing {
        let area = Path::new(joined(&closed), path.fill_rule()).close_subpaths();
        let whole = area.boolean_op(&area, BooleanOp::Union, DEFAULT_TOLERANCE)?;
        subpaths(tidy(&whole).as_bez_path())
    } else {
        closed
    };
    let whole = joined(&closed);
    let inside = |p: Point| covered(&whole, path.fill_rule(), p);
    // An outer contour has the area on one side and nothing on the other,
    // which its own winding tells apart from a hole.
    let mut outers: Vec<(usize, f64)> = Vec::new();
    let mut inner: Vec<usize> = Vec::new();
    for (i, sub) in closed.iter().enumerate() {
        let Some((a, b)) = beside(sub) else { continue };
        let (a_in, out_side) = if sub.winding(a) != 0 { (a, b) } else { (b, a) };
        if inside(a_in) && !inside(out_side) {
            outers.push((i, sub.area().abs()));
        } else {
            inner.push(i);
        }
    }
    let mut parts: Vec<(usize, Vec<usize>)> = outers.iter().map(|(i, _)| (*i, vec![*i])).collect();
    for i in inner {
        let Some((point, _)) = beside(&closed[i]) else {
            continue;
        };
        let owner = outers
            .iter()
            .enumerate()
            .filter(|(_, (o, _))| closed[*o].winding(point) != 0)
            .min_by(|a, b| a.1.1.total_cmp(&b.1.1));
        if let Some((at, _)) = owner {
            parts[at].1.push(i);
        }
    }
    let mut out: Vec<Path> = parts
        .into_iter()
        .map(|(_, of)| Path::new(joined(of.iter().map(|i| &closed[*i])), path.fill_rule()))
        .collect();
    out.extend(open.into_iter().map(|sub| Path::new(sub, path.fill_rule())));
    Ok(out)
}

/// Every region the outlines of `paths` (back to front) bound, once, each
/// with the place of the frontmost path that covers it.
///
/// # Errors
/// Those of [`Path::boolean_op`].
pub fn fracture(paths: &[Path]) -> Result<Vec<(usize, Path)>, PathOpError> {
    let mut regions: Vec<(usize, Path)> = Vec::new();
    let mut under = filled(BezPath::new());
    for (at, path) in paths.iter().enumerate() {
        let mut next = Vec::new();
        for (of, region) in regions {
            let shared = apply(&region, path, BooleanOp::Intersection)?;
            if shared.is_empty() {
                next.push((of, region));
                continue;
            }
            for (of, piece) in [
                (of, apply(&region, path, BooleanOp::Difference)?),
                (at, shared),
            ] {
                next.extend(components(&piece)?.into_iter().map(|p| (of, p)));
            }
        }
        let alone = apply(path, &under, BooleanOp::Difference)?;
        next.extend(components(&alone)?.into_iter().map(|p| (at, p)));
        under = apply(&under, path, BooleanOp::Union)?;
        regions = next;
    }
    Ok(regions)
}

/// What shows of each of `paths` (back to front) under the ones in front of
/// it, in the same order; empty when nothing does.
///
/// # Errors
/// Those of [`Path::boolean_op`].
pub fn flatten(paths: &[Path]) -> Result<Vec<Path>, PathOpError> {
    let mut over = filled(BezPath::new());
    let mut out = Vec::with_capacity(paths.len());
    for path in paths.iter().rev() {
        out.push(apply(path, &over, BooleanOp::Difference)?);
        over = apply(&over, path, BooleanOp::Union)?;
    }
    out.reverse();
    Ok(out)
}

/// The surface of `base` parted along the outline of `cutter`, open or
/// closed: one closed path per region of `base`. One region per part of
/// `base` means the cutter divided nothing.
///
/// # Errors
/// Those of [`Path::boolean_op`].
pub fn divide(base: &Path, cutter: &Path) -> Result<Vec<Path>, PathOpError> {
    if subpaths(cutter.as_bez_path()).iter().all(is_closed) {
        let cutter = cutter.close_subpaths();
        let mut out = components(&apply(base, &cutter, BooleanOp::Intersection)?)?;
        out.extend(components(&apply(base, &cutter, BooleanOp::Difference)?)?);
        return Ok(out);
    }
    // A base whose own outline crosses itself is made simple first: those
    // crossings are not cuts.
    let whole = if crosses_itself(base.as_bez_path()) {
        tidy(&base.boolean_op(base, BooleanOp::Union, DEFAULT_TOLERANCE)?)
    } else {
        base.clone()
    };
    Ok(Net::of(whole.as_bez_path(), cutter.as_bez_path()).faces(&whole))
}

/// `base` opened where `cutter` crosses it: its pieces, open, with no side
/// drawn to close them. A contour that is not crossed is a piece as it was;
/// empty when none is.
///
/// # Errors
/// [`PathOpError`] for a coordinate that is not finite or out of range.
pub fn cut(base: &Path, cutter: &Path) -> Result<Vec<BezPath>, PathOpError> {
    base.validate_finite()?;
    cutter.validate_finite()?;
    let mut out = Vec::new();
    let mut any = false;
    for sub in subpaths(base.as_bez_path()) {
        let places = cuts(&sub, cutter.as_bez_path());
        if places.is_empty() {
            out.push(sub);
            continue;
        }
        any = true;
        out.extend(opened(&sub, &places));
    }
    Ok(if any { out } else { Vec::new() })
}

/// The segments of a subpath, those of no length left out.
fn segments(path: &BezPath) -> Vec<PathSeg> {
    path.segments()
        .filter(|seg| seg.start().distance(seg.end()) > SAME || seg.arclen(1e-3) > SAME)
        .collect()
}

/// `path` parted at `places`, each a segment and how far along it is.
fn opened(path: &BezPath, places: &[(usize, f64)]) -> Vec<BezPath> {
    let segs = segments(path);
    let mut runs: Vec<Vec<PathSeg>> = vec![Vec::new()];
    for (i, seg) in segs.iter().enumerate() {
        let mut from = 0.0;
        for (_, t) in places.iter().filter(|(at, _)| *at == i) {
            if seg.eval(from).distance(seg.eval(*t)) > SAME
                && let Some(run) = runs.last_mut()
            {
                run.push(seg.subsegment(from..*t));
            }
            runs.push(Vec::new());
            from = *t;
        }
        if seg.eval(from).distance(seg.end()) > SAME
            && let Some(run) = runs.last_mut()
        {
            run.push(seg.subsegment(from..1.0));
        }
    }
    // A closed path starts anywhere: its last piece goes on in the first.
    if is_closed(path) && runs.len() > 1 {
        let first = runs.remove(0);
        if let Some(last) = runs.last_mut() {
            last.extend(first);
        }
    }
    runs.iter()
        .filter(|run| !run.is_empty())
        .map(|run| drawn(run))
        .collect()
}

/// The path through `segs`, each starting where the one before ends.
fn drawn(segs: &[PathSeg]) -> BezPath {
    let mut out = BezPath::new();
    for (i, seg) in segs.iter().enumerate() {
        if i == 0 {
            out.move_to(seg.start());
        }
        out.push(seg.as_path_el());
    }
    out
}

/// Where `cutter` goes through `base`, a subpath: the segment and how far
/// along, in order. A touch is not one, but the end of an open cutter on
/// `base` is: that is how the magnet leaves it.
fn cuts(base: &BezPath, cutter: &BezPath) -> Vec<(usize, f64)> {
    if !near(base.bounding_box(), cutter.bounding_box()) {
        return Vec::new();
    }
    let segs = segments(base);
    let closed = is_closed(base);
    let boxes: Vec<Rect> = segs.iter().map(Shape::bounding_box).collect();
    let mut found: Vec<(usize, f64)> = Vec::new();
    for other in subpaths(cutter) {
        let others = segments(&other);
        let round = is_closed(&other);
        let other_boxes: Vec<Rect> = others.iter().map(Shape::bounding_box).collect();
        for (i, a) in segs.iter().enumerate() {
            for (j, b) in others.iter().enumerate() {
                if !near(boxes[i], other_boxes[j]) {
                    continue;
                }
                for (t, s) in meetings(a, b) {
                    let own = around(&segs, closed, i, t);
                    let its = around(&others, round, j, s);
                    if goes_through(own, its, |dir| closed && base.winding(a.eval(t) + dir) != 0) {
                        found.push((i, t));
                    }
                }
            }
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let at = |(i, t): (usize, f64)| segs[i].eval(t);
    let mut out: Vec<(usize, f64)> = Vec::new();
    for place in found {
        let p = at(place);
        // The end of a segment and the start of the next are one place, and
        // the ends of an open path are open already.
        let end = !closed
            && (p.distance(segs[0].start()) <= SAME
                || p.distance(segs[segs.len() - 1].end()) <= SAME);
        if !end && out.iter().all(|other| at(*other).distance(p) > SAME) {
            out.push(place);
        }
    }
    out
}

/// The ways a path leaves the point `t` along its segment `i`: back and on;
/// none past the end of an open one.
fn around(segs: &[PathSeg], closed: bool, i: usize, t: f64) -> [Option<Vec2>; 2] {
    let n = segs.len();
    let here = segs[i].eval(t);
    let back = if t > 2.0 * STEP {
        Some(segs[i].eval(t - STEP))
    } else if i > 0 || closed {
        Some(segs[(i + n - 1) % n].eval(1.0 - STEP))
    } else {
        None
    };
    let on = if t < 1.0 - 2.0 * STEP {
        Some(segs[i].eval(t + STEP))
    } else if i + 1 < n || closed {
        Some(segs[(i + 1) % n].eval(STEP))
    } else {
        None
    };
    [back.map(|p| p - here), on.map(|p| p - here)]
}

/// Whether a path that leaves a point by `its` ways parts one that leaves
/// it by `own`: its two ways are on different sides. Where both run
/// together, only the way that leaves towards the `inside` parts it.
fn goes_through(
    own: [Option<Vec2>; 2],
    its: [Option<Vec2>; 2],
    inside: impl Fn(Vec2) -> bool,
) -> bool {
    let [Some(back), Some(on)] = own else {
        return false;
    };
    let turn = |v: Vec2| (v.atan2() - back.atan2()).rem_euclid(std::f64::consts::TAU);
    let full = turn(on);
    let same = |v: Vec2| {
        [back, on].into_iter().any(|d| {
            let (v, d) = (v / v.hypot(), d / d.hypot());
            (v - d).hypot() < 1e-7
        })
    };
    match its {
        [Some(a), Some(b)] => match (same(a), same(b)) {
            (false, false) => (turn(a) < full) != (turn(b) < full),
            (true, false) => inside(b),
            (false, true) => inside(a),
            (true, true) => false,
        },
        [Some(a), None] | [None, Some(a)] => !same(a),
        [None, None] => false,
    }
}

/// The pairs of segments whose boxes touch, by their places.
fn touching(segs: &[PathSeg]) -> Vec<(usize, usize)> {
    let boxes: Vec<Rect> = segs.iter().map(Shape::bounding_box).collect();
    let mut order: Vec<usize> = (0..segs.len()).collect();
    order.sort_by(|a, b| boxes[*a].x0.total_cmp(&boxes[*b].x0));
    let mut out = Vec::new();
    for (at, i) in order.iter().enumerate() {
        for j in &order[at + 1..] {
            if boxes[*j].x0 > boxes[*i].x1 + SAME {
                break;
            }
            if near(boxes[*i], boxes[*j]) {
                out.push((*i.min(j), *i.max(j)));
            }
        }
    }
    out
}

/// Whether the outline of `path` crosses itself, as a hand stroke that
/// loops does.
fn crosses_itself(path: &BezPath) -> bool {
    let segs: Vec<PathSeg> = subpaths(path).iter().flat_map(segments).collect();
    touching(&segs).into_iter().any(|(i, j)| {
        let ends = |seg: &PathSeg| [seg.start(), seg.end()];
        meetings(&segs[i], &segs[j]).into_iter().any(|(t, _)| {
            let p = segs[i].eval(t);
            let at_end = |seg| ends(seg).iter().any(|end| end.distance(p) <= SAME);
            !(at_end(&segs[i]) && at_end(&segs[j]))
        })
    })
}

fn near(a: Rect, b: Rect) -> bool {
    a.x0 <= b.x1 + SAME && b.x0 <= a.x1 + SAME && a.y0 <= b.y1 + SAME && b.y0 <= a.y1 + SAME
}

/// Whether `path`, filled by `rule`, covers `p`.
fn covered(path: &BezPath, rule: FillRule, p: Point) -> bool {
    let winding = path.winding(p);
    match rule {
        FillRule::NonZero => winding != 0,
        FillRule::EvenOdd => winding % 2 != 0,
    }
}

/// A point on each side of a contour, next to the middle of its longest
/// segment.
fn beside(path: &BezPath) -> Option<(Point, Point)> {
    let long = path
        .segments()
        .max_by(|a, b| a.arclen(0.1).total_cmp(&b.arclen(0.1)))?;
    let off = off_the_middle(&long, path.area().abs())?;
    let mid = long.eval(0.5);
    Some((mid + off, mid - off))
}

/// A short step to the left of the middle of `seg`, for a contour of
/// `area`.
fn off_the_middle(seg: &PathSeg, area: f64) -> Option<Vec2> {
    let along = seg.eval(0.5 + STEP) - seg.eval(0.5 - STEP);
    let step = (area.sqrt() * 1e-4).clamp(1e-7, 1e-2);
    (along.hypot() > 0.0).then(|| Vec2::new(-along.y, along.x) / along.hypot() * step)
}

/// Where two segments meet, as how far along each. Two that run together
/// give the ends of what they share.
fn meetings(a: &PathSeg, b: &PathSeg) -> Vec<(f64, f64)> {
    if !near(a.bounding_box(), b.bounding_box()) {
        return Vec::new();
    }
    let mut out = match (a, b) {
        (PathSeg::Line(a), PathSeg::Line(b)) => lines(*a, *b),
        (_, PathSeg::Line(line)) => a
            .intersect_line(*line)
            .iter()
            .map(|hit| (hit.segment_t, hit.line_t))
            .collect(),
        (PathSeg::Line(line), _) => b
            .intersect_line(*line)
            .iter()
            .map(|hit| (hit.line_t, hit.segment_t))
            .collect(),
        _ => curves(&a.to_cubic(), &b.to_cubic()),
    };
    // An end of one that sits on the other, which rounding may miss.
    for (s, p) in [(0.0, b.start()), (1.0, b.end())] {
        if let Some(t) = on(a, p) {
            out.push((t, s));
        }
    }
    for (t, p) in [(0.0, a.start()), (1.0, a.end())] {
        if let Some(s) = on(b, p) {
            out.push((t, s));
        }
    }
    let mut kept: Vec<(f64, f64)> = Vec::new();
    for (t, s) in out {
        let (t, s) = (t.clamp(0.0, 1.0), s.clamp(0.0, 1.0));
        let p = a.eval(t);
        if p.distance(b.eval(s)) <= SAME
            && kept
                .iter()
                .all(|(other, _)| a.eval(*other).distance(p) > SAME)
        {
            kept.push((t, s));
        }
    }
    kept
}

/// How far along `seg` the point `p` is, when it is on it.
fn on(seg: &PathSeg, p: Point) -> Option<f64> {
    use kurbo::ParamCurveNearest;
    let near = seg.nearest(p, 1e-9);
    (near.distance_sq.sqrt() <= SAME).then_some(near.t)
}

fn lines(a: Line, b: Line) -> Vec<(f64, f64)> {
    let (u, v) = (a.p1 - a.p0, b.p1 - b.p0);
    let det = u.cross(v);
    if det.abs() <= 1e-12 * u.hypot() * v.hypot() {
        return Vec::new();
    }
    let d = b.p0 - a.p0;
    let (t, s) = (d.cross(v) / det, d.cross(u) / det);
    let within = |v: f64| (-1e-9..=1.0 + 1e-9).contains(&v);
    if within(t) && within(s) {
        vec![(t, s)]
    } else {
        Vec::new()
    }
}

/// Where two curves meet: both halved while their boxes touch, until they
/// are as good as straight, and each meeting then made exact.
fn curves(a: &CubicBez, b: &CubicBez) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let mut work = vec![(0.0, 1.0, 0.0, 1.0)];
    let mut tried = 0;
    while let Some((t0, t1, s0, s1)) = work.pop() {
        tried += 1;
        if tried > MOST_PAIRS {
            return Vec::new();
        }
        let (pa, pb) = (a.subsegment(t0..t1), b.subsegment(s0..s1));
        if !near(hull(&pa), hull(&pb)) {
            continue;
        }
        if flat(&pa) && flat(&pb) {
            if let Some(hit) = exact(a, b, (t0 + t1) / 2.0, (s0 + s1) / 2.0) {
                out.push(hit);
            }
            continue;
        }
        let (tm, sm) = ((t0 + t1) / 2.0, (s0 + s1) / 2.0);
        for (t0, t1) in [(t0, tm), (tm, t1)] {
            for (s0, s1) in [(s0, sm), (sm, s1)] {
                work.push((t0, t1, s0, s1));
            }
        }
    }
    out
}

fn hull(c: &CubicBez) -> Rect {
    Rect::from_points(c.p0, c.p3).union_pt(c.p1).union_pt(c.p2)
}

fn flat(c: &CubicBez) -> bool {
    let chord = c.p3 - c.p0;
    let long = chord.hypot();
    let off = |p: Point| {
        if long > 0.0 {
            (p - c.p0).cross(chord).abs() / long
        } else {
            (p - c.p0).hypot()
        }
    };
    off(c.p1).max(off(c.p2)) <= 1e-3 * long.max(SAME)
}

/// The meeting of `a` and `b` next to `(t, s)`, by Newton's method.
fn exact(a: &CubicBez, b: &CubicBez, mut t: f64, mut s: f64) -> Option<(f64, f64)> {
    let (da, db) = (a.deriv(), b.deriv());
    for _ in 0..24 {
        let gap = b.eval(s) - a.eval(t);
        if gap.hypot() <= 1e-10 {
            break;
        }
        let (u, v) = (da.eval(t).to_vec2(), db.eval(s).to_vec2());
        let det = u.cross(v);
        if det == 0.0 {
            break;
        }
        t = (t + gap.cross(v) / det).clamp(0.0, 1.0);
        s = (s + gap.cross(u) / det).clamp(0.0, 1.0);
    }
    (a.eval(t).distance(b.eval(s)) <= SAME).then_some((t, s))
}

/// The outlines of a surface and of what divides it as a net: points and
/// the pieces of outline between them.
#[derive(Default)]
struct Net {
    points: Vec<Point>,
    places: BTreeMap<(i64, i64), Vec<usize>>,
    edges: Vec<(usize, usize, PathSeg)>,
}

impl Net {
    fn of(base: &BezPath, cutter: &BezPath) -> Self {
        // The base first, so a side both share is the one of the base.
        let segs: Vec<PathSeg> = subpaths(base)
            .iter()
            .chain(&subpaths(cutter))
            .flat_map(segments)
            .collect();
        let mut stops: Vec<Vec<f64>> = vec![vec![0.0, 1.0]; segs.len()];
        for (i, j) in touching(&segs) {
            for (t, s) in meetings(&segs[i], &segs[j]) {
                stops[i].push(t);
                stops[j].push(s);
            }
        }
        let mut net = Self::default();
        for (seg, mut stops) in segs.iter().zip(stops) {
            stops.sort_by(f64::total_cmp);
            let mut from = 0.0;
            for to in stops {
                if seg.eval(from).distance(seg.eval(to)) > SAME {
                    net.join(seg.subsegment(from..to));
                    from = to;
                }
            }
        }
        net.prune();
        net
    }

    /// The point at `p`, new or one already there.
    fn point(&mut self, p: Point) -> usize {
        let cell = |v: f64| (v / (4.0 * SAME)).round() as i64;
        let (x, y) = (cell(p.x), cell(p.y));
        for dx in -1..=1 {
            for dy in -1..=1 {
                let near = self.places.get(&(x + dx, y + dy));
                for at in near.into_iter().flatten() {
                    if self.points[*at].distance(p) <= 2.0 * SAME {
                        return *at;
                    }
                }
            }
        }
        self.points.push(p);
        let at = self.points.len() - 1;
        self.places.entry((x, y)).or_default().push(at);
        at
    }

    fn join(&mut self, seg: PathSeg) {
        let (a, b) = (self.point(seg.start()), self.point(seg.end()));
        let mid = seg.eval(0.5);
        let twin = self.edges.iter().any(|(c, d, other)| {
            ((*c, *d) == (a, b) || (*c, *d) == (b, a)) && on(other, mid).is_some()
        });
        if !twin {
            self.edges.push((a, b, seg));
        }
    }

    /// Without the pieces that end in the open: they part nothing.
    fn prune(&mut self) {
        loop {
            let mut ways = vec![0_usize; self.points.len()];
            for (a, b, _) in &self.edges {
                ways[*a] += 1;
                ways[*b] += 1;
            }
            let before = self.edges.len();
            self.edges.retain(|(a, b, _)| ways[*a] > 1 && ways[*b] > 1);
            if self.edges.len() == before {
                return;
            }
        }
    }

    /// The regions between the pieces that `base` covers, each a closed
    /// path with the holes in it.
    fn faces(&self, base: &Path) -> Vec<Path> {
        // Each piece both ways: `2 * edge`, and one more for backwards.
        let way = |h: usize| {
            let (a, b, seg) = &self.edges[h / 2];
            if h.is_multiple_of(2) {
                (*a, *b, *seg)
            } else {
                (*b, *a, seg.reverse())
            }
        };
        let mut leaving: Vec<Vec<(f64, usize)>> = vec![Vec::new(); self.points.len()];
        for h in 0..self.edges.len() * 2 {
            let (from, _, seg) = way(h);
            let angle = (seg.eval(STEP) - seg.start()).atan2();
            leaving[from].push((angle, h));
        }
        for list in &mut leaving {
            list.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        // On the left of a piece, the next is the one just before its way
        // back, turning round the point it ends in.
        let next = |h: usize| {
            let list = &leaving[way(h).1];
            let back = list.iter().position(|(_, other)| *other == h ^ 1);
            let back = back.unwrap_or(0);
            list[(back + list.len() - 1) % list.len()].1
        };
        let mut seen = vec![false; self.edges.len() * 2];
        let mut regions: Vec<(BezPath, f64, Vec<BezPath>)> = Vec::new();
        let mut around: Vec<BezPath> = Vec::new();
        for start in 0..seen.len() {
            if seen[start] {
                continue;
            }
            let mut segs = Vec::new();
            let mut h = start;
            while !seen[h] {
                seen[h] = true;
                segs.push(way(h).2);
                h = next(h);
            }
            let mut cycle = drawn(&segs);
            cycle.close_path();
            let area = cycle.area();
            if area > THIN * cycle.perimeter(0.1) {
                regions.push((cycle, area, Vec::new()));
            } else if area < 0.0 {
                around.push(cycle);
            }
        }
        for outline in around {
            let Some(p) = beside(&outline).map(|(left, _)| left) else {
                continue;
            };
            // Its left is the side out of it.
            let owner = regions
                .iter_mut()
                .filter(|(cycle, _, _)| cycle.winding(p) != 0)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((_, _, holes)) = owner {
                holes.push(outline);
            }
        }
        regions
            .into_iter()
            .filter(|(cycle, _, _)| {
                beside(cycle)
                    .is_some_and(|(left, _)| covered(base.as_bez_path(), base.fill_rule(), left))
            })
            .map(|(cycle, _, holes)| filled(joined(std::iter::once(&cycle).chain(&holes))))
            .collect()
    }
}
