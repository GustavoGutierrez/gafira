//! «Relieve» (spec 118): a height over the distance to the edge, its normal
//! and the shared light, in twenty kinds. Device px throughout: the width
//! and the depth are document units times the scale, so a slope is the same
//! at every zoom.
//!
//! The shading is relative to a flat surface under the same light, so a
//! relief with no depth leaves the colour as it is and a flat middle keeps
//! the colour of the fill.

use gafira_color::Color;
use gafira_doc::{ReliefFinish, ReliefKind, ReliefProfile};

use super::FinishQuality;
use super::lighting::{Light, SHININESS, normal_from_height};
use super::noise::{fbm, mix};
use super::sdf::signed_distance;

/// What the relief makes of the layer.
pub(super) struct Relieved {
    /// The finished element, premultiplied linear RGBA.
    pub(super) layer: Vec<f32>,
    /// What goes behind it (the glow of «Contraluz»).
    pub(super) behind: Option<Vec<f32>>,
}

/// The layer to relieve and where it sits.
pub(super) struct Layer<'a> {
    pub(super) rgba: &'a [f32],
    pub(super) mask: &'a [f32],
    pub(super) width: usize,
    pub(super) height: usize,
    /// Device px per document unit.
    pub(super) scale: f32,
    /// The box of the element in the layer's px: `[x0, y0, x1, y1]`.
    pub(super) bounds: [f32; 4],
    /// The page position of the layer's top-left pixel, device px.
    pub(super) origin: (i32, i32),
    pub(super) seed: u64,
}

/// `h(t)` of `profile`, `t` from the outer edge (0) to the inside (1),
/// clamped to `0..=1`.
#[must_use]
pub fn profile(profile: ReliefProfile, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match profile {
        ReliefProfile::Rounded => (1.0 - (1.0 - t) * (1.0 - t)).max(0.0).sqrt(),
        ReliefProfile::Linear => t,
        ReliefProfile::Quadratic => t * t,
        ReliefProfile::Quartic => t * t * t * t,
        ReliefProfile::Hyperbolic => (3.0 * t).tanh() / 3f32.tanh(),
        ReliefProfile::V => (2.0 * t - 1.0).abs(),
    }
}

