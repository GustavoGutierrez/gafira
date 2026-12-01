//! The outline of a shape with its style (spec 128): its ends, corners and
//! dashes, and the marks at the ends of an open path, as areas to fill.
//!
//! The render plan and the canvas both fill these areas, so the screen and
//! every export draw the same outline. Each area is filled on its own, so a
//! mark never cancels the winding of the body under it.

use gafira_doc::{LineCap, ShapeStroke, StrokeCap, StrokeDash, StrokeJoin};
use gafira_pathops::{Cap, FillRule, Join, StrokeStyle};
use kurbo::{BezPath, ParamCurve, ParamCurveArclen, PathEl, PathSeg, Point, Shape, Vec2};

/// The flattening tolerance of curves and arcs, in px.
const TOLERANCE: f64 = 0.25;

/// The accuracy of arc lengths, in px.
const ARC_ACCURACY: f64 = 1e-3;

/// The most dots or dashes one outline draws, so a very long path with a
/// thin outline cannot run without end.
const MAX_PIECES: usize = 20_000;

/// The areas the outline `stroke` covers along `outline` (in the same px as
/// the outline), back to front: the body, dashed when it has dashes, then
/// the mark at each end of an open path. Empty for an outline of width 0.
#[must_use]
pub fn stroke_layers(outline: &BezPath, stroke: &ShapeStroke) -> Vec<BezPath> {
    let width = stroke.width;
    if !(width.is_finite() && width > 0.0) {
        return Vec::new();
    }
    let mut subpaths = split(outline);
    if subpaths.is_empty() {
        return Vec::new();
    }
    // The marks sit at the start of the first and the end of the last
    // subpath, when that one is open.
    let mut marks = Vec::new();
    let first_open = !subpaths[0].1;
    let last = subpaths.len() - 1;
    let last_open = !subpaths[last].1;
    let scale = if stroke.mark_size.is_finite() {
        stroke.mark_size.clamp(0.25, 4.0)
    } else {
        1.0
    };
    if first_open
        && stroke.start != LineCap::None
        && let Some((at, dir)) = start_tangent(&subpaths[0].0)
    {
        let reach = mark_reach(stroke.start, width) * scale;
        subpaths[0].0 = trim_start(&subpaths[0].0, reach);
        marks.push((stroke.start, at, -dir));
    }
    if last_open
        && stroke.end != LineCap::None
        && let Some((at, dir)) = start_tangent(&subpaths[last].0.reverse_subpaths())
    {
        let reach = mark_reach(stroke.end, width) * scale;
        let trimmed = trim_start(&subpaths[last].0.reverse_subpaths(), reach);
        subpaths[last].0 = trimmed.reverse_subpaths();
        marks.push((stroke.end, at, -dir));
    }
    let mut body = BezPath::new();
    for (path, _) in &subpaths {
        body.extend(path.elements().iter().copied());
    }
    let style = StrokeStyle {
        width,
        cap: match stroke.cap {
            StrokeCap::Butt => Cap::Butt,
            StrokeCap::Round => Cap::Round,
            StrokeCap::Square => Cap::Square,
        },
        join: match stroke.join {
            StrokeJoin::Miter => Join::Miter,
            StrokeJoin::Round => Join::Round,
            StrokeJoin::Bevel => Join::Bevel,
        },
    };
    let mut out = Vec::new();
    match stroke.dash {
        StrokeDash::Solid => out.extend(stroked(&body, &style)),
        StrokeDash::Dashed => {
            let pattern = [4.0 * width, 2.0 * width];
            out.extend(stroked(
                &dashes(&subpaths, &pattern, stroke.fit_dashes),
                &style,
            ));
        }
        StrokeDash::Dotted => out.extend(dots(&subpaths, width, width / 2.0, 2.0 * width)),
        StrokeDash::DashDot => {
            let pattern = [4.0 * width, 4.0 * width];
            out.extend(stroked(
                &dashes(&subpaths, &pattern, stroke.fit_dashes),
                &style,
            ));
            for (path, closed) in &subpaths {
                let f = fit_factor(path, &pattern, stroke.fit_dashes);
                out.extend(dots(
                    &[(path.clone(), *closed)],
                    width,
                    6.0 * width * f,
                    8.0 * width * f,
                ));
            }
        }
    }
    for (cap, at, out_dir) in marks {
        out.extend(mark_layers_sized(cap, at, out_dir, width, scale));
    }
    out
}

