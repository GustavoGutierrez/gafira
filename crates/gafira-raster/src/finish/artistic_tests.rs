use gafira_color::{Color, Rgba};
use gafira_doc::{ArtisticFinish, ArtisticMedium, BrushSource, BuiltinBrush, BuiltinPaper};

use super::*;

const N: usize = 64;
const LO: usize = 16;
const HI: usize = 48;

/// An opaque square of `color` (linear) on a transparent layer, with a
/// hole of `hole` px in the middle when it is not 0.
fn square(color: [f32; 3], hole: usize) -> (Vec<f32>, Vec<f32>) {
    let mut rgba = vec![0.0; N * N * 4];
    let mut mask = vec![0.0; N * N];
    let (h0, h1) = (N / 2 - hole / 2, N / 2 + hole / 2);
    for y in LO..HI {
        for x in LO..HI {
            if hole > 0 && (h0..h1).contains(&x) && (h0..h1).contains(&y) {
                continue;
            }
            let i = y * N + x;
            mask[i] = 1.0;
            rgba[i * 4..i * 4 + 4].copy_from_slice(&[color[0], color[1], color[2], 1.0]);
        }
    }
    (rgba, mask)
}

fn layer<'a>(rgba: &'a [f32], mask: &'a [f32], scale: f32, seed: u64) -> Layer<'a> {
    Layer {
        rgba,
        mask,
        width: N,
        height: N,
        scale,
        origin: (-(LO as f64), -(LO as f64)),
        box_size: ((HI - LO) as f32, (HI - LO) as f32),
        seed,
        target: FinishTarget::Shape,
    }
}

/// A clean outline only: black ink, hard, no fill, paper or wave.
fn outline_only() -> ArtisticFinish {
    ArtisticFinish {
        outline_width: 3.0,
        outline_hardness: 1.0,
        outline_color: OutlineColor::Fixed(Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0))),
        outline_brush: BrushSource::Builtin(BuiltinBrush::Ink),
        overlap: false,
        fill_intensity: 0.0,
        thinning: 0.0,
        smear: 0.0,
        wave: 0.0,
        wave_strength: 0.0,
        paper_strength: 0.0,
        ..ArtisticFinish::default()
    }
}

fn px(out: &[f32], x: usize, y: usize) -> [f32; 4] {
    let i = (y * N + x) * 4;
    [out[i], out[i + 1], out[i + 2], out[i + 3]]
}

fn lum(p: [f32; 4]) -> f32 {
    if p[3] > 0.0 {
        luma([p[0] / p[3], p[1] / p[3], p[2] / p[3]])
    } else {
        0.0
    }
}

const GREY: [f32; 3] = [0.5, 0.5, 0.5];

// S120-01: with no strength the layer is the base, byte for byte; a stack
// without the finish draws nothing of it.
#[test]
fn s120_01_turning_off_restores_the_base() {
    let (rgba, mask) = square([0.8, 0.2, 0.1], 0);
    let off = ArtisticFinish {
        intensity: 0.0,
        ..ArtisticFinish::for_medium(ArtisticMedium::Watercolor)
    };
    let out = draw(&layer(&rgba, &mask, 1.0, 3), &off, FinishQuality::Export);
    assert_eq!(out, rgba);
    let on = draw(
        &layer(&rgba, &mask, 1.0, 3),
        &ArtisticFinish::for_medium(ArtisticMedium::Watercolor),
        FinishQuality::Export,
    );
    assert_ne!(on, rgba, "the finish changes the layer");
}

// S120-02: the outline follows the edge of the mask and of its hole; the
// middle of the wall keeps its colour; «Objeto» and «Oscuro» differ.
#[test]
fn s120_02_outline_follows_the_mask_and_its_holes() {
    let (rgba, mask) = square(GREY, 16);
    let out = draw(
        &layer(&rgba, &mask, 1.0, 3),
        &outline_only(),
        FinishQuality::Export,
    );
    // The outer edge, the edge of the hole, and the middle of the wall.
    let outer = px(&out, LO, N / 2);
    let hole = px(&out, N / 2 - 8, N / 2);
    let wall = px(&out, LO + 4, N / 2);
    assert!(lum(outer) < 0.1, "outer edge inked: {outer:?}");
    assert!(lum(hole) < 0.1, "hole edge inked: {hole:?}");
    assert!((lum(wall) - 0.5).abs() < 0.02, "the wall keeps its grey");
    // Far outside nothing is drawn; just outside, the outline reaches.
    assert_eq!(px(&out, 2, 2)[3], 0.0);
    assert!(px(&out, LO - 1, N / 2)[3] > 0.5);
    let object = ArtisticFinish {
        outline_color: OutlineColor::Object,
        ..outline_only()
    };
    let darker = ArtisticFinish {
        outline_color: OutlineColor::Darker,
        ..outline_only()
    };
    let a = draw(&layer(&rgba, &mask, 1.0, 3), &object, FinishQuality::Export);
    let b = draw(&layer(&rgba, &mask, 1.0, 3), &darker, FinishQuality::Export);
    let (ea, eb) = (lum(px(&a, LO, N / 2)), lum(px(&b, LO, N / 2)));
    assert!((ea - 0.5).abs() < 0.03, "object colour: {ea}");
    assert!((eb - 0.5 * 0.55).abs() < 0.03, "darker colour: {eb}");
}

