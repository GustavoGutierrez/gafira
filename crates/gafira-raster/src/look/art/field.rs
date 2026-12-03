//! The reusable steps of the artistic effects (spec 137 §3.2): planes of
//! `f32`, alpha-weighted Gaussians, an edge-preserving base, multiscale
//! edges, the direction of strokes, hatching by line integral convolution
//! and paper.

use rayon::prelude::*;

use crate::finish::value_noise;

/// A positive number for divisions.
pub(super) const EPS: f32 = 1e-6;

/// `x` within `0..=1`.
pub(super) fn sat(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

/// Smoothstep from `lo` to `hi`.
pub(super) fn smooth(lo: f32, hi: f32, x: f32) -> f32 {
    let t = sat((x - lo) / (hi - lo));
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// The index `i` reflected into `0..n` (the edge sample is repeated).
pub(super) fn reflect(i: isize, n: usize) -> usize {
    if n <= 1 {
        return 0;
    }
    let period = 2 * n as isize;
    let i = i.rem_euclid(period);
    // Within `0..2n`: the casts are exact.
    if i < n as isize {
        i as usize
    } else {
        (period - 1 - i) as usize
    }
}

/// A grid of numbers the size of the picture.
#[derive(Clone)]
pub(super) struct Plane {
    pub w: usize,
    pub h: usize,
    pub v: Vec<f32>,
}

impl Plane {
    /// Each pixel from `f`, rows in parallel.
    pub fn from_fn(w: usize, h: usize, f: impl Fn(usize, usize) -> f32 + Sync) -> Self {
        let mut v = vec![0.0; w * h];
        if w > 0 {
            v.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
                for (x, out) in row.iter_mut().enumerate() {
                    *out = f(x, y);
                }
            });
        }
        Self { w, h, v }
    }

    pub fn map(&self, f: impl Fn(f32) -> f32 + Sync + Send) -> Self {
        Self {
            w: self.w,
            h: self.h,
            v: self.v.par_iter().map(|v| f(*v)).collect(),
        }
    }

    pub fn zip(&self, other: &Self, f: impl Fn(f32, f32) -> f32 + Sync + Send) -> Self {
        Self {
            w: self.w,
            h: self.h,
            v: self
                .v
                .par_iter()
                .zip(&other.v)
                .map(|(a, b)| f(*a, *b))
                .collect(),
        }
    }

    pub fn at(&self, x: isize, y: isize) -> f32 {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            return self.v[y as usize * self.w + x as usize];
        }
        self.v[reflect(y, self.h) * self.w + reflect(x, self.w)]
    }

    /// The value of the pixel nearest to `(x, y)`.
    pub fn nearest(&self, x: f32, y: f32) -> f32 {
        // Pixel positions: the casts keep the whole part.
        self.at(x.round() as isize, y.round() as isize)
    }

    /// Bilinear sample at `(x, y)`, pixel centres at whole numbers.
    pub fn sample(&self, x: f32, y: f32) -> f32 {
        let (fx, fy) = (x.floor(), y.floor());
        let (tx, ty) = (x - fx, y - fy);
        // Pixel positions: the casts keep the whole part.
        let (ix, iy) = (fx as isize, fy as isize);
        if ix >= 0 && iy >= 0 && (ix as usize) + 1 < self.w && (iy as usize) + 1 < self.h {
            // Inside: no reflection.
            let i = iy as usize * self.w + ix as usize;
            let top = mix(self.v[i], self.v[i + 1], tx);
            let bottom = mix(self.v[i + self.w], self.v[i + self.w + 1], tx);
            return mix(top, bottom, ty);
        }
        let top = mix(self.at(ix, iy), self.at(ix + 1, iy), tx);
        let bottom = mix(self.at(ix, iy + 1), self.at(ix + 1, iy + 1), tx);
        mix(top, bottom, ty)
    }
}

