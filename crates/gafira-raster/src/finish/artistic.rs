//! «Acabado artístico» (spec 120): an element drawn by hand: a brushed
//! outline, a fill of strokes along a flow field, the load of the paint,
//! the paper and the wave of the edge.
//!
//! Device px throughout; every noise is laid in document units from the
//! corner of the box of the element, so a tile, the canvas and an export
//! draw the same strokes wherever the element is. The outline comes from the signed
//! distance to the edge, not from a polyline of stamps (D-135).

use gafira_color::Color;
use gafira_doc::{
    ArtisticFinish, ArtisticMedium, BrushSource, BuiltinBrush, BuiltinPaper, OutlineColor,
    PaintKind, PaperSource,
};

use super::FinishQuality;
use super::noise::{fbm, mix, value_noise};
use super::sdf::signed_distance;

/// What kind of element the finish draws on: a text measures its letters,
/// an image takes its strokes from the edges of the photo.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum FinishTarget {
    #[default]
    Shape,
    /// A text, with the height of its smallest letters in device px.
    Text {
        glyph_px: f32,
    },
    Image,
}

/// The layer to draw and where it sits.
pub(super) struct Layer<'a> {
    pub(super) rgba: &'a [f32],
    pub(super) mask: &'a [f32],
    pub(super) width: usize,
    pub(super) height: usize,
    /// Device px per document unit.
    pub(super) scale: f32,
    /// The top-left pixel of the layer measured from the top-left corner
    /// of the box of the element, device px: the strokes lie on the
    /// element, so moving it does not change them.
    pub(super) origin: (f64, f64),
    /// The size of the box of the element, device px.
    pub(super) box_size: (f32, f32),
    pub(super) seed: u64,
    pub(super) target: FinishTarget,
}

/// The height under which the letters of a text are small (spec 120 §8).
pub const SMALL_GLYPH_PX: f32 = 24.0;

/// The global direction of the strokes, degrees (spec 120 §3).
const FLOW_DEG: f32 = 35.0;

/// How a paint answers (spec 120 §3, «Pintura»).
#[derive(Clone, Copy, Debug)]
struct Paint {
    /// Saturation, 1 keeps it.
    saturation: f32,
    /// Contrast around the middle grey, 1 keeps it.
    contrast: f32,
    /// How much of the paper the strokes leave in sight, 0 to 1.
    gaps: f32,
    /// The darker rim of a wash at the edge, 0 to 1.
    rim: f32,
    /// Low blotches of a wash, 0 to 1.
    blotches: f32,
    /// A threshold of ink: the dark goes to ink, the light to paper.
    ink: bool,
    /// Length of the strokes, in multiples of the brush.
    length: f32,
}

fn paint(kind: PaintKind) -> Paint {
    let p = |saturation, contrast, gaps, rim, blotches, ink, length| Paint {
        saturation,
        contrast,
        gaps,
        rim,
        blotches,
        ink,
        length,
    };
    match kind {
        PaintKind::Wash => p(0.7, 0.8, 0.30, 0.10, 0.25, false, 1.0),
        PaintKind::Marker => p(1.25, 1.1, 0.10, 0.0, 0.0, false, 1.5),
        PaintKind::Watercolor => p(0.9, 0.9, 0.25, 0.30, 0.45, false, 1.0),
        PaintKind::Acrylic => p(1.15, 1.2, 0.35, 0.0, 0.05, false, 1.2),
        PaintKind::Chalk => p(0.85, 1.0, 0.70, 0.0, 0.0, false, 0.7),
        PaintKind::Oil => p(1.3, 1.1, 0.30, 0.0, 0.05, false, 2.0),
        PaintKind::Gouache => p(1.0, 1.0, 0.10, 0.05, 0.05, false, 1.0),
        PaintKind::Pencil => p(0.35, 1.05, 0.75, 0.0, 0.0, false, 0.6),
        PaintKind::ColoredPencil => p(1.0, 1.0, 0.70, 0.0, 0.0, false, 0.6),
        PaintKind::Ink => p(1.0, 1.0, 0.05, 0.0, 0.0, true, 1.0),
        PaintKind::InkWater => p(1.0, 1.0, 0.10, 0.25, 0.45, true, 1.0),
    }
}

