//! How a line runs between its ends (spec 152): straight through its bends,
//! curved through them, or in elbows that leave each shape straight out of
//! its side and go around both shapes.

use gafira_geom::{Point, Rect, Vec2};
use serde::{Deserialize, Serialize};

use crate::{LineEnd, LineNode, NodeKind, Page, Placement};

/// How long an elbow runs straight out of a shape before it turns, in px.
pub const ELBOW_STUB: f64 = 20.0;

/// The radius the corners of an elbow are rounded to, at most, in px.
pub const ELBOW_RADIUS: f64 = 10.0;

/// What a turn of an elbow costs when routes are compared, in px of length.
const TURN_COST: f64 = 2.0 * ELBOW_STUB;

/// Shorter than this, two points are one, in px.
const EPS: f64 = 1e-6;

/// How a line runs between its ends (spec 152).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineRoute {
    /// Straight segments through its bends.
    #[default]
    Straight,
    /// A smooth curve through its bends.
    Curved,
    /// Across and down only, out of each shape's side and around both.
    Elbow,
}

impl LineRoute {
    pub(crate) fn is_straight(&self) -> bool {
        *self == Self::Straight
    }
}

/// A middle segment of an elbow moved across itself by `by` px (spec 152).
/// It holds while the route has `of` segments; `segment` counts from the
/// start, and the first and last never move.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SegmentShift {
    pub segment: u32,
    pub of: u32,
    pub by: f64,
}

/// Where a bend `[t, n]` lies for a line with `ends`: `t` along the line
/// from its start and `n` across it (to its right on the page, whose y
/// runs down), both in lengths of the line. A bend kept this way follows
/// its ends.
#[must_use]
pub fn bend_point([a, b]: [Point; 2], [t, n]: [f64; 2]) -> Point {
    let d = b - a;
    a + d * t + Vec2::new(-d.y, d.x) * n
}

/// The bend `[t, n]` at `p` for a line with `ends` (the inverse of
/// [`bend_point`]); `[0, 0]` when the ends are one point.
#[must_use]
pub fn bend_of([a, b]: [Point; 2], p: Point) -> [f64; 2] {
    let d = b - a;
    let len2 = d.hypot2();
    if len2 <= EPS * EPS {
        return [0.0, 0.0];
    }
    let v = p - a;
    [v.dot(d) / len2, v.dot(Vec2::new(-d.y, d.x)) / len2]
}

/// The route a line takes, in page px.
#[derive(Clone, Debug, PartialEq)]
pub struct LinePath {
    /// The ends and the points between them: the bends of a straight or a
    /// curved line, the corners of an elbow.
    pub points: Vec<Point>,
    /// Drawn as a smooth curve through `points`.
    pub curved: bool,
    /// An elbow: its corners are rounded when drawn.
    pub elbow: bool,
}

/// One piece of the outline of a route, from where the last one ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RoutePiece {
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
}

impl LinePath {
    /// The pieces that draw the route from `points[0]`: a cubic through
    /// each pair of points of a curve, rounded corners of up to `radius`
    /// px on an elbow, straight lines otherwise.
    #[must_use]
    pub fn pieces(&self, radius: f64) -> Vec<RoutePiece> {
        let p = &self.points;
        if p.len() < 2 {
            return Vec::new();
        }
        if self.curved {
            return self
                .cubics()
                .into_iter()
                .map(|[_, c1, c2, e]| RoutePiece::Cubic(c1, c2, e))
                .collect();
        }
        if !self.elbow || radius <= 0.0 {
            return p[1..].iter().map(|q| RoutePiece::Line(*q)).collect();
        }
        let mut out = Vec::new();
        for i in 1..p.len() - 1 {
            let (u, v, w) = (p[i - 1], p[i], p[i + 1]);
            let (din, dout) = (v - u, w - v);
            let r = radius.min(din.hypot() / 2.0).min(dout.hypot() / 2.0);
            if r <= EPS {
                out.push(RoutePiece::Line(v));
                continue;
            }
            out.push(RoutePiece::Line(v - din.normalize() * r));
            out.push(RoutePiece::Quad(v, v + dout.normalize() * r));
        }
        out.push(RoutePiece::Line(p[p.len() - 1]));
        out
    }

