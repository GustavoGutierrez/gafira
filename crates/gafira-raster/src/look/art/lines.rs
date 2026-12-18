//! Line art from a photo (spec 138 §2.1): Canny edges on the lightness,
//! chains of their pixels, short gaps bridged, polylines simplified and
//! straightened, and strokes drawn with coverage.
//!
//! Points are in pixels of the picture, the centre of pixel `(x, y)` at
//! `(x, y)`.

use rayon::prelude::*;

use super::field::{EPS, Plane, gauss_by, gradient, mix, sat};

/// A point in pixels.
pub(super) type Pt = (f32, f32);

/// Thin edges: the pixels on them, with the strength and the direction of
/// their gradient.
pub(super) struct Thin {
    pub w: usize,
    pub h: usize,
    pub on: Vec<bool>,
    /// The gradient per reference pixel after non-maximum suppression.
    pub mag: Vec<f32>,
    /// The unit direction of the gradient.
    pub dir: Vec<[f32; 2]>,
    pub low: f32,
    pub high: f32,
}

impl Thin {
    fn empty(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            on: vec![false; w * h],
            mag: vec![0.0; w * h],
            dir: vec![[0.0; 2]; w * h],
            low: 1.0,
            high: 1.0,
        }
    }

    pub fn is_on(&self, x: isize, y: isize) -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < self.w
            && (y as usize) < self.h
            && self.on[y as usize * self.w + x as usize]
    }
}

/// The neighbour across an edge whose gradient points along `(dx, dy)`:
/// one of four directions.
fn across(dx: f32, dy: f32) -> (isize, isize) {
    const TAN_67: f32 = 2.414;
    if dx.abs() > TAN_67 * dy.abs() {
        (1, 0)
    } else if dy.abs() > TAN_67 * dx.abs() {
        (0, 1)
    } else if dx * dy > 0.0 {
        (1, 1)
    } else {
        (1, -1)
    }
}

/// Canny on `ls` smoothed by `sigma` pixels: the high threshold is the
/// `rank` quantile of the positive suppressed magnitudes, never below
/// `floor` (per reference pixel); the low one is 0.4 of it. A field with no
/// edge above `floor` gives none.
pub(super) fn canny(
    ls: &Plane,
    alpha: &Plane,
    sigma: f32,
    unit: f32,
    rank: f32,
    floor: f32,
) -> Thin {
    let (w, h) = (ls.w, ls.h);
    if w < 3 || h < 3 {
        return Thin::empty(w, h);
    }
    let soft = gauss_by(ls, alpha, sigma.max(0.5));
    let (gx, gy) = gradient(&soft, unit);
    let mag = gx.zip(&gy, f32::hypot);
    let kept: Vec<f32> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            let m = mag.v[i];
            if m <= EPS || alpha.v[i] < 0.02 {
                return 0.0;
            }
            // Pixel positions: the casts are exact.
            let (x, y) = ((i % w) as isize, (i / w) as isize);
            let (sx, sy) = across(gx.v[i], gy.v[i]);
            let ahead = mag.at(x + sx, y + sy);
            let behind = mag.at(x - sx, y - sy);
            if m > ahead && m >= behind { m } else { 0.0 }
        })
        .collect();
    let mut positive: Vec<f32> = kept.iter().copied().filter(|m| *m > 0.0).collect();
    if positive.is_empty() {
        return Thin::empty(w, h);
    }
    let k = ((positive.len() - 1) as f32 * rank.clamp(0.0, 1.0)).round() as usize;
    let (_, quantile, _) = positive.select_nth_unstable_by(k, f32::total_cmp);
    let high = quantile.max(floor);
    let low = 0.4 * high;
    let mut on = vec![false; w * h];
    let mut stack: Vec<usize> = (0..w * h).filter(|i| kept[*i] >= high).collect();
    for i in &stack {
        on[*i] = true;
    }
    while let Some(i) = stack.pop() {
        let (x, y) = ((i % w) as isize, (i / w) as isize);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx as usize >= w || ny as usize >= h {
                    continue;
                }
                let j = ny as usize * w + nx as usize;
                if !on[j] && kept[j] >= low {
                    on[j] = true;
                    stack.push(j);
                }
            }
        }
    }
    let dir = (0..w * h)
        .map(|i| {
            let m = mag.v[i].max(EPS);
            [gx.v[i] / m, gy.v[i] / m]
        })
        .collect();
    Thin {
        w,
        h,
        on,
        mag: kept,
        dir,
        low,
        high,
    }
}

