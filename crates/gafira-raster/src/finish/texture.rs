//! «Textura» (spec 119): an image or an original procedural pattern laid
//! over an element through a homography, sampled, and used as colour,
//! height, relief or transparency.
//!
//! Textures are straight (not premultiplied) linear RGBA. The built-in ones
//! are made here, periodic so they repeat with no seam, the same on every
//! run; no pixels are stored or copied from anywhere.

use std::sync::{Arc, OnceLock};

use gafira_doc::{BuiltinTexture, TextureFinish, TextureMode, TextureWrap};

use super::FinishQuality;
use super::lighting::Light;
use super::noise::mix;

/// The side of the built-in textures, in texels.
pub const BUILTIN_SIDE: usize = 512;

/// A texture: straight linear RGBA, row by row, with its box-filtered
/// levels for minification (level 0 first).
#[derive(Clone, Debug, PartialEq)]
pub struct TexturePixels {
    pub width: usize,
    pub height: usize,
    levels: Vec<(usize, usize, Vec<f32>)>,
}

fn srgb_to_linear(v: f32) -> f32 {
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn luma(c: [f32; 4]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// The coordinate `t` of a texture of `n` texels folded by `wrap` into the
/// texture, and the texel index of `i` under it.
fn fold(t: f64, wrap: TextureWrap) -> f64 {
    match wrap {
        TextureWrap::Repeat => t.rem_euclid(1.0),
        TextureWrap::Mirror => {
            let m = t.rem_euclid(2.0);
            if m > 1.0 { 2.0 - m } else { m }
        }
        TextureWrap::Clamp => t.clamp(0.0, 1.0),
    }
}

fn texel(i: i64, n: usize, wrap: TextureWrap) -> usize {
    let n = n as i64;
    match wrap {
        TextureWrap::Repeat => i.rem_euclid(n) as usize,
        TextureWrap::Mirror | TextureWrap::Clamp => i.clamp(0, n - 1) as usize,
    }
}

impl TexturePixels {
    /// From straight linear RGBA; `None` if the size does not match or is
    /// empty.
    #[must_use]
    pub fn new(width: usize, height: usize, rgba: Vec<f32>) -> Option<Self> {
        if width == 0 || height == 0 || rgba.len() != width * height * 4 {
            return None;
        }
        let mut levels = vec![(width, height, rgba)];
        while let Some((w, h, px)) = levels.last()
            && (*w > 1 || *h > 1)
        {
            let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
            let mut next = vec![0.0f32; nw * nh * 4];
            for y in 0..nh {
                for x in 0..nw {
                    let mut acc = [0.0f32; 4];
                    let mut count = 0.0f32;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let (sx, sy) = ((2 * x + dx).min(w - 1), (2 * y + dy).min(h - 1));
                        let i = (sy * w + sx) * 4;
                        for c in 0..4 {
                            acc[c] += px[i + c];
                        }
                        count += 1.0;
                    }
                    for c in 0..4 {
                        next[(y * nw + x) * 4 + c] = acc[c] / count;
                    }
                }
            }
            levels.push((nw, nh, next));
        }
        Some(Self {
            width,
            height,
            levels,
        })
    }

    /// From straight 8-bit sRGB RGBA.
    #[must_use]
    pub fn from_srgb8(width: usize, height: usize, rgba: &[u8]) -> Option<Self> {
        if rgba.len() != width * height * 4 {
            return None;
        }
        let px = rgba
            .chunks_exact(4)
            .flat_map(|p| {
                [
                    srgb_to_linear(f32::from(p[0]) / 255.0),
                    srgb_to_linear(f32::from(p[1]) / 255.0),
                    srgb_to_linear(f32::from(p[2]) / 255.0),
                    f32::from(p[3]) / 255.0,
                ]
            })
            .collect();
        Self::new(width, height, px)
    }

    /// From premultiplied 8-bit sRGB RGBA, the pixels an image asset is
    /// decoded to.
    #[must_use]
    pub fn from_premultiplied_srgb8(width: usize, height: usize, rgba: &[u8]) -> Option<Self> {
        if rgba.len() != width * height * 4 {
            return None;
        }
        let straight: Vec<u8> = rgba
            .chunks_exact(4)
            .flat_map(|p| {
                let a = u16::from(p[3]);
                let un = |c: u8| {
                    if a == 0 {
                        0
                    } else {
                        ((u16::from(c) * 255 + a / 2) / a).min(255) as u8
                    }
                };
                [un(p[0]), un(p[1]), un(p[2]), p[3]]
            })
            .collect();
        Self::from_srgb8(width, height, &straight)
    }

    /// How many levels it has.
    #[must_use]
    pub fn level_count(&self) -> usize {
        self.levels.len()
    }

    fn fetch(&self, level: usize, x: usize, y: usize) -> [f32; 4] {
        let (w, _, px) = &self.levels[level];
        let i = (y * w + x) * 4;
        [px[i], px[i + 1], px[i + 2], px[i + 3]]
    }

    /// The colour at `(u, v)` of level `level` (clamped to the last one),
    /// bilinear.
    #[must_use]
    pub fn bilinear(&self, u: f64, v: f64, wrap: TextureWrap, level: usize) -> [f32; 4] {
        let level = level.min(self.levels.len() - 1);
        let (w, h, _) = self.levels[level];
        let (u, v) = (fold(u, wrap), fold(v, wrap));
        let (x, y) = (u * w as f64 - 0.5, v * h as f64 - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (tx, ty) = ((x - x0) as f32, (y - y0) as f32);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let (xa, xb) = (texel(x0, w, wrap), texel(x0 + 1, w, wrap));
        let (ya, yb) = (texel(y0, h, wrap), texel(y0 + 1, h, wrap));
        let (a, b) = (self.fetch(level, xa, ya), self.fetch(level, xb, ya));
        let (c, d) = (self.fetch(level, xa, yb), self.fetch(level, xb, yb));
        let mut out = [0.0f32; 4];
        for k in 0..4 {
            let top = a[k] + (b[k] - a[k]) * tx;
            let bottom = c[k] + (d[k] - c[k]) * tx;
            out[k] = top + (bottom - top) * ty;
        }
        out
    }

    /// The colour at `(u, v)`, Catmull-Rom over 4 × 4 texels of level 0,
    /// clamped to the range of the texels it reads: no halo.
    #[must_use]
    pub fn bicubic(&self, u: f64, v: f64, wrap: TextureWrap) -> [f32; 4] {
        let (w, h) = (self.width, self.height);
        let (u, v) = (fold(u, wrap), fold(v, wrap));
        let (x, y) = (u * w as f64 - 0.5, v * h as f64 - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (tx, ty) = ((x - x0) as f32, (y - y0) as f32);
        let weights = |t: f32| {
            let (t2, t3) = (t * t, t * t * t);
            [
                0.5 * (-t3 + 2.0 * t2 - t),
                0.5 * (3.0 * t3 - 5.0 * t2 + 2.0),
                0.5 * (-3.0 * t3 + 4.0 * t2 + t),
                0.5 * (t3 - t2),
            ]
        };
        let (wx, wy) = (weights(tx), weights(ty));
        let mut out = [0.0f32; 4];
        let (mut lo, mut hi) = ([f32::INFINITY; 4], [f32::NEG_INFINITY; 4]);
        for (j, wyj) in wy.iter().enumerate() {
            let ty = texel(y0 as i64 - 1 + j as i64, h, wrap);
            for (i, wxi) in wx.iter().enumerate() {
                let tx = texel(x0 as i64 - 1 + i as i64, w, wrap);
                let c = self.fetch(0, tx, ty);
                for k in 0..4 {
                    out[k] += c[k] * wxi * wyj;
                    lo[k] = lo[k].min(c[k]);
                    hi[k] = hi[k].max(c[k]);
                }
            }
        }
        for k in 0..4 {
            out[k] = out[k].clamp(lo[k], hi[k]);
        }
        out
    }

    /// The brightness of each texel of level 0, 0 to 1.
    #[must_use]
    pub fn luma_plane(&self) -> Vec<f32> {
        self.levels[0]
            .2
            .chunks_exact(4)
            .map(|c| luma([c[0], c[1], c[2], c[3]]))
            .collect()
    }

    /// The brightness made to repeat: the difference between opposite edges
    /// taken out along each row and column, then brought to 0..1.
    #[must_use]
    pub fn seamless_height(&self) -> Vec<f32> {
        let (w, h) = (self.width, self.height);
        let mut out = self.luma_plane();
        if w > 1 {
            for y in 0..h {
                let step = out[y * w + w - 1] - out[y * w];
                for x in 0..w {
                    out[y * w + x] -= step * (x as f32 / (w - 1) as f32 - 0.5);
                }
            }
        }
        if h > 1 {
            for x in 0..w {
                let step = out[(h - 1) * w + x] - out[x];
                for y in 0..h {
                    out[y * w + x] -= step * (y as f32 / (h - 1) as f32 - 0.5);
                }
            }
        }
        let lo = out.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = out.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if hi - lo > 1e-6 {
            out.iter_mut().for_each(|v| *v = (*v - lo) / (hi - lo));
        } else {
            out.iter_mut().for_each(|v| *v = 0.5);
        }
        out
    }
}

/// A homography: `(x, y) -> (h0 x + h1 y + h2, h3 x + h4 y + h5) / (h6 x + h7 y + h8)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Homography(pub [f64; 9]);

fn cross(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

impl Homography {
    /// The homography taking `from[i]` to `to[i]`; `None` when three
    /// corners of either side are in line or the system has no solution.
    #[must_use]
    pub fn from_corners(from: [(f64, f64); 4], to: [(f64, f64); 4]) -> Option<Self> {
        for quad in [from, to] {
            for i in 0..4 {
                let (a, b, c) = (quad[i], quad[(i + 1) % 4], quad[(i + 2) % 4]);
                if cross(a, b, c).abs() < 1e-12 {
                    return None;
                }
            }
        }
        // Eight equations in h0..h7, h8 = 1.
        let mut m = [[0.0f64; 9]; 8];
        for (i, ((x, y), (u, v))) in from.iter().zip(&to).enumerate() {
            m[2 * i] = [*x, *y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, *u];
            m[2 * i + 1] = [0.0, 0.0, 0.0, *x, *y, 1.0, -v * x, -v * y, *v];
        }
        for col in 0..8 {
            let pivot = (col..8).max_by(|a, b| m[*a][col].abs().total_cmp(&m[*b][col].abs()))?;
            if m[pivot][col].abs() < 1e-12 {
                return None;
            }
            m.swap(col, pivot);
            for row in 0..8 {
                if row != col {
                    let f = m[row][col] / m[col][col];
                    let pivot_row = m[col];
                    for (cell, p) in m[row].iter_mut().zip(pivot_row).skip(col) {
                        *cell -= f * p;
                    }
                }
            }
        }
        let mut h = [0.0f64; 9];
        for (i, row) in m.iter().enumerate() {
            h[i] = row[8] / row[i];
        }
        h[8] = 1.0;
        h.iter().all(|v| v.is_finite()).then_some(Self(h))
    }

    /// The image of `p`; `None` at the line it sends to infinity.
    #[must_use]
    pub fn apply(&self, (x, y): (f64, f64)) -> Option<(f64, f64)> {
        let h = &self.0;
        let w = h[6] * x + h[7] * y + h[8];
        if w.abs() < 1e-12 {
            return None;
        }
        Some((
            (h[0] * x + h[1] * y + h[2]) / w,
            (h[3] * x + h[4] * y + h[5]) / w,
        ))
    }

    /// The homography that undoes this one.
    #[must_use]
    pub fn inverse(&self) -> Option<Self> {
        let [a, b, c, d, e, f, g, h, i] = self.0;
        let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
        if det.abs() < 1e-15 {
            return None;
        }
        let adj = [
            e * i - f * h,
            c * h - b * i,
            b * f - c * e,
            f * g - d * i,
            a * i - c * g,
            c * d - a * f,
            d * h - e * g,
            b * g - a * h,
            a * e - b * d,
        ];
        Some(Self(adj.map(|v| v / det)))
    }
}

/// Where the element is: from the layer's px to its local box, in
/// document units, and the size of the box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    /// The affine `[a, b, c, d, e, f]`: local = (a x + c y + e, b x + d y + f)
    /// for a point `(x, y)` of the layer, in px.
    pub to_local: [f64; 6],
    pub width: f64,
    pub height: f64,
    /// Device px per document unit.
    pub scale: f64,
}

impl Geometry {
    /// An upright box whose corner is at `(x, y)` px of the layer, `w` × `h`
    /// document units, at `scale`.
    #[must_use]
    pub fn upright(x: f64, y: f64, w: f64, h: f64, scale: f64) -> Self {
        Self {
            to_local: [1.0 / scale, 0.0, 0.0, 1.0 / scale, -x / scale, -y / scale],
            width: w,
            height: h,
            scale,
        }
    }

    fn local(&self, x: f64, y: f64) -> (f64, f64) {
        let [a, b, c, d, e, f] = self.to_local;
        (a * x + c * y + e, b * x + d * y + f)
    }
}

const BUILTIN: [BuiltinTexture; 12] = [
    BuiltinTexture::Paper,
    BuiltinTexture::Canvas,
    BuiltinTexture::Fabric,
    BuiltinTexture::Stone,
    BuiltinTexture::Wood,
    BuiltinTexture::Metal,
    BuiltinTexture::Clouds,
    BuiltinTexture::Grain,
    BuiltinTexture::Dots,
    BuiltinTexture::Lines,
    BuiltinTexture::Cracks,
    BuiltinTexture::Noise,
];

/// Value noise that repeats every `period` cells, in `0..1`.
fn periodic_noise(seed: u64, x: f64, y: f64, period: i64) -> f64 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i64, fy as i64);
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (smooth(x - fx), smooth(y - fy));
    let at = |dx: i64, dy: i64| {
        let (cx, cy) = ((ix + dx).rem_euclid(period), (iy + dy).rem_euclid(period));
        (mix(seed ^ mix(cx as u64 ^ mix(cy as u64))) >> 11) as f64 / (1u64 << 53) as f64
    };
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * tx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * tx;
    top + (bottom - top) * ty
}

/// `octaves` of periodic noise over the tile, the first with `cells`
/// across, each twice as fine and half as strong, in `0..1`.
fn periodic_fbm(seed: u64, u: f64, v: f64, cells: i64, octaves: u32) -> f64 {
    let (mut sum, mut total, mut amp) = (0.0, 0.0, 1.0);
    for o in 0..octaves {
        let p = cells << o;
        sum += amp * periodic_noise(mix(seed ^ u64::from(o)), u * p as f64, v * p as f64, p);
        total += amp;
        amp *= 0.5;
    }
    sum / total
}

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The colour of `kind` at `(u, v)` of the tile, 0 to 1, straight sRGB.
fn pattern(kind: BuiltinTexture, u: f64, v: f64) -> [f64; 3] {
    use std::f64::consts::TAU;
    let seed = 0x5EED_0000 + kind as u64;
    let grey = |g: f64| [g, g, g];
    let tint = |g: f64, t: [f64; 3]| [g * t[0], g * t[1], g * t[2]];
    match kind {
        BuiltinTexture::Paper => {
            let n = periodic_fbm(seed, u, v, 32, 5);
            tint(0.90 + 0.10 * n, [1.0, 0.985, 0.95])
        }
        BuiltinTexture::Grain => grey(0.35 + 0.4 * periodic_fbm(seed, u, v, 256, 2)),
        BuiltinTexture::Canvas => {
            let warp = (TAU * 64.0 * u).sin().abs();
            let weft = (TAU * 64.0 * v).sin().abs();
            let n = periodic_fbm(seed, u, v, 64, 3);
            tint(0.62 + 0.18 * warp.max(weft) + 0.12 * n, [1.0, 0.93, 0.80])
        }
        BuiltinTexture::Fabric => {
            let twill = 0.5 + 0.5 * (TAU * 48.0 * (u + v)).sin();
            let n = periodic_fbm(seed, u, v, 128, 2);
            tint(0.45 + 0.3 * twill + 0.15 * n, [0.80, 0.86, 1.0])
        }
        BuiltinTexture::Stone => {
            let n = periodic_fbm(seed, u, v, 8, 6);
            let ridge = 1.0 - (2.0 * n - 1.0).abs();
            grey(0.35 + 0.45 * ridge)
        }
        BuiltinTexture::Cracks => {
            let n = periodic_fbm(seed, u, v, 6, 5);
            let line = smoothstep(0.0, 0.04, (n - 0.5).abs());
            tint(0.25 + 0.6 * line, [1.0, 0.97, 0.92])
        }
        BuiltinTexture::Wood => {
            let warp = periodic_fbm(seed, u, v, 4, 4);
            let ring = (8.0 * u + 1.5 * warp).rem_euclid(1.0);
            let grain = periodic_fbm(seed ^ 1, u, v, 128, 2);
            let g = 0.55 + 0.25 * smoothstep(0.2, 0.8, ring) + 0.1 * grain;
            tint(g, [0.86, 0.6, 0.36])
        }
        BuiltinTexture::Metal => {
            // Brushed: fine across the strokes, long along them.
            let n = periodic_noise(seed, u * 8.0, v * 256.0, 8)
                .mul_add(0.6, 0.4 * periodic_noise(seed ^ 2, u * 16.0, v * 512.0, 16));
            grey(0.62 + 0.18 * n)
        }
        BuiltinTexture::Clouds => {
            let n = periodic_fbm(seed, u, v, 4, 6);
            tint(0.45 + 0.55 * smoothstep(0.3, 0.8, n), [0.92, 0.95, 1.0])
        }
        BuiltinTexture::Noise => grey(periodic_fbm(seed, u, v, 64, 4)),
        BuiltinTexture::Dots => {
            let (cu, cv) = (
                (u * 16.0).rem_euclid(1.0) - 0.5,
                (v * 16.0).rem_euclid(1.0) - 0.5,
            );
            let d = cu.hypot(cv);
            grey(0.2 + 0.75 * smoothstep(0.22, 0.28, d))
        }
        BuiltinTexture::Lines => grey(0.5 + 0.4 * (TAU * 24.0 * u).sin()),
    }
}

/// The built-in texture `kind`, made once.
#[must_use]
pub fn builtin(kind: BuiltinTexture) -> Arc<TexturePixels> {
    static MADE: [OnceLock<Arc<TexturePixels>>; 12] = [const { OnceLock::new() }; 12];
    let index = BUILTIN.iter().position(|k| *k == kind).unwrap_or(0);
    Arc::clone(MADE[index].get_or_init(|| {
        let n = BUILTIN_SIDE;
        let mut px = Vec::with_capacity(n * n * 4);
        for y in 0..n {
            for x in 0..n {
                let (u, v) = ((x as f64 + 0.5) / n as f64, (y as f64 + 0.5) / n as f64);
                let [r, g, b] = pattern(kind, u, v);
                px.extend_from_slice(&[
                    srgb_to_linear(r.clamp(0.0, 1.0) as f32),
                    srgb_to_linear(g.clamp(0.0, 1.0) as f32),
                    srgb_to_linear(b.clamp(0.0, 1.0) as f32),
                    1.0,
                ]);
            }
        }
        Arc::new(
            TexturePixels::new(n, n, px).unwrap_or_else(|| TexturePixels {
                width: 1,
                height: 1,
                levels: vec![(1, 1, vec![1.0; 4])],
            }),
        )
    }))
}

/// The texture coordinate of each pixel of the layer, and the size of one
/// layer pixel in texels (for the level of detail); `None` where the
/// perspective sends the pixel nowhere.
fn coordinates(
    size: (usize, usize),
    texture: &TextureFinish,
    pixels: &TexturePixels,
    geometry: &Geometry,
) -> (Vec<Option<(f64, f64)>>, f64) {
    let (w, h) = size;
    let (bw, bh) = (geometry.width.max(1e-9), geometry.height.max(1e-9));
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let inverse = texture.perspective.and_then(|c| {
        let to = [
            (c[0].x, c[0].y),
            (c[1].x, c[1].y),
            (c[2].x, c[2].y),
            (c[3].x, c[3].y),
        ];
        Homography::from_corners(square, to)?.inverse()
    });
    let (sin, cos) = (-texture.rotation_deg).to_radians().sin_cos();
    let scale = texture.scale.max(1e-6);
    let offset = (texture.offset_x / bw, texture.offset_y / bh);
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let (lx, ly) = geometry.local(x as f64 + 0.5, y as f64 + 0.5);
            let (nx, ny) = (lx / bw, ly / bh);
            let uv = match &inverse {
                Some(inv) => inv.apply((nx, ny)),
                None => Some((nx, ny)),
            };
            out.push(uv.map(|(u, v)| {
                let (du, dv) = ((u - 0.5) * scale, (v - 0.5) * scale);
                (
                    cos * du - sin * dv + 0.5 + offset.0,
                    sin * du + cos * dv + 0.5 + offset.1,
                )
            }));
        }
    }
    // One layer pixel is 1 / (box px) of the box, times the repetitions.
    let box_px = (bw * geometry.scale).max(bh * geometry.scale).max(1.0);
    let texels = scale * pixels.width.max(pixels.height) as f64 / box_px;
    (out, texels)
}