    /// The cubic from each point to the next: through all of them, smooth
    /// (Catmull-Rom) for a curve; straight for the others.
    #[must_use]
    pub fn cubics(&self) -> Vec<[Point; 4]> {
        let p = &self.points;
        let n = p.len();
        (0..n.saturating_sub(1))
            .map(|i| {
                let (a, b) = (p[i], p[i + 1]);
                if !self.curved {
                    return [a, a.lerp(b, 1.0 / 3.0), a.lerp(b, 2.0 / 3.0), b];
                }
                let before = p[i.saturating_sub(1)];
                let after = p[(i + 2).min(n - 1)];
                [a, a + (b - before) / 6.0, b - (after - a) / 6.0, b]
            })
            .collect()
    }

    /// The route as straight pieces: each curve cut in sixteen, so every
    /// point of `points` is one of them.
    #[must_use]
    pub fn polyline(&self) -> Vec<Point> {
        if !self.curved {
            return self.points.clone();
        }
        let mut out: Vec<Point> = self.points.first().copied().into_iter().collect();
        for c in self.cubics() {
            for k in 1..=16 {
                out.push(cubic_at(&c, f64::from(k) / 16.0));
            }
        }
        out
    }

    /// The length of [`Self::polyline`], in px.
    #[must_use]
    pub fn length(&self) -> f64 {
        self.polyline()
            .windows(2)
            .map(|w| (w[1] - w[0]).hypot())
            .sum()
    }

    /// The point `s` px along the route and the way it runs there.
    #[must_use]
    pub fn at_length(&self, s: f64) -> (Point, Vec2) {
        let line = self.polyline();
        let mut left = s.max(0.0);
        for w in line.windows(2) {
            let d = w[1] - w[0];
            let len = d.hypot();
            if len <= EPS {
                continue;
            }
            if left <= len {
                return (w[0] + d * (left / len), d / len);
            }
            left -= len;
        }
        let last = line.last().copied().unwrap_or(Point::ZERO);
        let dir = line
            .windows(2)
            .rev()
            .map(|w| w[1] - w[0])
            .find(|d| d.hypot() > EPS)
            .map_or(Vec2::new(1.0, 0.0), Vec2::normalize);
        (last, dir)
    }

    /// The point half way along the route, where its words go.
    #[must_use]
    pub fn middle(&self) -> Point {
        self.at_length(self.length() / 2.0).0
    }

    /// The route as drawn, in straight pieces: [`Self::pieces`] with
    /// corners of up to `radius` px, each curve cut in sixteen.
    #[must_use]
    pub fn outline(&self, radius: f64) -> Vec<Point> {
        let Some(&first) = self.points.first() else {
            return Vec::new();
        };
        let mut out = vec![first];
        for piece in self.pieces(radius) {
            let from = out.last().copied().unwrap_or(first);
            match piece {
                RoutePiece::Line(p) => out.push(p),
                RoutePiece::Quad(c, p) => {
                    for k in 1..=8 {
                        let t = f64::from(k) / 8.0;
                        let u = 1.0 - t;
                        out.push(Point::new(
                            u * u * from.x + 2.0 * u * t * c.x + t * t * p.x,
                            u * u * from.y + 2.0 * u * t * c.y + t * t * p.y,
                        ));
                    }
                }
                RoutePiece::Cubic(c1, c2, p) => {
                    for k in 1..=16 {
                        out.push(cubic_at(&[from, c1, c2, p], f64::from(k) / 16.0));
                    }
                }
            }
        }
        out
    }

    /// The middle of each segment, from the start: where it is grabbed to
    /// add a bend or to move an elbow's segment.
    #[must_use]
    pub fn handles(&self) -> Vec<Point> {
        self.cubics().iter().map(|c| cubic_at(c, 0.5)).collect()
    }
}

fn cubic_at([a, b, c, d]: &[Point; 4], t: f64) -> Point {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    Point::new(
        w[0] * a.x + w[1] * b.x + w[2] * c.x + w[3] * d.x,
        w[0] * a.y + w[1] * b.y + w[2] * c.y + w[3] * d.y,
    )
}

/// The axis direction closest to `v`; `None` for a null vector.
fn axis(v: Vec2) -> Option<Vec2> {
    let len = v.hypot();
    if len.is_nan() || len <= EPS {
        return None;
    }
    Some(if v.x.abs() >= v.y.abs() {
        Vec2::new(v.x.signum(), 0.0)
    } else {
        Vec2::new(0.0, v.y.signum())
    })
}