/// The pixels linked to pixel `i`: the four sides, and a corner only when
/// neither side next to it is on, so a staircase is one path.
fn links(thin: &Thin, i: usize, out: &mut Vec<usize>) {
    out.clear();
    let w = thin.w;
    let (x, y) = ((i % w) as isize, (i / w) as isize);
    let index = |x: isize, y: isize| y as usize * w + x as usize;
    for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
        if thin.is_on(x + dx, y + dy) {
            out.push(index(x + dx, y + dy));
        }
    }
    for (dx, dy) in [(1, 1), (-1, 1), (-1, -1), (1, -1)] {
        if thin.is_on(x + dx, y + dy) && !thin.is_on(x + dx, y) && !thin.is_on(x, y + dy) {
            out.push(index(x + dx, y + dy));
        }
    }
}

/// A path of edge pixels.
#[derive(Clone, Debug)]
pub(super) struct Chain {
    pub px: Vec<usize>,
    pub closed: bool,
}

impl Chain {
    pub fn points(&self, w: usize) -> Vec<Pt> {
        // Pixel positions: the casts are exact.
        self.px
            .iter()
            .map(|i| ((i % w) as f32, (i / w) as f32))
            .collect()
    }
}

/// The edge pixels as paths, in a fixed order: first from ends and
/// junctions, then the loops left.
pub(super) fn chains(thin: &Thin) -> Vec<Chain> {
    let n = thin.w * thin.h;
    let mut near = Vec::with_capacity(8);
    let degree: Vec<u8> = (0..n)
        .map(|i| {
            if !thin.on[i] {
                return 0;
            }
            let mut out = Vec::with_capacity(8);
            links(thin, i, &mut out);
            // At most eight.
            out.len() as u8
        })
        .collect();
    let mut used = vec![false; n];
    let mut out = Vec::new();
    for i in 0..n {
        if !thin.on[i] || degree[i] == 2 {
            continue;
        }
        links(thin, i, &mut near);
        if near.is_empty() {
            out.push(Chain {
                px: vec![i],
                closed: false,
            });
            continue;
        }
        let starts = near.clone();
        for j in starts {
            if degree[j] != 2 {
                if j > i {
                    out.push(Chain {
                        px: vec![i, j],
                        closed: false,
                    });
                }
                continue;
            }
            if used[j] {
                continue;
            }
            used[j] = true;
            let mut px = vec![i, j];
            let (mut prev, mut cur) = (i, j);
            loop {
                links(thin, cur, &mut near);
                let Some(next) = near.iter().copied().find(|k| *k != prev) else {
                    break;
                };
                px.push(next);
                if degree[next] != 2 || used[next] {
                    break;
                }
                used[next] = true;
                (prev, cur) = (cur, next);
            }
            out.push(Chain { px, closed: false });
        }
    }
    for i in 0..n {
        if !thin.on[i] || degree[i] != 2 || used[i] {
            continue;
        }
        used[i] = true;
        let mut px = vec![i];
        let (mut prev, mut cur) = (usize::MAX, i);
        let mut closed = false;
        loop {
            links(thin, cur, &mut near);
            let Some(next) = near.iter().copied().find(|k| *k != prev) else {
                break;
            };
            if next == i {
                closed = true;
                break;
            }
            if used[next] {
                break;
            }
            used[next] = true;
            px.push(next);
            (prev, cur) = (cur, next);
        }
        out.push(Chain { px, closed });
    }
    out
}

