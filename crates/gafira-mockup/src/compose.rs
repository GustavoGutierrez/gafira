//! The surface compositor of the photo profile v2 (spec 151, S151-03 and
//! S151-04): where each photo px reads the design, and how the print takes
//! the photo's light, in linear light. The same numbers as the reference of
//! the kit, so its pictures come back byte for byte.

use gafira_doc::{MockupFit, MockupLightMode, MockupProjection, MockupSettings, MockupSurface};
use rayon::prelude::*;

/// The maps of one surface, decoded as data, the size of the photo.
#[derive(Clone, Debug, Default)]
pub struct SurfaceMaps {
    /// Coverage, 8-bit: 0 keeps the photo, 255 prints.
    pub mask: Vec<u8>,
    /// R and G of the displacement, around 32768.
    pub xy: Option<Vec<[u16; 2]>>,
    /// R and G of the UV map of a sleeve (profile v3): U and V / 65535.
    pub uv: Option<Vec<[u16; 2]>>,
    pub diffuse: Option<Vec<u16>>,
    pub texture: Option<Vec<u16>>,
    pub specular: Option<Vec<u16>>,
}

/// A design: premultiplied linear RGBA, four `f32` a px.
#[derive(Clone, Debug)]
pub struct Art {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<f32>,
    /// The straight 8-bit sRGB RGBA it came from: a sleeve reads it as the
    /// reference does, for the same bytes.
    pub rgba: Vec<u8>,
}

/// The linear value of each 8-bit sRGB level.
fn linear_table() -> &'static [f64; 256] {
    static TABLE: std::sync::OnceLock<[f64; 256]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut out = [0.0; 256];
        for (i, v) in out.iter_mut().enumerate() {
            let c = i as f64;
            *v = if i < 11 {
                c / 3294.6
            } else {
                ((c / 255.0 + 0.055) / 1.055).powf(2.4)
            };
        }
        out
    })
}

/// The 8-bit sRGB level of a linear value.
fn to_srgb(x: f64) -> u8 {
    let s = if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    };
    (255.0 * s.clamp(0.0, 1.0)).round() as u8
}

impl Art {
    /// No design: a surface with only its colour.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            width: 0,
            height: 0,
            pixels: Vec::new(),
            rgba: Vec::new(),
        }
    }

    /// `rgba` (straight 8-bit sRGB, `width` × `height`) as a design.
    #[must_use]
    pub fn from_rgba8(width: u32, height: u32, rgba: &[u8]) -> Self {
        let lin = linear_table();
        let pixels = rgba
            .chunks_exact(4)
            .flat_map(|p| {
                let a = f64::from(p[3]) / 255.0;
                [
                    (lin[usize::from(p[0])] * a) as f32,
                    (lin[usize::from(p[1])] * a) as f32,
                    (lin[usize::from(p[2])] * a) as f32,
                    a as f32,
                ]
            })
            .collect();
        Self {
            width,
            height,
            pixels,
            rgba: rgba.to_vec(),
        }
    }
}

/// U of the front of a cylinder seen over `theta` radians on each side,
/// for `s` across its outline (profile v2): 0, ½ and 1 at the edges and
/// the middle.
#[must_use]
pub fn cylinder_u(s: f64, theta: f64) -> f64 {
    if theta.abs() < 1e-12 {
        return s;
    }
    0.5 + ((2.0 * s - 1.0) * theta.sin()).clamp(-1.0, 1.0).asin() / (2.0 * theta)
}

/// The UV on `surface` that the photo point `(x, y)` reads, before the
/// displacement; `None` outside the surface.
#[must_use]
pub fn surface_uv(surface: &MockupSurface, x: f64, y: f64) -> Option<(f64, f64)> {
    let [[l, t], [r, _], [b, h], [a, _]] = surface.quad_px;
    let v = (y - t) / (h - t);
    let u = (x - l - (a - l) * v) / ((r - l) * (1.0 - v) + (b - a) * v);
    if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
        return None;
    }
    let u = match surface.projection {
        MockupProjection::Plane | MockupProjection::Sleeve { .. } => u,
        MockupProjection::Cylinder { half_angle_deg } => {
            cylinder_u(u, half_angle_deg * std::f64::consts::PI / 180.0)
        }
    };
    Some((u, v))
}