/// Three planes from `f`, pixel by pixel in parallel.
pub(super) fn planes(
    w: usize,
    h: usize,
    f: impl Fn(usize) -> [f32; 3] + Sync + Send,
) -> [Plane; 3] {
    let done: Vec<[f32; 3]> = (0..w * h).into_par_iter().map(f).collect();
    [0, 1, 2].map(|c| Plane {
        w,
        h,
        v: done.iter().map(|p| p[c]).collect(),
    })
}

/// The normalised Gaussian of `sigma` pixels, cut at `3σ`.
fn kernel(sigma: f32) -> Vec<f32> {
    // A radius in pixels: small and positive.
    let r = (3.0 * sigma).ceil().max(1.0) as usize;
    let k: Vec<f32> = (0..=2 * r)
        .map(|i| {
            let d = i as f32 - r as f32;
            (-d * d / (2.0 * sigma * sigma)).exp()
        })
        .collect();
    let total: f32 = k.iter().sum();
    k.into_iter().map(|v| v / total).collect()
}

/// A separable Gaussian of `sigma` pixels, reflected at the sides.
pub(super) fn gauss(p: &Plane, sigma: f32) -> Plane {
    if sigma < 0.25 {
        return p.clone();
    }
    let k = kernel(sigma);
    let r = (k.len() / 2) as isize;
    let (w, h) = (p.w, p.h);
    if w == 0 || h == 0 {
        return p.clone();
    }
    let mut across = vec![0.0; w * h];
    across
        .par_chunks_mut(w)
        .zip(p.v.par_chunks(w))
        .for_each(|(out, row)| {
            for (x, o) in out.iter_mut().enumerate() {
                let mut sum = 0.0;
                for (j, kv) in k.iter().enumerate() {
                    sum += kv * row[reflect(x as isize + j as isize - r, w)];
                }
                *o = sum;
            }
        });
    let mut out = vec![0.0; w * h];
    out.par_chunks_mut(w).enumerate().for_each(|(y, to)| {
        for (j, kv) in k.iter().enumerate() {
            let from = reflect(y as isize + j as isize - r, h) * w;
            for (o, s) in to.iter_mut().zip(&across[from..][..w]) {
                *o += kv * s;
            }
        }
    });
    Plane { w, h, v: out }
}

/// A Gaussian of `p` weighted by `alpha`: what is see-through does not
/// count (§3.1, item 2).
pub(super) fn gauss_by(p: &Plane, alpha: &Plane, sigma: f32) -> Plane {
    let weighted = gauss(&p.zip(alpha, |v, a| v * a), sigma);
    let total = gauss(alpha, sigma);
    weighted.zip(&total, |v, t| if t > 1e-3 { v / t } else { 0.0 })
}

/// A colour in Oklab, plane by plane.
#[derive(Clone)]
pub(super) struct Lab {
    pub l: Plane,
    pub a: Plane,
    pub b: Plane,
}

/// One pass of the joint bilateral filter along a line of pixels: spatial
/// weight `sigma` pixels, range weight `range` in Oklab, alpha-weighted.
fn bilateral_pass(lab: &Lab, alpha: &Plane, sigma: f32, range: f32, down: bool) -> Lab {
    let k = kernel(sigma.max(0.5));
    let r = (k.len() / 2) as isize;
    let (w, h) = (lab.l.w, lab.l.h);
    let inv = 1.0 / (2.0 * range * range);
    // exp(−t) for t in 0..8, by a table: beyond, the weight is nought.
    const STEPS: f32 = 64.0;
    let table: Vec<f32> = (0..=512).map(|i| (-(i as f32) / STEPS).exp()).collect();
    let fall = |t: f32| table.get((t * STEPS) as usize).copied().unwrap_or(0.0);
    let pixel = |i: usize| -> [f32; 3] {
        let (x, y) = (i % w, i / w);
        let me = [lab.l.v[i], lab.a.v[i], lab.b.v[i]];
        let (mut sum, mut total) = ([0.0_f32; 3], 0.0_f32);
        for (j, kv) in k.iter().enumerate() {
            let d = j as isize - r;
            let at = if down {
                reflect(y as isize + d, h) * w + x
            } else {
                y * w + reflect(x as isize + d, w)
            };
            let them = [lab.l.v[at], lab.a.v[at], lab.b.v[at]];
            let dist =
                (me[0] - them[0]).powi(2) + (me[1] - them[1]).powi(2) + (me[2] - them[2]).powi(2);
            let wgt = kv * alpha.v[at] * fall(dist * inv);
            total += wgt;
            for (s, t) in sum.iter_mut().zip(them) {
                *s += wgt * t;
            }
        }
        if total > EPS {
            sum.map(|s| s / total)
        } else {
            me
        }
    };
    let [l, a, b] = planes(w, h, pixel);
    Lab { l, a, b }
}