/// The mean alpha of the outline band outside the square.
fn band(out: &[f32]) -> f32 {
    let ys = LO + 4..HI - 4;
    let n = ys.len() as f32;
    ys.map(|y| px(out, LO - 1, y)[3] + px(out, LO - 2, y)[3])
        .sum::<f32>()
        / n
}

// S120-03: the brush is the same for the same seed and another for another
// seed; overlapping strokes cover more.
#[test]
fn s120_03_the_brush_stamp_is_deterministic() {
    let (rgba, mask) = square(GREY, 0);
    let pencil = ArtisticFinish {
        outline_brush: BrushSource::Builtin(BuiltinBrush::Chalk),
        outline_hardness: 0.6,
        overlap: false,
        ..outline_only()
    };
    let one = draw(&layer(&rgba, &mask, 1.0, 3), &pencil, FinishQuality::Export);
    let again = draw(&layer(&rgba, &mask, 1.0, 3), &pencil, FinishQuality::Export);
    let other = draw(&layer(&rgba, &mask, 1.0, 9), &pencil, FinishQuality::Export);
    assert_eq!(one, again);
    assert_ne!(one, other);
    let overlapped = ArtisticFinish {
        overlap: true,
        ..pencil
    };
    let dense = draw(
        &layer(&rgba, &mask, 1.0, 3),
        &overlapped,
        FinishQuality::Export,
    );
    assert!(
        band(&dense) > band(&one) + 0.05,
        "{} > {}",
        band(&dense),
        band(&one)
    );
}

// S120-04: the strokes run along the flow: two points along it are closer
// than two across it.
#[test]
fn s120_04_lic_follows_the_flow_field() {
    let f = (FLOW_DEG.to_radians().cos(), FLOW_DEG.to_radians().sin());
    let (mut along, mut across) = (0.0f32, 0.0f32);
    for k in 0..400 {
        let (x, y) = (f64::from(k % 20) * 7.3, f64::from(k / 20) * 5.1);
        let at = |dx: f32, dy: f32| {
            strokes(
                (x + f64::from(dx), y + f64::from(dy)),
                f,
                (0.8, 1.8),
                (12, 1),
                5,
            )
        };
        let here = at(0.0, 0.0);
        along += (here - at(f.0 * 1.5, f.1 * 1.5)).abs();
        across += (here - at(-f.1 * 1.5, f.0 * 1.5)).abs();
    }
    assert!(along * 1.5 < across, "along {along} across {across}");
}

fn variance(v: &[f32]) -> f32 {
    let mean = v.iter().sum::<f32>() / v.len() as f32;
    v.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / v.len() as f32
}

// S120-04: several phases of the strokes give less noise than one.
#[test]
fn s120_04_multisample_reduces_variance() {
    let f = (1.0, 0.0);
    let sample = |passes: usize| -> Vec<f32> {
        (0..900)
            .map(|k| {
                let (x, y) = (f64::from(k % 30) * 3.1, f64::from(k / 30) * 2.7);
                strokes((x, y), f, (0.8, 1.8), (12, passes), 5)
            })
            .collect()
    };
    let (one, many) = (variance(&sample(1)), variance(&sample(16)));
    assert!(many < one * 0.7, "16 passes {many} < 1 pass {one}");
}