/// The design px (centres at half px) that the surface point `uv` reads
/// for a design of `size` under `settings` (profile v2 §5.4).
#[must_use]
pub fn art_px(
    surface: &MockupSurface,
    settings: &MockupSettings,
    (u, v): (f64, f64),
    (w, h): (f64, f64),
) -> (f64, f64) {
    let aspect = surface.print_aspect;
    let (ka, kb) = (aspect / w, 1.0 / h);
    let k = settings.zoom
        * match settings.fit {
            MockupFit::Contain => ka.min(kb),
            MockupFit::Cover => ka.max(kb),
        };
    let angle = settings.rotation_deg * std::f64::consts::PI / 180.0;
    let (c, s) = (angle.cos(), angle.sin());
    let x = (u - settings.center[0]) * aspect;
    let y = v - settings.center[1];
    (
        (x * c + y * s) / k + w / 2.0 - 0.5,
        (y * c - x * s) / k + h / 2.0 - 0.5,
    )
}

/// The design at `(u, v)` px, bilinear, transparent outside.
fn sample(art: &Art, u: f64, v: f64) -> [f64; 4] {
    let (w, h) = (i64::from(art.width), i64::from(art.height));
    let mut out = [0.0; 4];
    let (u0, v0) = (u.floor() as i64, v.floor() as i64);
    for j in v0..=v0 + 1 {
        for a in u0..=u0 + 1 {
            if j < 0 || a < 0 || j >= h || a >= w {
                continue;
            }
            let t = (1.0 - (u - a as f64).abs()) * (1.0 - (v - j as f64).abs());
            let i = 4 * (j * w + a) as usize;
            for (ch, o) in out.iter_mut().enumerate() {
                *o += t * f64::from(art.pixels[i + ch]);
            }
        }
    }
    out
}

/// The design around a sleeve at `(x, y)` design px (profile v3): bilinear,
/// repeated across and held at the top and bottom; premultiplied linear,
/// summed in the order of the reference.
fn sample_wrapped(art: &Art, x: f64, y: f64) -> [f64; 4] {
    let lin = linear_table();
    let (w, h) = (art.width as usize, art.height as usize);
    let (ix, iy) = (x.floor() as i64, y.floor() as i64);
    let mut p = [0.0; 4];
    for j in iy..=iy + 1 {
        for k in ix..=ix + 1 {
            let row = (j as usize).min(h - 1);
            let col = (k + w as i64).rem_euclid(w as i64) as usize;
            let q = 4 * (row * w + col);
            let a = f64::from(art.rgba[q + 3]) / 255.0
                * (1.0 - (x - k as f64).abs())
                * (1.0 - (y - j as f64).abs());
            p[3] += a;
            for c in 0..3 {
                p[c] += a * lin[usize::from(art.rgba[q + c])];
            }
        }
    }
    p
}

/// The design `p` (premultiplied linear) over the opaque colour `fill`.
fn under_fill(p: &mut [f64; 4], fill: Option<[u8; 3]>) {
    let Some(fill) = fill else {
        return;
    };
    let lin = linear_table();
    let rest = 1.0 - p[3];
    for c in 0..3 {
        p[c] += lin[usize::from(fill[c])] * rest;
    }
    p[3] = 1.0;
}

/// One sleeve over the px `i` (profile v3): the UV map gives where the
/// design is read, turned by the rotation; the 8-bit light maps shade it.
fn sleeve_px(
    (surface, maps, art): (&MockupSurface, &SurfaceMaps, &Art),
    i: usize,
    under: &mut [f64; 3],
) -> bool {
    let Some(uv) = &maps.uv else {
        return false;
    };
    if maps.mask[i] == 0 {
        return false;
    }
    let settings = &surface.settings;
    let [ru, rv] = uv[i];
    let u = f64::from(ru) / 65535.0 + settings.rotation_deg / 360.0;
    let v = f64::from(rv) / 65535.0;
    let mut p = if art.width == 0 || art.height == 0 {
        [0.0; 4]
    } else {
        let (w, h) = (f64::from(art.width), f64::from(art.height));
        let u = if settings.flip_x { 1.0 - u } else { u };
        let v = if settings.flip_y { 1.0 - v } else { v };
        let x = (u - u.floor()) * w - 0.5;
        let y = (v * h - 0.5).clamp(0.0, h - 1.0);
        sample_wrapped(art, x, y)
    };
    under_fill(&mut p, surface.fill);
    if p[3] == 0.0 {
        return false;
    }
    if settings.opacity < 1.0 {
        for c in &mut p {
            *c *= settings.opacity;
        }
    }
    // 8-bit maps read through 16 bits: level × 257, given back exactly.
    let level =
        |map: &Option<Vec<u16>>, none: f64| map.as_ref().map_or(none, |m| f64::from(m[i]) / 257.0);
    let d = level(&maps.diffuse, 255.0) / 255.0;
    let t = level(&maps.texture, 128.0) / 128.0;
    let s = level(&maps.specular, 0.0) / 255.0;
    for c in 0..3 {
        under[c] = (1.0 - p[3]) * under[c] + d * t * p[c] + s * p[3];
    }
    true
}

