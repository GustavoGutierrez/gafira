//! The shapes of a layer at one instant: which paths each fill and stroke
//! paints. A style paints every path before it in its group, those of the
//! groups inside too; a trim cuts them the same way.

use std::f64::consts::{FRAC_PI_2, TAU};

use kurbo::{Affine, BezPath, ParamCurve, ParamCurveArclen, PathEl, PathSeg, Point, Vec2};

use super::prop::Prop;
use super::read::{Figure, Item, Style};

/// The most copies of a repeater.
const MOST_COPIES: f64 = 500.0;
/// The most paths a layer draws at once.
const MOST_RUNS: usize = 20_000;

/// A fill or a stroke with all it paints, in its own space.
pub(crate) struct Painted<'a> {
    pub(crate) style: &'a Style,
    pub(crate) place: Affine,
    pub(crate) opacity: f64,
    pub(crate) path: BezPath,
}

struct Run {
    path: BezPath,
    place: Affine,
    trims: Vec<usize>,
    styles: Vec<usize>,
}

struct Trim {
    from: f64,
    to: f64,
    one_by_one: bool,
}

struct Walk<'a> {
    f: f64,
    styles: Vec<Painted<'a>>,
    runs: Vec<Run>,
    trims: Vec<Trim>,
}

/// What `items` paint at the frame `f`, the first one at the bottom.
pub(crate) fn painted(items: &[Item], f: f64) -> Vec<Painted<'_>> {
    let mut walk = Walk {
        f,
        styles: Vec::new(),
        runs: Vec::new(),
        trims: Vec::new(),
    };
    walk.items(items, (Affine::IDENTITY, 1.0), &[], &[]);
    walk.trim();
    for run in &walk.runs {
        for style in &run.styles {
            let to = &mut walk.styles[*style];
            // A style flattened to nothing paints nothing.
            if to.place.determinant().abs() < 1e-12 {
                continue;
            }
            to.path
                .extend((to.place.inverse() * run.place) * run.path.clone());
        }
    }
    walk.styles
        .retain(|style| !style.path.elements().is_empty());
    walk.styles
}

impl<'a> Walk<'a> {
    fn items(
        &mut self,
        items: &'a [Item],
        (place, opacity): (Affine, f64),
        styles: &[usize],
        trims: &[usize],
    ) {
        let f = self.f;
        let (mut styles, mut trims) = (styles.to_vec(), trims.to_vec());
        // From the bottom up: what comes after an item applies to it.
        for (i, item) in items.iter().enumerate().rev() {
            if self.runs.len() > MOST_RUNS {
                return;
            }
            match item {
                Item::Style(style) => {
                    styles.push(self.styles.len());
                    self.styles.push(Painted {
                        style,
                        place,
                        opacity: opacity * style.opacity.one(f) / 100.0,
                        path: BezPath::new(),
                    });
                }
                Item::Trim {
                    from,
                    to,
                    offset,
                    one_by_one,
                } => {
                    let (a, b) = (from.one(f) / 100.0, to.one(f) / 100.0);
                    let (a, b) = (a.clamp(0.0, 1.0), b.clamp(0.0, 1.0));
                    let turn = offset.one(f) / 360.0;
                    trims.push(self.trims.len());
                    self.trims.push(Trim {
                        from: a.min(b) + turn,
                        to: a.max(b) + turn,
                        one_by_one: *one_by_one,
                    });
                }
                Item::Group { items, place: own } => {
                    let inner = (place * own.at(f), opacity * own.opacity.one(f) / 100.0);
                    self.items(items, inner, &styles, &trims);
                }
                Item::Figure { figure, backwards } => {
                    let mut path = drawn(figure, f);
                    if *backwards {
                        path = path.reverse_subpaths();
                    }
                    self.runs.push(Run {
                        path,
                        place,
                        trims: trims.clone(),
                        styles: styles.clone(),
                    });
                }
                Item::Repeat {
                    copies,
                    offset,
                    below,
                    place: step,
                    first_opacity,
                    last_opacity,
                } => {
                    // Within [0, MOST_COPIES]: the cast is exact enough.
                    let copies = copies.one(f).clamp(0.0, MOST_COPIES).ceil() as u32;
                    let offset = offset.one(f);
                    let (first, last) = (first_opacity.one(f), last_opacity.one(f));
                    for k in 0..copies {
                        // The bottom one first.
                        let k = if *below { copies - 1 - k } else { k };
                        let share = f64::from(k) / f64::from(copies.max(2) - 1);
                        let faded = (first + (last - first) * share) / 100.0;
                        let moved = place * step.repeated(f, f64::from(k) + offset);
                        self.items(&items[..i], (moved, opacity * faded), &styles, &trims);
                    }
                    return;
                }
            }
        }
    }

