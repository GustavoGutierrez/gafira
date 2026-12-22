//! «Recolorear» (spec 161): the light of each pixel, as the eye sees it,
//! chooses its colour in a palette ordered from dark to light. It depends
//! on the light alone, so it is worked out once for each step of it.

use gafira_color::{Color, Oklab};
use gafira_doc::ImageRecolor;
use rayon::prelude::*;

use super::art::encoder;
use crate::transfer::Transfer;
use crate::{EffectError, ImageBuf, PixelBuf, premultiply_u8, unpremultiply_u8};

/// The steps of light the palette is worked out for.
const STEPS: usize = 1024;
/// The steps of light the flat areas are told apart by.
const BINS: usize = 256;

/// The palette, dark to light, or the other way round.
fn ordered(p: &ImageRecolor) -> Vec<Oklab> {
    let mut colors: Vec<Oklab> = p
        .colors
        .iter()
        .map(|c| {
            let c = Color::to_linear_srgb(*c);
            Oklab::from_linear_srgb([c.r, c.g, c.b])
        })
        .collect();
    colors.sort_by(|a, b| a.l.total_cmp(&b.l));
    if p.invert {
        colors.reverse();
    }
    colors
}

fn mix(a: Oklab, b: Oklab, t: f32) -> Oklab {
    Oklab {
        l: a.l + (b.l - a.l) * t,
        a: a.a + (b.a - a.a) * t,
        b: a.b + (b.b - a.b) * t,
    }
}

/// `c` with another light: its tint goes as it nears black or white.
fn lit(c: Oklab, l: f32) -> Oklab {
    let keep = if l <= c.l {
        l / c.l.max(1e-4)
    } else {
        (1.0 - l) / (1.0 - c.l).max(1e-4)
    }
    .clamp(0.0, 1.0);
    Oklab {
        l,
        a: c.a * keep,
        b: c.b * keep,
    }
}

/// The colour for the light `l`, 0 to 1, mixing those of the palette.
fn blended(colors: &[Oklab], l: f32, p: &ImageRecolor) -> Oklab {
    let [first, .., last] = colors else {
        // One colour: from black through it to white.
        let only = colors
            .first()
            .copied()
            .unwrap_or(Oklab { l, a: 0.0, b: 0.0 });
        return lit(only, if p.invert { 1.0 - l } else { l });
    };
    let at = l.clamp(0.0, 1.0) * (colors.len() - 1) as f32;
    let i = (at.floor() as usize).min(colors.len() - 2);
    let found = match (colors.get(i), colors.get(i + 1)) {
        (Some(a), Some(b)) => mix(*a, *b, at - i as f32),
        _ => mix(*first, *last, l),
    };
    let own = if p.invert { 1.0 - l } else { l };
    lit(found, found.l + (own - found.l) * p.depth as f32)
}

/// Where the lights of a picture gather, at most `most` places, dark to
/// light: the split of `counts` with the least spread inside each group.
fn gathered(counts: &[f64; BINS], most: usize) -> Vec<f32> {
    let used: Vec<(f64, f64)> = counts
        .iter()
        .enumerate()
        .filter(|(_, n)| **n > 0.0)
        .map(|(i, n)| (i as f64, *n))
        .collect();
    let n = used.len();
    let most = most.min(n);
    if most == 0 {
        return Vec::new();
    }
    // Sums up to each step: how many, their light and its square.
    let mut sums = vec![[0.0f64; 3]; n + 1];
    for (i, (x, c)) in used.iter().enumerate() {
        sums[i + 1] = [sums[i][0] + c, sums[i][1] + c * x, sums[i][2] + c * x * x];
    }
    let spread = |i: usize, j: usize| {
        let d = [0, 1, 2].map(|k| sums[j][k] - sums[i][k]);
        (d[2] - d[1] * d[1] / d[0]).max(0.0)
    };
    // best[j]: the least spread of the first `j`, in the groups so far.
    let mut best: Vec<f64> = (0..=n)
        .map(|j| if j == 0 { 0.0 } else { spread(0, j) })
        .collect();
    let mut from: Vec<Vec<usize>> = vec![vec![0; n + 1]];
    for groups in 2..=most {
        let mut next = vec![f64::MAX; n + 1];
        let mut cut = vec![0; n + 1];
        for j in groups..=n {
            for (i, before) in best.iter().enumerate().take(j).skip(groups - 1) {
                let v = before + spread(i, j);
                if v < next[j] {
                    next[j] = v;
                    cut[j] = i;
                }
            }
        }
        best = next;
        from.push(cut);
    }
    let mut out = Vec::with_capacity(most);
    let mut j = n;
    for cut in from.iter().rev() {
        let i = cut[j];
        let mean = (sums[j][1] - sums[i][1]) / (sums[j][0] - sums[i][0]);
        out.push((mean / (BINS - 1) as f64) as f32);
        j = i;
    }
    out.reverse();
    out
}