/// The area `width` px wide along `path`, with `style`'s ends and corners;
/// `None` when the path is empty or out of range.
fn stroked(path: &BezPath, style: &StrokeStyle) -> Option<BezPath> {
    if path.elements().len() < 2 {
        return None;
    }
    gafira_pathops::Path::new(path.clone(), FillRule::NonZero)
        .stroke_outline(style, TOLERANCE)
        .ok()
        .map(|path| path.as_bez_path().clone())
}

/// Each subpath cut into dashes of `pattern`; fitted, the pattern of each
/// is stretched or shrunk so it ends on a whole dash.
fn dashes(subpaths: &[(BezPath, bool)], pattern: &[f64], fit: bool) -> BezPath {
    let mut out = BezPath::new();
    for (path, _) in subpaths {
        let f = fit_factor(path, pattern, fit);
        let scaled: Vec<f64> = pattern.iter().map(|v| v * f).collect();
        out.extend(dashed(path, &scaled).elements().iter().copied());
    }
    out
}

/// How much `pattern` (on, off) stretches along `path` so it ends on a whole
/// dash, within a fifth either way; 1 when not fitted or out of reach.
fn fit_factor(path: &BezPath, pattern: &[f64], fit: bool) -> f64 {
    let period: f64 = pattern.iter().sum();
    let gap = pattern.last().copied().unwrap_or(0.0);
    if !fit || period.is_nan() || period <= 0.0 {
        return 1.0;
    }
    let length = path.segments().map(|s| s.arclen(ARC_ACCURACY)).sum::<f64>();
    let count = ((length + gap) / period).round().max(1.0);
    // `count` dashes and one gap fewer fill the length exactly.
    let f = length / (count * period - gap);
    if (0.8..=1.2).contains(&f) { f } else { 1.0 }
}

/// `path` cut into dashes of `pattern` (on, off, …), measured along it.
fn dashed(path: &BezPath, pattern: &[f64]) -> BezPath {
    let mut out = BezPath::new();
    let mut count = 0;
    for el in kurbo::dash(path.elements().iter().copied(), 0.0, pattern) {
        if matches!(el, PathEl::MoveTo(_)) {
            count += 1;
            if count > MAX_PIECES {
                break;
            }
        }
        out.push(el);
    }
    out
}

/// Round dots `width` wide along each subpath, the first `first` px from
/// its start and then one every `every` px.
fn dots(subpaths: &[(BezPath, bool)], width: f64, first: f64, every: f64) -> Vec<BezPath> {
    let mut out = BezPath::new();
    let mut count = 0;
    for (path, _) in subpaths {
        for at in points_along(path, first, every) {
            count += 1;
            if count > MAX_PIECES {
                break;
            }
            out.extend(kurbo::Circle::new(at, width / 2.0).path_elements(TOLERANCE));
        }
    }
    if out.elements().is_empty() {
        Vec::new()
    } else {
        vec![out]
    }
}

/// The points `first`, `first + every`, … px along `path`, up to its length.
fn points_along(path: &BezPath, first: f64, every: f64) -> Vec<Point> {
    let mut out = Vec::new();
    if every.is_nan() || every <= 0.0 {
        return out;
    }
    let mut next = first;
    let mut walked = 0.0;
    for seg in path.segments() {
        let length = seg.arclen(ARC_ACCURACY);
        while next <= walked + length && out.len() < MAX_PIECES {
            let t = if length > 0.0 {
                seg.inv_arclen(next - walked, ARC_ACCURACY)
            } else {
                0.0
            };
            out.push(seg.eval(t));
            next += every;
        }
        walked += length;
    }
    out
}

