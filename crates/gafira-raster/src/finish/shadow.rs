//! «Sombra» (spec 121): one shadow for every element, in fourteen kinds,
//! from the silhouette of the element: what goes behind it, what goes over
//! it cut to its silhouette, or, for «Sombra recortada», what replaces it.
//!
//! Device px throughout: distances, blurs and spreads are document units
//! times the scale. The blur is the shared Gaussian (σ = blur / 3).

use gafira_color::Color;
use gafira_doc::{ArtisticFinish, FinishShadowKind, ShadowFinish, ShadowLayer};

use super::artistic::paper_at;
use super::noise::{fbm, mix};
use super::sdf::signed_distance;

/// What the shadow makes of the layer: premultiplied linear RGBA planes of
/// the layer's size.
#[derive(Debug, Default)]
pub(super) struct Cast {
    pub(super) behind: Option<Vec<f32>>,
    pub(super) overlay: Option<Vec<f32>>,
    /// The element is not drawn: this goes instead (`Knockout`).
    pub(super) instead: Option<Vec<f32>>,
}

/// The silhouette to cast and where it sits.
pub(super) struct Silhouette<'a> {
    /// The element as drawn, premultiplied linear RGBA: «Eco» copies it.
    pub(super) rgba: &'a [f32],
    /// The coverage, 0 to 1.
    pub(super) mask: &'a [f32],
    pub(super) width: usize,
    pub(super) height: usize,
    /// Device px per document unit.
    pub(super) scale: f32,
    /// The box of the element in the layer's px: `[x0, y0, x1, y1]`.
    pub(super) bounds: [f32; 4],
    /// The top-left pixel of the layer from the corner of the box, device
    /// px, for the noise of a drawn shadow.
    pub(super) origin: (f64, f64),
    pub(super) seed: u64,
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The direction of `angle_deg`, clockwise from the right with y down.
fn direction(angle_deg: f64) -> (f32, f32) {
    let (s, c) = (angle_deg as f32).to_radians().sin_cos();
    (c, s)
}

/// The length of a directional shadow, document units: longer as the
/// light comes lower, at most 500 (spec 121 §2).
#[must_use]
pub fn directional_length(distance: f64, elevation_deg: f64) -> f64 {
    let tan = elevation_deg.to_radians().tan().max(0.1);
    (distance / tan).clamp(0.0, 500.0)
}

/// How far the shadow reaches past the box of `size` (document units), in
/// document units (spec 121 §5).
#[must_use]
pub fn reach(shadow: &ShadowFinish, size: [f64; 2]) -> f64 {
    let blur = shadow.blur;
    let spread = shadow.spread;
    let distance = shadow.distance;
    use FinishShadowKind as K;
    let own = match shadow.kind {
        K::Soft | K::Gradient | K::Cutout | K::Knockout | K::InsetAndOuter => {
            distance + spread + blur
        }
        K::Directional => {
            // The sweep, its bend and its far end blurred 1.4 times.
            let length = directional_length(distance, shadow.elevation_deg);
            length + spread + 1.4 * blur + shadow.curve * length * 0.5
        }
        K::Glow | K::Ambient => spread + blur,
        K::Outline => distance + spread + 1.0,
        K::Echo | K::Split => distance + spread + blur,
        K::Contact => distance + blur,
        K::Inset => 0.0,
        K::Halo => spread + 2.0 * blur,
        // Down: the silhouette folded on the ground, as long as its height
        // under the light and no longer than the distance; sideways, its
        // widening; the far end blurred twice.
        K::Perspective => {
            let down = distance.min(size[1] * shadow.elevation_deg.to_radians().sin().max(0.2));
            down.max(spread * size[0] * 0.5) + 2.0 * blur
        }
        K::Layered => shadow
            .layers
            .iter()
            .map(|l| l.distance + l.spread + l.blur)
            .fold(0.0, f64::max),
    };
    own.max(0.0) + 1.0
}