/// The route of an elbow from `start` to `end`, each a point and the way it
/// leaves its shape (outwards; `None`, a loose end: towards the other end),
/// around the shapes `boxes` of the start and of the end: only across and
/// down, out of each side for at least [`ELBOW_STUB`] px (less towards an
/// end closer than that), through no shape, the shortest with the fewest turns. Its corners are its points.
#[must_use]
pub fn elbow_route(
    (a, ha): (Point, Option<Vec2>),
    (b, hb): (Point, Option<Vec2>),
    boxes: [Option<Rect>; 2],
) -> Vec<Point> {
    if (b - a).hypot() <= EPS {
        return vec![a, b];
    }
    let ha = ha
        .and_then(axis)
        .or_else(|| axis(b - a))
        .unwrap_or(Vec2::new(1.0, 0.0));
    let hb = hb
        .and_then(axis)
        .or_else(|| axis(a - b))
        .unwrap_or(Vec2::new(-1.0, 0.0));
    // Straight out for a stub, or less when the other end is closer ahead:
    // half way when both face each other, up to its line otherwise.
    let share = if ha.dot(hb) < -0.5 { 0.5 } else { 1.0 };
    let stub = |ahead: f64| {
        if ahead > EPS {
            ELBOW_STUB.min(ahead * share)
        } else {
            ELBOW_STUB
        }
    };
    let sa = a + ha * stub((b - a).dot(ha));
    let sb = b + hb * stub((a - b).dot(hb));
    // The places a turn may sit: half way first, so a tie keeps the middle.
    let mut xs = vec![(a.x + b.x) / 2.0, (sa.x + sb.x) / 2.0, sa.x, sb.x];
    let mut ys = vec![(a.y + b.y) / 2.0, (sa.y + sb.y) / 2.0, sa.y, sb.y];
    let shapes: Vec<Rect> = boxes.into_iter().flatten().collect();
    for r in &shapes {
        xs.extend([r.x0 - ELBOW_STUB, r.x1 + ELBOW_STUB]);
        ys.extend([r.y0 - ELBOW_STUB, r.y1 + ELBOW_STUB]);
    }
    if let [r, s] = shapes[..] {
        // Half way between the two shapes, when there is a gap.
        if r.x1 < s.x0 || s.x1 < r.x0 {
            xs.insert(0, (r.x1.min(s.x1) + r.x0.max(s.x0)) / 2.0);
        }
        if r.y1 < s.y0 || s.y1 < r.y0 {
            ys.insert(0, (r.y1.min(s.y1) + r.y0.max(s.y0)) / 2.0);
        }
    }
    let mut candidates: Vec<Vec<Point>> = Vec::new();
    for &x in &xs {
        candidates.push(vec![a, sa, Point::new(x, sa.y), Point::new(x, sb.y), sb, b]);
    }
    for &y in &ys {
        candidates.push(vec![a, sa, Point::new(sa.x, y), Point::new(sb.x, y), sb, b]);
    }
    for &x in &xs {
        for &y in &ys {
            candidates.push(vec![
                a,
                sa,
                Point::new(x, sa.y),
                Point::new(x, y),
                Point::new(sb.x, y),
                sb,
                b,
            ]);
            candidates.push(vec![
                a,
                sa,
                Point::new(sa.x, y),
                Point::new(x, y),
                Point::new(x, sb.y),
                sb,
                b,
            ]);
        }
    }
    let mut best: Option<((usize, f64), Vec<Point>)> = None;
    for candidate in candidates {
        let route = simplify(&candidate);
        let faults = faults(&route, ha, hb, &shapes);
        let turns = route.len().saturating_sub(2) as f64;
        let length: f64 = route.windows(2).map(|w| (w[1] - w[0]).hypot()).sum();
        let score = (faults, length + turns * TURN_COST);
        let better = best
            .as_ref()
            .is_none_or(|(s, _)| score.0 < s.0 || (score.0 == s.0 && score.1 < s.1 - 1e-9));
        if better {
            best = Some((score, route));
        }
    }
    best.map_or_else(|| vec![a, b], |(_, route)| route)
}

