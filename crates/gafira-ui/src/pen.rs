//! The pen (spec 128): a path drawn point by point, and the points of a
//! path shape edited one by one.
//!
//! A path is a list of contours, each a list of knots: a point with the
//! handles that leave it, stored relative to the point (a zero handle is no
//! handle). Between two knots the segment is a cubic from `a.at` through
//! `a.at + a.out` and `b.at + b.inn` to `b.at`, or a straight line when
//! both handles are zero. A closed contour runs from its last knot back to
//! its first without repeating it.
//!
//! The geometry here is pure: the editor turns pointer gestures into these
//! calls and the result into one command.

use gafira_doc::{PathCommand, Placement, ShapePath};
use kurbo::{
    Affine, BezPath, CubicBez, Line, ParamCurve, ParamCurveNearest, PathEl, PathSeg, Point, Rect,
    Shape, Vec2,
};

/// Below this length a handle is no handle, in px.
const NO_HANDLE: f64 = 1e-6;

/// A point of a path with the handles that leave it, relative to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Knot {
    pub(crate) at: Point,
    /// The handle the segment arriving at the point leaves from.
    pub(crate) inn: Vec2,
    /// The handle the segment leaving the point starts along.
    pub(crate) out: Vec2,
}

impl Knot {
    /// A corner point without handles.
    pub(crate) const fn corner(at: Point) -> Self {
        Self {
            at,
            inn: Vec2::ZERO,
            out: Vec2::ZERO,
        }
    }

    /// Whether both handles exist and point opposite ways: moving one turns
    /// the other.
    pub(crate) fn smooth(&self) -> bool {
        let (a, b) = (self.inn.hypot(), self.out.hypot());
        a > NO_HANDLE && b > NO_HANDLE && self.inn.dot(self.out) / (a * b) < -0.999
    }
}

/// A run of knots, open or closed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Contour {
    pub(crate) knots: Vec<Knot>,
    pub(crate) closed: bool,
}

/// One of the two handles of a knot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    In,
    Out,
}

/// What a point of the screen lands on while editing points, in order of
/// priority: a handle, a knot, a segment (with where along it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hit {
    Handle(usize, usize, Side),
    Knot(usize, usize),
    Segment(usize, usize, f64),
}

/// The segment from knot `a` to knot `b`.
fn segment(a: &Knot, b: &Knot) -> PathSeg {
    if a.out.hypot() <= NO_HANDLE && b.inn.hypot() <= NO_HANDLE {
        PathSeg::Line(Line::new(a.at, b.at))
    } else {
        PathSeg::Cubic(CubicBez::new(a.at, a.at + a.out, b.at + b.inn, b.at))
    }
}

impl Contour {
    /// The segments in order; segment `i` leaves knot `i`.
    pub(crate) fn segments(&self) -> Vec<PathSeg> {
        let n = self.knots.len();
        let count = if self.closed { n } else { n.saturating_sub(1) };
        (0..count)
            .map(|i| segment(&self.knots[i], &self.knots[(i + 1) % n]))
            .collect()
    }

    /// The contour as a path.
    pub(crate) fn path(&self) -> BezPath {
        let mut out = BezPath::new();
        let Some(first) = self.knots.first() else {
            return out;
        };
        out.move_to(first.at);
        let segments = self.segments();
        let last = segments.len();
        for (i, seg) in segments.into_iter().enumerate() {
            match seg {
                // The closing line is the close itself.
                PathSeg::Line(_) if self.closed && i + 1 == last => {}
                PathSeg::Line(line) => out.line_to(line.p1),
                PathSeg::Cubic(c) => out.curve_to(c.p1, c.p2, c.p3),
                PathSeg::Quad(q) => out.quad_to(q.p1, q.p2),
            }
        }
        if self.closed {
            out.close_path();
        }
        out
    }
}

/// The contours as one path.
pub(crate) fn path_of(contours: &[Contour]) -> BezPath {
    let mut out = BezPath::new();
    for contour in contours {
        out.extend(contour.path().elements().iter().copied());
    }
    out
}