/// The mean luminance, mean saturation and spread of the luminance of
/// the inside of `out`.
fn signature(out: &[f32]) -> [f32; 3] {
    let mut l = Vec::new();
    let mut sat = 0.0;
    for y in LO + 3..HI - 3 {
        for x in LO + 3..HI - 3 {
            let p = px(out, x, y);
            let c = [p[0] / p[3], p[1] / p[3], p[2] / p[3]];
            let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
            sat += if hi > 0.0 { (hi - lo) / hi } else { 0.0 };
            l.push(luma(c));
        }
    }
    let n = l.len() as f32;
    [l.iter().sum::<f32>() / n, sat / n, variance(&l).sqrt()]
}

// S120-05: the twelve mediums give twelve distinct results.
#[test]
fn s120_05_the_mediums_are_distinct() {
    let (rgba, mask) = square([0.6, 0.15, 0.05], 0);
    let signs: Vec<(ArtisticMedium, [f32; 3])> = ArtisticFinish::MEDIUMS
        .iter()
        .map(|m| {
            let out = draw(
                &layer(&rgba, &mask, 1.0, 3),
                &ArtisticFinish::for_medium(*m),
                FinishQuality::Export,
            );
            (*m, signature(&out))
        })
        .collect();
    for (i, (ma, a)) in signs.iter().enumerate() {
        for (mb, b) in &signs[i + 1..] {
            let d: f32 = a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum();
            assert!(d > 0.01, "{ma:?} and {mb:?} look alike: {a:?} {b:?}");
        }
    }
}

// S120-06: thinning lightens and lets the paper through; a smear stays
// inside the element; the wave moves the edge.
#[test]
fn s120_06_thinning_lightens_and_smear_stays_inside_edges() {
    let (rgba, mask) = square([0.4, 0.1, 0.05], 0);
    let plain = ArtisticFinish {
        outline_width: 0.0,
        ..outline_only()
    };
    let thin = ArtisticFinish {
        thinning: 1.0,
        ..plain.clone()
    };
    let a = draw(&layer(&rgba, &mask, 1.0, 3), &plain, FinishQuality::Export);
    let b = draw(&layer(&rgba, &mask, 1.0, 3), &thin, FinishQuality::Export);
    let (pa, pb) = (px(&a, N / 2, N / 2), px(&b, N / 2, N / 2));
    assert!(lum(pb) > lum(pa) + 0.1, "lighter");
    assert!((pb[3] - 0.65).abs() < 1e-4, "more transparent: {}", pb[3]);
    let smear = ArtisticFinish {
        smear: 1.0,
        ..plain.clone()
    };
    let s = draw(&layer(&rgba, &mask, 1.0, 3), &smear, FinishQuality::Export);
    for y in 0..N {
        for x in 0..N {
            if mask[y * N + x] == 0.0 {
                assert_eq!(px(&s, x, y)[3], 0.0, "nothing outside at {x},{y}");
            }
        }
    }
    let waved = ArtisticFinish {
        wave: 60.0,
        ..plain
    };
    let w = draw(&layer(&rgba, &mask, 1.0, 3), &waved, FinishQuality::Export);
    let moved = (0..N * N)
        .filter(|i| (w[i * 4 + 3] - a[i * 4 + 3]).abs() > 0.2)
        .count();
    assert!(moved > 20, "the edge moves at {moved} px");
    // Only near the edge: the middle stays.
    assert_eq!(px(&w, N / 2, N / 2), px(&a, N / 2, N / 2));
}

// S120-07: no paper changes nothing; a paper changes the grain and never
// the alpha.
#[test]
fn s120_07_paper_zero_is_identity() {
    let (rgba, mask) = square(GREY, 0);
    let none = ArtisticFinish {
        paper: PaperSource::Builtin(BuiltinPaper::Rough),
        paper_strength: 0.0,
        ..outline_only()
    };
    let other = ArtisticFinish {
        paper: PaperSource::Builtin(BuiltinPaper::Canvas),
        ..none.clone()
    };
    let a = draw(&layer(&rgba, &mask, 1.0, 3), &none, FinishQuality::Export);
    let b = draw(&layer(&rgba, &mask, 1.0, 3), &other, FinishQuality::Export);
    assert_eq!(a, b);
    let rough = ArtisticFinish {
        paper_strength: 1.0,
        ..none
    };
    let c = draw(&layer(&rgba, &mask, 1.0, 3), &rough, FinishQuality::Export);
    assert_ne!(a, c);
    let alphas = |v: &[f32]| v.chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>();
    assert_eq!(alphas(&a), alphas(&c), "the paper keeps the alpha");
}