/// `points` without repeated points or points in the middle of a straight
/// run.
fn simplify(points: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::with_capacity(points.len());
    for &p in points {
        if out.last().is_some_and(|q| (p - *q).hypot() <= EPS) {
            continue;
        }
        if out.len() >= 2 {
            let (u, v) = (out[out.len() - 2], out[out.len() - 1]);
            let (d1, d2) = (v - u, p - v);
            let same_way =
                d1.cross(d2).abs() <= EPS * (d1.hypot() + d2.hypot()) && d1.dot(d2) > 0.0;
            if same_way {
                out.pop();
            }
        }
        out.push(p);
    }
    out
}

/// What is wrong with an elbow `route`: a segment that turns back on the
/// one before, a start not out of its side, an end not into its side, or a
/// segment through a shape.
fn faults(route: &[Point], ha: Vec2, hb: Vec2, shapes: &[Rect]) -> usize {
    let mut faults = 0;
    let n = route.len();
    if n < 2 {
        return 1;
    }
    let dir = |i: usize| (route[i + 1] - route[i]).normalize();
    if (dir(0) - ha).hypot() > 1e-6 {
        faults += 1;
    }
    if (dir(n - 2) + hb).hypot() > 1e-6 {
        faults += 1;
    }
    for i in 0..n - 1 {
        if i + 2 < n && dir(i).dot(dir(i + 1)) < -0.5 {
            faults += 1;
        }
        for r in shapes {
            if crosses(route[i], route[i + 1], *r) {
                faults += 1;
            }
        }
    }
    faults
}

/// Whether the segment `a`–`b` runs through the inside of `r`.
fn crosses(a: Point, b: Point, r: Rect) -> bool {
    let r = r.inset(-0.5);
    if r.width() <= 0.0 || r.height() <= 0.0 {
        return false;
    }
    let (x0, x1) = (a.x.min(b.x), a.x.max(b.x));
    let (y0, y1) = (a.y.min(b.y), a.y.max(b.y));
    x1 > r.x0 && x0 < r.x1 && y1 > r.y0 && y0 < r.y1
}

/// The side of a unit box nearest to `at`, as the way out of it; `None`
/// well inside the box (its centre), where the end leaves by the side
/// facing the other end.
fn side_of(at: [f64; 2]) -> Option<(Vec2, [f64; 2])> {
    let [x, y] = at;
    let sides = [
        (y, Vec2::new(0.0, -1.0), [0.5, 0.0]),
        (1.0 - x, Vec2::new(1.0, 0.0), [1.0, 0.5]),
        (1.0 - y, Vec2::new(0.0, 1.0), [0.5, 1.0]),
        (x, Vec2::new(-1.0, 0.0), [0.0, 0.5]),
    ];
    let (d, out, _) = sides
        .iter()
        .copied()
        .min_by(|p, q| p.0.total_cmp(&q.0))
        .unwrap_or(sides[0]);
    (d < 0.25).then_some((out, at))
}

impl LineNode {
    /// The route of the line placed at `placement` on `page` (spec 152), in
    /// page px, from its start to its end.
    #[must_use]
    pub fn route(&self, page: &Page, placement: &Placement) -> LinePath {
        let ends = self.ends(page, placement);
        match self.route {
            LineRoute::Straight | LineRoute::Curved => {
                let mut points = vec![ends[0]];
                points.extend(self.bends.iter().map(|b| bend_point(ends, *b)));
                points.push(ends[1]);
                LinePath {
                    curved: self.route == LineRoute::Curved && !self.bends.is_empty(),
                    points,
                    elbow: false,
                }
            }
            LineRoute::Elbow => {
                let start = elbow_end(page, &self.start, ends[0], ends[1]);
                let end = elbow_end(page, &self.end, ends[1], start.0);
                let mut points = elbow_route((start.0, start.1), (end.0, end.1), [start.2, end.2]);
                shift(&mut points, &self.shifts);
                LinePath {
                    points,
                    curved: false,
                    elbow: true,
                }
            }
        }
    }
}