/// The contours of a path: its subpaths with their points as knots. A
/// closed subpath whose last point is its first keeps that point once, and
/// quadratic curves become cubics.
pub(crate) fn contours_of(path: &BezPath) -> Vec<Contour> {
    let mut out: Vec<Contour> = Vec::new();
    let mut last = Point::ORIGIN;
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                out.push(Contour {
                    knots: vec![Knot::corner(p)],
                    closed: false,
                });
                last = p;
            }
            PathEl::LineTo(p) => {
                if let Some(contour) = out.last_mut() {
                    contour.knots.push(Knot::corner(p));
                }
                last = p;
            }
            PathEl::QuadTo(c, p) => {
                let cubic = kurbo::QuadBez::new(last, c, p).raise();
                push_cubic(out.last_mut(), cubic);
                last = p;
            }
            PathEl::CurveTo(a, b, p) => {
                push_cubic(out.last_mut(), CubicBez::new(last, a, b, p));
                last = p;
            }
            PathEl::ClosePath => {
                if let Some(contour) = out.last_mut() {
                    contour.closed = true;
                    let n = contour.knots.len();
                    // The last point back on the first is the first.
                    if n > 1 && (contour.knots[n - 1].at - contour.knots[0].at).hypot() < 1e-9 {
                        let twin = contour.knots.pop().expect("n > 1");
                        contour.knots[0].inn = twin.inn;
                    }
                    last = contour.knots[0].at;
                }
            }
        }
    }
    out.retain(|contour| !contour.knots.is_empty());
    out
}

fn push_cubic(contour: Option<&mut Contour>, cubic: CubicBez) {
    let Some(contour) = contour else {
        return;
    };
    if let Some(prev) = contour.knots.last_mut() {
        prev.out = cubic.p1 - cubic.p0;
    }
    contour.knots.push(Knot {
        at: cubic.p3,
        inn: cubic.p2 - cubic.p3,
        out: Vec2::ZERO,
    });
}

/// `p` moved so the line from `from` to it turns in steps of 45°, keeping
/// its length along that direction.
pub(crate) fn snap_45(from: Point, p: Point) -> Point {
    let d = p - from;
    let length = d.hypot();
    if length <= NO_HANDLE {
        return p;
    }
    let step = std::f64::consts::FRAC_PI_4;
    let angle = (d.atan2() / step).round() * step;
    from + Vec2::from_angle(angle) * length
}

/// A path being drawn with the pen, in page px.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Draft {
    pub(crate) knots: Vec<Knot>,
    /// Which points «Curva suave» placed: their handles follow their
    /// neighbours (spec 128). Missing entries are not.
    pub(crate) auto: Vec<bool>,
}

impl Draft {
    /// A draft of `knots` placed by hand, to continue a path.
    pub(crate) fn of(knots: Vec<Knot>) -> Self {
        let auto = vec![false; knots.len()];
        Self { knots, auto }
    }

    /// Puts a corner point at `at`.
    pub(crate) fn push(&mut self, at: Point) {
        self.knots.push(Knot::corner(at));
        self.auto.push(false);
        self.resmooth(false);
    }

    /// Puts a point at `at` whose handles follow its neighbours, as do
    /// those of the other smooth points next to it («Curva suave»).
    pub(crate) fn push_smooth(&mut self, at: Point) {
        self.knots.push(Knot::corner(at));
        self.auto.resize(self.knots.len() - 1, false);
        self.auto.push(true);
        self.resmooth(false);
    }

    /// The last point made a corner: no handles, and no longer smooth.
    pub(crate) fn corner_last(&mut self) {
        let n = self.knots.len();
        if let Some(last) = self.knots.last_mut() {
            *last = Knot::corner(last.at);
            self.auto.resize(n, false);
            self.auto[n - 1] = false;
            self.resmooth(false);
        }
    }

    /// Whether the last point is a smooth one of «Curva suave».
    pub(crate) fn last_is_smooth(&self) -> bool {
        self.auto
            .get(self.knots.len().wrapping_sub(1))
            .copied()
            .unwrap_or(false)
    }

    /// The handles of the smooth points worked out again.
    fn resmooth(&mut self, closed: bool) {
        if self.auto.iter().any(|a| *a) {
            crate::pen_fit::smooth_handles(&mut self.knots, closed, &self.auto);
        }
    }

    /// Pulls the handles of the last point toward `handle`: the one it
    /// leaves along points there, the one it arrives from opposite, as long.
    /// A pulled point is placed by hand.
    pub(crate) fn pull(&mut self, handle: Point) {
        let n = self.knots.len();
        if let Some(last) = self.knots.last_mut() {
            last.out = handle - last.at;
            last.inn = -last.out;
            if let Some(auto) = self.auto.get_mut(n - 1) {
                *auto = false;
            }
        }
    }

    /// Pulls the handle the path arrives at its first point from, when a
    /// drag closes it: opposite to `handle`, keeping the one it leaves from.
    pub(crate) fn pull_first_in(&mut self, handle: Point) {
        if let Some(first) = self.knots.first_mut() {
            first.inn = -(handle - first.at);
        }
    }

    /// Takes the last point away.
    pub(crate) fn pop(&mut self) {
        self.knots.pop();
        self.auto.truncate(self.knots.len());
        self.resmooth(false);
    }

