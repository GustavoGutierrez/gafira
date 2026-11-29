//! «Contorno» (spec 123, D-136): the geometry of an outline along the
//! silhouette of an element. The silhouette is a coverage on a grid; its
//! signed distance gives level curves at any distance from the edge, and
//! the line, its rings and its ornaments are closed polygons on that grid,
//! filled with the non-zero rule. The caller maps the grid to the page and
//! fills the polygons as vector paths.

use gafira_doc::{OutlineFinish, OutlineKind, OutlinePosition, OutlineShape};

use crate::finish::signed_distance;

/// A point on the grid, in its px.
pub type Pt = (f64, f64);

/// Which colour of the outline a piece takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// The colour, or the gradient.
    First,
    /// The second colour (sticker edge, alternate bands).
    Second,
}

/// A piece of the outline: closed polygons on the grid, filled with the
/// non-zero rule, in one ink at `alpha` times the opacity.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub polygons: Vec<Vec<Pt>>,
    pub ink: Ink,
    pub alpha: f32,
}

/// The coverage of `polygons` (non-zero) on a `w` × `h` grid, with four
/// rows of samples per px and exact spans across.
#[must_use]
pub fn fill(polygons: &[Vec<Pt>], w: usize, h: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; w * h];
    const SUB: usize = 4;
    let mut crossings: Vec<(f64, i32)> = Vec::new();
    for y in 0..h {
        for s in 0..SUB {
            let sy = y as f64 + (s as f64 + 0.5) / SUB as f64;
            crossings.clear();
            for poly in polygons {
                let n = poly.len();
                for i in 0..n {
                    let (a, b) = (poly[i], poly[(i + 1) % n]);
                    if (a.1 <= sy) == (b.1 <= sy) {
                        continue;
                    }
                    let t = (sy - a.1) / (b.1 - a.1);
                    let x = a.0 + t * (b.0 - a.0);
                    crossings.push((x, if b.1 > a.1 { 1 } else { -1 }));
                }
            }
            crossings.sort_by(|p, q| p.0.total_cmp(&q.0));
            let mut winding = 0;
            for k in 0..crossings.len() {
                let before = winding;
                winding += crossings[k].1;
                if before == 0 && winding != 0 {
                    // A span opens here; it closes where the winding is 0.
                    let x0 = crossings[k].0;
                    let mut wnd = winding;
                    let mut x1 = x0;
                    for c in &crossings[k + 1..] {
                        wnd += c.1;
                        if wnd == 0 {
                            x1 = c.0;
                            break;
                        }
                    }
                    span(&mut out[y * w..(y + 1) * w], x0, x1, 1.0 / SUB as f32);
                }
            }
        }
    }
    out
}

/// Adds `amount` over `[x0, x1)` of a row, with the partial px at its ends.
fn span(row: &mut [f32], x0: f64, x1: f64, amount: f32) {
    let w = row.len() as f64;
    let (x0, x1) = (x0.clamp(0.0, w), x1.clamp(0.0, w));
    if x1 <= x0 {
        return;
    }
    let (i0, i1) = (x0.floor() as usize, x1.floor() as usize);
    if i0 == i1 {
        row[i0.min(row.len() - 1)] += amount * (x1 - x0) as f32;
        return;
    }
    row[i0] += amount * (1.0 - (x0 - x0.floor())) as f32;
    let end = i1.min(row.len());
    for v in &mut row[i0 + 1..end] {
        *v += amount;
    }
    if i1 < row.len() {
        row[i1] += amount * (x1 - x1.floor()) as f32;
    }
}