    /// Cuts the paths, the trim nearest to them first.
    fn trim(&mut self) {
        for (index, trim) in self.trims.iter().enumerate().rev() {
            let mut cut: Vec<&mut Run> = self
                .runs
                .iter_mut()
                .filter(|run| run.trims.contains(&index))
                .collect();
            if !trim.one_by_one {
                for run in cut {
                    run.path = part(&run.path, trim.from, trim.to);
                }
                continue;
            }
            // One after another, in the order they are written.
            cut.reverse();
            let lengths: Vec<f64> = cut.iter().map(|run| length(&run.path)).collect();
            let whole: f64 = lengths.iter().sum();
            if whole <= 0.0 {
                continue;
            }
            let mut gone = 0.0;
            for (run, own) in cut.into_iter().zip(lengths) {
                let mut kept = BezPath::new();
                if own > 0.0 {
                    let floor = trim.from.floor();
                    for lap in [0.0, 1.0] {
                        let on =
                            |at: f64| (((at - floor - lap) * whole - gone) / own).clamp(0.0, 1.0);
                        let (a, b) = (on(trim.from), on(trim.to));
                        if b > a {
                            kept.extend(part(&run.path, a, b));
                        }
                    }
                }
                run.path = kept;
                gone += own;
            }
        }
    }
}

fn length(path: &BezPath) -> f64 {
    path.segments().map(|s| s.arclen(1e-2)).sum()
}

/// The part of `path` from `from` to `to`, shares of its length; past its
/// end it goes on from its start.
fn part(path: &BezPath, from: f64, to: f64) -> BezPath {
    if to - from >= 1.0 - 1e-9 {
        return path.clone();
    }
    if to - from <= 1e-9 {
        return BezPath::new();
    }
    let floor = from.floor();
    let (from, to) = (from - floor, to - floor);
    let segments: Vec<(PathSeg, f64)> = path.segments().map(|s| (s, s.arclen(1e-2))).collect();
    let whole: f64 = segments.iter().map(|(_, l)| l).sum();
    let mut out = BezPath::new();
    let mut last: Option<Point> = None;
    let mut keep = |a: f64, b: f64| {
        let (a, b) = (a * whole, b * whole);
        let mut gone = 0.0;
        for (segment, own) in &segments {
            let (start, end) = ((a - gone).max(0.0), (b - gone).min(*own));
            gone += own;
            if *own <= 0.0 || end - start <= 1e-9 {
                continue;
            }
            let at = |l: f64| {
                if l <= 0.0 {
                    0.0
                } else if l >= *own {
                    1.0
                } else {
                    segment.inv_arclen(l, 1e-2)
                }
            };
            let piece = segment.subsegment(at(start)..at(end));
            // Pieces that touch are one line, with no caps between them.
            if last.is_none_or(|l| (l - piece.start()).hypot() > 1e-3) {
                out.move_to(piece.start());
            }
            out.push(piece.as_path_el());
            last = Some(piece.end());
        }
    };
    if to <= 1.0 {
        keep(from, to);
    } else {
        keep(from, 1.0);
        keep(0.0, to - 1.0);
    }
    out
}