    /// Drops the last points that sit within `reach` of the one before
    /// them: the extra point the second click of a double click puts on
    /// top of the first.
    pub(crate) fn drop_repeats(&mut self, reach: f64) {
        while self.knots.len() >= 2 {
            let n = self.knots.len();
            if (self.knots[n - 1].at - self.knots[n - 2].at).hypot() > reach {
                break;
            }
            // The point kept takes the handle the pulled repeat had.
            let gone = self.knots[n - 1];
            self.pop();
            if let Some(last) = self.knots.last_mut()
                && gone.out.hypot() > NO_HANDLE
            {
                last.out = gone.out;
            }
        }
    }

    /// The segment to `pointer` as «Curva suave» would place the next point.
    pub(crate) fn preview_smooth(&self, pointer: Option<Point>) -> BezPath {
        let mut next = self.clone();
        if let Some(p) = pointer
            && !next.knots.is_empty()
        {
            next.push_smooth(p);
        }
        next.path(false)
    }

    /// The path as drawn so far, open, followed by the segment from the
    /// last point to `pointer` when there is one.
    pub(crate) fn preview(&self, pointer: Option<Point>) -> BezPath {
        let mut knots = self.knots.clone();
        if let Some(p) = pointer
            && !knots.is_empty()
        {
            knots.push(Knot::corner(p));
        }
        Contour {
            knots,
            closed: false,
        }
        .path()
    }

    /// The finished path, closed or open; a closed one smooths its points
    /// across the closing segment too.
    pub(crate) fn path(&self, closed: bool) -> BezPath {
        let mut knots = self.knots.clone();
        if closed && self.auto.iter().any(|a| *a) {
            crate::pen_fit::smooth_handles(&mut knots, true, &self.auto);
        }
        Contour { knots, closed }.path()
    }

    /// Whether the draft makes an open line: two points apart, or a curve
    /// of some length.
    pub(crate) fn can_finish(&self) -> bool {
        self.knots.len() >= 2 && self.path(false).perimeter(0.1) > 0.5
    }

    /// Whether the draft makes a closed shape: some area once closed. The
    /// area is measured unsigned piece by piece, so a figure eight, whose
    /// two loops cancel, still closes.
    pub(crate) fn can_close(&self) -> bool {
        if self.knots.len() < 2 {
            return false;
        }
        let closed = self.path(true);
        let flat = flatten(&closed);
        loops_area(&flat) > 1.0
    }

    /// Whether `p` lies within `reach` px of the first point, so a click
    /// there closes the path.
    pub(crate) fn near_first(&self, p: Point, reach: f64) -> bool {
        self.knots.len() >= 2
            && self
                .knots
                .first()
                .is_some_and(|first| (first.at - p).hypot() <= reach)
    }
}

/// The points of `path` with its curves flattened.
fn flatten(path: &BezPath) -> Vec<Point> {
    let mut out = Vec::new();
    kurbo::flatten(path.elements().iter().copied(), 0.1, |el| match el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) => out.push(p),
        _ => {}
    });
    out
}

/// The area the polygon `points` encloses, each self-crossing loop counted
/// as positive: the sum, over a fine grid of the box, of the cells inside
/// by the even-odd rule.
fn loops_area(points: &[Point]) -> f64 {
    if points.len() < 3 {
        return 0.0;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for p in points {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    let (w, h) = (x1 - x0, y1 - y0);
    if !(w > 0.0 && h > 0.0) {
        return 0.0;
    }
    const CELLS: usize = 48;
    let (cw, ch) = (w / CELLS as f64, h / CELLS as f64);
    let mut inside = 0usize;
    for j in 0..CELLS {
        let y = y0 + (j as f64 + 0.5) * ch;
        for i in 0..CELLS {
            let x = x0 + (i as f64 + 0.5) * cw;
            let mut odd = false;
            for k in 0..points.len() {
                let (a, b) = (points[k], points[(k + 1) % points.len()]);
                if (a.y > y) != (b.y > y) && x < a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x) {
                    odd = !odd;
                }
            }
            inside += usize::from(odd);
        }
    }
    inside as f64 * cw * ch
}

/// A path in page px as a shape: its box (top-left, size) and its points
/// in the unit box, or `None` for an empty path or one too long. A box
/// narrower than 1 px is 1 px wide, so a straight line keeps a size.
pub(crate) fn to_shape(path: &BezPath) -> Option<((f64, f64, f64, f64), ShapePath)> {
    if path.elements().len() < 2 || path.elements().len() > ShapePath::MAX_COMMANDS {
        return None;
    }
    let tight = path.bounding_box();
    // Handles may stick out of the tight box; past the unit box's range
    // the box takes every handle in.
    let mut hull = tight;
    for el in path.elements() {
        for p in points_of(el) {
            hull = hull.union_pt(p);
        }
    }
    [tight, hull]
        .into_iter()
        .find_map(|rect| shape_in(path, rect))
}

/// `path` in the box `rect`, at least 1 px a side; `None` when a point is
/// too far out of it.
fn shape_in(path: &BezPath, rect: Rect) -> Option<((f64, f64, f64, f64), ShapePath)> {
    let (w, h) = (rect.width().max(1.0), rect.height().max(1.0));
    let unit = |p: Point| [(p.x - rect.x0) / w, (p.y - rect.y0) / h];
    let commands: Vec<PathCommand> = path
        .elements()
        .iter()
        .map(|el| match *el {
            PathEl::MoveTo(p) => PathCommand::MoveTo(unit(p)),
            PathEl::LineTo(p) => PathCommand::LineTo(unit(p)),
            PathEl::QuadTo(c, p) => PathCommand::QuadTo(unit(c), unit(p)),
            PathEl::CurveTo(a, b, p) => PathCommand::CubicTo(unit(a), unit(b), unit(p)),
            PathEl::ClosePath => PathCommand::Close,
        })
        .collect();
    let shape = ShapePath { commands };
    let inside = shape
        .coordinates()
        .all(|v| (ShapePath::MIN_COORDINATE..=ShapePath::MAX_COORDINATE).contains(&v));
    inside.then_some(((rect.x0, rect.y0, w, h), shape))
}

fn points_of(el: &PathEl) -> Vec<Point> {
    match *el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) => vec![p],
        PathEl::QuadTo(a, p) => vec![a, p],
        PathEl::CurveTo(a, b, p) => vec![a, b, p],
        PathEl::ClosePath => Vec::new(),
    }
}