/// One surface over the px `i` at `(x, y)`: the linear colour `under`
/// becomes the print; `photo` is the photo's own linear colour, which
/// lights it. Whether it printed.
fn print_px(
    (surface, maps, art): (&MockupSurface, &SurfaceMaps, &Art),
    i: usize,
    (x, y): (f64, f64),
    photo: [f64; 3],
    under: &mut [f64; 3],
) -> bool {
    if surface.is_sleeve() {
        return sleeve_px((surface, maps, art), i, under);
    }
    let mask = maps.mask[i];
    if mask == 0 {
        return false;
    }
    let settings = &surface.settings;
    let Some((u, v)) = surface_uv(surface, x, y) else {
        return false;
    };
    let (u, v) = match (surface.displacement, &maps.xy) {
        (Some(d), Some(xy)) => {
            let [dx, dy] = xy[i];
            let shift = |c: u16| ((f64::from(c) - 32768.0) / 32767.0).clamp(-1.0, 1.0);
            (
                u + settings.strength * d.amplitude_uv[0] * shift(dx),
                v + settings.strength * d.amplitude_uv[1] * shift(dy),
            )
        }
        _ => (u, v),
    };
    if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
        return false;
    }
    let (w, h) = (f64::from(art.width), f64::from(art.height));
    let mut p = if art.width == 0 || art.height == 0 {
        [0.0; 4]
    } else {
        let (au, av) = art_px(surface, settings, (u, v), (w, h));
        let au = if settings.flip_x { w - 1.0 - au } else { au };
        let av = if settings.flip_y { h - 1.0 - av } else { av };
        if au <= -1.0 || av <= -1.0 || au >= w || av >= h {
            [0.0; 4]
        } else {
            sample(art, au, av)
        }
    };
    under_fill(&mut p, surface.fill);
    if p[3] == 0.0 {
        return false;
    }
    let f = f64::from(mask) / 255.0 * settings.opacity;
    let read = |map: &Option<Vec<u16>>| map.as_ref().map_or(0.0, |m| f64::from(m[i]));
    let diffuse = maps.diffuse.as_ref().map_or(65535.0, |m| f64::from(m[i])) / 65535.0;
    let texture = maps.texture.as_ref().map_or(32768.0, |m| f64::from(m[i])) / 32768.0;
    let specular = read(&maps.specular) / 65535.0 * settings.specular_gain;
    for ch in 0..3 {
        let b = photo[ch];
        let light = b.min(specular);
        let d = match surface.lighting.mode {
            MockupLightMode::Base | MockupLightMode::Sleeve => b - light,
            MockupLightMode::Maps => diffuse * (1.0 + (texture - 1.0) * settings.texture_gain),
        };
        under[ch] = under[ch] * (1.0 - f * p[3]) + f * (p[ch] * d + p[3] * light);
    }
    true
}

/// `photo` (straight 8-bit sRGB RGBA, `width` × `height`) with each
/// surface's design printed on it, back to front. A px no design reaches
/// is copied as it was; the alpha of the photo is kept.
#[must_use]
pub fn compose(
    photo: &[u8],
    (width, _height): (u32, u32),
    surfaces: &[(&MockupSurface, &SurfaceMaps, &Art)],
) -> Vec<u8> {
    let lin = linear_table();
    let w = width as usize;
    let mut out = photo.to_vec();
    out.par_chunks_mut(w * 4)
        .enumerate()
        .for_each(|(row, line)| {
            let y = row as f64 + 0.5;
            for (col, px) in line.chunks_exact_mut(4).enumerate() {
                if px[3] == 0 {
                    continue;
                }
                let i = row * w + col;
                let x = col as f64 + 0.5;
                let photo = [
                    lin[usize::from(px[0])],
                    lin[usize::from(px[1])],
                    lin[usize::from(px[2])],
                ];
                let mut under = photo;
                let mut printed = false;
                for layer in surfaces {
                    printed |= print_px(*layer, i, (x, y), photo, &mut under);
                }
                if printed {
                    for ch in 0..3 {
                        px[ch] = to_srgb(under[ch].clamp(0.0, 1.0));
                    }
                }
            }
        });
    out
}

/// One channel of the light formula (profile v2): the photo `base`, the
/// premultiplied design `art` of alpha `alpha`, the coverage `mask`, the
/// opacity and the highlight `specular`, in the photo's own light.
#[must_use]
pub fn shade_channel(
    base: f64,
    art: f64,
    alpha: f64,
    (mask, opacity): (f64, f64),
    specular: f64,
) -> f64 {
    let f = mask * opacity;
    if f * alpha == 0.0 {
        return base;
    }
    let s = specular.clamp(0.0, base);
    (base * (1.0 - f * alpha) + f * (art * (base - s) + alpha * s)).clamp(0.0, 1.0)
}