/// The plane `a` sampled bilinearly at `(x, y)`, 0 outside.
fn sample(a: &[f32], w: usize, h: usize, x: f32, y: f32) -> f32 {
    let (fx, fy) = (x - 0.5, y - 0.5);
    let (x0, y0) = (fx.floor(), fy.floor());
    let (tx, ty) = (fx - x0, fy - y0);
    let at = |ix: f32, iy: f32| -> f32 {
        if ix < 0.0 || iy < 0.0 || ix >= w as f32 || iy >= h as f32 {
            0.0
        } else {
            a[iy as usize * w + ix as usize]
        }
    };
    let top = at(x0, y0) * (1.0 - tx) + at(x0 + 1.0, y0) * tx;
    let bottom = at(x0, y0 + 1.0) * (1.0 - tx) + at(x0 + 1.0, y0 + 1.0) * tx;
    top * (1.0 - ty) + bottom * ty
}

/// `a` moved by `(dx, dy)` px.
fn shifted(a: &[f32], w: usize, h: usize, (dx, dy): (f32, f32)) -> Vec<f32> {
    let mut out = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            out[y * w + x] = sample(a, w, h, x as f32 + 0.5 - dx, y as f32 + 0.5 - dy);
        }
    }
    out
}

/// The Gaussian of σ = `blur_px` / 3 over `a`.
fn blurred(a: &[f32], w: usize, h: usize, blur_px: f32) -> Vec<f32> {
    if blur_px <= 0.0 {
        return a.to_vec();
    }
    // The shared blur takes the radius, 2σ.
    crate::effects::blur_plane(a, w, h, f64::from(blur_px) * 2.0 / 3.0)
}

/// The silhouette grown by `spread_px` with the signed distance, so its
/// edge stays soft (spec 121 §1).
fn spread(d: &[f32], spread_px: f32) -> Vec<f32> {
    d.iter()
        .map(|v| smoothstep(-spread_px - 1.0, -spread_px + 1.0, *v))
        .collect()
}

/// A soft shadow of `a` (already spread): moved and blurred.
fn soft(a: &[f32], w: usize, h: usize, offset: (f32, f32), blur_px: f32) -> Vec<f32> {
    blurred(&shifted(a, w, h, offset), w, h, blur_px)
}