/// An edge-preserving base of `lab`: a separable joint bilateral filter,
/// worked out on a smaller grid when the reach is wide (§3.2).
pub(super) fn bilateral(lab: &Lab, alpha: &Plane, sigma: f32, range: f32) -> Lab {
    // A wide filter on a grid where it is about three pixels.
    let k = (sigma / 3.0).floor().max(1.0) as usize;
    if k == 1 {
        let across = bilateral_pass(lab, alpha, sigma, range, false);
        return bilateral_pass(&across, alpha, sigma, range, true);
    }
    let small_alpha = shrink(alpha, k);
    let weighted = |p: &Plane| {
        let sum = shrink(&p.zip(alpha, |v, a| v * a), k);
        sum.zip(&small_alpha, |v, a| if a > 1e-4 { v / a } else { 0.0 })
    };
    let small = Lab {
        l: weighted(&lab.l),
        a: weighted(&lab.a),
        b: weighted(&lab.b),
    };
    let s = sigma / k as f32;
    let across = bilateral_pass(&small, &small_alpha, s, range, false);
    let done = bilateral_pass(&across, &small_alpha, s, range, true);
    Lab {
        l: grow(&done.l, k, lab.l.w, lab.l.h),
        a: grow(&done.a, k, lab.l.w, lab.l.h),
        b: grow(&done.b, k, lab.l.w, lab.l.h),
    }
}

/// The mean of each block of `k` × `k`.
fn shrink(p: &Plane, k: usize) -> Plane {
    let (w, h) = (p.w.div_ceil(k), p.h.div_ceil(k));
    let mut sum = vec![0.0_f32; w * h];
    let mut count = vec![0.0_f32; w * h];
    for y in 0..p.h {
        for x in 0..p.w {
            let i = y / k * w + x / k;
            sum[i] += p.v[y * p.w + x];
            count[i] += 1.0;
        }
    }
    let v = sum
        .iter()
        .zip(&count)
        .map(|(s, c)| s / c.max(1.0))
        .collect();
    Plane { w, h, v }
}

/// `p`, made by [`shrink`] with `k`, back to `w` × `h`.
fn grow(p: &Plane, k: usize, w: usize, h: usize) -> Plane {
    let k = k as f32;
    Plane::from_fn(w, h, |x, y| {
        p.sample((x as f32 + 0.5) / k - 0.5, (y as f32 + 0.5) / k - 0.5)
    })
}

/// The lines of `ls` on the dark side of its edges (§3.2, multiscale DoG):
/// `sigma` in pixels. Weak fine lines count less where `order` says the
/// edges are not coherent, so foliage and skin do not fill with lines.
pub(super) fn edges(ls: &Plane, alpha: &Plane, sigma: f32, order: &Plane) -> Plane {
    let dog = |s: f32| {
        let near = gauss_by(ls, alpha, s);
        let far = gauss_by(ls, alpha, 1.6 * s);
        near.zip(&far, |a, b| (b - a).max(0.0))
    };
    let fine = dog(sigma);
    let coarse = dog(1.8 * sigma);
    Plane::from_fn(ls.w, ls.h, |x, y| {
        let i = y * ls.w + x;
        let (f, c) = (fine.v[i], coarse.v[i]);
        let keep = mix(0.3, 1.0, order.v[i].max(smooth(0.06, 0.15, f)));
        let fine = smooth(0.007, 0.038, f) * keep;
        let coarse = smooth(0.010, 0.055, c) * keep.sqrt();
        (0.45 * fine).max(fine * coarse).max(0.75 * coarse)
    })
}