/// The path of a shape in its own box, in px (0..w, 0..h).
pub(crate) fn local_path(path: &ShapePath, placement: &Placement) -> BezPath {
    crate::shapes::bez(path, placement.w, placement.h)
}

/// The shape a path edited in the box of `placement` (its px) becomes: the
/// box grown or shrunk to fit the path, its turn, slant and flips kept, so
/// every point stays where it is on the page.
pub(crate) fn reshape(placement: &Placement, local: &BezPath) -> Option<(Placement, ShapePath)> {
    Some(placed(placement, to_shape(local)?))
}

/// [`reshape`] with the box `around`, in the px of the old one.
pub(crate) fn reshape_in(
    placement: &Placement,
    local: &BezPath,
    around: Rect,
) -> Option<(Placement, ShapePath)> {
    Some(placed(placement, shape_in(local, around)?))
}

fn placed(
    placement: &Placement,
    ((x0, y0, w, h), shape): ((f64, f64, f64, f64), ShapePath),
) -> (Placement, ShapePath) {
    let to_page: Affine = placement.to_transform();
    let centre = to_page * Point::new(x0 + w / 2.0, y0 + h / 2.0);
    let mut out = *placement;
    out.w = w;
    out.h = h;
    out.x = centre.x - w / 2.0;
    out.y = centre.y - h / 2.0;
    (out, shape)
}

/// What `p` (in the contours' px) lands on: a handle of a knot in
/// `handles_of`, then a knot, then a segment, each within `reach` px.
pub(crate) fn hit(
    contours: &[Contour],
    p: Point,
    reach: f64,
    handles_of: &[(usize, usize)],
) -> Option<Hit> {
    let mut best: Option<(f64, Hit)> = None;
    let consider = |d: f64, hit: Hit, best: &mut Option<(f64, Hit)>| {
        if d <= reach && best.is_none_or(|(b, _)| d < b) {
            *best = Some((d, hit));
        }
    };
    for &(c, k) in handles_of {
        let Some(knot) = contours.get(c).and_then(|c| c.knots.get(k)) else {
            continue;
        };
        for (side, handle) in [(Side::In, knot.inn), (Side::Out, knot.out)] {
            if handle.hypot() > NO_HANDLE {
                consider(
                    (knot.at + handle - p).hypot(),
                    Hit::Handle(c, k, side),
                    &mut best,
                );
            }
        }
    }
    if best.is_some() {
        return best.map(|(_, hit)| hit);
    }
    for (c, contour) in contours.iter().enumerate() {
        for (k, knot) in contour.knots.iter().enumerate() {
            consider((knot.at - p).hypot(), Hit::Knot(c, k), &mut best);
        }
    }
    if best.is_some() {
        return best.map(|(_, hit)| hit);
    }
    for (c, contour) in contours.iter().enumerate() {
        for (s, seg) in contour.segments().into_iter().enumerate() {
            let near = seg.nearest(p, 1e-6);
            consider(
                near.distance_sq.sqrt(),
                Hit::Segment(c, s, near.t),
                &mut best,
            );
        }
    }
    best.map(|(_, hit)| hit)
}