fn sub(a: Pt, b: Pt) -> Pt {
    (a.0 - b.0, a.1 - b.1)
}

fn dot(a: Pt, b: Pt) -> f32 {
    a.0 * b.0 + a.1 * b.1
}

fn unit(v: Pt) -> Pt {
    let n = v.0.hypot(v.1).max(EPS);
    (v.0 / n, v.1 / n)
}

/// The length of a polyline.
pub(super) fn length(pts: &[Pt]) -> f32 {
    pts.windows(2)
        .map(|p| sub(p[1], p[0]).0.hypot(sub(p[1], p[0]).1))
        .sum()
}

/// An open end of a chain: where it is and the way it points out.
struct End {
    chain: usize,
    last: bool,
    at: Pt,
    out: Pt,
}

/// Joins ends of chains across gaps of at most `reach` pixels when they
/// point at each other, the gradient between them is at least `weak`, and
/// the bridge crosses no other edge (§2.1, item 2).
pub(super) fn bridge(chains: Vec<Chain>, thin: &Thin, reach: f32, weak: f32) -> Vec<Chain> {
    let w = thin.w;
    let mut ends = Vec::new();
    for (c, chain) in chains.iter().enumerate() {
        if chain.closed || chain.px.len() < 4 {
            continue;
        }
        let pts = chain.points(w);
        let k = pts.len().min(5) - 1;
        ends.push(End {
            chain: c,
            last: false,
            at: pts[0],
            out: unit(sub(pts[0], pts[k])),
        });
        let l = pts.len() - 1;
        ends.push(End {
            chain: c,
            last: true,
            at: pts[l],
            out: unit(sub(pts[l], pts[l - k])),
        });
    }
    let mut pairs = Vec::new();
    for (i, a) in ends.iter().enumerate() {
        for (j, b) in ends.iter().enumerate().skip(i + 1) {
            if a.chain == b.chain {
                continue;
            }
            let gap = sub(b.at, a.at);
            let d = gap.0.hypot(gap.1);
            if d < 1.5 || d > reach {
                continue;
            }
            let u = unit(gap);
            if dot(a.out, u) < 0.8 || dot(b.out, (-u.0, -u.1)) < 0.8 {
                continue;
            }
            if supported(thin, a.at, b.at, weak) {
                pairs.push((d, i, j));
            }
        }
    }
    pairs.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)).then(p.2.cmp(&q.2)));
    let mut taken = vec![false; ends.len()];
    // For each chain, what its first and last ends are joined to.
    let mut joined: Vec<[Option<(usize, bool)>; 2]> = vec![[None, None]; chains.len()];
    for (_, i, j) in pairs {
        if taken[i] || taken[j] {
            continue;
        }
        let (a, b) = (&ends[i], &ends[j]);
        if same_line(&joined, (a.chain, a.last), b.chain) {
            continue;
        }
        taken[i] = true;
        taken[j] = true;
        joined[a.chain][usize::from(a.last)] = Some((b.chain, b.last));
        joined[b.chain][usize::from(b.last)] = Some((a.chain, a.last));
    }
    let mut out = Vec::new();
    let mut done = vec![false; chains.len()];
    for c in 0..chains.len() {
        if done[c] || (joined[c][0].is_some() && joined[c][1].is_some()) {
            continue;
        }
        if joined[c] == [None, None] {
            done[c] = true;
            out.push(chains[c].clone());
            continue;
        }
        // Start where nothing is joined: walk out of the other end.
        let mut px = Vec::new();
        let (mut cur, mut from_last) = (c, joined[c][0].is_some());
        loop {
            done[cur] = true;
            let mut piece = chains[cur].px.clone();
            if from_last {
                piece.reverse();
            }
            px.extend(piece);
            let exit = usize::from(!from_last);
            match joined[cur][exit] {
                Some((next, at_last)) if !done[next] => {
                    cur = next;
                    from_last = at_last;
                }
                _ => break,
            }
        }
        out.push(Chain { px, closed: false });
    }
    // Rings of chains are not made: `same_line` refuses the last join.
    out
}