/// The subpaths of `path`, each with whether it is closed.
fn split(path: &BezPath) -> Vec<(BezPath, bool)> {
    let mut out: Vec<(BezPath, bool)> = Vec::new();
    for el in path.elements() {
        match el {
            PathEl::MoveTo(_) => out.push((BezPath::from_vec(vec![*el]), false)),
            PathEl::ClosePath => {
                if let Some(last) = out.last_mut() {
                    last.0.push(*el);
                    last.1 = true;
                }
            }
            _ => {
                if let Some(last) = out.last_mut() {
                    last.0.push(*el);
                }
            }
        }
    }
    out.retain(|(path, _)| path.elements().len() > 1);
    out
}

/// Where the subpath `path` starts and the unit direction it leaves in,
/// taken from the first control or point apart from the start; `None`
/// when every point is the start.
pub(crate) fn start_tangent(path: &BezPath) -> Option<(Point, Vec2)> {
    let mut elements = path.elements().iter();
    let Some(PathEl::MoveTo(start)) = elements.next() else {
        return None;
    };
    for el in elements {
        let points: &[Point] = match el {
            PathEl::LineTo(p) => std::slice::from_ref(p),
            PathEl::QuadTo(a, b) => &[*a, *b],
            PathEl::CurveTo(a, b, c) => &[*a, *b, *c],
            PathEl::MoveTo(_) | PathEl::ClosePath => return None,
        };
        for p in points {
            let d = *p - *start;
            let length = d.hypot();
            if length > 1e-9 {
                return Some((*start, d / length));
            }
        }
    }
    None
}

/// `path` without its first `length` px, measured along it.
fn trim_start(path: &BezPath, length: f64) -> BezPath {
    if length.is_nan() || length <= 0.0 {
        return path.clone();
    }
    let mut out = BezPath::new();
    let mut left = length;
    let mut started = false;
    for seg in path.segments() {
        if started {
            out.push(seg.as_path_el());
            continue;
        }
        let seg_length = seg.arclen(ARC_ACCURACY);
        if left >= seg_length {
            left -= seg_length;
            continue;
        }
        let t = seg.inv_arclen(left, ARC_ACCURACY);
        let rest: PathSeg = seg.subsegment(t..1.0);
        out.move_to(rest.start());
        out.push(rest.as_path_el());
        started = true;
    }
    out
}

/// The size of the marks of an outline `width` px wide.
fn mark_size(width: f64) -> f64 {
    (width * 2.5).max(5.0)
}

/// How far the mark `cap` reaches back along the outline from its end, so
/// the body stops where a hollow mark starts.
pub(crate) fn mark_reach(cap: LineCap, width: f64) -> f64 {
    match cap {
        LineCap::None | LineCap::Arrow | LineCap::Bar => 0.0,
        LineCap::Circle
        | LineCap::CircleFilled
        | LineCap::Diamond
        | LineCap::DiamondFilled
        | LineCap::Square
        | LineCap::SquareFilled => mark_size(width),
    }
}

/// The areas of the mark `cap` at the end `at` of an outline `width` px
/// wide that leaves in the unit direction `out_dir`.
pub(crate) fn mark_layers(cap: LineCap, at: Point, out_dir: Vec2, width: f64) -> Vec<BezPath> {
    mark_layers_sized(cap, at, out_dir, width, 1.0)
}