/// The path kept in the numbers of `path` at `f`.
pub(crate) fn path_at(path: &Prop, f: f64) -> BezPath {
    let all = path.at(f);
    let mut out = BezPath::new();
    let Some((closed, all)) = all.split_first() else {
        return out;
    };
    let count = all.len() / 6;
    let at = |block: usize, i: usize| {
        let i = (block * count + i) * 2;
        Vec2::new(all[i], all[i + 1])
    };
    if count == 0 {
        return out;
    }
    let point = |i: usize| at(0, i).to_point();
    out.move_to(point(0));
    let closed = *closed != 0.0;
    for i in 0..if closed { count } else { count - 1 } {
        let next = (i + 1) % count;
        let (out_of, into) = (at(2, i), at(1, next));
        if out_of == Vec2::ZERO && into == Vec2::ZERO {
            out.line_to(point(next));
        } else {
            out.curve_to(point(i) + out_of, point(next) + into, point(next));
        }
    }
    if closed {
        out.close_path();
    }
    out
}

fn drawn(figure: &Figure, f: f64) -> BezPath {
    // The handles of a quarter of a circle.
    const K: f64 = 0.552_284_749_8;
    let mut out = BezPath::new();
    match figure {
        Figure::Path(path) => return path_at(path, f),
        Figure::Ellipse { at, size } => {
            let (cx, cy) = at.two(f);
            let (w, h) = size.two(f);
            let (rx, ry) = (w / 2.0, h / 2.0);
            let p = |x: f64, y: f64| Point::new(cx + x * rx, cy + y * ry);
            // From the top, clockwise.
            out.move_to(p(0.0, -1.0));
            out.curve_to(p(K, -1.0), p(1.0, -K), p(1.0, 0.0));
            out.curve_to(p(1.0, K), p(K, 1.0), p(0.0, 1.0));
            out.curve_to(p(-K, 1.0), p(-1.0, K), p(-1.0, 0.0));
            out.curve_to(p(-1.0, -K), p(-K, -1.0), p(0.0, -1.0));
            out.close_path();
        }
        Figure::Rect { at, size, round } => {
            let (cx, cy) = at.two(f);
            let (w, h) = size.two(f);
            let (x, y) = (w.abs() / 2.0, h.abs() / 2.0);
            let r = round.one(f).clamp(0.0, x.min(y));
            let k = r * (1.0 - K);
            let p = |px: f64, py: f64| Point::new(cx + px, cy + py);
            // From the top right, clockwise.
            out.move_to(p(x, -y + r));
            out.line_to(p(x, y - r));
            if r > 0.0 {
                out.curve_to(p(x, y - k), p(x - k, y), p(x - r, y));
            }
            out.line_to(p(-x + r, y));
            if r > 0.0 {
                out.curve_to(p(-x + k, y), p(-x, y - k), p(-x, y - r));
            }
            out.line_to(p(-x, -y + r));
            if r > 0.0 {
                out.curve_to(p(-x, -y + k), p(-x + k, -y), p(-x + r, -y));
            }
            out.line_to(p(x - r, -y));
            if r > 0.0 {
                out.curve_to(p(x - k, -y), p(x, -y + k), p(x, -y + r));
            }
            out.close_path();
        }
        Figure::Star {
            at,
            points,
            turn,
            outer,
            outer_round,
            inner,
        } => {
            let count = points.one(f).floor().clamp(0.0, 1000.0);
            if count < 2.0 {
                return out;
            }
            let (cx, cy) = at.two(f);
            let sides = if inner.is_some() { count * 2.0 } else { count };
            let (long, long_round) = (outer.one(f), outer_round.one(f) / 100.0);
            let start = turn.one(f).to_radians() - FRAC_PI_2;
            // Each corner and how far its handles go.
            let corner = |i: u32| {
                let short = inner.as_ref().filter(|_| i % 2 == 1);
                let (radius, round) = short.map_or((long, long_round), |(r, round)| {
                    (r.one(f), round.one(f) / 100.0)
                });
                let angle = start + TAU * f64::from(i) / sides;
                let way = Vec2::from_angle(angle);
                let reach = TAU * radius / (sides * if inner.is_some() { 2.0 } else { 4.0 });
                let along = Vec2::new(-way.y, way.x) * reach * round;
                (Point::new(cx, cy) + way * radius, along)
            };
            // At most two thousand: the cast is exact.
            let all: Vec<(Point, Vec2)> = (0..sides as u32).map(corner).collect();
            out.move_to(all[0].0);
            for (i, (from, out_of)) in all.iter().enumerate() {
                let (to, into) = all[(i + 1) % all.len()];
                if *out_of == Vec2::ZERO && into == Vec2::ZERO {
                    out.line_to(to);
                } else {
                    out.curve_to(*from + *out_of, to - into, to);
                }
            }
            out.close_path();
        }
    }
    out
}