/// The closed level curves `d = level` of the signed distance `d` (positive
/// inside) on a `w` × `h` grid, at px centres, with the inside
/// (`d > level`) on the left of the way they run in a y-down grid: outer
/// curves and holes turn opposite ways, so the region `d > level` is their
/// non-zero fill.
#[must_use]
pub fn levels(d: &[f32], w: usize, h: usize, level: f32) -> Vec<Vec<Pt>> {
    // A ring of outside around the grid, so every curve closes.
    let (pw, ph) = (w + 2, h + 2);
    let f = |x: usize, y: usize| -> f64 {
        if x == 0 || y == 0 || x > w || y > h {
            -1.0e6
        } else {
            // A hair off the level: a distance that falls on it exactly (a
            // straight edge at a half px) would leave the curve undecided.
            f64::from(d[(y - 1) * w + (x - 1)]) - f64::from(level) - 1.0e-3
        }
    };
    // A point on the edge between two samples, where the field is 0.
    let cut = |(x0, y0): (usize, usize), (x1, y1): (usize, usize)| -> Pt {
        let (a, b) = (f(x0, y0), f(x1, y1));
        let t = if (a - b).abs() > 1e-12 {
            a / (a - b)
        } else {
            0.5
        };
        let t = t.clamp(0.0, 1.0);
        // On the padded grid; shifted to the grid once oriented.
        (
            x0 as f64 + (x1 as f64 - x0 as f64) * t,
            y0 as f64 + (y1 as f64 - y0 as f64) * t,
        )
    };
    // Edge ids: 0 top, 1 right, 2 bottom, 3 left of the cell (x, y).
    let edge_id = |x: usize, y: usize, e: u8| -> u64 {
        // The shared edges of neighbouring cells get one id.
        let (ex, ey, horizontal) = match e {
            0 => (x, y, true),
            2 => (x, y + 1, true),
            3 => (x, y, false),
            _ => (x + 1, y, false),
        };
        ((ey as u64) << 33) | ((ex as u64) << 1) | u64::from(horizontal)
    };
    struct Seg {
        from: (u64, Pt),
        to: (u64, Pt),
    }
    let mut segs: Vec<Seg> = Vec::new();
    for y in 0..ph - 1 {
        for x in 0..pw - 1 {
            let (tl, tr, br, bl) = (f(x, y), f(x + 1, y), f(x + 1, y + 1), f(x, y + 1));
            let inside = [tl > 0.0, tr > 0.0, br > 0.0, bl > 0.0];
            let case = inside
                .iter()
                .enumerate()
                .fold(0u8, |c, (i, v)| c | (u8::from(*v) << i));
            if case == 0 || case == 15 {
                continue;
            }
            let point = |e: u8| -> (u64, Pt) {
                let p = match e {
                    0 => cut((x, y), (x + 1, y)),
                    1 => cut((x + 1, y), (x + 1, y + 1)),
                    2 => cut((x, y + 1), (x + 1, y + 1)),
                    _ => cut((x, y), (x, y + 1)),
                };
                (edge_id(x, y, e), p)
            };
            // The edges each segment joins, running with the inside on its
            // left (y down): tl=1, tr=2, br=4, bl=8.
            let centre = (tl + tr + br + bl) / 4.0 > 0.0;
            let pairs: &[(u8, u8)] = match case {
                1 => &[(0, 3)],
                2 => &[(1, 0)],
                3 => &[(1, 3)],
                4 => &[(2, 1)],
                5 => {
                    if centre {
                        &[(0, 1), (2, 3)]
                    } else {
                        &[(0, 3), (2, 1)]
                    }
                }
                6 => &[(2, 0)],
                7 => &[(2, 3)],
                8 => &[(3, 2)],
                9 => &[(0, 2)],
                10 => {
                    if centre {
                        &[(3, 0), (1, 2)]
                    } else {
                        &[(1, 0), (3, 2)]
                    }
                }
                11 => &[(1, 2)],
                12 => &[(3, 1)],
                13 => &[(0, 1)],
                _ => &[(3, 0)],
            };
            // A corner the segment cuts off, whose side is known: the one
            // its two edges share, or the top-left one for edges facing
            // each other.
            let corner = |a: u8, b: u8| -> (Pt, bool) {
                let (lo, hi) = (a.min(b), a.max(b));
                let (cx, cy, inside_now) = match (lo, hi) {
                    (0, 1) => (x + 1, y, inside[1]),
                    (1, 2) => (x + 1, y + 1, inside[2]),
                    (2, 3) => (x, y + 1, inside[3]),
                    _ => (x, y, inside[0]),
                };
                ((cx as f64, cy as f64), inside_now)
            };
            for (a, b) in pairs {
                let (mut from, mut to) = (point(*a), point(*b));
                let ((cx, cy), corner_inside) = corner(*a, *b);
                let (dx, dy) = (to.1.0 - from.1.0, to.1.1 - from.1.1);
                // On the left of the way it runs, y down.
                let left = (cx - from.1.0) * dy - (cy - from.1.1) * dx > 0.0;
                if left != corner_inside {
                    std::mem::swap(&mut from, &mut to);
                }
                let back = |(id, (px_, py_)): (u64, Pt)| (id, (px_ - 0.5, py_ - 0.5));
                segs.push(Seg {
                    from: back(from),
                    to: back(to),
                });
            }
        }
    }
    // Link the segments: each one starts where another ends.
    let mut by_start: std::collections::BTreeMap<u64, usize> = std::collections::BTreeMap::new();
    for (i, s) in segs.iter().enumerate() {
        by_start.insert(s.from.0, i);
    }
    let mut used = vec![false; segs.len()];
    let mut loops = Vec::new();
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        let mut poly = Vec::new();
        let mut at = start;
        loop {
            used[at] = true;
            poly.push(segs[at].from.1);
            match by_start.get(&segs[at].to.0) {
                Some(&next) if !used[next] => at = next,
                _ => break,
            }
        }
        if poly.len() >= 3 {
            loops.push(poly);
        }
    }
    loops
}