/// The cast of `shadow` from `silhouette` (spec 121 §2–4), with the drawn
/// look of `artistic` when it has one (spec 120 §6).
pub(super) fn cast(
    silhouette: &Silhouette<'_>,
    shadow: &ShadowFinish,
    artistic: Option<&ArtisticFinish>,
) -> Cast {
    let (w, h) = (silhouette.width, silhouette.height);
    if w == 0 || h == 0 {
        return Cast::default();
    }
    let px = silhouette.scale;
    let a = silhouette.mask;
    let d = signed_distance(a, w, h);
    let (dx, dy) = direction(shadow.angle_deg);
    let distance = shadow.distance as f32 * px;
    let blur = shadow.blur as f32 * px;
    let spread_px = shadow.spread as f32 * px;
    let opacity = shadow.opacity as f32;
    let offset = (dx * distance, dy * distance);
    let [bx0, by0, bx1, by1] = silhouette.bounds;
    let centre = ((bx0 + bx1) / 2.0, (by0 + by1) / 2.0);
    // A drawn shadow waves its silhouette (spec 120 §6).
    let waved: Option<Vec<f32>> = artistic
        .filter(|art| art.shadow_wave && art.wave > 0.0)
        .map(|art| {
            let s = f64::from(px);
            let seed = mix(silhouette.seed ^ 0x5AD0);
            let (ox, oy) = silhouette.origin;
            (0..w * h)
                .map(|i| {
                    let (x, y) = ((i % w) as f64 + 0.5 + ox, (i / w) as f64 + 0.5 + oy);
                    let n = fbm(seed, x / s / 64.0, y / s / 64.0, 3) * 2.0 - 1.0;
                    (d[i] + 0.5 * art.wave as f32 * 0.2 * n * px + 0.5).clamp(0.0, 1.0)
                })
                .collect()
        });
    let d_cast = match &waved {
        Some(m) => signed_distance(m, w, h),
        None => d.clone(),
    };
    let grown = spread(&d_cast, spread_px);
    use FinishShadowKind as K;
    let mut behind: Option<Vec<f32>> = None;
    let mut overlay: Option<Vec<f32>> = None;
    let mut instead: Option<Vec<f32>> = None;
    // A shadow of two colours, already in colour (`Split`).
    let mut coloured: Option<Vec<f32>> = None;
    match shadow.kind {
        K::Soft => behind = Some(soft(&grown, w, h, offset, blur)),
        K::Glow => behind = Some(blurred(&grown, w, h, blur)),
        K::Outline => behind = Some(shifted(&grown, w, h, offset)),
        K::Gradient => {
            let mut s = soft(&grown, w, h, offset, blur);
            let reach = (distance + (bx1 - bx0).max(by1 - by0) / 2.0).max(1.0);
            for (i, v) in s.iter_mut().enumerate() {
                let (x, y) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
                let t = (((x - centre.0) * dx + (y - centre.1) * dy) / reach).clamp(0.0, 1.0);
                *v *= 1.0 - smoothstep(0.15, 1.0, t);
            }
            behind = Some(s);
        }
        K::Contact => {
            let band_h = 0.25 * (by1 - by0);
            let band: Vec<f32> = grown
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let y = (i / w) as f32 + 0.5;
                    v * smoothstep(by1 - band_h, by1, y)
                })
                .collect();
            behind = Some(soft(&band, w, h, (0.0, distance), blur));
        }
        K::Directional => behind = Some(directional(&grown, (w, h), shadow, px, centre)),
        K::Inset => overlay = Some(inset(a, &grown, (w, h), offset, blur)),
        K::InsetAndOuter => {
            overlay = Some(inset(a, &grown, (w, h), offset, blur));
            behind = Some(soft(&grown, w, h, offset, blur));
        }
        K::Halo => {
            let thick = blur.max(0.5);
            let ring: Vec<f32> = d_cast
                .iter()
                .map(|v| {
                    let e = -v;
                    smoothstep(spread_px - thick, spread_px, e)
                        * (1.0 - smoothstep(spread_px, spread_px + thick, e))
                })
                .collect();
            behind = Some(ring);
        }
        K::Cutout | K::Knockout => {
            let mut s = soft(&grown, w, h, offset, blur);
            for (v, m) in s.iter_mut().zip(a) {
                *v *= 1.0 - m;
            }
            if shadow.kind == K::Knockout {
                instead = Some(s);
            } else {
                behind = Some(s);
            }
        }
        K::Perspective => behind = Some(perspective(&grown, (w, h), shadow, px, (centre.0, by1))),
        K::Ambient => {
            let mut s = blurred(&grown, w, h, blur);
            for (v, dv) in s.iter_mut().zip(&d_cast) {
                *v =
                    (*v * (1.0 + 0.4 * (1.0 - smoothstep(0.0, 2.0 * blur.max(1.0), -dv)))).min(1.0);
            }
            behind = Some(s);
        }
        K::Layered => behind = Some(layered(&d_cast, (w, h), &shadow.layers, px)),
        K::Echo => {
            // Three copies of the element itself along the light, the far
            // one faintest, each over the ones behind it (owner reference).
            let mut out = vec![0.0f32; w * h * 4];
            for (k, seen) in [(3.0f32, 0.3f32), (2.0, 0.55), (1.0, 0.8)] {
                let step = (offset.0 * k / 3.0, offset.1 * k / 3.0);
                let fade = seen * opacity;
                for c in 0..4 {
                    let plane: Vec<f32> = silhouette.rgba.chunks_exact(4).map(|p| p[c]).collect();
                    let moved = blurred(&shifted(&plane, w, h, step), w, h, blur);
                    if c == 3 {
                        // The alpha last: the colours went over with it.
                        for (i, v) in moved.into_iter().enumerate() {
                            let a = (v * fade).clamp(0.0, 1.0);
                            out[i * 4 + 3] = a + out[i * 4 + 3] * (1.0 - a);
                        }
                    } else {
                        let alpha: Vec<f32> =
                            silhouette.rgba.chunks_exact(4).map(|p| p[3]).collect();
                        let under = blurred(&shifted(&alpha, w, h, step), w, h, blur);
                        for (i, v) in moved.into_iter().enumerate() {
                            let a = (under[i] * fade).clamp(0.0, 1.0);
                            out[i * 4 + c] = v * fade + out[i * 4 + c] * (1.0 - a);
                        }
                    }
                }
            }
            coloured = Some(out);
        }
        K::Split => {
            let first = soft(&grown, w, h, offset, blur);
            let second = soft(&grown, w, h, (-offset.0, -offset.1), blur);
            let (c1, c2) = (
                linear(shadow.color),
                linear(shadow.second.unwrap_or(shadow.color)),
            );
            let mut out = vec![0.0f32; w * h * 4];
            for i in 0..w * h {
                // The second under the first.
                let a2 = (second[i] * opacity).clamp(0.0, 1.0);
                let a1 = (first[i] * opacity).clamp(0.0, 1.0);
                for c in 0..3 {
                    out[i * 4 + c] = c1[c] * a1 + c2[c] * a2 * (1.0 - a1);
                }
                out[i * 4 + 3] = a1 + a2 * (1.0 - a1);
            }
            coloured = Some(out);
        }
    }
    let color = linear(shadow.color);
    let finish = |plane: Vec<f32>, opacity: f32| -> Vec<f32> {
        let mut out = vec![0.0f32; w * h * 4];
        for (i, v) in plane.into_iter().enumerate() {
            let mut alpha = v.clamp(0.0, 1.0);
            if let Some(art) = artistic {
                // A drawn shadow: hard, or with the strokes and the paper.
                if art.shadow_clamp {
                    alpha = smoothstep(0.45, 0.55, alpha);
                }
                if art.shadow_texturize && alpha > 0.0 {
                    let s = f64::from(px);
                    let (ox, oy) = silhouette.origin;
                    let (x, y) = ((i % w) as f64 + 0.5 + ox, (i / w) as f64 + 0.5 + oy);
                    let (x, y) = (x / s, y / s);
                    let grain =
                        smoothstep(0.25, 0.75, fbm(mix(silhouette.seed), x / 1.6, y / 1.6, 2));
                    let paper = paper_at(art.paper, mix(silhouette.seed ^ 7), x, y);
                    alpha *= (0.55 + 0.45 * grain) * paper;
                }
            }
            let alpha = alpha * opacity;
            out[i * 4] = color[0] * alpha;
            out[i * 4 + 1] = color[1] * alpha;
            out[i * 4 + 2] = color[2] * alpha;
            out[i * 4 + 3] = alpha;
        }
        out
    };
    // A layered shadow carries the opacity of each layer.
    let layer_opacity = if shadow.kind == K::Layered {
        1.0
    } else {
        opacity
    };
    Cast {
        behind: coloured.or_else(|| behind.map(|p| finish(p, layer_opacity))),
        overlay: overlay.map(|p| finish(p, opacity)),
        instead: instead.map(|p| finish(p, opacity)),
    }
}