/// Whether the end `(chain, last)` and `other` are already on one line.
fn same_line(joined: &[[Option<(usize, bool)>; 2]], from: (usize, bool), other: usize) -> bool {
    // Walk from the far end of `from.0` along the joins.
    let (mut cur, mut exit_last) = (from.0, !from.1);
    for _ in 0..joined.len() {
        if cur == other {
            return true;
        }
        match joined[cur][usize::from(exit_last)] {
            Some((next, at_last)) => {
                cur = next;
                exit_last = !at_last;
            }
            None => return false,
        }
    }
    true
}

/// Whether a bridge from `a` to `b` has gradient under it and crosses no
/// other edge.
fn supported(thin: &Thin, a: Pt, b: Pt, weak: f32) -> bool {
    let d = sub(b, a);
    let steps = d.0.abs().max(d.1.abs()).ceil().max(1.0) as usize;
    let mut sum = 0.0;
    let mut n = 0.0;
    for s in 1..steps {
        let t = s as f32 / steps as f32;
        let (x, y) = (
            (a.0 + d.0 * t).round() as isize,
            (a.1 + d.1 * t).round() as isize,
        );
        if x < 0 || y < 0 || x as usize >= thin.w || y as usize >= thin.h {
            return false;
        }
        let near_end = |p: Pt| (p.0 - x as f32).abs() <= 1.0 && (p.1 - y as f32).abs() <= 1.0;
        if thin.is_on(x, y) && !near_end(a) && !near_end(b) {
            return false;
        }
        // The gradient before suppression is not kept: the strongest
        // neighbour stands for it.
        let mut best: f32 = 0.0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && (nx as usize) < thin.w && (ny as usize) < thin.h {
                    best = best.max(thin.mag[ny as usize * thin.w + nx as usize]);
                }
            }
        }
        sum += best;
        n += 1.0;
    }
    n == 0.0 || sum / n >= weak
}

/// Douglas–Peucker with tolerance `tol` pixels; a loop is split at its
/// farthest point so its closing point is kept.
pub(super) fn simplify(pts: &[Pt], closed: bool, tol: f32) -> Vec<Pt> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    if closed {
        let far = (1..pts.len())
            .max_by(|i, j| {
                let d = |k: usize| {
                    let v = sub(pts[k], pts[0]);
                    v.0.hypot(v.1)
                };
                d(*i).total_cmp(&d(*j))
            })
            .unwrap_or(0);
        let mut first = simplify(&pts[..=far], false, tol);
        let mut rest: Vec<Pt> = pts[far..].to_vec();
        rest.push(pts[0]);
        let second = simplify(&rest, false, tol);
        first.pop();
        first.extend(second);
        return first;
    }
    let mut keep = vec![false; pts.len()];
    keep[0] = true;
    keep[pts.len() - 1] = true;
    let mut stack = vec![(0, pts.len() - 1)];
    while let Some((a, b)) = stack.pop() {
        let (pa, pb) = (pts[a], pts[b]);
        let v = sub(pb, pa);
        let len = v.0.hypot(v.1);
        let mut best = (0.0, a);
        for (k, p) in pts.iter().enumerate().take(b).skip(a + 1) {
            let q = sub(*p, pa);
            let d = if len < EPS {
                q.0.hypot(q.1)
            } else {
                (q.0 * v.1 - q.1 * v.0).abs() / len
            };
            if d > best.0 {
                best = (d, k);
            }
        }
        if best.0 > tol {
            keep[best.1] = true;
            stack.push((a, best.1));
            stack.push((best.1, b));
        }
    }
    pts.iter()
        .zip(keep)
        .filter(|(_, k)| *k)
        .map(|(p, _)| *p)
        .collect()
}