/// `poly` running the other way.
fn reversed(poly: &[Pt]) -> Vec<Pt> {
    poly.iter().rev().copied().collect()
}

/// The region between the level curves at `outer` and `inner` distance
/// outside the edge (`outer` > `inner`; negative inside): the outer
/// curves, and the inner ones reversed, so their non-zero fill is the ring.
fn ring(d: &[f32], (w, h): (usize, usize), (inner, outer): (f32, f32)) -> Vec<Vec<Pt>> {
    let mut out = levels(d, w, h, -outer);
    out.extend(levels(d, w, h, -inner).iter().map(|p| reversed(p)));
    out
}

/// `poly` (closed) with a point every `step` px along it, and the length.
fn resample(poly: &[Pt], step: f64) -> (Vec<Pt>, f64) {
    let n = poly.len();
    let mut length = 0.0;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        length += (b.0 - a.0).hypot(b.1 - a.1);
    }
    if length <= 0.0 {
        return (Vec::new(), 0.0);
    }
    let count = (length / step).round().max(3.0) as usize;
    let step = length / count as f64;
    let mut out = Vec::with_capacity(count);
    let (mut i, mut walked, mut next) = (0usize, 0.0f64, 0.0f64);
    while out.len() < count {
        let (a, b) = (poly[i % n], poly[(i + 1) % n]);
        let seg = (b.0 - a.0).hypot(b.1 - a.1);
        if walked + seg >= next || seg == 0.0 && i > n * 2 {
            let t = if seg > 0.0 {
                (next - walked) / seg
            } else {
                0.0
            };
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            next += step;
        } else {
            walked += seg;
            i += 1;
        }
    }
    (out, length)
}

/// The unit normal at `i` of a closed resampled curve, to its outside
/// (the right of the way it runs, y down).
fn normal(pts: &[Pt], i: usize) -> Pt {
    let n = pts.len();
    let (a, b) = (pts[(i + n - 1) % n], pts[(i + 1) % n]);
    let (tx, ty) = (b.0 - a.0, b.1 - a.1);
    let len = tx.hypot(ty).max(1e-9);
    // Inside is on the left, (ty, −tx) in a y-down grid; the outside is
    // the right.
    (-ty / len, tx / len)
}

/// A closed band `half` wide on each side of the closed curve `pts`: its
/// outer side and its inner side reversed.
fn band(pts: &[Pt], half: f64) -> Vec<Vec<Pt>> {
    let n = pts.len();
    if n < 3 {
        return Vec::new();
    }
    let side = |k: f64| -> Vec<Pt> {
        (0..n)
            .map(|i| {
                let (nx, ny) = normal(pts, i);
                (pts[i].0 + nx * half * k, pts[i].1 + ny * half * k)
            })
            .collect()
    };
    vec![side(1.0), reversed(&side(-1.0))]
}

/// A short stroke from `i0` to `i1` of `pts`, `half` wide each side.
fn dash(pts: &[Pt], (i0, i1): (usize, usize), half: f64) -> Vec<Pt> {
    let n = pts.len();
    let idx: Vec<usize> = (i0..=i1).map(|i| i % n).collect();
    let mut left: Vec<Pt> = Vec::with_capacity(idx.len() * 2);
    for &i in &idx {
        let (nx, ny) = normal(pts, i);
        left.push((pts[i].0 - nx * half, pts[i].1 - ny * half));
    }
    for &i in idx.iter().rev() {
        let (nx, ny) = normal(pts, i);
        left.push((pts[i].0 + nx * half, pts[i].1 + ny * half));
    }
    left
}