/// Moves a handle to `to` (relative to its knot). A smooth knot turns its
/// other handle to stay opposite, keeping that one's length, unless
/// `break_smooth`.
pub(crate) fn move_handle(knot: &mut Knot, side: Side, to: Vec2, break_smooth: bool) {
    let smooth = knot.smooth() && !break_smooth;
    let (this, other) = match side {
        Side::In => (&mut knot.inn, &mut knot.out),
        Side::Out => (&mut knot.out, &mut knot.inn),
    };
    *this = to;
    let length = to.hypot();
    if smooth && length > NO_HANDLE {
        *other = -to / length * other.hypot();
    }
}

/// Puts a knot at `t` along segment `s` of `contour`, splitting the curve
/// without changing its shape. Returns the index of the new knot.
pub(crate) fn insert(contour: &mut Contour, s: usize, t: f64) -> Option<usize> {
    let n = contour.knots.len();
    let seg = *contour.segments().get(s)?;
    let next = (s + 1) % n;
    let at = seg.eval(t);
    let knot = match seg {
        PathSeg::Cubic(c) => {
            let (left, right) = c.subdivide_at(t);
            contour.knots[s].out = left.p1 - left.p0;
            contour.knots[next].inn = right.p2 - right.p3;
            Knot {
                at,
                inn: left.p2 - left.p3,
                out: right.p1 - right.p0,
            }
        }
        _ => Knot::corner(at),
    };
    contour.knots.insert(s + 1, knot);
    Some(s + 1)
}

trait Subdivide {
    fn subdivide_at(&self, t: f64) -> (CubicBez, CubicBez);
}

impl Subdivide for CubicBez {
    /// De Casteljau: the two halves of the curve at `t`.
    fn subdivide_at(&self, t: f64) -> (CubicBez, CubicBez) {
        (self.subsegment(0.0..t), self.subsegment(t..1.0))
    }
}

/// Takes knot `k` away; its neighbours join with the handles they had. A
/// contour keeps at least two knots: `false` when it has no more to spare.
pub(crate) fn remove(contour: &mut Contour, k: usize) -> bool {
    let least = if contour.closed { 3 } else { 2 };
    if contour.knots.len() <= least || k >= contour.knots.len() {
        return false;
    }
    contour.knots.remove(k);
    true
}

/// Turns knot `k` into a corner without handles, or a smooth knot whose
/// handles follow the line between its neighbours, a third of the way to
/// each.
pub(crate) fn toggle_smooth(contour: &mut Contour, k: usize) {
    let n = contour.knots.len();
    let Some(knot) = contour.knots.get(k).copied() else {
        return;
    };
    if knot.inn.hypot() > NO_HANDLE || knot.out.hypot() > NO_HANDLE {
        contour.knots[k].inn = Vec2::ZERO;
        contour.knots[k].out = Vec2::ZERO;
        return;
    }
    let prev = if k > 0 {
        Some(contour.knots[k - 1].at)
    } else if contour.closed {
        Some(contour.knots[n - 1].at)
    } else {
        None
    };
    let next = if k + 1 < n {
        Some(contour.knots[k + 1].at)
    } else if contour.closed {
        Some(contour.knots[0].at)
    } else {
        None
    };
    let dir = match (prev, next) {
        (Some(a), Some(b)) => b - a,
        (Some(a), None) => knot.at - a,
        (None, Some(b)) => b - knot.at,
        (None, None) => return,
    };
    let length = dir.hypot();
    if length <= NO_HANDLE {
        return;
    }
    let dir = dir / length;
    let reach = |q: Option<Point>| q.map_or(0.0, |q| (q - knot.at).hypot() / 3.0);
    contour.knots[k].inn = -dir * reach(prev);
    contour.knots[k].out = dir * reach(next);
}

/// The contour run the other way: its points in reverse order, each with
/// its handles swapped, so the path draws the same and its start and end
/// (and their marks) trade places.
pub(crate) fn reverse(contour: &Contour) -> Contour {
    let mut knots: Vec<Knot> = contour
        .knots
        .iter()
        .rev()
        .map(|k| Knot {
            at: k.at,
            inn: k.out,
            out: k.inn,
        })
        .collect();
    // A closed contour keeps its first point first.
    if contour.closed && !knots.is_empty() {
        knots.rotate_right(1);
    }
    Contour {
        knots,
        closed: contour.closed,
    }
}