/// `path` for the drawing library; none when there is nothing to draw.
pub(crate) fn skia(path: &BezPath) -> Option<tiny_skia::Path> {
    let mut out = tiny_skia::PathBuilder::new();
    for el in path.elements() {
        // Coordinates of a drawing: an f32 is enough for them.
        match *el {
            PathEl::MoveTo(p) => out.move_to(p.x as f32, p.y as f32),
            PathEl::LineTo(p) => out.line_to(p.x as f32, p.y as f32),
            PathEl::QuadTo(a, p) => {
                out.quad_to(a.x as f32, a.y as f32, p.x as f32, p.y as f32);
            }
            PathEl::CurveTo(a, b, p) => out.cubic_to(
                a.x as f32, a.y as f32, b.x as f32, b.y as f32, p.x as f32, p.y as f32,
            ),
            PathEl::ClosePath => out.close(),
        }
    }
    out.finish()
}

#[cfg(test)]
mod tests {
    use kurbo::Shape;

    use super::*;

    fn line() -> BezPath {
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        path.line_to((100.0, 0.0));
        path
    }

    // A trim keeps its part, and one past the end goes on from the start.
    #[test]
    fn s173_p1_a_trim_keeps_its_part() {
        let b = part(&line(), 0.25, 0.5).bounding_box();
        assert!((b.x0 - 25.0).abs() < 0.1 && (b.x1 - 50.0).abs() < 0.1);
        assert!(part(&line(), 0.5, 0.5).elements().is_empty());
        assert_eq!(part(&line(), 0.3, 1.3), line());
        let two = part(&line(), 0.9, 1.1);
        assert!((length(&two) - 20.0).abs() < 0.1);
        assert_eq!(
            two.elements()
                .iter()
                .filter(|e| matches!(e, PathEl::MoveTo(_)))
                .count(),
            2
        );
    }

    // Round shapes start at the top and go clockwise, as a trim expects.
    #[test]
    fn s173_p1_shapes_start_where_a_trim_does() {
        let n = |v: &[f64]| Prop::fixed(v.to_vec());
        let circle = Figure::Ellipse {
            at: n(&[0.0, 0.0]),
            size: n(&[20.0, 20.0]),
        };
        let quarter = part(&drawn(&circle, 0.0), 0.0, 0.25).bounding_box();
        assert!(quarter.x0 > -0.1 && quarter.y1 < 0.1, "{quarter:?}");
        let star = Figure::Star {
            at: n(&[0.0, 0.0]),
            points: n(&[5.0]),
            turn: n(&[0.0]),
            outer: n(&[10.0]),
            outer_round: n(&[0.0]),
            inner: Some((n(&[5.0]), n(&[0.0]))),
        };
        let path = drawn(&star, 0.0);
        assert_eq!(path.segments().count(), 10);
        assert!((path.bounding_box().y0 + 10.0).abs() < 1e-9);
    }
}
