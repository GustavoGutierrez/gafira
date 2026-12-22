//! «Pixelado» (spec 159): a photo as cells of the mean colour of what each
//! one covers, worked out in linear light and weighed by the opacity. The
//! cells are laid on the photo, so a preview, a crop and an export show the
//! same ones.

use gafira_color::{Color, Oklab};
use gafira_doc::{ImagePixelate, PixelShape};

use super::art::{ArtFrame, encoder};
use crate::transfer::Transfer;
use crate::{EffectError, ImageBuf, PixelBuf, premultiply_u8, unpremultiply_u8};

/// The cell a point is in and the middle of it, in cells of side 1.
fn cell_of(shape: PixelShape, x: f64, y: f64) -> ((i64, i64), (f64, f64)) {
    match shape {
        PixelShape::Square | PixelShape::Circle => {
            let (i, j) = (x.floor(), y.floor());
            ((i as i64, j as i64), (i + 0.5, j + 0.5))
        }
        PixelShape::Diamond => {
            // Squares of area 1 turned an eighth: their diagonal is √2.
            let d = std::f64::consts::SQRT_2;
            let (u, v) = (((x + y) / d).floor(), ((x - y) / d).floor());
            let middle = ((u + v + 1.0) * d / 2.0, (u - v) * d / 2.0);
            ((u as i64, v as i64), middle)
        }
        PixelShape::Hexagon => {
            // Hexagons with a corner up, of area 1.
            let q = (x * 3f64.sqrt() / 3.0 - y / 3.0) / HEX;
            let r = y * 2.0 / 3.0 / HEX;
            let (mut a, mut b) = (q.round(), r.round());
            let c = (-q - r).round();
            let (da, db, dc) = ((a - q).abs(), (b - r).abs(), (c + q + r).abs());
            if da > db && da > dc {
                a = -b - c;
            } else if db > dc {
                b = -a - c;
            }
            let middle = (HEX * 3f64.sqrt() * (a + b / 2.0), HEX * 1.5 * b);
            ((a as i64, b as i64), middle)
        }
    }
}

/// The side of a hexagon of area 1.
const HEX: f64 = 0.620_403_239_401_4;

/// How far the point `(dx, dy)` from the middle of a cell is inside its
/// figure, made smaller by `gap`; negative outside. In cells of side 1.
fn inside(shape: PixelShape, dx: f64, dy: f64, gap: f64) -> f64 {
    let keep = 1.0 - gap;
    let (ax, ay) = (dx.abs(), dy.abs());
    match shape {
        PixelShape::Square => 0.5 * keep - ax.max(ay),
        PixelShape::Circle => 0.5 * keep - ax.hypot(ay),
        PixelShape::Diamond => 0.5 * keep - (ax + ay) / std::f64::consts::SQRT_2,
        PixelShape::Hexagon => {
            let half = 3f64.sqrt() / 2.0;
            HEX * half * keep - ax.max(ax * 0.5 + ay * half)
        }
    }
}

/// The threshold of the regular pattern at the cell `(i, j)`, −½ to ½.
fn pattern(i: i64, j: i64) -> f32 {
    const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let at = BAYER[j.rem_euclid(4) as usize][i.rem_euclid(4) as usize];
    (f32::from(at) + 0.5) / 16.0 - 0.5
}

/// At most `most` colours that stand for `colors`, by halving the widest
/// group of them at its middle.
fn palette(colors: &[[f32; 3]], most: usize) -> Vec<[f32; 3]> {
    let width = |group: &[[f32; 3]]| {
        (0..3)
            .map(|c| {
                let (lo, hi) = group.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| {
                    (lo.min(v[c]), hi.max(v[c]))
                });
                (hi - lo, c)
            })
            .fold((0.0f32, 0), |a, b| if b.0 > a.0 { b } else { a })
    };
    let mut groups: Vec<Vec<[f32; 3]>> = vec![colors.to_vec()];
    while groups.len() < most {
        let widest = groups
            .iter()
            .enumerate()
            .map(|(i, g)| (i, width(g)))
            .fold((0, (0.0f32, 0)), |a, b| if b.1.0 > a.1.0 { b } else { a });
        let (i, (range, channel)) = widest;
        if range <= 1e-4 {
            break;
        }
        let mut group = groups.swap_remove(i);
        group.sort_by(|a, b| a[channel].total_cmp(&b[channel]));
        // At the middle, moved so equal values stay together.
        let mut cut = group.len() / 2;
        while cut > 0 && group[cut - 1][channel] == group[cut][channel] {
            cut -= 1;
        }
        if cut == 0 {
            cut = group
                .iter()
                .position(|v| v[channel] > group[0][channel])
                .unwrap_or(group.len() / 2);
        }
        let rest = group.split_off(cut);
        groups.push(group);
        groups.push(rest);
    }
    groups
        .iter()
        .filter(|g| !g.is_empty())
        .map(|g| {
            let mut mean = [0.0f32; 3];
            for v in g {
                for c in 0..3 {
                    mean[c] += v[c] / g.len() as f32;
                }
            }
            mean
        })
        .collect()
}