/// A closed contour opened at knot `k`: it starts there and ends on a copy
/// of it, so every segment keeps its shape. `None` for an open contour.
pub(crate) fn open_at(contour: &Contour, k: usize) -> Option<Contour> {
    if !contour.closed || k >= contour.knots.len() {
        return None;
    }
    let mut knots = contour.knots.clone();
    knots.rotate_left(k);
    let first = knots[0];
    knots[0].inn = Vec2::ZERO;
    knots.push(Knot {
        at: first.at,
        inn: first.inn,
        out: Vec2::ZERO,
    });
    Some(Contour {
        knots,
        closed: false,
    })
}

/// Whether knot `k` is an end of an open contour: its first or last point.
pub(crate) fn is_end(contour: &Contour, k: usize) -> bool {
    !contour.closed && (k == 0 || k + 1 == contour.knots.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Point, b: Point) -> bool {
        (a - b).hypot() < 1e-9
    }

    #[test]
    fn s128_02_clicks_make_lines_and_a_drag_makes_a_curve() {
        let mut draft = Draft::default();
        draft.push(Point::new(0.0, 0.0));
        draft.push(Point::new(100.0, 0.0));
        assert_eq!(
            draft.path(false).elements(),
            &[
                PathEl::MoveTo(Point::new(0.0, 0.0)),
                PathEl::LineTo(Point::new(100.0, 0.0))
            ]
        );
        // Dragging from the second point pulls symmetric handles.
        draft.pull(Point::new(130.0, 20.0));
        draft.push(Point::new(200.0, 0.0));
        let knot = draft.knots[1];
        assert!(knot.smooth());
        assert!(near(knot.at + knot.out, Point::new(130.0, 20.0)));
        assert!(near(knot.at + knot.inn, Point::new(70.0, -20.0)));
        let els = draft.path(false);
        assert!(matches!(els.elements()[1], PathEl::CurveTo(..)));
        assert!(matches!(els.elements()[2], PathEl::CurveTo(..)));
    }

    #[test]
    fn s128_02_finish_and_close_need_a_drawable_result() {
        let mut draft = Draft::default();
        draft.push(Point::new(0.0, 0.0));
        assert!(!draft.can_finish() && !draft.can_close());
        draft.push(Point::new(0.0, 0.0));
        assert!(!draft.can_finish(), "two points on one spot");
        draft.pop();
        draft.push(Point::new(50.0, 0.0));
        assert!(draft.can_finish());
        assert!(!draft.can_close(), "a straight line has no area");
        // Two points with handles bend into an area.
        draft.pull(Point::new(50.0, 40.0));
        assert!(draft.can_close());
    }

    #[test]
    fn s128_02_a_figure_eight_closes_though_its_signed_area_cancels() {
        let mut draft = Draft::default();
        for (x, y) in [(0.0, 0.0), (100.0, 100.0), (100.0, 0.0), (0.0, 100.0)] {
            draft.push(Point::new(x, y));
        }
        assert!(draft.path(true).area().abs() < 1e-6);
        assert!(draft.can_close());
    }

    #[test]
    fn s128_02_the_first_point_closes_within_reach() {
        let mut draft = Draft::default();
        draft.push(Point::new(10.0, 10.0));
        assert!(!draft.near_first(Point::new(10.0, 10.0), 8.0), "one point");
        draft.push(Point::new(60.0, 10.0));
        assert!(draft.near_first(Point::new(15.0, 14.0), 8.0));
        assert!(!draft.near_first(Point::new(30.0, 10.0), 8.0));
    }

    #[test]
    fn s128_02_shift_turns_in_steps_of_45_degrees() {
        let from = Point::new(0.0, 0.0);
        let p = snap_45(from, Point::new(100.0, 10.0));
        assert!(near(p, Point::new(100.498_756_211_208_9, 0.0)));
        let p = snap_45(from, Point::new(50.0, 45.0));
        assert!((p.x - p.y).abs() < 1e-9);
    }

    #[test]
    fn s128_03_a_path_becomes_a_shape_in_its_box() {
        let mut draft = Draft::default();
        draft.push(Point::new(100.0, 50.0));
        draft.push(Point::new(300.0, 150.0));
        let ((x, y, w, h), shape) = to_shape(&draft.path(false)).expect("a shape");
        assert_eq!((x, y, w, h), (100.0, 50.0, 200.0, 100.0));
        assert_eq!(
            shape.commands,
            vec![
                PathCommand::MoveTo([0.0, 0.0]),
                PathCommand::LineTo([1.0, 1.0])
            ]
        );
        // A flat line keeps a box 1 px high.
        let mut flat = Draft::default();
        flat.push(Point::new(0.0, 20.0));
        flat.push(Point::new(80.0, 20.0));
        let ((_, _, w, h), _) = to_shape(&flat.path(false)).expect("a shape");
        assert_eq!((w, h), (80.0, 1.0));
    }

    #[test]
    fn s128_03_contours_round_trip_with_a_closed_curve_once() {
        let mut draft = Draft::default();
        draft.push(Point::new(0.0, 0.0));
        draft.pull(Point::new(20.0, -20.0));
        draft.push(Point::new(100.0, 0.0));
        draft.push(Point::new(50.0, 80.0));
        draft.pull_first_in(Point::new(-10.0, 10.0));
        let path = draft.path(true);
        let contours = contours_of(&path);
        assert_eq!(contours.len(), 1);
        assert!(contours[0].closed);
        assert_eq!(
            contours[0].knots.len(),
            3,
            "the closing point is not doubled"
        );
        assert_eq!(path_of(&contours), path);
    }

    #[test]
    fn s128_04_reshaping_keeps_the_points_on_the_page() {
        let mut placement = Placement::new(100.0, 100.0, 200.0, 100.0);
        placement.rotation_deg = 30.0;
        placement.flip.x = true;
        let mut local = BezPath::new();
        local.move_to((0.0, 0.0));
        local.line_to((200.0, 100.0));
        // The end moves out of the box: the box grows.
        let mut moved = BezPath::new();
        moved.move_to((0.0, 0.0));
        moved.line_to((260.0, 140.0));
        let (out, shape) = reshape(&placement, &moved).expect("a shape");
        assert_eq!((out.w, out.h), (260.0, 140.0));
        let page = |p: &Placement, x: f64, y: f64| p.to_transform() * Point::new(x, y);
        let [a, b] = [shape.commands[0], shape.commands[1]].map(|c| match c {
            PathCommand::MoveTo(p) | PathCommand::LineTo(p) => p,
            _ => unreachable!(),
        });
        let start = page(&out, a[0] * out.w, a[1] * out.h);
        let end = page(&out, b[0] * out.w, b[1] * out.h);
        assert!(near(start, page(&placement, 0.0, 0.0)), "{start:?}");
        assert!(near(end, page(&placement, 260.0, 140.0)), "{end:?}");
    }

    #[test]
    fn s128_04_inserting_a_knot_keeps_the_curve() {
        let mut contour = Contour {
            knots: vec![
                Knot {
                    at: Point::new(0.0, 0.0),
                    inn: Vec2::ZERO,
                    out: Vec2::new(30.0, 60.0),
                },
                Knot {
                    at: Point::new(100.0, 0.0),
                    inn: Vec2::new(-30.0, 60.0),
                    out: Vec2::ZERO,
                },
            ],
            closed: false,
        };
        let before = contour.segments()[0];
        let k = insert(&mut contour, 0, 0.3).expect("inserted");
        assert_eq!(k, 1);
        let after = contour.segments();
        assert_eq!(after.len(), 2);
        for i in 0..=10 {
            let t = f64::from(i) / 10.0;
            assert!(near(after[0].eval(t), before.eval(t * 0.3)));
            assert!(near(after[1].eval(t), before.eval(0.3 + t * 0.7)));
        }
    }

    #[test]
    fn s128_04_a_smooth_handle_turns_its_twin() {
        let mut knot = Knot {
            at: Point::new(0.0, 0.0),
            inn: Vec2::new(-10.0, 0.0),
            out: Vec2::new(20.0, 0.0),
        };
        move_handle(&mut knot, Side::Out, Vec2::new(0.0, 40.0), false);
        assert!((knot.inn - Vec2::new(0.0, -10.0)).hypot() < 1e-9);
        move_handle(&mut knot, Side::Out, Vec2::new(40.0, 0.0), true);
        assert!((knot.inn - Vec2::new(0.0, -10.0)).hypot() < 1e-9, "broken");
    }

    #[test]
    fn s128_04_handles_win_over_knots_and_knots_over_segments() {
        let contours = vec![Contour {
            knots: vec![
                Knot {
                    at: Point::new(0.0, 0.0),
                    inn: Vec2::ZERO,
                    out: Vec2::new(4.0, 0.0),
                },
                Knot::corner(Point::new(100.0, 0.0)),
            ],
            closed: false,
        }];
        let p = Point::new(3.0, 0.0);
        assert_eq!(hit(&contours, p, 5.0, &[]), Some(Hit::Knot(0, 0)));
        assert_eq!(
            hit(&contours, p, 5.0, &[(0, 0)]),
            Some(Hit::Handle(0, 0, Side::Out))
        );
        match hit(&contours, Point::new(50.0, 2.0), 5.0, &[]) {
            Some(Hit::Segment(0, 0, t)) => assert!(t > 0.3 && t < 0.7),
            other => panic!("{other:?}"),
        }
        assert_eq!(hit(&contours, Point::new(50.0, 30.0), 5.0, &[]), None);
    }

    #[test]
    fn s128_04_removing_and_toggling_knots() {
        let mut contour = Contour {
            knots: vec![
                Knot::corner(Point::new(0.0, 0.0)),
                Knot::corner(Point::new(50.0, 50.0)),
                Knot::corner(Point::new(100.0, 0.0)),
            ],
            closed: false,
        };
        toggle_smooth(&mut contour, 1);
        let knot = contour.knots[1];
        assert!(knot.smooth());
        assert!((knot.out - Vec2::new(70.710_678_118_654_76 / 3.0, 0.0)).hypot() < 1e-6);
        toggle_smooth(&mut contour, 1);
        assert_eq!(contour.knots[1], Knot::corner(Point::new(50.0, 50.0)));
        assert!(remove(&mut contour, 1));
        assert!(!remove(&mut contour, 0), "an open path keeps two points");
    }

    #[test]
    fn s128_13_reversing_draws_the_same_path_the_other_way() {
        let mut draft = Draft::default();
        draft.push(Point::new(0.0, 0.0));
        draft.pull(Point::new(20.0, 30.0));
        draft.push(Point::new(100.0, 0.0));
        draft.push(Point::new(150.0, 60.0));
        let contour = contours_of(&draft.path(false)).remove(0);
        let back = reverse(&contour);
        assert_eq!(back.knots[0].at, Point::new(150.0, 60.0));
        let (a, b) = (contour.segments(), back.segments());
        for i in 0..=10 {
            let t = f64::from(i) / 10.0;
            assert!(near(a[0].eval(t), b[1].eval(1.0 - t)));
        }
        assert_eq!(reverse(&back), contour);
    }

    #[test]
    fn s128_13_opening_a_closed_contour_keeps_every_segment() {
        let mut draft = Draft::default();
        draft.push(Point::new(0.0, 0.0));
        draft.pull(Point::new(30.0, -20.0));
        draft.push(Point::new(100.0, 0.0));
        draft.push(Point::new(50.0, 80.0));
        let closed = contours_of(&draft.path(true)).remove(0);
        let open = open_at(&closed, 1).expect("opens");
        assert!(!open.closed);
        assert_eq!(open.knots.len(), closed.knots.len() + 1);
        assert_eq!(open.knots[0].at, Point::new(100.0, 0.0));
        assert_eq!(
            open.knots.last().map(|k| k.at),
            Some(Point::new(100.0, 0.0))
        );
        // The same curves, starting one later.
        let (a, b) = (closed.segments(), open.segments());
        for s in 0..3 {
            for i in 0..=4 {
                let t = f64::from(i) / 4.0;
                assert!(near(a[(s + 1) % 3].eval(t), b[s].eval(t)));
            }
        }
        assert!(open_at(&open, 0).is_none());
        assert!(is_end(&open, 0) && is_end(&open, 3) && !is_end(&open, 1));
    }

    #[test]
    fn s128_12_smooth_points_curve_through_and_a_drag_takes_over() {
        let mut draft = Draft::default();
        draft.push_smooth(Point::new(0.0, 0.0));
        draft.push_smooth(Point::new(100.0, 80.0));
        draft.push_smooth(Point::new(200.0, 0.0));
        assert!(draft.knots[1].smooth());
        assert!(draft.last_is_smooth());
        let path = draft.path(false);
        assert!(
            path.elements()
                .iter()
                .all(|e| !matches!(e, PathEl::LineTo(_)))
        );
        // «Esquina» on the last point: no handles; the middle one keeps its.
        draft.corner_last();
        assert_eq!(draft.knots[2], Knot::corner(Point::new(200.0, 0.0)));
        assert!(!draft.last_is_smooth());
        assert!(draft.knots[1].smooth());
        // A drag sets the handles by hand.
        draft.push_smooth(Point::new(300.0, 80.0));
        draft.pull(Point::new(330.0, 80.0));
        assert!(!draft.last_is_smooth());
        assert!((draft.knots[3].out - Vec2::new(30.0, 0.0)).hypot() < 1e-9);
        draft.pop();
        assert_eq!(draft.auto.len(), draft.knots.len());
    }

    #[test]
    fn s128_16_a_double_click_leaves_no_point_on_top_of_another() {
        let mut draft = Draft::default();
        draft.push(Point::new(0.0, 0.0));
        draft.push(Point::new(100.0, 0.0));
        // The second click of the double click, a pixel away.
        draft.push(Point::new(100.5, 0.5));
        draft.drop_repeats(3.0);
        assert_eq!(draft.knots.len(), 2);
        assert_eq!(draft.knots[1].at, Point::new(100.0, 0.0));
        assert!(draft.can_finish());
        // Points apart stay.
        draft.push(Point::new(200.0, 0.0));
        draft.drop_repeats(3.0);
        assert_eq!(draft.knots.len(), 3);
    }
}