/// The chain as one straight segment when it is one: at least `long`
/// pixels, an RMS distance to its fitted line of at most `rms` and none
/// farther than `most` (§2.1, item 3).
pub(super) fn straight(pts: &[Pt], long: f32, rms: f32, most: f32) -> Option<[Pt; 2]> {
    if pts.len() < 3 {
        return None;
    }
    let n = pts.len() as f32;
    let mean = pts
        .iter()
        .fold((0.0, 0.0), |s, p| (s.0 + p.0 / n, s.1 + p.1 / n));
    let (mut sxx, mut sxy, mut syy) = (0.0, 0.0, 0.0);
    for p in pts {
        let q = sub(*p, mean);
        sxx += q.0 * q.0;
        sxy += q.0 * q.1;
        syy += q.1 * q.1;
    }
    let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let v = (angle.cos(), angle.sin());
    let normal = (-v.1, v.0);
    let (mut lo, mut hi, mut sq, mut worst) = (f32::MAX, f32::MIN, 0.0, 0.0_f32);
    for p in pts {
        let q = sub(*p, mean);
        let along = dot(q, v);
        let off = dot(q, normal);
        lo = lo.min(along);
        hi = hi.max(along);
        sq += off * off;
        worst = worst.max(off.abs());
    }
    if hi - lo < long || (sq / n).sqrt() > rms || worst > most {
        return None;
    }
    let at = |t: f32| (mean.0 + v.0 * t, mean.1 + v.1 * t);
    Some([at(lo), at(hi)])
}

/// A piece of a stroke and its opacity.
#[derive(Clone, Copy)]
pub(super) struct Seg {
    pub a: Pt,
    pub b: Pt,
    pub alpha: f32,
}

/// A stroke: segments of radius `r` pixels, drawn as one mark.
pub(super) struct Stroke {
    pub segs: Vec<Seg>,
    pub r: f32,
}

impl Stroke {
    /// The polyline `pts`, of opacity `alpha`; one point is a dot.
    pub fn line(pts: &[Pt], r: f32, alpha: f32) -> Self {
        let segs = if pts.len() == 1 {
            vec![Seg {
                a: pts[0],
                b: pts[0],
                alpha,
            }]
        } else {
            pts.windows(2)
                .map(|p| Seg {
                    a: p[0],
                    b: p[1],
                    alpha,
                })
                .collect()
        };
        Self { segs, r }
    }
}

/// The coverage of a pixel whose centre is `d` pixels from the spine of a
/// line of radius `r`; a line thinner than a pixel is a pixel wide and
/// fainter, so its tone is kept.
pub(super) fn cover(r: f32, d: f32) -> f32 {
    if r >= 0.5 {
        sat(r + 0.5 - d)
    } else {
        2.0 * r * sat(1.0 - d)
    }
}

/// The distance from `p` to the segment from `a` to `b`.
fn to_segment(p: Pt, a: Pt, b: Pt) -> f32 {
    let v = sub(b, a);
    let q = sub(p, a);
    let len2 = dot(v, v);
    let u = if len2 < EPS {
        0.0
    } else {
        sat(dot(q, v) / len2)
    };
    let d = (q.0 - u * v.0, q.1 - u * v.1);
    d.0.hypot(d.1)
}

/// Rows per band when strokes are drawn in parallel.
const BAND: usize = 32;