/// `colors` (linear, straight, with their cells) brought to few of them.
fn limited(colors: &mut [([f32; 3], (i64, i64))], p: &ImagePixelate) {
    let ok = |c: &[f32; 3]| {
        let o = Oklab::from_linear_srgb(*c);
        [o.l, o.a, o.b]
    };
    let labs: Vec<[f32; 3]> = colors.iter().map(|(c, _)| ok(c)).collect();
    if labs.is_empty() {
        return;
    }
    let few = palette(&labs, p.colors as usize);
    // As far as one colour of the palette is from the next, more or less.
    let step = 0.7 / (p.colors as f32).cbrt() * p.dither as f32;
    for ((color, (i, j)), lab) in colors.iter_mut().zip(&labs) {
        let l = lab[0] + pattern(*i, *j) * step;
        let far =
            |v: &[f32; 3]| (v[0] - l).powi(2) + (v[1] - lab[1]).powi(2) + (v[2] - lab[2]).powi(2);
        let near = few
            .iter()
            .fold(few[0], |a, b| if far(b) < far(&a) { *b } else { a });
        *color = Oklab {
            l: near[0],
            a: near[1],
            b: near[2],
        }
        .to_linear_srgb()
        .map(|v| v.clamp(0.0, 1.0));
    }
}