/// The colour for the light `l` when each flat area takes one: that of the
/// nearest of `places`, exact at them. Halfway between two there is a short
/// step, so the edges stay smooth. `depth` brings back the blacks, the
/// whites and the folds of a photo around each place.
fn exact(colors: &[Oklab], places: &[f32], l: f32, depth: f32) -> Oklab {
    let last = colors.len() - 1;
    // Fewer lights than colours: those they have, spread over the palette.
    let of = |k: usize| {
        if places.len() <= 1 {
            colors[(l * last as f32).round() as usize]
        } else {
            colors[(k * last + (places.len() - 1) / 2) / (places.len() - 1)]
        }
    };
    // How far `l` is from `from` on the way to `to`; next to either, there.
    let way = |from: f32, to: f32| {
        let near = 2.0 / BINS as f32;
        (((l - from).abs() - near) / ((to - from).abs() - 2.0 * near).max(1e-3)).clamp(0.0, 1.0)
    };
    match places.iter().position(|p| *p > l) {
        Some(0) => {
            let c = of(0);
            let to = places.first().map_or(0.0, |p| way(*p, 0.0));
            lit(c, c.l * (1.0 - to * depth))
        }
        None => {
            let c = of(places.len().saturating_sub(1));
            let to = places.last().map_or(0.0, |p| way(*p, 1.0));
            lit(c, c.l + (1.0 - c.l) * to * depth)
        }
        Some(k) => {
            let (a, b) = (of(k - 1), of(k));
            let t = way(places[k - 1], places[k]);
            let c = mix(a, b, ((t - 0.5) * 5.0 + 0.5).clamp(0.0, 1.0));
            lit(c, c.l + (a.l + (b.l - a.l) * t - c.l) * depth)
        }
    }
}

/// `image` (8-bit, premultiplied) in the colours of `p`.
///
/// # Errors
///
/// [`EffectError`] for another pixel format.
pub fn recolored(p: &ImageRecolor, image: &ImageBuf) -> Result<ImageBuf, EffectError> {
    let PixelBuf::Rgba8(bytes) = image.data() else {
        return Err(super::unsupported(image));
    };
    let t = (p.intensity / 100.0).clamp(0.0, 1.0) as f32;
    let colors = ordered(p);
    if t <= 0.0 || colors.is_empty() || bytes.is_empty() {
        return Ok(image.clone());
    }
    let transfer = Transfer::new();
    let decode: Vec<f32> = transfer.decode.iter().map(|v| *v as f32).collect();
    let encode = encoder(&transfer);
    let linear = |px: &[u8]| [0, 1, 2].map(|c| decode[usize::from(unpremultiply_u8(px[c], px[3]))]);
    let light = |rgb: [f32; 3]| Oklab::from_linear_srgb(rgb).l.clamp(0.0, 1.0);
    let row = image.width() as usize * 4;
    let places = if p.exact {
        // Of a share of the rows in a large picture: enough to tell them.
        let skip = (image.height() as usize / 1024).max(1);
        // A photo that keeps its lights keeps its blacks and its whites:
        // they take no colour from the areas between them.
        let own = 0.4 * p.depth as f32..=1.0 - 0.03 * p.depth as f32;
        let mut counts = [0.0f64; BINS];
        for line in bytes.chunks_exact(row).step_by(skip) {
            for px in line.chunks_exact(4).filter(|px| px[3] > 0) {
                let l = light(linear(px));
                if own.contains(&l) {
                    let bin = (l * (BINS - 1) as f32).round() as usize;
                    counts[bin] += f64::from(px[3]);
                }
            }
        }
        gathered(&counts, colors.len())
    } else {
        Vec::new()
    };
    let table: Vec<[f32; 3]> = (0..=STEPS)
        .map(|i| {
            let l = i as f32 / STEPS as f32;
            let c = if p.exact {
                exact(&colors, &places, l, p.depth as f32)
            } else {
                blended(&colors, l, p).into_gamut()
            };
            c.to_linear_srgb().map(|v| v.clamp(0.0, 1.0))
        })
        .collect();
    let mut out = vec![0u8; bytes.len()];
    out.par_chunks_exact_mut(row)
        .zip(bytes.par_chunks_exact(row))
        .for_each(|(to, from)| {
            for (to, px) in to.chunks_exact_mut(4).zip(from.chunks_exact(4)) {
                if px[3] == 0 {
                    continue;
                }
                let own = linear(px);
                let new = table[(light(own) * STEPS as f32).round() as usize];
                for c in 0..3 {
                    let v = own[c] + (new[c] - own[c]) * t;
                    to[c] = premultiply_u8(encode(v), px[3]);
                }
                to[3] = px[3];
            }
        });
    Ok(ImageBuf::new(
        image.width(),
        image.height(),
        PixelBuf::Rgba8(out),
    )?)
}