/// Where an elbow leaves the shape `end` sticks to: the point (moved to
/// the side facing `other` when it sticks to the middle), the way out and
/// the upright box of the shape; a loose end leaves from `here`.
fn elbow_end(
    page: &Page,
    end: &LineEnd,
    here: Point,
    other: Point,
) -> (Point, Option<Vec2>, Option<Rect>) {
    let Some(attached) = end.attached else {
        return (here, None, None);
    };
    let Some(target) = page.node(attached.node) else {
        return (here, None, None);
    };
    if matches!(target.kind, NodeKind::Line(_)) {
        return (here, None, None);
    }
    let p = &target.base.placement;
    let t = p.to_transform();
    let at = |u: [f64; 2]| t * Point::new(u[0] * p.w, u[1] * p.h);
    let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(at);
    let bounds = corners
        .iter()
        .skip(1)
        .fold(Rect::from_points(corners[0], corners[0]), |r, q| {
            r.union_pt(*q)
        });
    // The way out of a side, on the page: the side's outward direction
    // turned and flipped with the shape.
    let out_of = |out: Vec2, u: [f64; 2]| {
        let from = at(u);
        let to = at([u[0] + out.x * 0.01, u[1] + out.y * 0.01]);
        axis(to - from)
    };
    if let Some((out, u)) = side_of(attached.at) {
        return (here, out_of(out, u), Some(bounds));
    }
    // From the middle: the side whose way out looks most at the other end.
    let sides = [
        (Vec2::new(0.0, -1.0), [0.5, 0.0]),
        (Vec2::new(1.0, 0.0), [1.0, 0.5]),
        (Vec2::new(0.0, 1.0), [0.5, 1.0]),
        (Vec2::new(-1.0, 0.0), [0.0, 0.5]),
    ];
    let towards = other - here;
    let best = sides
        .iter()
        .filter_map(|(out, u)| {
            let point = at(*u);
            let way = out_of(*out, *u)?;
            Some((way.dot(towards), point, way))
        })
        .max_by(|p, q| p.0.total_cmp(&q.0));
    match best {
        Some((_, point, way)) => (point, Some(way), Some(bounds)),
        None => (here, None, Some(bounds)),
    }
}

/// `route` with each shift that still holds applied: a middle segment moved
/// across itself, its two ends with it.
fn shift(route: &mut [Point], shifts: &[SegmentShift]) {
    let segments = route.len().saturating_sub(1);
    for s in shifts {
        let i = s.segment as usize;
        if s.of as usize != segments || i == 0 || i + 1 >= segments || !s.by.is_finite() {
            continue;
        }
        let (p, q) = (route[i], route[i + 1]);
        if (p.y - q.y).abs() <= EPS {
            route[i].y += s.by;
            route[i + 1].y += s.by;
        } else {
            route[i].x += s.by;
            route[i + 1].x += s.by;
        }
    }
}

/// The pieces of the route `line` (straight pieces) outside the box
/// `hole`, in order, each cut where it meets the box: the gap the words of
/// a line leave in it (spec 152).
#[must_use]
pub fn outside(line: &[Point], hole: Rect) -> Vec<Vec<Point>> {
    let inside = |p: Point| p.x > hole.x0 && p.x < hole.x1 && p.y > hole.y0 && p.y < hole.y1;
    let mut out: Vec<Vec<Point>> = Vec::new();
    let mut current: Vec<Point> = Vec::new();
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        // The part of a–b inside the box, as fractions of it (Liang-Barsky).
        let d = b - a;
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        let mut hits = true;
        for (p, q) in [
            (-d.x, a.x - hole.x0),
            (d.x, hole.x1 - a.x),
            (-d.y, a.y - hole.y0),
            (d.y, hole.y1 - a.y),
        ] {
            if p.abs() <= EPS {
                if q <= 0.0 {
                    hits = false;
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    t0 = t0.max(r);
                } else {
                    t1 = t1.min(r);
                }
            }
        }
        let hits = hits && t1 - t0 > EPS;
        if current.is_empty() && !inside(a) {
            current.push(a);
        }
        if !hits {
            current.push(b);
            continue;
        }
        if t0 > EPS {
            current.push(a + d * t0);
        }
        if current.len() >= 2 {
            out.push(std::mem::take(&mut current));
        } else {
            current.clear();
        }
        if t1 < 1.0 - EPS {
            current.push(a + d * t1);
            current.push(b);
        }
    }
    if current.len() >= 2 {
        out.push(current);
    }
    out
}