/// Whether a relief of `width` document units is cut to half the shorter
/// side of a box of `box_w` × `box_h` (spec 118, small elements).
#[must_use]
pub fn relief_is_clamped(width: f64, box_w: f64, box_h: f64) -> bool {
    width > box_w.min(box_h) / 2.0
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn linear(color: Option<Color>, or: [f32; 3]) -> [f32; 3] {
    color.map_or(or, |c| {
        let l = c.to_linear_srgb();
        [l.r, l.g, l.b]
    })
}

/// The colour of a premultiplied pixel, straight.
fn straight(px: &[f32]) -> [f32; 3] {
    if px[3] > 0.0 {
        [px[0] / px[3], px[1] / px[3], px[2] / px[3]]
    } else {
        [0.0; 3]
    }
}

/// Samples of a directional or radial blur.
fn samples(quality: FinishQuality, preview: usize, export: usize) -> usize {
    match quality {
        FinishQuality::Preview => preview,
        FinishQuality::Export => export,
    }
}

/// The relief of `layer`.
pub(super) fn relieve(
    layer: &Layer<'_>,
    relief: &ReliefFinish,
    quality: FinishQuality,
) -> Relieved {
    let (w, h) = (layer.width, layer.height);
    let scale = layer.scale;
    let [bx0, by0, bx1, by1] = layer.bounds;
    let (box_w, box_h) = ((bx1 - bx0).max(1.0), (by1 - by0).max(1.0));
    // Small elements: the width is at most half the shorter side.
    let width_px = ((relief.width as f32) * scale)
        .max(0.5)
        .min(box_w.min(box_h) / 2.0)
        .max(0.5);
    let depth_px = relief.depth as f32 * scale;
    let intensity = relief.intensity as f32;
    let light = Light::new(relief.light_azimuth_deg, relief.light_elevation_deg);
    let (sin_t, cos_t) = (relief.light_azimuth_deg as f32).to_radians().sin_cos();
    // The kinds laid over the box or the layer need no distance to the edge.
    let measured = !matches!(
        relief.kind,
        ReliefKind::Trail
            | ReliefKind::Zoom
            | ReliefKind::Blur
            | ReliefKind::GradientLight
            | ReliefKind::Sphere
    );
    let d = if measured {
        signed_distance(layer.mask, w, h)
    } else {
        Vec::new()
    };
    let t_at = |i: usize| (d[i] / width_px).clamp(0.0, 1.0);
    let centre = ((bx0 + bx1) / 2.0, (by0 + by1) / 2.0);
    let radial = |x: usize, y: usize| {
        let u = 2.0 * (x as f32 + 0.5 - centre.0) / box_w;
        let v = 2.0 * (y as f32 + 0.5 - centre.1) / box_h;
        (u, v)
    };
    let mut out = layer.rgba.to_vec();
    match relief.kind {
        ReliefKind::Edge => {
            let color = layer_color(relief.light_color);
            for i in 0..w * h {
                if layer.mask[i] <= 0.0 {
                    continue;
                }
                let band = (width_px - d[i] + 0.5).clamp(0.0, 1.0) * intensity;
                let px = &mut out[i * 4..i * 4 + 4];
                let base = straight(px);
                let paint = color.unwrap_or(base);
                for c in 0..3 {
                    px[c] = lerp(base[c], paint[c], band) * px[3];
                }
            }
        }
        ReliefKind::SoftEdge => {
            for i in 0..w * h {
                let fade = smoothstep(0.0, 1.0, t_at(i));
                for c in 0..4 {
                    out[i * 4 + c] *= fade;
                }
            }
        }
        ReliefKind::Sphere => {
            let flat = Shading::flat(&light, 48.0);
            for y in 0..h {
                for x in 0..w {
                    let i = y * w + x;
                    if layer.mask[i] <= 0.0 {
                        continue;
                    }
                    let (u, v) = radial(x, y);
                    let r2 = u * u + v * v;
                    let n = normalize([u, v, (1.0 - r2).max(0.0).sqrt()]);
                    shade_pixel(
                        &mut out[i * 4..i * 4 + 4],
                        &light,
                        n,
                        &flat,
                        relief,
                        intensity,
                        1.0,
                    );
                }
            }
        }
        ReliefKind::Block => out = block(layer, &d, depth_px, (cos_t, sin_t), &light, quality),
        ReliefKind::Trail => {
            let n = samples(quality, 8, 32);
            let step = (cos_t * width_px, sin_t * width_px);
            let trailed = trail(layer, n, step);
            blend_into(&mut out, &trailed, intensity);
        }
        ReliefKind::Zoom => {
            let n = samples(quality, 8, 32);
            let focus = (
                centre.0 + cos_t * box_w / 2.0,
                centre.1 + sin_t * box_h / 2.0,
            );
            let strength = width_px / box_w.max(box_h);
            // As many samples as the longest step needs, one every 1.5 px.
            let far = [
                (0.0, 0.0),
                (w as f32, 0.0),
                (0.0, h as f32),
                (w as f32, h as f32),
            ]
            .iter()
            .map(|(x, y)| (x - focus.0).hypot(y - focus.1))
            .fold(0.0f32, f32::max);
            let n = n.min(((far * strength) / 1.5).ceil().max(4.0) as usize);
            let zoomed = zoom(layer, n, focus, strength);
            blend_into(&mut out, &zoomed, intensity);
        }
        ReliefKind::Backlight => {
            let glow = backlight(layer, &d, width_px, relief, intensity);
            return Relieved {
                layer: out,
                behind: Some(glow),
            };
        }
        ReliefKind::Blur => {
            // σ = width / 3; the shared blur takes the radius, 2σ.
            let radius = f64::from(2.0 * width_px / 3.0);
            let mut blurred = vec![0.0; w * h * 4];
            for c in 0..4 {
                let plane: Vec<f32> = (0..w * h).map(|i| layer.rgba[i * 4 + c]).collect();
                let done = crate::effects::blur_plane(&plane, w, h, radius);
                for (i, v) in done.into_iter().enumerate() {
                    blurred[i * 4 + c] = v;
                }
            }
            blend_into(&mut out, &blurred, intensity);
        }
        ReliefKind::GradientLight => {
            let max_dim = box_w.max(box_h);
            for y in 0..h {
                for x in 0..w {
                    let i = y * w + x;
                    let (dx, dy) = (x as f32 + 0.5 - centre.0, y as f32 + 0.5 - centre.1);
                    let g = (0.5 + 0.5 * (dx * cos_t + dy * sin_t) / max_dim).clamp(0.0, 1.0);
                    let k = 1.0 + intensity * (2.0 * g - 1.0);
                    let px = &mut out[i * 4..i * 4 + 4];
                    for c in 0..3 {
                        px[c] = (px[c] * k).clamp(0.0, px[3]);
                    }
                }
            }
        }
        // The kinds with a height over the distance to the edge.
        _ => {
            let heights = heights(
                layer,
                relief,
                &d,
                width_px,
                depth_px,
                (box_w, box_h),
                &radial,
            );
            let shininess = match relief.kind {
                ReliefKind::SpotHighlight => 128.0,
                ReliefKind::Glass => 48.0,
                _ => SHININESS,
            };
            let flat = Shading::flat(&light, shininess);
            for y in 0..h {
                for x in 0..w {
                    let i = y * w + x;
                    if layer.mask[i] <= 0.0 {
                        continue;
                    }
                    let n = normal_from_height(&heights, w, h, x, y);
                    let px = &mut out[i * 4..i * 4 + 4];
                    match relief.kind {
                        ReliefKind::ReliefOnly => {
                            // The relief alone, in the light colour.
                            let s = flat.relative(&light, n);
                            let white = linear(relief.light_color, [1.0; 3]);
                            let a = layer.mask[i] * smoothstep(0.0, 1.0, t_at(i));
                            for c in 0..3 {
                                px[c] = (white[c] * s.0).clamp(0.0, 1.0) * a;
                            }
                            px[3] = a;
                        }
                        ReliefKind::Glass => {
                            let s = flat.relative(&light, n);
                            let base = straight(px);
                            let fresnel = (1.0 - n[2]).max(0.0).powi(3);
                            let a = layer.mask[i] * lerp(0.35, 1.0, fresnel.min(1.0));
                            let spec = linear(relief.light_color, [1.0; 3]);
                            for c in 0..3 {
                                let glass = base[c] * (0.6 + 0.4 * s.0) + spec[c] * s.1;
                                px[c] = lerp(base[c], glass, intensity).clamp(0.0, 1.0) * a;
                            }
                            px[3] = a;
                        }
                        ReliefKind::SpotHighlight => {
                            let s = flat.relative(&light, n);
                            let base = straight(px);
                            let spec = linear(relief.light_color, [1.0; 3]);
                            for c in 0..3 {
                                let lit = base[c] * (0.75 + 0.25 * s.0) + spec[c] * s.1;
                                px[c] = lerp(base[c], lit, intensity).clamp(0.0, 1.0) * px[3];
                            }
                        }
                        _ => shade_pixel(px, &light, n, &flat, relief, intensity, 1.0),
                    }
                }
            }
        }
    }
    Relieved {
        layer: out,
        behind: None,
    }
}

fn layer_color(color: Option<Color>) -> Option<[f32; 3]> {
    color.map(|c| {
        let l = c.to_linear_srgb();
        [l.r, l.g, l.b]
    })
}

fn normalize([x, y, z]: [f32; 3]) -> [f32; 3] {
    let len = (x * x + y * y + z * z).sqrt();
    if len > 0.0 {
        [x / len, y / len, z / len]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// The light on a flat surface, the reference every relief is shaded against.
struct Shading {
    diffuse: f32,
    specular: f32,
    shininess: f32,
}

impl Shading {
    fn flat(light: &Light, shininess: f32) -> Self {
        Self {
            diffuse: light.shade([0.0, 0.0, 1.0]),
            specular: light.specular([0.0, 0.0, 1.0], shininess),
            shininess,
        }
    }

    /// The shading of a surface of normal `n` relative to a flat one, and
    /// the specular light it adds over it.
    fn relative(&self, light: &Light, n: [f32; 3]) -> (f32, f32) {
        let diffuse = light.shade(n) / self.diffuse.max(1e-6);
        let specular = (light.specular(n, self.shininess) - self.specular).max(0.0);
        (diffuse, specular)
    }
}

/// Shades the premultiplied pixel `px` of normal `n`: the base colour times
/// the relative light, the shade colour on the dark side, the light colour
/// in the highlight; mixed by `intensity`.
fn shade_pixel(
    px: &mut [f32],
    light: &Light,
    n: [f32; 3],
    flat: &Shading,
    relief: &ReliefFinish,
    intensity: f32,
    specular: f32,
) {
    let (diffuse, spec) = flat.relative(light, n);
    let base = straight(px);
    let highlight = linear(relief.light_color, [1.0; 3]);
    let shade = layer_color(relief.shade_color);
    for c in 0..3 {
        let lit = match shade {
            Some(dark) if diffuse < 1.0 => lerp(dark[c], base[c], diffuse),
            _ => base[c] * diffuse,
        } + highlight[c] * spec * specular;
        px[c] = lerp(base[c], lit, intensity).clamp(0.0, 1.0) * px[3];
    }
}

/// The height field of the kinds with a profile, in device px.
fn heights(
    layer: &Layer<'_>,
    relief: &ReliefFinish,
    d: &[f32],
    width_px: f32,
    depth_px: f32,
    (box_w, box_h): (f32, f32),
    radial: &dyn Fn(usize, usize) -> (f32, f32),
) -> Vec<f32> {
    let (w, h) = (layer.width, layer.height);
    let seed = mix(layer.seed ^ mix(relief.seed));
    let period = (relief.width as f32).max(8.0);
    let [bx0, by0, _, _] = layer.bounds;
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if layer.mask[i] <= 0.0 {
                continue;
            }
            let t = (d[i] / width_px).clamp(0.0, 1.0);
            let shape = match relief.kind {
                ReliefKind::Frame => smoothstep(0.0, 0.35, t) * (1.0 - smoothstep(0.65, 1.0, t)),
                ReliefKind::InnerFrame => (-((t - 0.8) / 0.12).powi(2)).exp(),
                ReliefKind::Bulged => {
                    let (u, v) = radial(x, y);
                    (1.0 - u * u - v * v).max(0.0).sqrt()
                }
                _ => profile(relief.profile, t),
            };
            let mut height = depth_px * shape;
            if matches!(relief.kind, ReliefKind::Noise | ReliefKind::TexturedRelief)
                && relief.noise > 0.0
            {
                // Noise in the element's own document space.
                let doc_x = f64::from((layer.origin.0 as f32 + x as f32 + 0.5 - bx0) / layer.scale);
                let doc_y = f64::from((layer.origin.1 as f32 + y as f32 + 0.5 - by0) / layer.scale);
                let n = fbm(
                    seed,
                    doc_x / f64::from(period),
                    doc_y / f64::from(period),
                    4,
                );
                height += depth_px * relief.noise as f32 * 0.5 * n;
            }
            out[i] = if relief.invert { -height } else { height };
        }
    }
    let _ = (box_w, box_h);
    if relief.softness > 0.0 {
        let radius = f64::from(relief.softness as f32 * width_px);
        out = crate::effects::blur_plane(&out, w, h, radius);
    }
    out
}

/// `out` mixed towards `other` by `t`, premultiplied.
fn blend_into(out: &mut [f32], other: &[f32], t: f32) {
    for (a, b) in out.iter_mut().zip(other) {
        *a = lerp(*a, *b, t);
    }
}

/// «Bloque»: the silhouette swept towards the light, its side shaded by the
/// outward normal of the edge, the top the colour of the element.
fn block(
    layer: &Layer<'_>,
    d: &[f32],
    depth_px: f32,
    (cos_t, sin_t): (f32, f32),
    light: &Light,
    quality: FinishQuality,
) -> Vec<f32> {
    let (w, h) = (layer.width, layer.height);
    let n = samples(quality, 16, 64);
    let e = (cos_t * depth_px, sin_t * depth_px);
    // The source pixel of each pixel: the top (the element moved by the
    // whole extrusion) first, then the nearest step of the sweep. One pass
    // over the layer per step, each a plain shifted copy.
    const NONE: usize = usize::MAX;
    let mut top = vec![NONE; w * h];
    let mut side = vec![NONE; w * h];
    let shifted = |f: f32, into: &mut Vec<usize>, only_empty: Option<&Vec<usize>>| {
        // Pixel `p` reads `floor(p + 0.5 − e·f)`.
        let (ox, oy) = (
            (0.5 - e.0 * f).floor() as isize,
            (0.5 - e.1 * f).floor() as isize,
        );
        for y in 0..h {
            let sy = y as isize + oy;
            if sy < 0 || sy >= h as isize {
                continue;
            }
            for x in 0..w {
                let sx = x as isize + ox;
                if sx < 0 || sx >= w as isize {
                    continue;
                }
                let i = y * w + x;
                if into[i] != NONE || only_empty.is_some_and(|t| t[i] != NONE) {
                    continue;
                }
                let j = sy as usize * w + sx as usize;
                if layer.mask[j] > 0.0 {
                    into[i] = j;
                }
            }
        }
    };
    shifted(1.0, &mut top, None);
    for k in 0..=n {
        shifted(k as f32 / n as f32, &mut side, Some(&top));
    }
    let grad = |i: usize| -> (f32, f32) {
        let (x, y) = (i % w, i / w);
        let dx = d[y * w + (x + 1).min(w - 1)] - d[y * w + x.saturating_sub(1)];
        let dy = d[(y + 1).min(h - 1) * w + x] - d[y.saturating_sub(1) * w + x];
        let len = dx.hypot(dy).max(1e-6);
        (dx / len, dy / len)
    };
    let mut out = vec![0.0; w * h * 4];
    for i in 0..w * h {
        let o = i * 4;
        if top[i] != NONE {
            let j = top[i];
            out[o..o + 4].copy_from_slice(&layer.rgba[j * 4..j * 4 + 4]);
        } else if side[i] != NONE {
            let j = side[i];
            let (gx, gy) = grad(j);
            // The distance grows inwards, so the outward normal is −∇d.
            let facing = (-gx * light.dir[0] - gy * light.dir[1]).max(0.0);
            let shade = super::lighting::AMBIENT + (1.0 - super::lighting::AMBIENT) * facing;
            let base = straight(&layer.rgba[j * 4..j * 4 + 4]);
            let a = layer.mask[j];
            for c in 0..3 {
                out[o + c] = (base[c] * shade).clamp(0.0, 1.0) * a;
            }
            out[o + 3] = a;
        }
    }
    out
}

/// «Zoom»: the layer averaged over `n` copies scaled about `focus` by
/// `1 / (1 + k·strength)`, each weighted `(1 − k)²`; every copy is one tight
/// bilinear pass, row by row.
fn zoom(layer: &Layer<'_>, n: usize, focus: (f32, f32), strength: f32) -> Vec<f32> {
    let (w, h) = (layer.width, layer.height);
    let mut acc = vec![0.0f32; w * h * 4];
    let mut total = 0.0f32;
    let texel = |x: isize, y: isize| -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h)
            .then(|| (y as usize * w + x as usize) * 4)
    };
    for i in 0..n {
        let k = i as f32 / n as f32;
        let weight = (1.0 - k).powi(2);
        total += weight;
        let inv = 1.0 / (1.0 + k * strength);
        for y in 0..h {
            let sy = focus.1 + (y as f32 + 0.5 - focus.1) * inv - 0.5;
            let y0 = sy.floor();
            let ty = sy - y0;
            let y0 = y0 as isize;
            for x in 0..w {
                let sx = focus.0 + (x as f32 + 0.5 - focus.0) * inv - 0.5;
                let x0 = sx.floor();
                let tx = sx - x0;
                let x0 = x0 as isize;
                let o = (y * w + x) * 4;
                for (dx, dy, wt) in [
                    (0, 0, (1.0 - tx) * (1.0 - ty)),
                    (1, 0, tx * (1.0 - ty)),
                    (0, 1, (1.0 - tx) * ty),
                    (1, 1, tx * ty),
                ] {
                    if let Some(t) = texel(x0 + dx, y0 + dy) {
                        let wt = wt * weight;
                        for c in 0..4 {
                            acc[o + c] += layer.rgba[t + c] * wt;
                        }
                    }
                }
            }
        }
    }
    for v in &mut acc {
        *v /= total;
    }
    acc
}