/// A shape of `size` centred on `c`, turned to the tangent `(tx, ty)`.
fn stamp(shape: OutlineShape, c: Pt, size: f64, (tx, ty): Pt) -> Vec<Pt> {
    let r = size / 2.0;
    let unit: Vec<Pt> = match shape {
        OutlineShape::Circle => (0..20)
            .map(|k| {
                let a = f64::from(k) / 20.0 * std::f64::consts::TAU;
                (a.cos(), a.sin())
            })
            .collect(),
        OutlineShape::Square => vec![(-0.8, -0.8), (0.8, -0.8), (0.8, 0.8), (-0.8, 0.8)],
        OutlineShape::Triangle => vec![(0.0, -1.0), (0.87, 0.5), (-0.87, 0.5)],
        OutlineShape::Star => (0..10)
            .map(|k| {
                let a = f64::from(k) / 10.0 * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
                let rr = if k % 2 == 0 { 1.0 } else { 0.45 };
                (rr * a.cos(), rr * a.sin())
            })
            .collect(),
        OutlineShape::Heart => (0..24)
            .map(|k| {
                let t = f64::from(k) / 24.0 * std::f64::consts::TAU;
                let x = 16.0 * t.sin().powi(3);
                let y = -(13.0 * t.cos()
                    - 5.0 * (2.0 * t).cos()
                    - 2.0 * (3.0 * t).cos()
                    - (4.0 * t).cos());
                (x / 17.0, y / 17.0)
            })
            .collect(),
    };
    let len = tx.hypot(ty).max(1e-9);
    let (cs, sn) = (tx / len, ty / len);
    // Upright stamps keep their «up» across the line, not along it.
    let (cs, sn) = (sn, -cs);
    unit.iter()
        .map(|(x, y)| {
            let (x, y) = (x * r, y * r);
            (c.0 + x * cs - y * sn, c.1 + x * sn + y * cs)
        })
        .collect()
}