/// The level of detail for `texels` texels per layer pixel.
fn level_for(texels: f64, pixels: &TexturePixels) -> usize {
    if texels <= 1.0 {
        0
    } else {
        (texels.log2().floor() as usize).min(pixels.level_count() - 1)
    }
}

/// The colour of the texture at `uv`, by the quality asked for.
fn sample(
    pixels: &TexturePixels,
    uv: (f64, f64),
    wrap: TextureWrap,
    level: usize,
    quality: FinishQuality,
) -> [f32; 4] {
    if level == 0 && quality == FinishQuality::Export {
        pixels.bicubic(uv.0, uv.1, wrap)
    } else {
        pixels.bilinear(uv.0, uv.1, wrap, level)
    }
}

fn straight(px: &[f32]) -> [f32; 3] {
    if px[3] > 0.0 {
        [px[0] / px[3], px[1] / px[3], px[2] / px[3]]
    } else {
        [0.0; 3]
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn normalize([x, y, z]: [f32; 3]) -> [f32; 3] {
    let len = (x * x + y * y + z * z).sqrt();
    if len > 0.0 {
        [x / len, y / len, z / len]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// The layer `rgba` (premultiplied linear, coverage `mask`, `size`) with
/// `texture` of `pixels` on it; `heights`, a material's own height, is what
/// the relief modes light in place of the brightness of `pixels` (D-134).
#[must_use]
pub fn apply(
    rgba: &[f32],
    mask: &[f32],
    size: (usize, usize),
    texture: &TextureFinish,
    (pixels, heights): (&TexturePixels, Option<&TexturePixels>),
    geometry: &Geometry,
    quality: FinishQuality,
) -> Vec<f32> {
    let (w, h) = size;
    let mut out = rgba.to_vec();
    let (uvs, texels) = coordinates(size, texture, pixels, geometry);
    let level = level_for(texels, pixels);
    let samples: Vec<[f32; 4]> = uvs
        .iter()
        .zip(mask)
        .map(|(uv, m)| match uv {
            Some(uv) if *m > 0.0 => sample(pixels, *uv, texture.wrap, level, quality),
            _ => [0.0; 4],
        })
        .collect();
    let mixing = texture.mix as f32;
    let light = Light::new(texture.light_azimuth_deg, texture.light_elevation_deg);
    let flat = light.shade([0.0, 0.0, 1.0]).max(1e-6);
    // One texel in layer px, for the soft modes.
    let texel_px = (1.0 / texels.max(1e-6)) as f32;
    match texture.mode {
        TextureMode::Color => {
            for i in 0..w * h {
                if mask[i] <= 0.0 {
                    continue;
                }
                let px = &mut out[i * 4..i * 4 + 4];
                let base = straight(px);
                let tex = samples[i];
                let t = mixing * tex[3];
                for c in 0..3 {
                    let painted = if texture.screen {
                        1.0 - (1.0 - base[c]) * (1.0 - tex[c])
                    } else {
                        tex[c]
                    };
                    px[c] = lerp(base[c], painted, t).clamp(0.0, 1.0) * px[3];
                }
            }
        }
        TextureMode::Height => {}
        TextureMode::Transparency => {
            for i in 0..w * h {
                if mask[i] <= 0.0 {
                    continue;
                }
                let l = luma(samples[i]);
                let a = if texture.invert { l } else { 1.0 - l };
                let keep = lerp(1.0, a, mixing).clamp(0.0, 1.0);
                for c in 0..4 {
                    out[i * 4 + c] *= keep;
                }
            }
        }
        TextureMode::Relief | TextureMode::ReliefColor | TextureMode::ReliefSoft => {
            let mut height: Vec<f32> = match heights {
                // The material's height, at the same place of the texture.
                Some(heights) => {
                    let level = level_for(texels, heights);
                    uvs.iter()
                        .zip(mask)
                        .map(|(uv, m)| match uv {
                            Some(uv) if *m > 0.0 => {
                                luma(sample(heights, *uv, texture.wrap, level, quality))
                            }
                            _ => 0.0,
                        })
                        .collect()
                }
                None => samples.iter().map(|c| luma(*c)).collect(),
            };
            if texture.invert {
                height.iter_mut().for_each(|v| *v = 1.0 - *v);
            }
            if texture.mode == TextureMode::ReliefSoft {
                // σ = 2 texels; the shared blur takes the radius, 2σ.
                height = crate::effects::blur_plane(&height, w, h, f64::from(4.0 * texel_px));
            }
            let k = texture.depth as f32 / 10.0;
            for y in 0..h {
                for x in 0..w {
                    let i = y * w + x;
                    if mask[i] <= 0.0 {
                        continue;
                    }
                    let at = |x: usize, y: usize| height[y * w + x];
                    let (x0, x1) = (x.saturating_sub(1), (x + 1).min(w - 1));
                    let (y0, y1) = (y.saturating_sub(1), (y + 1).min(h - 1));
                    let gx = (at(x1, y) - at(x0, y)) / (x1 - x0).max(1) as f32;
                    let gy = (at(x, y1) - at(x, y0)) / (y1 - y0).max(1) as f32;
                    let n = normalize([-gx * k, -gy * k, 1.0]);
                    let shade = light.shade(n) / flat;
                    let px = &mut out[i * 4..i * 4 + 4];
                    let base = straight(px);
                    let tex = samples[i];
                    for c in 0..3 {
                        let lit = base[c] * shade;
                        let color = if texture.mode == TextureMode::ReliefColor {
                            lerp(lit, tex[c] * shade, mixing)
                        } else {
                            lit
                        };
                        px[c] = color.clamp(0.0, 1.0) * px[3];
                    }
                }
            }
        }
        TextureMode::ImageRelief | TextureMode::ImageReliefSoft => {
            let k = texture.depth as f32 / 50.0;
            // The normal a map stores, read in its own encoding.
            let mut normals: Vec<[f32; 3]> = samples
                .iter()
                .map(|c| {
                    let n = [
                        2.0 * linear_to_srgb(c[0]) - 1.0,
                        2.0 * linear_to_srgb(c[1]) - 1.0,
                        2.0 * linear_to_srgb(c[2]) - 1.0,
                    ];
                    let ny = if texture.flip_y { -n[1] } else { n[1] };
                    normalize([n[0] * k, ny * k, n[2].max(1e-3)])
                })
                .collect();
            if texture.mode == TextureMode::ImageReliefSoft {
                let radius = f64::from(3.0 * texel_px);
                let planes: Vec<Vec<f32>> = (0..3)
                    .map(|c| {
                        let plane: Vec<f32> = normals.iter().map(|n| n[c]).collect();
                        crate::effects::blur_plane(&plane, w, h, radius)
                    })
                    .collect();
                normals = (0..w * h)
                    .map(|i| normalize([planes[0][i], planes[1][i], planes[2][i]]))
                    .collect();
            }
            for i in 0..w * h {
                if mask[i] <= 0.0 {
                    continue;
                }
                let shade = light.shade(normals[i]) / flat;
                let px = &mut out[i * 4..i * 4 + 4];
                let base = straight(px);
                let tex = samples[i];
                for c in 0..3 {
                    let lit = base[c] * shade;
                    let color = if mixing > 0.0 {
                        lerp(lit, tex[c] * shade, mixing)
                    } else {
                        lit
                    };
                    px[c] = color.clamp(0.0, 1.0) * px[3];
                }
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "texture_tests.rs"]
mod tests;