/// The grain a brush leaves in its stroke, 0 to 1.
fn brush_grain(brush: BrushSource) -> f32 {
    match brush {
        BrushSource::Builtin(BuiltinBrush::Round) => 0.15,
        BrushSource::Builtin(BuiltinBrush::Flat) => 0.25,
        BrushSource::Builtin(BuiltinBrush::Chalk) => 0.70,
        BrushSource::Builtin(BuiltinBrush::Crayon) => 0.60,
        BrushSource::Builtin(BuiltinBrush::Dry) => 0.85,
        BrushSource::Builtin(BuiltinBrush::Ink | BuiltinBrush::Marker) => 0.05,
        BrushSource::Builtin(BuiltinBrush::Pencil) => 0.55,
        // A brush of the user's is read as a round one in this version.
        BrushSource::Asset(_) => 0.15,
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// The noise of `seed` at the document point, centred: −1 to 1.
fn signed(seed: u64, x: f64, y: f64, octaves: u32) -> f32 {
    fbm(seed, x, y, octaves) * 2.0 - 1.0
}

/// The paper at the document point, 1 is no mark (spec 120 §5).
pub fn paper_at(paper: PaperSource, seed: u64, x: f64, y: f64) -> f32 {
    let kind = match paper {
        PaperSource::Builtin(kind) => kind,
        // A paper of the user's is read as grain in this version.
        PaperSource::Asset(_) => BuiltinPaper::Grain,
    };
    match kind {
        BuiltinPaper::Smooth => 1.0 - 0.15 * fbm(seed, x / 2.0, y / 2.0, 2),
        BuiltinPaper::Grain => {
            let g = fbm(seed, x / 1.2, y / 1.2, 3);
            1.0 - smoothstep(0.35, 0.8, g)
        }
        BuiltinPaper::Canvas => {
            let (u, v) = ((x * 1.4).sin() as f32, (y * 1.4).sin() as f32);
            let weave = 0.5 + 0.25 * (u + v) + 0.15 * (u * v);
            let fibre = fbm(seed, x / 1.5, y / 6.0, 2);
            1.0 - (0.6 * (1.0 - weave) + 0.4 * fibre).clamp(0.0, 1.0)
        }
        BuiltinPaper::Rough => {
            let g = fbm(seed, x / 3.0, y / 3.0, 4);
            1.0 - smoothstep(0.3, 0.75, g)
        }
        BuiltinPaper::Watercolor => {
            let low = fbm(seed, x / 9.0, y / 9.0, 3);
            let fine = fbm(mix(seed), x / 1.5, y / 1.5, 2);
            1.0 - (0.6 * smoothstep(0.35, 0.8, low) + 0.4 * smoothstep(0.4, 0.85, fine))
        }
    }
}

/// The colour of a pixel and its alpha, straight.
fn straight(px: &[f32]) -> ([f32; 3], f32) {
    if px[3] > 1e-6 {
        ([px[0] / px[3], px[1] / px[3], px[2] / px[3]], px[3])
    } else {
        ([0.0; 3], 0.0)
    }
}

/// Saturation and contrast of `c`.
fn tone(c: [f32; 3], saturation: f32, contrast: f32) -> [f32; 3] {
    let y = luma(c);
    c.map(|v| {
        let s = y + (v - y) * saturation;
        ((s - 0.5) * contrast + 0.5).clamp(0.0, 1.0)
    })
}

/// How much the artistic finish draws: the values once the size of the
/// element and of its letters are taken in (spec 120 §2.7, §8).
#[derive(Clone, Copy, Debug)]
struct Sizes {
    /// Half the width of the outline, device px.
    half: f32,
    /// The size of a brush cell, document units.
    cell: f64,
    /// The jitter, 0 to 1.
    jitter: f32,
    /// The strength of the paper.
    paper: f32,
    /// Samples of the line integral and of the multisample.
    taps: usize,
    passes: usize,
}

fn sizes(layer: &Layer<'_>, a: &ArtisticFinish, quality: FinishQuality) -> Sizes {
    let scale = layer.scale;
    let mut width = a.outline_width as f32;
    if a.size_relative {
        let shorter = layer.box_size.0.min(layer.box_size.1) / scale;
        width *= (shorter / 512.0).clamp(0.5, 4.0);
    }
    let mut jitter = 1.0;
    let mut paper = a.paper_strength as f32;
    let mut taps = 12;
    let mut passes = if a.multisample {
        match quality {
            FinishQuality::Preview => 4,
            FinishQuality::Export => 8,
        }
    } else {
        1
    };
    // Several phases need a shorter line each (spec 120, «Coste»).
    if passes > 1 {
        taps = 8;
    }
    if let FinishTarget::Text { glyph_px } = layer.target
        && glyph_px < SMALL_GLYPH_PX
        && a.small_text
    {
        // In device px: the letters of a small text keep their shape.
        let thin = (glyph_px / 12.0).max(0.75) / scale;
        width = width.min(thin).max(0.75 / scale);
        jitter = 0.5;
        passes = passes.max(8);
        taps = 6;
        paper *= 0.5;
    }
    Sizes {
        half: (width * scale / 2.0).max(0.0),
        cell: f64::from((a.outline_width as f32).max(1.0)) * 0.6 + 0.6,
        jitter,
        paper,
        taps,
        passes,
    }
}

/// Whether a text of letters `glyph_px` high loses its legibility with the
/// finish: small and «Texto pequeño legible» off (spec 120 §8).
#[must_use]
pub fn small_text_warning(a: &ArtisticFinish, glyph_px: f32) -> bool {
    glyph_px < SMALL_GLYPH_PX && !a.small_text
}

/// The reach of the finish past the edge, device px: the outline, its
/// jitter and the wave.
#[must_use]
pub fn reach(a: &ArtisticFinish, scale: f32) -> f32 {
    let half = a.outline_width as f32 * if a.size_relative { 4.0 } else { 1.0 } / 2.0;
    (half * 1.4 + wave_doc(a) + 2.0) * scale
}

/// The most the edge moves with the wave, document units (spec 120 §4, §7).
fn wave_doc(a: &ArtisticFinish) -> f32 {
    a.wave as f32 * 0.2 + a.wave_strength as f32 * 2.0
}

/// The artistic finish of `layer`: the element drawn by hand,
/// premultiplied linear RGBA of the same size.
#[allow(clippy::too_many_lines)]
pub(super) fn draw(layer: &Layer<'_>, a: &ArtisticFinish, quality: FinishQuality) -> Vec<f32> {
    let (w, h) = (layer.width, layer.height);
    let scale = layer.scale;
    let s = f64::from(scale);
    let (ox, oy) = layer.origin;
    let doc = |x: usize, y: usize| ((x as f64 + 0.5 + ox) / s, (y as f64 + 0.5 + oy) / s);
    let size = sizes(layer, a, quality);
    let pnt = paint(a.paint);
    let engraving = a.medium == ArtisticMedium::Engraving;
    let seeds: [u64; 8] = std::array::from_fn(|k| mix(layer.seed ^ mix(0xA27 + k as u64)));

    let d = signed_distance(layer.mask, w, h);
    // The colour of the element at each pixel, straight; outside it, the
    // colour of the nearest inside pixel along the slope of the distance.
    let at = |x: isize, y: isize| -> usize {
        let x = x.clamp(0, w as isize - 1) as usize;
        let y = y.clamp(0, h as isize - 1) as usize;
        y * w + x
    };
    let slope = |i: usize| -> (f32, f32) {
        let (x, y) = ((i % w) as isize, (i / w) as isize);
        let gx = d[at(x + 1, y)] - d[at(x - 1, y)];
        let gy = d[at(x, y + 1)] - d[at(x, y - 1)];
        let len = (gx * gx + gy * gy).sqrt();
        if len > 1e-6 {
            (gx / len, gy / len)
        } else {
            (0.0, 0.0)
        }
    };
    let base = |i: usize| -> ([f32; 3], f32) {
        let (c, alpha) = straight(&layer.rgba[i * 4..i * 4 + 4]);
        if alpha > 0.02 {
            return (c, alpha);
        }
        let (nx, ny) = slope(i);
        let step = (-d[i]).max(0.0) + 1.5;
        let (x, y) = ((i % w) as f32, (i / w) as f32);
        let j = at(
            (x + nx * step).round() as isize,
            (y + ny * step).round() as isize,
        );
        straight(&layer.rgba[j * 4..j * 4 + 4])
    };

    // The flow of the strokes (spec 120 §3.1): a global direction bent by
    // a low noise; on an image, across the edges of the photo.
    let lum: Vec<f32> = if layer.target == FinishTarget::Image {
        let mut l: Vec<f32> = (0..w * h)
            .map(|i| luma(straight(&layer.rgba[i * 4..i * 4 + 4]).0))
            .collect();
        blur(&mut l, w, h, (2.0 * scale).max(1.0) as usize);
        l
    } else {
        Vec::new()
    };
    // The low fields on a coarse grid of the page.
    let grid = Coarse::new(layer);
    let bends = grid.field(|x, y| signed(seeds[0], x / 160.0, y / 160.0, 2) * 45.0);
    let wave = wave_doc(a) > 0.0;
    let waves = wave.then(|| {
        grid.field(|x, y| {
            a.wave as f32 * 0.2 * signed(seeds[1], x / 64.0, y / 64.0, 3)
                + a.wave_strength as f32 * 2.0 * signed(seeds[2], x / 48.0, y / 48.0, 2)
        })
    });
    let blotches =
        (pnt.blotches > 0.0).then(|| grid.field(|x, y| signed(seeds[4], x / 40.0, y / 40.0, 3)));
    let flow = |i: usize| -> (f32, f32) {
        let bend = grid.at(&bends, i % w, i / w);
        let (sy, cx) = (FLOW_DEG + bend).to_radians().sin_cos();
        let (mut fx, mut fy) = (cx, sy);
        if !lum.is_empty() {
            let (px, py) = ((i % w) as isize, (i / w) as isize);
            let gx = lum[at(px + 1, py)] - lum[at(px - 1, py)];
            let gy = lum[at(px, py + 1)] - lum[at(px, py - 1)];
            let g = (gx * gx + gy * gy).sqrt();
            let k = smoothstep(0.005, 0.05, g);
            if g > 1e-6 {
                // Along the edge: perpendicular to the slope of the light.
                let (ex, ey) = (-gy / g, gx / g);
                let (ex, ey) = if ex * fx + ey * fy < 0.0 {
                    (-ex, -ey)
                } else {
                    (ex, ey)
                };
                fx = lerp(fx, ex, k);
                fy = lerp(fy, ey, k);
            }
        }
        let len = (fx * fx + fy * fy).sqrt().max(1e-6);
        (fx / len, fy / len)
    };

    let mut out = vec![0.0f32; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let (dx, dy) = doc(x, y);
            // The wave moves the edge (spec 120 §4, §7), in device px.
            let shift = waves.as_ref().map_or(0.0, |f| grid.at(f, x, y) * scale);
            let dist = d[i] + shift;
            let (color, alpha) = base(i);
            let cover = (dist + 0.5).clamp(0.0, 1.0) * if alpha > 0.0 { 1.0 } else { 0.0 };
            let alpha_in = alpha.min(1.0);

            // The fill (spec 120 §3).
            let mut fill = [0.0f32; 4];
            if cover > 0.0 {
                let (fx, fy) = flow(i);
                let step = f64::from((size.cell as f32 * 0.5).max(1.0 / scale));
                let strokes = strokes(
                    (dx, dy),
                    (fx, fy),
                    (step * f64::from(pnt.length), size.cell),
                    (size.taps, size.passes),
                    seeds[3],
                );
                let mut c = tone(color, pnt.saturation, pnt.contrast);
                if let Some(field) = &blotches {
                    let b = grid.at(field, x, y);
                    c = c.map(|v| (v * (1.0 + 0.35 * pnt.blotches * b)).clamp(0.0, 1.0));
                }
                if pnt.rim > 0.0 {
                    let edge = 1.0 - smoothstep(0.0, 3.0 * scale, dist);
                    c = c.map(|v| v * (1.0 - 0.45 * pnt.rim * edge));
                }
                let streak = ((strokes - 0.5) * 3.0 + 0.5).clamp(0.0, 1.0);
                let painted = if engraving {
                    // Fine hatching across the flow, thicker in the dark.
                    let across = dx * f64::from(-fy) + dy * f64::from(fx);
                    let period = 3.0;
                    let line = (0.5 + 0.5 * (across * std::f64::consts::TAU / period).cos()) as f32;
                    let dark = 1.0 - luma(color);
                    let ink = 1.0 - smoothstep(dark - 0.15, dark + 0.15, line);
                    let v = lerp(0.97, 0.06, ink);
                    [v, v, v]
                } else if pnt.ink {
                    let y = luma(color) + (streak - 0.5) * 0.15;
                    let ink = 1.0 - smoothstep(0.32, 0.42, y);
                    let paper_tint = c.map(|v| lerp(0.97, v, 0.25));
                    let mut v = [0.0; 3];
                    for k in 0..3 {
                        v[k] = lerp(paper_tint[k], 0.05, ink);
                    }
                    v
                } else {
                    // The gaps between the strokes show the paper.
                    let density = 1.0 - pnt.gaps * (1.0 - streak);
                    c.map(|v| lerp(0.97, v, density))
                };
                let fi = a.fill_intensity as f32;
                let mut f = [0.0; 3];
                for k in 0..3 {
                    f[k] = lerp(color[k], painted[k], fi);
                }
                // The load of the paint (spec 120 §4).
                let thin = a.thinning as f32;
                f = f.map(|v| lerp(v, 1.0, thin * 0.5));
                let mut fa = alpha_in * cover * (1.0 - 0.35 * thin);
                if a.smear > 0.0 {
                    let smeared =
                        along(layer, &d, (x, y), (fx, fy), size.cell as f32 * scale * 2.0);
                    if let Some(sm) = smeared {
                        for k in 0..3 {
                            f[k] = lerp(f[k], sm[k], a.smear as f32);
                        }
                    }
                }
                fa = fa.clamp(0.0, 1.0);
                fill = [f[0] * fa, f[1] * fa, f[2] * fa, fa];
            }

            // The outline (spec 120 §2, D-135).
            let line = outline(a, &size, dist, (dx, dy), &seeds);
            let mut px = fill;
            if line > 0.0 {
                let c = match a.outline_color {
                    OutlineColor::Fixed(c) => linear(c),
                    OutlineColor::Object => color,
                    OutlineColor::Darker => color.map(|v| v * 0.55),
                };
                let la = (line * if a.use_layer_alpha { alpha } else { 1.0 }).clamp(0.0, 1.0);
                for k in 0..3 {
                    px[k] = c[k] * la + px[k] * (1.0 - la);
                }
                px[3] = la + px[3] * (1.0 - la);
            }

            // The paper (spec 120 §5): the colour, never the alpha.
            if size.paper > 0.0 && px[3] > 0.0 {
                let p = paper_at(a.paper, seeds[5], dx, dy);
                let k = 1.0 - size.paper * (1.0 - p);
                for v in &mut px[..3] {
                    *v *= k;
                }
            }

            // The strength of the whole (spec 120, `intensity`).
            let t = a.intensity as f32;
            let src = &layer.rgba[i * 4..i * 4 + 4];
            for k in 0..4 {
                out[i * 4 + k] = lerp(src[k], px[k], t);
            }
        }
    }
    out
}

fn linear(c: Color) -> [f32; 3] {
    let l = c.to_linear_srgb();
    [l.r, l.g, l.b]
}

/// The stroke of the outline at `dist` from the edge, 0 to 1: a band of
/// the brush with its hardness, grain and jitter, and a second pass when
/// the strokes overlap (D-135).
fn outline(
    a: &ArtisticFinish,
    size: &Sizes,
    dist: f32,
    (x, y): (f64, f64),
    seeds: &[u64; 8],
) -> f32 {
    if size.half <= 0.0 || a.outline_width <= 0.0 {
        return 0.0;
    }
    let grain = brush_grain(a.outline_brush);
    let soft = 1.0 - a.outline_hardness as f32;
    // Beyond the widest a stroke can be.
    if dist.abs() > size.half * 1.6 + 2.0 {
        return 0.0;
    }
    let cell = size.cell;
    let pass = |seed_a: u64, seed_b: u64| -> f32 {
        // The hand moves the stroke and its width a little (±15 %, ±10 %).
        let off = 0.3 * size.jitter * signed(seed_a, x / (cell * 8.0), y / (cell * 8.0), 2);
        let grow = 1.0 + 0.2 * size.jitter * signed(seed_b, x / (cell * 5.0), y / (cell * 5.0), 2);
        let half = (size.half * grow).max(0.35);
        let r = (dist - off * size.half).abs() / half;
        let aa = 1.0 / half.max(0.5);
        let core = 1.0 - smoothstep(1.0 - soft * 0.9 - aa, 1.0 + aa, r);
        if core <= 0.0 {
            return 0.0;
        }
        let g = fbm(
            mix(seed_a ^ seed_b),
            x / (cell * 0.35),
            y / (cell * 0.35),
            2,
        );
        let g = smoothstep(0.2, 0.8, g);
        core * (1.0 - grain * (1.0 - g))
    };
    let first = pass(seeds[6], seeds[7]);
    if a.overlap {
        let second = pass(mix(seeds[6]), mix(seeds[7]));
        first + second * (1.0 - first)
    } else {
        first
    }
}

/// The strokes of the fill at the document point `p`, 0 to 1: the line
/// integral of a fine noise along the flow `f`, with a triangular kernel
/// of `taps` samples `step` apart, over `passes` phases (spec 120 §3.2–3).
fn strokes(
    (x, y): (f64, f64),
    (fx, fy): (f32, f32),
    (step, cell): (f64, f64),
    (taps, passes): (usize, usize),
    seed: u64,
) -> f32 {
    let (fx, fy) = (f64::from(fx), f64::from(fy));
    let half = taps as f64 / 2.0;
    let mut total = 0.0f32;
    for pass in 0..passes {
        let s = mix(seed ^ pass as u64);
        let jx = (s >> 11) as f64 / (1u64 << 53) as f64 - 0.5;
        let jy = (mix(s) >> 11) as f64 / (1u64 << 53) as f64 - 0.5;
        let (mut acc, mut weights) = (0.0f64, 0.0f64);
        for k in 0..taps {
            let t = k as f64 - half + 0.5;
            let kernel = 1.0 - t.abs() / (half + 0.5);
            let (px, py) = (x + fx * t * step + jx * 0.5, y + fy * t * step + jy * 0.5);
            acc += kernel * f64::from(value_noise(s, px / cell, py / cell));
            weights += kernel;
        }
        // The average of the line, stretched back to the spread of a sample.
        let v = acc / weights;
        total += (0.5 + (v - 0.5) * 2.2).clamp(0.0, 1.0) as f32;
    }
    total / passes as f32
}

/// The colour of the element blurred along the flow from `(x, y)`, `reach`
/// device px each way, only through the inside of the element: a smear
/// never crosses an edge (spec 120 §4).
fn along(
    layer: &Layer<'_>,
    d: &[f32],
    (x, y): (usize, usize),
    (fx, fy): (f32, f32),
    reach: f32,
) -> Option<[f32; 3]> {
    let (w, h) = (layer.width, layer.height);
    let steps = (reach.ceil() as i32).clamp(1, 24);
    let mut acc = [0.0f32; 3];
    let mut weights = 0.0f32;
    for dir in [1.0f32, -1.0] {
        for k in 0..=steps {
            if dir < 0.0 && k == 0 {
                continue;
            }
            let t = dir * k as f32 * reach / steps as f32;
            let (px, py) = (x as f32 + fx * t, y as f32 + fy * t);
            if px < 0.0 || py < 0.0 || px >= w as f32 || py >= h as f32 {
                break;
            }
            let j = py as usize * w + px as usize;
            // Stop at the edge.
            if d[j] < 0.0 {
                break;
            }
            let (c, alpha) = straight(&layer.rgba[j * 4..j * 4 + 4]);
            let wgt = alpha * (1.0 - k as f32 / (steps as f32 + 1.0));
            for i in 0..3 {
                acc[i] += c[i] * wgt;
            }
            weights += wgt;
        }
    }
    (weights > 1e-6).then(|| acc.map(|v| v / weights))
}

/// A grid on the element every [`Coarse::STEP`] device px, where the low
/// fields are laid and read back bilinearly: the nodes sit on the element,
/// so every tile reads the same values.
struct Coarse {
    /// The first node, in steps from the corner of the box.
    first: (i64, i64),
    /// The number of nodes across and down.
    nodes: (usize, usize),
    /// The top-left pixel of the layer from the corner of the box.
    origin: (f64, f64),
    scale: f64,
}

impl Coarse {
    const STEP: f64 = 4.0;

    fn new(layer: &Layer<'_>) -> Self {
        let (ox, oy) = layer.origin;
        let node = |v: f64| (v / Self::STEP).floor() as i64;
        let first = (node(ox), node(oy));
        let last = (
            node(ox + layer.width as f64) + 1,
            node(oy + layer.height as f64) + 1,
        );
        Self {
            first,
            nodes: (
                (last.0 - first.0 + 1) as usize,
                (last.1 - first.1 + 1) as usize,
            ),
            origin: (ox, oy),
            scale: f64::from(layer.scale),
        }
    }

    /// `f` of the document point of each node.
    fn field(&self, f: impl Fn(f64, f64) -> f32) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.nodes.0 * self.nodes.1);
        for j in 0..self.nodes.1 {
            for i in 0..self.nodes.0 {
                let px = (self.first.0 + i as i64) as f64 * Self::STEP;
                let py = (self.first.1 + j as i64) as f64 * Self::STEP;
                out.push(f(px / self.scale, py / self.scale));
            }
        }
        out
    }

    /// The field at the pixel `(x, y)` of the layer.
    fn at(&self, field: &[f32], x: usize, y: usize) -> f32 {
        let px = self.origin.0 + x as f64 + 0.5;
        let py = self.origin.1 + y as f64 + 0.5;
        let (gx, gy) = (px / Self::STEP, py / Self::STEP);
        let (kx, ky) = (gx.floor(), gy.floor());
        let (tx, ty) = ((gx - kx) as f32, (gy - ky) as f32);
        let i = ((kx as i64 - self.first.0) as usize).min(self.nodes.0 - 2);
        let j = ((ky as i64 - self.first.1) as usize).min(self.nodes.1 - 2);
        let n = self.nodes.0;
        let v = |a: usize, b: usize| field[b * n + a];
        let top = lerp(v(i, j), v(i + 1, j), tx);
        let bottom = lerp(v(i, j + 1), v(i + 1, j + 1), tx);
        lerp(top, bottom, ty)
    }
}

/// A box blur of `plane` with `radius`, in place, by rows and columns.
fn blur(plane: &mut [f32], w: usize, h: usize, radius: usize) {
    if radius == 0 || w == 0 || h == 0 {
        return;
    }
    let mut tmp = vec![0.0f32; plane.len()];
    for y in 0..h {
        for x in 0..w {
            let (lo, hi) = (x.saturating_sub(radius), (x + radius).min(w - 1));
            let sum: f32 = plane[y * w + lo..=y * w + hi].iter().sum();
            tmp[y * w + x] = sum / (hi - lo + 1) as f32;
        }
    }
    for x in 0..w {
        for y in 0..h {
            let (lo, hi) = (y.saturating_sub(radius), (y + radius).min(h - 1));
            let sum: f32 = (lo..=hi).map(|k| tmp[k * w + x]).sum();
            plane[y * w + x] = sum / (hi - lo + 1) as f32;
        }
    }
}

#[cfg(test)]
#[path = "artistic_tests.rs"]
mod tests;