// S120-10: the outline of a small text is thinned to its letters; the
// warning is for a small text with «Texto pequeño legible» off.
#[test]
fn s120_10_small_text_stays_legible() {
    let (rgba, mask) = square(GREY, 0);
    let a = ArtisticFinish::for_medium(ArtisticMedium::Charcoal);
    let mut text = layer(&rgba, &mask, 1.0, 3);
    text.target = FinishTarget::Text { glyph_px: 12.0 };
    let small = sizes(&text, &a, FinishQuality::Export);
    assert!(small.half <= 0.5 + 1e-6, "thin outline: {}", small.half);
    assert!(small.passes >= 8 && small.taps == 6);
    assert!((small.paper - a.paper_strength as f32 * 0.5).abs() < 1e-6);
    let large = sizes(&layer(&rgba, &mask, 1.0, 3), &a, FinishQuality::Export);
    assert!((large.half - 3.0).abs() < 1e-6);
    assert!(!small_text_warning(&a, 12.0));
    let off = ArtisticFinish {
        small_text: false,
        ..a
    };
    assert!(small_text_warning(&off, 12.0));
    assert!(!small_text_warning(&off, 30.0));
    let kept = sizes(&text, &off, FinishQuality::Export);
    assert!((kept.half - 3.0).abs() < 1e-6, "off: the normal finish");
}

// S120-11: the same seed, stack and scale give the same bytes; a tile of
// the layer draws the same pixels as the whole layer; another scale draws
// the same picture.
#[test]
fn s120_11_same_seed_same_bytes() {
    let (rgba, mask) = square([0.2, 0.4, 0.7], 0);
    let a = ArtisticFinish::for_medium(ArtisticMedium::Crayon);
    let whole = draw(&layer(&rgba, &mask, 1.0, 3), &a, FinishQuality::Export);
    assert_eq!(
        whole,
        draw(&layer(&rgba, &mask, 1.0, 3), &a, FinishQuality::Export)
    );
    // The lower half as a tile holds it: its rows from 24 on, its origin
    // moved.
    let cut = 24;
    let tile_rgba = rgba[cut * N * 4..].to_vec();
    let tile_mask = mask[cut * N..].to_vec();
    let mut tile = layer(&tile_rgba, &tile_mask, 1.0, 3);
    tile.height = N - cut;
    tile.origin = (-(LO as f64), cut as f64 - LO as f64);
    let part = draw(&tile, &a, FinishQuality::Export);
    // Away from the cut, beyond the reach, the pixels are the same.
    let from = 16;
    let reach = reach(&a, 1.0).ceil() as usize;
    assert!(reach < from);
    for y in from..N - cut {
        for x in 0..N {
            let (p, q) = (px(&whole, x, y + cut), {
                let i = (y * N + x) * 4;
                [part[i], part[i + 1], part[i + 2], part[i + 3]]
            });
            for k in 0..4 {
                assert!((p[k] - q[k]).abs() < 1e-5, "{x},{y}: {p:?} {q:?}");
            }
        }
    }
    // Twice the scale: the same mean colour of the inside.
    let (big_rgba, big_mask) = {
        let mut r = vec![0.0; 4 * N * N * 4];
        let mut m = vec![0.0; 4 * N * N];
        for y in 0..2 * N {
            for x in 0..2 * N {
                let (i, j) = (y * 2 * N + x, (y / 2) * N + x / 2);
                m[i] = mask[j];
                r[i * 4..i * 4 + 4].copy_from_slice(&rgba[j * 4..j * 4 + 4]);
            }
        }
        (r, m)
    };
    let mut big = layer(&big_rgba, &big_mask, 2.0, 3);
    big.width = 2 * N;
    big.height = 2 * N;
    big.box_size = (64.0, 64.0);
    big.origin = (-(2.0 * LO as f64), -(2.0 * LO as f64));
    let twice = draw(&big, &a, FinishQuality::Export);
    let mean = |v: &[f32], side: usize, lo: usize, hi: usize| {
        let mut sum = 0.0;
        let mut n = 0.0;
        for y in lo..hi {
            for x in lo..hi {
                sum += v[(y * side + x) * 4 + 1];
                n += 1.0;
            }
        }
        sum / n
    };
    let (m1, m2) = (
        mean(&whole, N, LO + 4, HI - 4),
        mean(&twice, 2 * N, 2 * (LO + 4), 2 * (HI - 4)),
    );
    assert!((m1 - m2).abs() < 0.03, "scale 1 {m1} scale 2 {m2}");
}