#[cfg(test)]
mod tests {
    use gafira_color::Rgba;

    use super::*;

    fn row(px: &[[u8; 4]]) -> ImageBuf {
        let data = px.iter().flatten().copied().collect();
        ImageBuf::new(px.len() as u32, 1, PixelBuf::Rgba8(data)).expect("size")
    }

    fn made(p: &ImageRecolor, px: &[[u8; 4]]) -> Vec<[u8; 4]> {
        let out = recolored(p, &row(px)).expect("recolours");
        let PixelBuf::Rgba8(bytes) = out.data() else {
            panic!("8 bits");
        };
        bytes
            .chunks_exact(4)
            .map(|p| [p[0], p[1], p[2], p[3]])
            .collect()
    }

    fn color([r, g, b]: [u8; 3]) -> Color {
        let v = |c: u8| f32::from(c) / 255.0;
        Color::Srgb(Rgba::new(v(r), v(g), v(b), 1.0))
    }

    fn with(colors: &[[u8; 3]]) -> ImageRecolor {
        ImageRecolor {
            colors: colors.iter().copied().map(color).collect(),
            ..ImageRecolor::default()
        }
    }

    fn near(a: [u8; 4], b: [u8; 3]) -> bool {
        (0..3).all(|c| a[c].abs_diff(b[c]) <= 2)
    }

    const DARK: [u8; 3] = [38, 66, 70];
    const LIGHT: [u8; 3] = [223, 253, 253];

    // S161-02: the ends of the palette, in whatever order they were chosen.
    #[test]
    fn s161_02_the_light_chooses_the_colour() {
        for palette in [[DARK, LIGHT], [LIGHT, DARK]] {
            let out = made(&with(&palette), &[[0, 0, 0, 255], [255; 4]]);
            assert!(near(out[0], DARK), "{out:?}");
            assert!(near(out[1], LIGHT), "{out:?}");
        }
        let three = with(&[[255, 255, 255], [200, 30, 40], [0, 0, 0]]);
        let out = made(&three, &[[99, 99, 99, 255]]);
        assert!(out[0][0] > out[0][1].saturating_add(60), "red: {out:?}");
    }

    // S161-02: black and white is the light of the photo, in greys.
    #[test]
    fn s161_02_black_and_white_is_grey() {
        let out = made(
            &ImageRecolor::default(),
            &[[200, 40, 40, 255], [30, 90, 200, 255], [120, 120, 120, 255]],
        );
        for px in &out {
            assert!(px[0].abs_diff(px[1]) <= 1 && px[1].abs_diff(px[2]) <= 1);
        }
        assert!(near(out[2], [120; 3]), "a grey stays: {out:?}");
    }