/// The pieces of `outline` around the silhouette with signed distance `d`
/// on a `w` × `h` grid of `px` grid px per document unit (spec 123).
#[must_use]
pub fn pieces(d: &[f32], (w, h): (usize, usize), outline: &OutlineFinish, px: f64) -> Vec<Piece> {
    let o = outline;
    let width = (o.width * px) as f32;
    let dist = (o.distance * px) as f32;
    // The band of a line, as distances outside the edge.
    let line = |at: f32| -> (f32, f32) {
        match o.position {
            OutlinePosition::Outside => (at, at + width),
            OutlinePosition::Center => (at - width / 2.0, at + width / 2.0),
            OutlinePosition::Inside => (at - width, at),
        }
    };
    let piece = |polygons: Vec<Vec<Pt>>, ink: Ink, alpha: f32| Piece {
        polygons,
        ink,
        alpha,
    };
    let gap = (o.gap * px) as f32;
    let centre_curves = |at: f32| -> Vec<Vec<Pt>> { levels(d, w, h, -at) };
    let middle = {
        let (a, b) = line(dist);
        (a + b) / 2.0
    };
    let step = |v: f64| (v * px).max(1.0);
    let mut out = Vec::new();
    match o.kind {
        OutlineKind::Solid | OutlineKind::Inner | OutlineKind::Offset => {
            out.push(piece(ring(d, (w, h), line(dist)), Ink::First, 1.0));
        }
        OutlineKind::Double => {
            let (a, b) = line(dist);
            out.push(piece(ring(d, (w, h), (a, b)), Ink::First, 1.0));
            let shift = b - a + gap;
            out.push(piece(
                ring(d, (w, h), (a + shift, b + shift)),
                Ink::First,
                1.0,
            ));
        }
        OutlineKind::Bands => {
            let (a, _) = line(dist);
            for k in 0..o.count.clamp(2, 6) {
                let from = a + k as f32 * (width + gap);
                let ink = if k % 2 == 0 { Ink::First } else { Ink::Second };
                out.push(piece(ring(d, (w, h), (from, from + width)), ink, 1.0));
            }
        }
        OutlineKind::Sticker => {
            // The wide band from the edge, and a fine line past it.
            let wide = (dist, dist + width);
            out.push(piece(ring(d, (w, h), wide), Ink::First, 1.0));
            let fine = (2.0 * px as f32).max(1.0);
            out.push(piece(
                ring(d, (w, h), (wide.1, wide.1 + fine)),
                Ink::Second,
                1.0,
            ));
        }
        OutlineKind::Neon => {
            // A soft glow of widening rings, then the line.
            let (a, b) = line(dist);
            for (k, alpha) in [(4.0f32, 0.12f32), (3.0, 0.18), (2.0, 0.26), (1.0, 0.36)] {
                // Outwards only: the element keeps its own colour.
                let spread = k * width;
                out.push(piece(ring(d, (w, h), (a, b + spread)), Ink::First, alpha));
            }
            out.push(piece(ring(d, (w, h), (a, b)), Ink::First, 1.0));
        }
        OutlineKind::Dashed | OutlineKind::Dotted | OutlineKind::Stitched => {
            let mut polys = Vec::new();
            for curve in centre_curves(middle) {
                let (pts, _) = resample(&curve, 1.0);
                let n = pts.len();
                if n < 3 {
                    continue;
                }
                let period = step(o.dash).max(2.0) as usize;
                let on = match o.kind {
                    OutlineKind::Dotted => 0,
                    // Stitches: short dashes, wide gaps.
                    OutlineKind::Stitched => (period * 3 / 5).max(1),
                    _ => (period / 2).max(1),
                };
                let mut i = 0;
                while i + period / 2 < n {
                    if o.kind == OutlineKind::Dotted {
                        polys.push(stamp(
                            OutlineShape::Circle,
                            pts[i],
                            f64::from(width),
                            (1.0, 0.0),
                        ));
                    } else {
                        polys.push(dash(&pts, (i, (i + on).min(n + i)), f64::from(width) / 2.0));
                    }
                    i += period;
                }
            }
            out.push(piece(polys, Ink::First, 1.0));
        }
        OutlineKind::Wavy | OutlineKind::Zigzag => {
            let mut polys = Vec::new();
            let amp = o.amplitude * px;
            for curve in centre_curves(middle) {
                let (pts, length) = resample(&curve, 1.0);
                let n = pts.len();
                if n < 3 {
                    continue;
                }
                // A whole number of waves around the curve, so it closes.
                let waves = (length / step(o.wavelength)).round().max(1.0);
                let moved: Vec<Pt> = (0..n)
                    .map(|i| {
                        let t = i as f64 / n as f64 * waves;
                        let phase = t.fract();
                        let f = if o.kind == OutlineKind::Wavy {
                            (t * std::f64::consts::TAU).sin()
                        } else {
                            // A triangle wave: up, down.
                            1.0 - 4.0 * (phase - 0.5).abs()
                        };
                        let (nx, ny) = normal(&pts, i);
                        (pts[i].0 + nx * amp * f, pts[i].1 + ny * amp * f)
                    })
                    .collect();
                polys.extend(band(&moved, f64::from(width) / 2.0));
            }
            out.push(piece(polys, Ink::First, 1.0));
        }
        OutlineKind::Shapes => {
            let mut polys = Vec::new();
            for curve in centre_curves(middle) {
                let (pts, length) = resample(&curve, 1.0);
                let n = pts.len();
                if n < 3 {
                    continue;
                }
                let count = (length / step(o.dash)).round().max(1.0) as usize;
                for k in 0..count {
                    let i = k * n / count;
                    let (a, b) = (pts[(i + n - 1) % n], pts[(i + 1) % n]);
                    polys.push(stamp(o.shape, pts[i], o.size * px, (b.0 - a.0, b.1 - a.1)));
                }
            }
            out.push(piece(polys, Ink::First, 1.0));
        }
    }
    out.retain(|p| !p.polygons.is_empty());
    out
}

/// How far an outline reaches past the edge of the element, document
/// units: what the box of its element grows by.
#[must_use]
pub fn reach(o: &OutlineFinish) -> f64 {
    let width = o.width;
    let lines = match o.kind {
        OutlineKind::Double => 2.0 * width + o.gap,
        OutlineKind::Bands => f64::from(o.count.clamp(2, 6)) * (width + o.gap),
        OutlineKind::Sticker => width + 2.0,
        OutlineKind::Neon => 5.0 * width,
        OutlineKind::Wavy | OutlineKind::Zigzag => width + o.amplitude,
        OutlineKind::Shapes => o.size,
        _ => width,
    };
    (o.distance.max(0.0) + lines + 2.0).max(2.0)
}

/// The signed distance of the coverage `mask` on a `w` × `h` grid: what
/// [`pieces`] reads.
#[must_use]
pub fn distance(mask: &[f32], w: usize, h: usize) -> Vec<f32> {
    signed_distance(mask, w, h)
}

#[cfg(test)]
#[path = "outline_tests.rs"]
mod tests;
