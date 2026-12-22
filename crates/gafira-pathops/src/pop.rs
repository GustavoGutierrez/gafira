//! The two outlines of «Marco con desborde» (spec 162): what the photo is
//! cut by and what the colour fills. One photo and one cut, never two
//! copies, so half-transparent hair keeps its transparency.

use gafira_doc::{FrameNode, ShapeGeometry};
use gafira_geom::{Affine, Point, Rect};
use kurbo::{BezPath, PathEl, Shape as _};

use crate::{Cap, FillRule, Join, Path, PathOpError, StrokeStyle};

/// How exact the operations are, in px of the frame.
const TOLERANCE: f64 = 1e-6;
/// How exact the curves of an ellipse or a rounded corner are.
const CURVES: f64 = 0.01;

/// The outlines of a frame that lets its photo out, in px of its box; both
/// with the non-zero rule.
#[derive(Clone, Debug, PartialEq)]
pub struct PopPaths {
    /// The shape and the part let out, as one: it cuts the photo.
    pub clip: BezPath,
    /// The shape, for its colour. Where the clip follows the shape it goes
    /// a little past it: the clip alone softens that edge, so no colour is
    /// seen round the photo.
    pub fill: BezPath,
}

/// The outline of the shape of `frame` in a box of `w` × `h`.
#[must_use]
pub fn frame_outline(frame: &FrameNode, w: f64, h: f64) -> BezPath {
    let rect = Rect::new(0.0, 0.0, w, h);
    match &frame.clip_shape {
        ShapeGeometry::Path(path) => {
            use gafira_doc::PathCommand;
            let at = |[x, y]: [f64; 2]| Point::new(x * w, y * h);
            path.commands
                .iter()
                .map(|command| match *command {
                    PathCommand::MoveTo(p) => PathEl::MoveTo(at(p)),
                    PathCommand::LineTo(p) => PathEl::LineTo(at(p)),
                    PathCommand::QuadTo(c, p) => PathEl::QuadTo(at(c), at(p)),
                    PathCommand::CubicTo(a, b, p) => PathEl::CurveTo(at(a), at(b), at(p)),
                    PathCommand::Close => PathEl::ClosePath,
                })
                .collect()
        }
        ShapeGeometry::Ellipse => kurbo::Ellipse::from_rect(rect).to_path(CURVES),
        ShapeGeometry::Rect => {
            let radius = frame.corner_radius.clamp(0.0, w.min(h).max(0.0) / 2.0);
            kurbo::RoundedRect::from_rect(rect, radius).to_path(CURVES)
        }
    }
}

/// The outlines of `frame` in a box of `w` × `h`, drawn at `scale` device
/// px per px of the box; `None` when it does not let its photo out.
#[must_use]
pub fn pop_paths(frame: &FrameNode, (w, h): (f64, f64), scale: f64) -> Option<PopPaths> {
    frame.pop.as_ref()?;
    if !(w > 0.0 && h > 0.0) {
        return None;
    }
    let shape = frame_outline(frame, w, h);
    let shape = Path::new(shape, FillRule::NonZero).close_subpaths();
    let out = released(frame, &shape, (w, h)).unwrap_or_else(|_| empty());
    let clip = shape
        .union(&out, TOLERANCE)
        .map_or_else(|_| shape.as_bez_path().clone(), |p| p.as_bez_path().clone());
    let band = 3.0 / scale.clamp(1e-3, 1e3);
    let fill = filled(&shape, &out, band)
        .map_or_else(|_| shape.as_bez_path().clone(), |p| p.as_bez_path().clone());
    Some(PopPaths { clip, fill })
}

fn empty() -> Path {
    Path::new(BezPath::new(), FillRule::NonZero)
}

/// The part let out: the guide without the holes of the shape, then each
/// zone drawn by hand in its order.
fn released(frame: &FrameNode, shape: &Path, (w, h): (f64, f64)) -> Result<Path, PathOpError> {
    let Some(pop) = &frame.pop else {
        return Ok(empty());
    };
    let Some(photo) = frame.turned_photo(w, h) else {
        return Ok(empty());
    };
    // A little past the photo, so its own edge is not softened twice.
    let photo = photo.inflate(4.0, 4.0);
    let mut out = match pop.released((w, h), photo) {
        Some(rect) => Path::new(rect.to_path(CURVES), FillRule::NonZero),
        None => empty(),
    };
    if !out.is_empty() && shape.subpath_count() > 1 {
        let mut whole = empty();
        for part in subpaths(shape.as_bez_path()) {
            whole = whole.union(&Path::new(part, FillRule::NonZero), TOLERANCE)?;
        }
        out = out.difference(&whole.difference(shape, TOLERANCE)?, TOLERANCE)?;
    }
    for edit in &pop.edits {
        let mut zone = BezPath::new();
        for (i, p) in edit.points.iter().enumerate() {
            let at = Point::new(p[0] * w, p[1] * h);
            if i == 0 {
                zone.move_to(at);
            } else {
                zone.line_to(at);
            }
        }
        zone.close_path();
        let zone = Path::new(zone, FillRule::NonZero);
        out = if edit.show {
            out.union(&zone, TOLERANCE)?
        } else {
            out.difference(&zone, TOLERANCE)?
        };
    }
    Ok(out)
}