/// `image` (8-bit, premultiplied), the part `frame` of its photo, as cells.
///
/// # Errors
///
/// [`EffectError`] for another pixel format.
pub fn pixelated(
    p: &ImagePixelate,
    image: &ImageBuf,
    frame: ArtFrame,
) -> Result<ImageBuf, EffectError> {
    let PixelBuf::Rgba8(bytes) = image.data() else {
        return Err(super::unsupported(image));
    };
    let t = (p.intensity / 100.0).clamp(0.0, 1.0) as f32;
    let (w, h) = (image.width() as usize, image.height() as usize);
    let side = p.size * frame.long();
    // A cell of a pixel or less changes nothing that shows.
    if t <= 0.0 || w == 0 || h == 0 || !side.is_finite() || side <= 1.0 {
        return Ok(image.clone());
    }
    let transfer = Transfer::new();
    let decode: Vec<f32> = transfer.decode.iter().map(|v| *v as f32).collect();
    let encode = encoder(&transfer);
    let linear = |px: &[u8]| {
        let a = f32::from(px[3]) / 255.0;
        let of = |c: u8| decode[usize::from(unpremultiply_u8(c, px[3]))] * a;
        [of(px[0]), of(px[1]), of(px[2]), a]
    };
    let (ox, oy) = frame.origin();
    let at = |x: usize, y: usize| {
        let (u, v) = ((x as f64 + 0.5 + ox) / side, (y as f64 + 0.5 + oy) / side);
        let (cell, middle) = cell_of(p.shape, u, v);
        (cell, (u - middle.0, v - middle.1))
    };
    // The cells there are: their numbers are bounded by the picture.
    let (mut lo, mut hi) = ((i64::MAX, i64::MAX), (i64::MIN, i64::MIN));
    for y in 0..h {
        for x in 0..w {
            let ((i, j), _) = at(x, y);
            lo = (lo.0.min(i), lo.1.min(j));
            hi = (hi.0.max(i), hi.1.max(j));
        }
    }
    let wide = (hi.0 - lo.0 + 1) as usize;
    let index = |(i, j): (i64, i64)| (j - lo.1) as usize * wide + (i - lo.0) as usize;
    let mut sums = vec![[0.0f64; 5]; wide * (hi.1 - lo.1 + 1) as usize];
    for (y, row) in bytes.chunks_exact(w * 4).enumerate() {
        for (x, px) in row.chunks_exact(4).enumerate() {
            let sum = &mut sums[index(at(x, y).0)];
            for (s, v) in sum.iter_mut().zip(linear(px)) {
                *s += f64::from(v);
            }
            sum[4] += 1.0;
        }
    }
    // The colour of each cell, straight, and its opacity.
    let mut cells = vec![[0.0f32; 4]; sums.len()];
    let mut colors: Vec<([f32; 3], (i64, i64))> = Vec::new();
    let mut whose: Vec<usize> = Vec::new();
    for (k, s) in sums.iter().enumerate() {
        if s[4] > 0.0 && s[3] > 0.0 {
            let color = [0, 1, 2].map(|c| (s[c] / s[3]) as f32);
            cells[k][3] = (s[3] / s[4]) as f32;
            colors.push((color, ((k % wide) as i64 + lo.0, (k / wide) as i64 + lo.1)));
            whose.push(k);
        }
    }
    if p.colors >= 2 {
        limited(&mut colors, p);
    }
    for ((color, _), k) in colors.iter().zip(&whose) {
        cells[*k][..3].copy_from_slice(color);
    }
    let under = p.background.map(|c| {
        let c = Color::to_linear_srgb(c);
        [c.r, c.g, c.b, c.a]
    });
    let whole = p.gap <= 0.0 && p.shape != PixelShape::Circle;
    let mut out = vec![0u8; bytes.len()];
    for (y, row) in out.chunks_exact_mut(w * 4).enumerate() {
        for (x, to) in row.chunks_exact_mut(4).enumerate() {
            let (cell, (dx, dy)) = at(x, y);
            let [r, g, b, a] = cells[index(cell)];
            let cover = if whole {
                1.0
            } else {
                (inside(p.shape, dx, dy, p.gap) * side + 0.5).clamp(0.0, 1.0) as f32
            };
            // The cell over what shows between them, premultiplied.
            let mut px = [r * a * cover, g * a * cover, b * a * cover, a * cover];
            if let Some([ur, ug, ub, ua]) = under {
                let rest = a * (1.0 - cover) * ua;
                for (v, u) in px.iter_mut().zip([ur, ug, ub, 1.0]) {
                    *v += u * rest;
                }
            }
            if t < 1.0 {
                let from = linear(&bytes[(y * w + x) * 4..][..4]);
                for (v, f) in px.iter_mut().zip(from) {
                    *v = f + (*v - f) * t;
                }
            }
            let alpha = (px[3].clamp(0.0, 1.0) * 255.0).round() as u8;
            if alpha > 0 {
                for c in 0..3 {
                    to[c] = premultiply_u8(encode(px[c] / px[3]), alpha);
                }
                to[3] = alpha;
            }
        }
    }
    Ok(ImageBuf::new(
        image.width(),
        image.height(),
        PixelBuf::Rgba8(out),
    )?)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use gafira_color::Rgba;

    use super::*;

    fn picture(w: u32, h: u32, of: impl Fn(u32, u32) -> [u8; 4]) -> ImageBuf {
        let data = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .flat_map(|(x, y)| of(x, y))
            .collect();
        ImageBuf::new(w, h, PixelBuf::Rgba8(data)).expect("size")
    }

    fn bytes(image: &ImageBuf) -> &[u8] {
        match image.data() {
            PixelBuf::Rgba8(b) => b,
            _ => panic!("8 bits"),
        }
    }

    fn whole(image: &ImageBuf, p: &ImagePixelate) -> ImageBuf {
        let frame = ArtFrame::whole(image.width(), image.height());
        pixelated(p, image, frame).expect("cells")
    }

    // S159-02: a flat photo stays as it is, whatever the figure.
    #[test]
    fn s159_02_a_flat_photo_does_not_change() {
        let flat = picture(60, 40, |_, _| [200, 90, 30, 255]);
        for shape in [PixelShape::Square, PixelShape::Diamond, PixelShape::Hexagon] {
            let p = ImagePixelate {
                shape,
                size: 0.1,
                ..ImagePixelate::default()
            };
            assert_eq!(bytes(&whole(&flat, &p)), bytes(&flat), "{shape:?}");
        }
    }

    // S159-02: the mean is of light, and what is clear does not darken it.
    #[test]
    fn s159_02_a_cell_is_the_mean_of_the_light() {
        let half = |x: u32, _: u32| if x < 5 { [255; 4] } else { [0, 0, 0, 255] };
        let p = ImagePixelate {
            size: 1.0 / 2.0,
            ..ImagePixelate::default()
        };
        // A cell of 10 px, half white and half black: 188 in sRGB.
        let made = whole(&picture(20, 10, half), &p);
        assert_eq!(&bytes(&made)[..4], &[188, 188, 188, 255]);
        let cut = |x: u32, _: u32| if x < 5 { [255; 4] } else { [0; 4] };
        let made = whole(&picture(20, 10, cut), &p);
        assert_eq!(
            &bytes(&made)[..4],
            &[128, 128, 128, 128],
            "white, half there"
        );
    }

    // S159-03: the cells are of the photo: twice the pixels, the same
    // cells; a part of it, the same ones too.
    #[test]
    fn s159_03_the_cells_are_of_the_photo() {
        let of = |k: u32| {
            move |x: u32, y: u32| {
                let v = ((x / k) * 7 + (y / k) * 13) % 251;
                [v as u8, (250 - v) as u8, 40, 255]
            }
        };
        let small = picture(40, 40, of(1));
        let large = picture(80, 80, of(2));
        for shape in PixelShape::ALL {
            let p = ImagePixelate {
                shape,
                size: 0.2,
                gap: 0.0,
                ..ImagePixelate::default()
            };
            let (a, b) = (whole(&small, &p), whole(&large, &p));
            // In the middle of a cell of 8 and of 16 px.
            for (x, y) in [(4usize, 4usize), (12, 20), (28, 36)] {
                let (i, j) = ((y * 40 + x) * 4, (y * 2 * 80 + x * 2) * 4);
                for c in 0..4 {
                    let (u, v) = (bytes(&a)[i + c], bytes(&b)[j + c]);
                    assert!(u.abs_diff(v) <= 6, "{shape:?} {x} {y}: {u} {v}");
                }
            }
        }
        let p = ImagePixelate {
            size: 0.2,
            ..ImagePixelate::default()
        };
        let part = gafira_doc::ImageCrop {
            x: 0.2,
            y: 0.4,
            w: 0.4,
            h: 0.4,
            ..gafira_doc::ImageCrop::default()
        };
        let cropped = super::super::cropped(&small, &part);
        let frame = ArtFrame::of_part(cropped.width(), cropped.height(), &part);
        let made = pixelated(&p, &cropped, frame).expect("cells");
        let all = super::super::cropped(&whole(&small, &p), &part);
        assert_eq!(bytes(&made), bytes(&all), "the crop falls on whole cells");
    }

    // S159-04: no more colours than asked for, the same every time.
    #[test]
    fn s159_04_the_colours_are_counted() {
        let photo = picture(64, 64, |x, y| [(x * 4) as u8, (y * 4) as u8, 128, 255]);
        for (colors, dither) in [(2, 0.0), (8, 0.0), (16, 1.0), (64, 0.5)] {
            let p = ImagePixelate {
                size: 1.0 / 32.0,
                colors,
                dither,
                ..ImagePixelate::default()
            };
            let made = whole(&photo, &p);
            let seen: BTreeSet<&[u8]> = bytes(&made).chunks_exact(4).collect();
            assert!(seen.len() <= colors as usize, "{colors}: {}", seen.len());
            assert!(seen.len() >= 2);
            assert_eq!(bytes(&made), bytes(&whole(&photo, &p)));
        }
    }

    // Between the cells: clear, or the colour chosen.
    #[test]
    fn s159_02_the_room_between_cells() {
        let photo = picture(40, 40, |_, _| [255; 4]);
        let mut p = ImagePixelate {
            shape: PixelShape::Circle,
            size: 0.25,
            gap: 0.2,
            ..ImagePixelate::default()
        };
        let made = whole(&photo, &p);
        assert_eq!(&bytes(&made)[..4], &[0; 4], "a corner is clear");
        let middle = (5 * 40 + 5) * 4;
        assert_eq!(&bytes(&made)[middle..middle + 4], &[255; 4]);
        p.background = Some(Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0)));
        let made = whole(&photo, &p);
        assert_eq!(&bytes(&made)[..4], &[0, 0, 0, 255]);
        p.intensity = 0.0;
        assert_eq!(bytes(&whole(&photo, &p)), bytes(&photo));
    }
}