/// The lines of the edges of one scale, for broad media.
pub(super) fn broad_edges(ls: &Plane, alpha: &Plane, sigma: f32) -> Plane {
    let near = gauss_by(ls, alpha, sigma);
    let far = gauss_by(ls, alpha, 1.6 * sigma);
    near.zip(&far, |a, b| smooth(0.010, 0.050, (b - a).max(0.0)))
}

/// The gradient of `p` by Sobel, per reference pixel (`unit` pixels each).
pub(super) fn gradient(p: &Plane, unit: f32) -> (Plane, Plane) {
    let v = |x: usize, y: usize, dx: isize, dy: isize| p.at(x as isize + dx, y as isize + dy);
    let gx = Plane::from_fn(p.w, p.h, |x, y| {
        let s = (v(x, y, 1, -1) + 2.0 * v(x, y, 1, 0) + v(x, y, 1, 1))
            - (v(x, y, -1, -1) + 2.0 * v(x, y, -1, 0) + v(x, y, -1, 1));
        s / 8.0 * unit
    });
    let gy = Plane::from_fn(p.w, p.h, |x, y| {
        let s = (v(x, y, -1, 1) + 2.0 * v(x, y, 0, 1) + v(x, y, 1, 1))
            - (v(x, y, -1, -1) + 2.0 * v(x, y, 0, -1) + v(x, y, 1, -1));
        s / 8.0 * unit
    });
    (gx, gy)
}

/// The direction strokes follow, as `(cos 2θ, sin 2θ)` of their angle, and
/// how sure it is: the tangent of the edges where they are clear, `rest`
/// elsewhere (§3.2).
pub(super) struct Flow {
    pub c2: Plane,
    pub s2: Plane,
    /// Coherence times energy, `0..=1`.
    pub sure: Plane,
}

pub(super) fn flow(ls: &Plane, sigma: f32, unit: f32, rest: f32) -> Flow {
    let (gx, gy) = gradient(ls, unit);
    let jxx = gauss(&gx.zip(&gx, |a, b| a * b), sigma);
    let jxy = gauss(&gx.zip(&gy, |a, b| a * b), sigma);
    let jyy = gauss(&gy.zip(&gy, |a, b| a * b), sigma);
    let (rc, rs) = ((2.0 * rest).cos(), (2.0 * rest).sin());
    let (w, h) = (ls.w, ls.h);
    let [c2, s2, sure] = planes(w, h, |i| {
        let (xx, xy, yy) = (jxx.v[i], jxy.v[i], jyy.v[i]);
        let trace = xx + yy;
        let diff = ((xx - yy).powi(2) + 4.0 * xy * xy).sqrt();
        let coherence = diff / (trace + EPS);
        let k = coherence * smooth(0.0005, 0.005, trace);
        // The normal is at 2θn = atan2(2Jxy, Jxx−Jyy); the tangent is a
        // half turn of 2θ away.
        let (nc, ns) = if diff > EPS {
            ((xx - yy) / diff, 2.0 * xy / diff)
        } else {
            (-rc, -rs)
        };
        let (c, s) = (mix(rc, -nc, k), mix(rs, -ns, k));
        let len = (c * c + s * s).sqrt();
        if len > 1e-3 {
            [c / len, s / len, k]
        } else {
            [rc, rs, k]
        }
    });
    Flow { c2, s2, sure }
}