/// The coverage of `strokes` over a picture `w` × `h`: within a stroke the
/// most of its segments, across strokes `1 − ∏(1 − a)`.
pub(super) fn draw_strokes(w: usize, h: usize, strokes: &[Stroke]) -> Plane {
    let mut v = vec![0.0_f32; w * h];
    if w == 0 || h == 0 {
        return Plane { w, h, v };
    }
    let boxes: Vec<[f32; 4]> = strokes
        .iter()
        .map(|s| {
            let pad = s.r.max(0.5) + 1.0;
            s.segs.iter().flat_map(|g| [g.a, g.b]).fold(
                [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
                |b, p| {
                    [
                        b[0].min(p.0 - pad),
                        b[1].min(p.1 - pad),
                        b[2].max(p.0 + pad),
                        b[3].max(p.1 + pad),
                    ]
                },
            )
        })
        .collect();
    v.par_chunks_mut(BAND * w)
        .enumerate()
        .for_each(|(band, rows)| {
            let top = band * BAND;
            let bottom = top + rows.len() / w;
            let mut local = Vec::new();
            for (s, bx) in strokes.iter().zip(&boxes) {
                if s.segs.is_empty() || bx[3] < top as f32 || bx[1] >= bottom as f32 {
                    continue;
                }
                // Clamped to the picture: the casts keep whole pixels.
                let x0 = bx[0].floor().max(0.0) as usize;
                let x1 = (bx[2].ceil().max(0.0) as usize).min(w - 1);
                let y0 = (bx[1].floor().max(top as f32) as usize).max(top);
                let y1 = (bx[3].ceil().max(0.0) as usize).min(bottom - 1);
                if x0 > x1 || y0 > y1 {
                    continue;
                }
                let lw = x1 - x0 + 1;
                local.clear();
                local.resize(lw * (y1 - y0 + 1), 0.0_f32);
                let reach = s.r.max(0.5) + 1.0;
                for &Seg { a, b, alpha } in &s.segs {
                    if a.1.max(b.1) + reach < y0 as f32 || a.1.min(b.1) - reach > y1 as f32 {
                        continue;
                    }
                    let sx0 = ((a.0.min(b.0) - reach).floor().max(x0 as f32)) as usize;
                    let sx1 = ((a.0.max(b.0) + reach).ceil().max(0.0) as usize).min(x1);
                    let sy0 = ((a.1.min(b.1) - reach).floor().max(y0 as f32)) as usize;
                    let sy1 = ((a.1.max(b.1) + reach).ceil().max(0.0) as usize).min(y1);
                    for y in sy0..=sy1.max(sy0) {
                        if y > y1 {
                            break;
                        }
                        for x in sx0..=sx1.max(sx0) {
                            if x > x1 {
                                break;
                            }
                            let c = alpha * cover(s.r, to_segment((x as f32, y as f32), a, b));
                            let slot = &mut local[(y - y0) * lw + x - x0];
                            *slot = slot.max(c);
                        }
                    }
                }
                for y in y0..=y1 {
                    let row = &mut rows[(y - top) * w..][..w];
                    for x in x0..=x1 {
                        let c = local[(y - y0) * lw + x - x0];
                        if c > 0.0 {
                            row[x] = 1.0 - (1.0 - row[x]) * (1.0 - c);
                        }
                    }
                }
            }
        });
    Plane { w, h, v }
}

/// A point of a mark: where it is, its radius in pixels and its opacity.
#[derive(Clone, Copy)]
pub(super) struct Mark {
    pub p: Pt,
    pub r: f32,
    pub a: f32,
}

/// The coverage of `marks` over a picture `w` × `h`: polylines whose radius
/// and opacity change along them, interpolated between their points.
/// Within a mark the most of its segments, across marks `1 − ∏(1 − a)`, as
/// in [`draw_strokes`].
pub(super) fn draw_marks(w: usize, h: usize, marks: &[Vec<Mark>]) -> Plane {
    let mut v = vec![0.0_f32; w * h];
    if w == 0 || h == 0 {
        return Plane { w, h, v };
    }
    let boxes: Vec<[f32; 4]> = marks
        .iter()
        .map(|m| {
            m.iter()
                .fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, k| {
                    let pad = k.r.max(0.5) + 1.0;
                    [
                        b[0].min(k.p.0 - pad),
                        b[1].min(k.p.1 - pad),
                        b[2].max(k.p.0 + pad),
                        b[3].max(k.p.1 + pad),
                    ]
                })
        })
        .collect();
    v.par_chunks_mut(BAND * w)
        .enumerate()
        .for_each(|(band, rows)| {
            let top = band * BAND;
            let bottom = top + rows.len() / w;
            let mut local = Vec::new();
            for (m, bx) in marks.iter().zip(&boxes) {
                if m.is_empty() || bx[3] < top as f32 || bx[1] >= bottom as f32 {
                    continue;
                }
                // Clamped to the picture: the casts keep whole pixels.
                let x0 = bx[0].floor().max(0.0) as usize;
                let x1 = (bx[2].ceil().max(0.0) as usize).min(w - 1);
                let y0 = (bx[1].floor().max(top as f32) as usize).max(top);
                let y1 = (bx[3].ceil().max(0.0) as usize).min(bottom - 1);
                if x0 > x1 || y0 > y1 {
                    continue;
                }
                let lw = x1 - x0 + 1;
                local.clear();
                local.resize(lw * (y1 - y0 + 1), 0.0_f32);
                let pairs: Vec<(Mark, Mark)> = if m.len() == 1 {
                    vec![(m[0], m[0])]
                } else {
                    m.windows(2).map(|k| (k[0], k[1])).collect()
                };
                for (s, e) in pairs {
                    if s.a <= 0.0 && e.a <= 0.0 {
                        continue;
                    }
                    let reach = s.r.max(e.r).max(0.5) + 1.0;
                    let (a, b) = (s.p, e.p);
                    if a.1.max(b.1) + reach < y0 as f32 || a.1.min(b.1) - reach > y1 as f32 {
                        continue;
                    }
                    let sx0 = ((a.0.min(b.0) - reach).floor().max(x0 as f32)) as usize;
                    let sx1 = ((a.0.max(b.0) + reach).ceil().max(0.0) as usize).min(x1);
                    let sy0 = ((a.1.min(b.1) - reach).floor().max(y0 as f32)) as usize;
                    let sy1 = ((a.1.max(b.1) + reach).ceil().max(0.0) as usize).min(y1);
                    let ab = sub(b, a);
                    let len2 = dot(ab, ab);
                    for y in sy0..=sy1.max(sy0) {
                        if y > y1 {
                            break;
                        }
                        for x in sx0..=sx1.max(sx0) {
                            if x > x1 {
                                break;
                            }
                            let q = sub((x as f32, y as f32), a);
                            let u = if len2 < EPS {
                                0.0
                            } else {
                                sat(dot(q, ab) / len2)
                            };
                            let d = (q.0 - u * ab.0).hypot(q.1 - u * ab.1);
                            let r = mix(s.r, e.r, u);
                            let c = mix(s.a, e.a, u) * cover(r, d);
                            let slot = &mut local[(y - y0) * lw + x - x0];
                            *slot = slot.max(c);
                        }
                    }
                }
                for y in y0..=y1 {
                    let row = &mut rows[(y - top) * w..][..w];
                    for x in x0..=x1 {
                        let c = local[(y - y0) * lw + x - x0];
                        if c > 0.0 {
                            row[x] = 1.0 - (1.0 - row[x]) * (1.0 - c);
                        }
                    }
                }
            }
        });
    Plane { w, h, v }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thin_of(w: usize, h: usize, on: &[(usize, usize)]) -> Thin {
        let mut thin = Thin::empty(w, h);
        for (x, y) in on {
            thin.on[y * w + x] = true;
            thin.mag[y * w + x] = 1.0;
        }
        thin
    }

    // S138-03: a field with no edge gives none.
    #[test]
    fn s138_03_flat_has_no_edges() {
        let flat = Plane::from_fn(20, 20, |_, _| 0.5);
        let alpha = Plane::from_fn(20, 20, |_, _| 1.0);
        let thin = canny(&flat, &alpha, 1.0, 1.0, 0.8, 0.02);
        assert!(thin.on.iter().all(|on| !on));
    }

    // S138-03: the outline of a square is one closed chain; a staircase is
    // one path.
    #[test]
    fn s138_03_chains() {
        let mut ring = Vec::new();
        for i in 2..10 {
            ring.extend([(i, 2), (i, 9), (2, i), (9, i)]);
        }
        ring.sort_unstable();
        ring.dedup();
        let found = chains(&thin_of(12, 12, &ring));
        assert_eq!(found.len(), 1);
        assert!(found[0].closed);
        assert_eq!(found[0].px.len(), ring.len());
        let stairs = [(1, 1), (2, 1), (2, 2), (3, 2), (3, 3), (4, 3)];
        let found = chains(&thin_of(8, 8, &stairs));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].px.len(), stairs.len());
    }

    // S138-03: a wobbly straight run is one segment; a corner is kept.
    #[test]
    fn s138_03_simplify_and_straighten() {
        let run: Vec<Pt> = (0..40)
            .map(|i| (i as f32, 5.0 + if i % 2 == 0 { 0.3 } else { -0.3 }))
            .collect();
        assert_eq!(simplify(&run, false, 0.7).len(), 2);
        let line = straight(&run, 18.0, 0.65, 1.4).expect("straight");
        assert!((line[0].1 - 5.0).abs() < 0.1 && (line[1].0 - line[0].0 - 39.0).abs() < 0.5);
        let corner: Vec<Pt> = (0..20)
            .map(|i| (i as f32, 0.0))
            .chain((1..20).map(|i| (19.0, i as f32)))
            .collect();
        assert_eq!(simplify(&corner, false, 0.5).len(), 3);
        assert!(straight(&corner, 18.0, 0.65, 1.4).is_none());
    }

    // S138-03: two near parallel edges are never bridged into one; two
    // ends of one broken line are.
    #[test]
    fn s138_03_bridges() {
        let mut parallel = Vec::new();
        for x in 2..20 {
            parallel.push((x, 5));
            parallel.push((x + 3, 8));
        }
        let thin = thin_of(30, 14, &parallel);
        let joined = bridge(chains(&thin), &thin, 6.0, 0.1);
        assert_eq!(joined.len(), 2);
        let mut broken: Vec<(usize, usize)> = (2..12).map(|x| (x, 5)).collect();
        broken.extend((15..25).map(|x| (x, 5)));
        let mut thin = thin_of(30, 10, &broken);
        for x in 12..15 {
            thin.mag[5 * 30 + x] = 0.5;
        }
        let joined = bridge(chains(&thin), &thin, 6.0, 0.1);
        assert_eq!(joined.len(), 1);
        assert_eq!(joined[0].px.len(), 20);
    }

    // S138-03: a stroke of radius 1 covers its spine and fades within a
    // pixel; a thin one keeps its tone.
    #[test]
    fn s138_03_coverage() {
        let line = Stroke::line(&[(2.0, 5.0), (17.0, 5.0)], 1.0, 1.0);
        let plane = draw_strokes(20, 10, &[line]);
        assert_eq!(plane.v[5 * 20 + 10], 1.0);
        assert_eq!(plane.v[3 * 20 + 10], 0.0);
        assert!((plane.v[4 * 20 + 10] - 0.5).abs() < 1e-6);
        let thin = Stroke::line(&[(2.0, 5.0), (17.0, 5.0)], 0.2, 1.0);
        let plane = draw_strokes(20, 10, &[thin]);
        let column: f32 = (0..10).map(|y| plane.v[y * 20 + 10]).sum();
        assert!((column - 0.4).abs() < 1e-4, "{column}");
    }
}