/// «Estela»: the layer averaged over `n` copies moved along `step`, each
/// weighted `(1 − k)²`; every copy is one shifted, bilinear pass.
fn trail(layer: &Layer<'_>, n: usize, step: (f32, f32)) -> Vec<f32> {
    let (w, h) = (layer.width, layer.height);
    let mut acc = vec![0.0f32; w * h * 4];
    let mut total = 0.0f32;
    for i in 0..n {
        let k = i as f32 / n as f32;
        let weight = (1.0 - k).powi(2);
        total += weight;
        add_shifted(
            layer.rgba,
            (w, h),
            (step.0 * k, step.1 * k),
            weight,
            &mut acc,
        );
    }
    for v in &mut acc {
        *v /= total;
    }
    acc
}

/// Adds `weight` × the layer read at `p + (dx, dy)` (bilinear, transparent
/// outside) to `acc`.
fn add_shifted(
    rgba: &[f32],
    (w, h): (usize, usize),
    (dx, dy): (f32, f32),
    weight: f32,
    acc: &mut [f32],
) {
    let (x0, y0) = (dx.floor(), dy.floor());
    let (fx, fy) = (dx - x0, dy - y0);
    let (x0, y0) = (x0 as isize, y0 as isize);
    let taps = [
        (0, 0, (1.0 - fx) * (1.0 - fy)),
        (1, 0, fx * (1.0 - fy)),
        (0, 1, (1.0 - fx) * fy),
        (1, 1, fx * fy),
    ];
    for (tx, ty, tw) in taps {
        let wt = tw * weight;
        if wt == 0.0 {
            continue;
        }
        let (ox, oy) = (x0 + tx, y0 + ty);
        // The output rows and columns whose source is inside the layer.
        let ys = (-oy).max(0) as usize..((h as isize - oy).min(h as isize)).max(0) as usize;
        let xs = (-ox).max(0) as usize..((w as isize - ox).min(w as isize)).max(0) as usize;
        if xs.is_empty() {
            continue;
        }
        for y in ys {
            let sy = (y as isize + oy) as usize;
            let src = &rgba[(sy * w + (xs.start as isize + ox) as usize) * 4
                ..(sy * w + (xs.end as isize + ox) as usize) * 4];
            let dst = &mut acc[(y * w + xs.start) * 4..(y * w + xs.end) * 4];
            for (a, s) in dst.iter_mut().zip(src) {
                *a += s * wt;
            }
        }
    }
}

/// «Contraluz»: a band around the edge, spread outwards, in the light colour
/// (or white), behind the element.
fn backlight(
    layer: &Layer<'_>,
    d: &[f32],
    width_px: f32,
    relief: &ReliefFinish,
    intensity: f32,
) -> Vec<f32> {
    let (w, h) = (layer.width, layer.height);
    let band: Vec<f32> = d.iter().map(|v| (-(v / width_px).powi(2)).exp()).collect();
    let spread = crate::effects::blur_plane(&band, w, h, f64::from(width_px));
    let color = linear(relief.light_color, [1.0; 3]);
    let mut out = vec![0.0; w * h * 4];
    for (i, b) in spread.into_iter().enumerate() {
        let a = (b * intensity).clamp(0.0, 1.0);
        for c in 0..3 {
            out[i * 4 + c] = color[c] * a;
        }
        out[i * 4 + 3] = a;
    }
    out
}

#[cfg(test)]
#[path = "relief_tests.rs"]
mod tests;