/// Hatching by line integral convolution of `noise` along `flow` turned by
/// `turn`: `reach` pixels each way, stopping where `stop` says (§3.2).
pub(super) fn hatch(
    noise: &Plane,
    flow: &Flow,
    turn: f32,
    reach: f32,
    stop: &(dyn Fn(f32, f32) -> bool + Sync),
    skip: &(dyn Fn(usize) -> bool + Sync),
) -> Plane {
    let (w, h) = (noise.w, noise.h);
    // The direction at each pixel, worked out once.
    let [dir_x, dir_y, _] = planes(w, h, |i| {
        let theta = 0.5 * flow.s2.v[i].atan2(flow.c2.v[i]) + turn;
        [theta.cos(), theta.sin(), 0.0]
    });
    let near = |x: f32, y: f32| {
        // The nearest pixel: positions are small.
        let (ix, iy) = (x.round() as isize, y.round() as isize);
        (dir_x.at(ix, iy), dir_y.at(ix, iy))
    };
    // Four to eight samples each way, about a pixel apart.
    let n = reach.ceil().clamp(1.0, 8.0) as usize;
    let step = reach / n as f32;
    Plane::from_fn(w, h, |x, y| {
        let i = y * w + x;
        if skip(i) {
            return 0.5;
        }
        let mut sum = noise.v[i] * (n as f32 + 1.0);
        let mut total = n as f32 + 1.0;
        for sign in [1.0_f32, -1.0] {
            let (mut px, mut py) = (x as f32, y as f32);
            let (mut dx, mut dy) = (sign * dir_x.v[i], sign * dir_y.v[i]);
            for j in 1..=n {
                // Midpoint: the direction halfway along the step.
                let (mut ex, mut ey) = near(px + 0.5 * step * dx, py + 0.5 * step * dy);
                if ex * dx + ey * dy < 0.0 {
                    ex = -ex;
                    ey = -ey;
                }
                px += step * ex;
                py += step * ey;
                (dx, dy) = (ex, ey);
                if stop(px, py) {
                    break;
                }
                // Triangular weights.
                let wgt = (n + 1 - j) as f32;
                sum += wgt * noise.sample(px, py);
                total += wgt;
            }
        }
        sum / total
    })
}

/// Where a pixel is on the photo, in reference pixels (§3.1, item 4).
#[derive(Clone, Copy)]
pub(super) struct Anchor {
    /// Pixels of the picture per reference pixel.
    pub unit: f32,
    /// The pixel `(0, 0)` of the picture in pixels of the photo at this size.
    pub origin: (f64, f64),
}

impl Anchor {
    pub fn at(&self, x: usize, y: usize) -> (f64, f64) {
        let unit = f64::from(self.unit);
        (
            (x as f64 + 0.5 + self.origin.0) / unit,
            (y as f64 + 0.5 + self.origin.1) / unit,
        )
    }
}

/// Value noise on the photo, centred on 0.5: octaves of `cells` reference
/// pixels, each one fading as it becomes finer than the pixels can show.
pub(super) fn noise(w: usize, h: usize, anchor: Anchor, seed: u64, cells: &[f32]) -> Plane {
    let mut weights = Vec::new();
    let mut total = 0.0;
    for (k, cell) in cells.iter().enumerate() {
        let amp = 0.6_f32.powi(k as i32);
        total += amp;
        let seen = smooth(0.8, 1.8, cell * anchor.unit);
        weights.push((
            amp * seen,
            f64::from(*cell),
            seed ^ ((k as u64 + 1) * 0x9E37),
        ));
    }
    let weights: Vec<_> = weights.into_iter().filter(|(a, ..)| *a > 1e-3).collect();
    Plane::from_fn(w, h, |x, y| {
        let (px, py) = anchor.at(x, y);
        let mut v = 0.0;
        for (amp, cell, s) in &weights {
            v += amp * (value_noise(*s, px / cell, py / cell) - 0.5);
        }
        0.5 + v / total
    })
}

/// Fine noise for strands of hatching: cells of `cell` reference pixels, but
/// never finer than the pixels can show.
pub(super) fn strands(w: usize, h: usize, anchor: Anchor, seed: u64, cell: f32) -> Plane {
    let cell = f64::from(cell.max(1.2 / anchor.unit));
    Plane::from_fn(w, h, |x, y| {
        let (px, py) = anchor.at(x, y);
        value_noise(seed, px / cell, py / cell)
    })
}