    // S161-03
    #[test]
    fn s161_03_inverted() {
        let p = ImageRecolor {
            invert: true,
            ..with(&[DARK, LIGHT])
        };
        let out = made(&p, &[[0, 0, 0, 255], [255; 4]]);
        assert!(near(out[0], LIGHT) && near(out[1], DARK), "{out:?}");
        let p = ImageRecolor {
            invert: true,
            ..with(&[[200, 30, 40]])
        };
        let out = made(&p, &[[0, 0, 0, 255], [255; 4]]);
        assert!(near(out[0], [255; 3]) && near(out[1], [0; 3]), "{out:?}");
    }

    // S161-04: flat areas take the colours as they are, close as their
    // lights may be and few as they may be.
    #[test]
    fn s161_04_flat_areas_take_the_exact_colours() {
        let palette = [[24, 36, 59], [255, 107, 87], [250, 250, 247]];
        let p = ImageRecolor {
            exact: true,
            depth: 1.0,
            ..with(&palette)
        };
        let flat = [
            [90, 90, 90, 255],
            [120, 120, 120, 255],
            [140, 140, 140, 255],
        ];
        let out = made(&p, &flat);
        for (px, c) in out.iter().zip(palette) {
            assert_eq!(&px[..3], &c, "{out:?}");
        }
        let out = made(&p, &flat[..2]);
        assert_eq!(&out[0][..3], &palette[0]);
        assert_eq!(&out[1][..3], &palette[2]);
        let out = made(&p, &[[0, 0, 0, 255], [0, 0, 0, 255]]);
        assert_eq!(&out[0][..3], &palette[0], "one light");
    }

    // S161-04: a photo keeps its blacks, its whites and its folds.
    #[test]
    fn s161_04_the_photo_keeps_its_lights() {
        let p = ImageRecolor {
            exact: true,
            depth: 1.0,
            ..with(&[[185, 185, 185], [255, 119, 98]])
        };
        // A lot of two areas, a little hair, teeth and a fold.
        let mut photo = vec![[80, 80, 80, 255]; 200];
        photo.extend(vec![[190, 190, 190, 255]; 200]);
        photo.extend([[0, 0, 0, 255], [255; 4], [60, 60, 60, 255]]);
        let out = made(&p, &photo);
        assert!(near(out[0], [255, 119, 98]) || near(out[0], [185; 3]));
        assert!(near(out[400], [0; 3]), "{:?}", out[400]);
        assert!(near(out[401], [255; 3]), "{:?}", out[401]);
        assert!(out[402][0] < out[0][0], "{:?}", out[402]);
    }

    // S161-05: what is clear stays so, and none of it is black.
    #[test]
    fn s161_05_the_opacity_stays() {
        let out = made(
            &with(&[[200, 30, 40]]),
            &[[0; 4], [100, 100, 100, 128], [255; 4], [0, 0, 0, 255]],
        );
        assert_eq!(
            out.iter().map(|p| p[3]).collect::<Vec<_>>(),
            [0, 128, 255, 255]
        );
        assert!(near(out[2], [255; 3]) && near(out[3], [0; 3]), "{out:?}");
        assert!(out[1][0] > out[1][1] + 25, "tinted: {out:?}");
        let none = ImageRecolor {
            intensity: 0.0,
            ..with(&[DARK])
        };
        assert_eq!(made(&none, &[[9, 80, 7, 255]]), [[9, 80, 7, 255]]);
    }

    // S161-06: after the filter, before the cells.
    #[test]
    fn s161_06_the_cells_are_of_the_new_colours() {
        use gafira_doc::{ImageLook, ImagePixelate};
        let look = ImageLook {
            recolor: Some(with(&[DARK, LIGHT])),
            pixelate: Some(ImagePixelate {
                size: 0.2,
                ..ImagePixelate::default()
            }),
            ..ImageLook::default()
        };
        let photo = row(&[[0, 0, 0, 255]; 20]);
        let out = super::super::apply_look(&look, &photo, &|_| None, 1.0).expect("looks");
        let PixelBuf::Rgba8(bytes) = out.data() else {
            panic!("8 bits");
        };
        assert!(near([bytes[0], bytes[1], bytes[2], 255], DARK));
    }
}