/// [`mark_layers`] at `scale` times the usual size.
fn mark_layers_sized(
    cap: LineCap,
    at: Point,
    out_dir: Vec2,
    width: f64,
    scale: f64,
) -> Vec<BezPath> {
    let size = mark_size(width) * scale;
    let normal = Vec2::new(-out_dir.y, out_dir.x);
    let style = StrokeStyle {
        width,
        cap: Cap::Butt,
        join: Join::Miter,
    };
    let stroke = |path: &BezPath| stroked(path, &style);
    let mut out = Vec::new();
    match cap {
        LineCap::None => {}
        LineCap::Arrow => {
            let back = at - out_dir * size * 1.6;
            let mut arrow = BezPath::new();
            arrow.move_to(back + normal * size);
            arrow.line_to(at);
            arrow.line_to(back - normal * size);
            out.extend(stroke(&arrow));
        }
        LineCap::Circle | LineCap::CircleFilled => {
            let centre = at - out_dir * size;
            let circle = kurbo::Circle::new(centre, size).to_path(TOLERANCE);
            if cap == LineCap::CircleFilled {
                out.push(circle.clone());
            }
            out.extend(stroke(&circle));
        }
        LineCap::Bar => {
            let mut bar = BezPath::new();
            bar.move_to(at + normal * size);
            bar.line_to(at - normal * size);
            out.extend(stroke(&bar));
        }
        LineCap::Diamond | LineCap::DiamondFilled => {
            let centre = at - out_dir * size;
            let mut diamond = BezPath::new();
            diamond.move_to(at);
            diamond.line_to(centre + normal * size);
            diamond.line_to(centre - out_dir * size);
            diamond.line_to(centre - normal * size);
            diamond.close_path();
            if cap == LineCap::DiamondFilled {
                out.push(diamond.clone());
            }
            out.extend(stroke(&diamond));
        }
        LineCap::Square | LineCap::SquareFilled => {
            let centre = at - out_dir * size;
            let half = size * 0.8;
            let mut square = BezPath::new();
            for (i, (u, v)) in [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)]
                .into_iter()
                .enumerate()
            {
                let p = centre + out_dir * (half * u) + normal * (half * v);
                if i == 0 {
                    square.move_to(p);
                } else {
                    square.line_to(p);
                }
            }
            square.close_path();
            if cap == LineCap::SquareFilled {
                out.push(square.clone());
            }
            out.extend(stroke(&square));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_color::{Color, Rgba};

    fn pen(width: f64) -> ShapeStroke {
        ShapeStroke::new(Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0)), width)
    }

    fn line(length: f64) -> BezPath {
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        path.line_to((length, 0.0));
        path
    }

    fn area(paths: &[BezPath]) -> f64 {
        paths.iter().map(|p| p.area().abs()).sum()
    }

    #[test]
    fn s128_10_a_solid_outline_covers_its_length_times_its_width() {
        let layers = stroke_layers(&line(100.0), &pen(2.0));
        assert_eq!(layers.len(), 1);
        assert!((area(&layers) - 200.0).abs() < 1.0, "{}", area(&layers));
        // A round cap adds a half circle at each end.
        let round = ShapeStroke {
            cap: StrokeCap::Round,
            ..pen(2.0)
        };
        let expected = 200.0 + std::f64::consts::PI;
        assert!((area(&stroke_layers(&line(100.0), &round)) - expected).abs() < 1.0);
    }

    #[test]
    fn s128_10_dashes_follow_the_length_not_the_parameter() {
        // Dashes 8 on, 4 off along 120 px: ten dashes, 80 px drawn.
        let dashed = ShapeStroke {
            dash: StrokeDash::Dashed,
            ..pen(2.0)
        };
        let layers = stroke_layers(&line(120.0), &dashed);
        assert!((area(&layers) - 160.0).abs() < 1.0, "{}", area(&layers));
        // The same on a curve whose parameter runs fast at one end.
        let mut curve = BezPath::new();
        curve.move_to((0.0, 0.0));
        curve.curve_to((1.0, 0.0), (2.0, 0.0), (120.0, 0.0));
        let layers = stroke_layers(&curve, &dashed);
        assert!((area(&layers) - 160.0).abs() < 2.0, "{}", area(&layers));
    }

    #[test]
    fn s128_10_dots_are_round_and_one_per_two_widths() {
        let dotted = ShapeStroke {
            dash: StrokeDash::Dotted,
            ..pen(2.0)
        };
        let layers = stroke_layers(&line(40.0), &dotted);
        // At 1, 5, 9, …, 37: ten dots of radius 1.
        let expected = 10.0 * std::f64::consts::PI;
        assert!((area(&layers) - expected).abs() < 0.5, "{}", area(&layers));
    }

    #[test]
    fn s128_10_marks_sit_on_open_ends_only() {
        let arrow = ShapeStroke {
            end: LineCap::Arrow,
            start: LineCap::CircleFilled,
            ..pen(2.0)
        };
        assert_eq!(stroke_layers(&line(100.0), &arrow).len(), 1 + 1 + 2);
        let mut closed = line(100.0);
        closed.line_to((50.0, 50.0));
        closed.close_path();
        assert_eq!(stroke_layers(&closed, &arrow).len(), 1);
    }

    #[test]
    fn s128_10_a_hollow_mark_cuts_the_body_back() {
        let ring = ShapeStroke {
            end: LineCap::Circle,
            ..pen(2.0)
        };
        let layers = stroke_layers(&line(100.0), &ring);
        // The body stops where the ring starts: 100 − 5 px long.
        let body = layers[0].bounding_box();
        assert!((body.x1 - 95.0).abs() < 0.01, "{body:?}");
    }

    #[test]
    fn s128_10_the_start_tangent_skips_a_handle_on_the_point() {
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        path.curve_to((0.0, 0.0), (0.0, 10.0), (0.0, 20.0));
        let (_, dir) = start_tangent(&path).expect("a direction");
        assert!((dir - Vec2::new(0.0, 1.0)).hypot() < 1e-9);
        let mut still = BezPath::new();
        still.move_to((3.0, 3.0));
        still.line_to((3.0, 3.0));
        assert!(start_tangent(&still).is_none());
    }

    #[test]
    fn s128_10_nothing_for_a_zero_width() {
        assert!(stroke_layers(&line(10.0), &pen(0.0)).is_empty());
    }

    #[test]
    fn s128_14_fitted_dashes_end_on_a_whole_dash() {
        // 125 px of 8 on, 4 off: unfitted, the last dash is 5 px long;
        // fitted, every dash is as long, the last one too.
        let lengths = |fit: bool| -> Vec<f64> {
            let path = dashes(&[(line(125.0), false)], &[8.0, 4.0], fit);
            path.segments().map(|s| s.arclen(1e-6)).collect()
        };
        // kurbo hands the first dash last; the order does not matter.
        let loose = lengths(false);
        let shortest = loose.iter().copied().fold(f64::MAX, f64::min);
        assert!((shortest - 5.0).abs() < 1e-6, "{loose:?}");
        let fitted = lengths(true);
        let first = fitted[0];
        assert!(
            fitted.iter().all(|l| (l - first).abs() < 1e-6),
            "{fitted:?}"
        );
        assert!((first - 8.0).abs() < 8.0 * 0.2);
    }

    #[test]
    fn s128_14_marks_grow_with_their_size() {
        let small = ShapeStroke {
            end: LineCap::CircleFilled,
            ..pen(2.0)
        };
        let large = ShapeStroke {
            mark_size: 2.0,
            ..small
        };
        let mark = |s: &ShapeStroke| stroke_layers(&line(100.0), s)[1].bounding_box().height();
        assert!((mark(&large) / mark(&small) - 2.0).abs() < 0.05);
    }

    #[test]
    fn s128_15_ten_thousand_segments_with_dashes_and_dots_stay_bounded() {
        // A long wavy path: every piece is drawn, and no pattern runs past
        // its cap however thin the outline (spec 128, V4).
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        for i in 0..10_000 {
            let x = f64::from(i) * 10.0;
            path.curve_to((x + 3.0, 8.0), (x + 7.0, -8.0), (x + 10.0, 0.0));
        }
        for dash in [StrokeDash::Solid, StrokeDash::Dashed, StrokeDash::DashDot] {
            let layers = stroke_layers(&path, &ShapeStroke { dash, ..pen(2.0) });
            assert!(!layers.is_empty(), "{dash:?}");
        }
        // Round ends and corners, the pen's own, refine their arcs too.
        let round = stroke_layers(
            &path,
            &ShapeStroke {
                cap: StrokeCap::Round,
                join: StrokeJoin::Round,
                ..pen(2.0)
            },
        );
        assert_eq!(round.len(), 1);
        let dotted = stroke_layers(
            &path,
            &ShapeStroke {
                dash: StrokeDash::Dotted,
                ..pen(0.01)
            },
        );
        let dots = dotted[0]
            .elements()
            .iter()
            .filter(|e| matches!(e, PathEl::MoveTo(_)))
            .count();
        assert!(dots <= MAX_PIECES, "{dots}");
    }
}