fn linear(c: Color) -> [f32; 3] {
    let l = c.to_linear_srgb();
    [l.r, l.g, l.b]
}

/// Inside the silhouette, on the side away from the light: a hollow
/// (spec 121 §3).
fn inset(
    a: &[f32],
    grown: &[f32],
    (w, h): (usize, usize),
    offset: (f32, f32),
    blur: f32,
) -> Vec<f32> {
    let lit = soft(grown, w, h, (-offset.0, -offset.1), blur);
    a.iter().zip(&lit).map(|(m, l)| m * (1.0 - l)).collect()
}

/// The silhouette cast away from the light: swept along its direction as
/// far as the light is low, keeping its width, bent at its far end, fainter
/// and softer away from the element (spec 121 §2).
fn directional(
    a: &[f32],
    (w, h): (usize, usize),
    shadow: &ShadowFinish,
    px: f32,
    _centre: (f32, f32),
) -> Vec<f32> {
    let (dx, dy) = direction(shadow.angle_deg);
    let (nx, ny) = (-dy, dx);
    let length = (directional_length(shadow.distance, shadow.elevation_deg) as f32 * px).max(1.0);
    let curve = shadow.curve as f32;
    // A copy every pixel or so along the sweep, at most 128.
    let steps = (length.ceil() as usize).clamp(1, 128);
    let mut cast = vec![0.0f32; w * h];
    let mut along = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let (mut best, mut at) = (0.0f32, 0.0f32);
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                let reach = t * length;
                let bend = curve * t * t * 0.5 * length;
                let (sx, sy) = (fx - dx * reach - nx * bend, fy - dy * reach - ny * bend);
                let v = sample(a, w, h, sx, sy) * (1.0 - 0.6 * t);
                if v > best {
                    best = v;
                    at = t;
                }
            }
            cast[y * w + x] = best;
            along[y * w + x] = at;
        }
    }
    let blur = shadow.blur as f32 * px;
    let near = blurred(&cast, w, h, blur * 0.6);
    let mid = blurred(&cast, w, h, blur);
    let far = blurred(&cast, w, h, blur * 1.4);
    (0..w * h)
        .map(|i| {
            let t = along[i];
            if t < 0.5 {
                near[i] + (mid[i] - near[i]) * (t * 2.0)
            } else {
                mid[i] + (far[i] - mid[i]) * ((t - 0.5) * 2.0)
            }
        })
        .collect()
}