/// `shape` and a band of `band` round it where nothing is let out.
fn filled(shape: &Path, out: &Path, band: f64) -> Result<Path, PathOpError> {
    let round = |width: f64| StrokeStyle {
        width,
        cap: Cap::Round,
        join: Join::Round,
    };
    let fine = (band / 20.0).max(TOLERANCE);
    let mut past = shape.stroke_outline(&round(2.0 * band), fine)?;
    if !out.is_empty() {
        let edge = out.stroke_outline(&round(band), fine)?;
        past = past
            .difference(out, TOLERANCE)?
            .difference(&edge, TOLERANCE)?;
    }
    shape.union(&past, TOLERANCE)
}

fn subpaths(path: &BezPath) -> Vec<BezPath> {
    let mut all: Vec<BezPath> = Vec::new();
    for el in path.elements() {
        if matches!(el, PathEl::MoveTo(_)) || all.is_empty() {
            all.push(BezPath::new());
        }
        if let Some(last) = all.last_mut() {
            last.push(*el);
        }
    }
    all.retain(|p| p.elements().len() > 1);
    all
}

/// How much of each pixel of a picture of `w` × `h` is inside of `path`
/// (non-zero), 0 to 255, by rows; `to` takes the path to the picture.
#[must_use]
pub fn coverage(path: &BezPath, to: Affine, (w, h): (u32, u32)) -> Vec<u8> {
    const ROWS: usize = 4;
    let (wide, high) = (w as usize, h as usize);
    let mut lines: Vec<(Point, Point)> = Vec::new();
    let (mut first, mut last) = (Point::ZERO, Point::ZERO);
    kurbo::flatten(to * path.clone(), 0.05, |el| match el {
        PathEl::MoveTo(p) => {
            lines.push((last, first));
            (first, last) = (p, p);
        }
        PathEl::LineTo(p) => {
            lines.push((last, p));
            last = p;
        }
        PathEl::ClosePath => {
            lines.push((last, first));
            last = first;
        }
        PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
    });
    lines.push((last, first));
    // Where each quarter of a row crosses the outline.
    let mut rows: Vec<Vec<(f64, i32)>> = vec![Vec::new(); high * ROWS];
    for (a, b) in lines {
        if a.y == b.y || !(a.is_finite() && b.is_finite()) {
            continue;
        }
        let (top, foot, turn) = if a.y < b.y { (a, b, 1) } else { (b, a, -1) };
        let row = |y: f64| (y * ROWS as f64 - 0.5).ceil().clamp(0.0, rows.len() as f64) as usize;
        let (from, to) = (row(top.y), row(foot.y));
        for (i, crossings) in rows.iter_mut().enumerate().take(to).skip(from) {
            let y = (i as f64 + 0.5) / ROWS as f64;
            let x = top.x + (y - top.y) / (foot.y - top.y) * (foot.x - top.x);
            crossings.push((x, turn));
        }
    }
    let mut out = vec![0u8; wide * high];
    let mut sums = vec![0f64; wide];
    for (y, group) in rows.chunks_mut(ROWS).enumerate() {
        sums.fill(0.0);
        for row in group {
            row.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut inside = 0;
            for pair in row.windows(2) {
                inside += pair[0].1;
                if inside == 0 {
                    continue;
                }
                let (x0, x1) = (pair[0].0.max(0.0), pair[1].0.min(w.into()));
                if x1 <= x0 {
                    continue;
                }
                let (from, to) = (x0 as usize, (x1.ceil() as usize).min(wide));
                for (x, sum) in sums.iter_mut().enumerate().take(to).skip(from) {
                    *sum += (x1.min(x as f64 + 1.0) - x0.max(x as f64)).max(0.0);
                }
            }
        }
        for (x, sum) in sums.iter().enumerate() {
            out[y * wide + x] = (sum / ROWS as f64 * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}