/// The silhouette laid on the ground from its bottom edge, wider and
/// softer away from it (spec 121 §4).
fn perspective(
    a: &[f32],
    (w, h): (usize, usize),
    shadow: &ShadowFinish,
    px: f32,
    (cx, bottom): (f32, f32),
) -> Vec<f32> {
    let distance = (shadow.distance as f32 * px).max(1.0);
    let sin = (shadow.elevation_deg as f32).to_radians().sin().max(0.2);
    let widen = shadow.spread as f32;
    let mut cast = vec![0.0f32; w * h];
    let mut along = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let (xf, yf) = (x as f32 + 0.5, y as f32 + 0.5);
            if yf < bottom {
                continue;
            }
            let t = ((yf - bottom) / distance).clamp(0.0, 1.0);
            let grow = 1.0 + t * widen;
            // The ground in front: the silhouette folded down from the
            // bottom edge, squashed by the light.
            let src = ((xf - cx) / grow + cx, bottom - (yf - bottom) / sin);
            cast[y * w + x] = sample(a, w, h, src.0, src.1) * (1.0 - t);
            along[y * w + x] = t;
        }
    }
    let blur = shadow.blur as f32 * px;
    let near = blurred(&cast, w, h, blur * 0.7);
    let far = blurred(&cast, w, h, blur * 2.0);
    (0..w * h)
        .map(|i| near[i] + (far[i] - near[i]) * along[i])
        .collect()
}

/// Up to three soft shadows, the far one first, each over the others.
fn layered(d: &[f32], (w, h): (usize, usize), layers: &[ShadowLayer], px: f32) -> Vec<f32> {
    let mut out = vec![0.0f32; w * h];
    for layer in layers.iter().rev().take(ShadowFinish::MAX_LAYERS) {
        let (dx, dy) = direction(layer.angle_deg);
        let distance = layer.distance as f32 * px;
        let grown = spread(d, layer.spread as f32 * px);
        let s = soft(
            &grown,
            w,
            h,
            (dx * distance, dy * distance),
            layer.blur as f32 * px,
        );
        let opacity = layer.opacity as f32;
        for (o, v) in out.iter_mut().zip(s) {
            let a = (v * opacity).clamp(0.0, 1.0);
            *o = a + *o * (1.0 - a);
        }
    }
    out
}

#[cfg(test)]
#[path = "shadow_tests.rs"]
mod tests;
