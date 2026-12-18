//! The technical media of spec 138: architectural ink, technical
//! illustration, blueprint, topographic lines and micro stippling. Each one
//! returns the drawing in straight linear RGB.

use gafira_doc::ImageArt;
use rayon::prelude::*;

use super::field::{EPS, Plane, bilateral, gauss, gauss_by, gradient, mix, sat, smooth};
use super::lines::{
    Chain, Pt, Seg, Stroke, Thin, bridge, canny, chains, cover, draw_strokes, length, simplify,
    straight,
};
use super::media::{Photo, Rgb, seeded, share};

/// White paper and black ink, linear.
pub(super) const PAPER: [f32; 3] = [0.955, 0.955, 0.945];
pub(super) const INK: [f32; 3] = [0.012, 0.012, 0.016];

/// An sRGB colour, written `0xRRGGBB`, in linear light.
fn linear(hex: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| {
        // One byte: the cast is exact.
        let v = f32::from(((hex >> shift) & 0xff) as u8) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// `ink` over `paper`, `a` of it (§2: `mix(P, T, a)`).
pub(super) fn paint(paper: [f32; 3], ink: [f32; 3], a: &Plane) -> Rgb {
    [0, 1, 2].map(|c| a.map(|a| mix(paper[c], ink[c], sat(a))))
}

/// The lightness with a gentle edge-preserving smoothing: `Ls` (§2).
pub(super) fn base(photo: &Photo) -> Plane {
    bilateral(&photo.lab, &photo.alpha, photo.px(1.6).max(0.7), 0.06).l
}

/// A family of parallel lines along `angle` degrees, every `spacing`
/// reference pixels and `width` wide, anchored to the photo: their
/// coverage at pixel `(x, y)`. Lines closer than the pixels can show become
/// their mean tone.
fn family(photo: &Photo, x: usize, y: usize, angle: f32, spacing: f32, width: f32) -> f32 {
    ruled(photo, photo.anchor.at(x, y), angle, spacing, width)
}

/// The same lines at the place `(rx, ry)` of the photo, in reference
/// pixels.
fn ruled(photo: &Photo, (rx, ry): (f64, f64), angle: f32, spacing: f32, width: f32) -> f32 {
    let normal = (angle + 90.0).to_radians();
    let along = rx * f64::from(normal.cos()) + ry * f64::from(normal.sin());
    let v = along / f64::from(spacing);
    // Within half a period: the cast loses nothing that counts.
    let off = ((v - v.round()).abs() * f64::from(spacing)) as f32;
    let unit = photo.anchor.unit;
    let (r, gap) = (0.5 * width * unit, spacing * unit);
    let sharp = cover(r, off * unit);
    let mean = sat(2.0 * r / gap);
    mix(mean, sharp, smooth(2.5, 4.0, gap))
}

/// A traced line with what it is worth (§3, item 1).
pub(super) struct Traced {
    pub pts: Vec<Pt>,
    /// Persistence across scales.
    pub p: f32,
    /// Length, normalised.
    pub q: f32,
    /// Strength.
    pub e: f32,
    /// Length in reference pixels.
    pub long: f32,
}

/// How a photo is traced.
pub(super) struct Trace {
    /// The fine and the coarse scale, in reference pixels.
    pub fine: f32,
    pub coarse: f32,
    /// 0 to 1: more and weaker lines.
    pub detail: f32,
    /// 0 to 1: how readily nearly straight lines become straight.
    pub straighten: f32,
}

/// The share of `chain` that a coarse edge runs along, within `reach`
/// pixels and at most about 37° apart.
fn persistence(chain: &Chain, fine: &Thin, coarse: &Thin, reach: isize) -> f32 {
    let w = fine.w;
    let hits = chain
        .px
        .iter()
        .filter(|i| {
            // Pixel positions: the casts are exact.
            let (x, y) = ((*i % w) as isize, (*i / w) as isize);
            let d = fine.dir[**i];
            (-reach..=reach).any(|dy| {
                (-reach..=reach).any(|dx| {
                    coarse.is_on(x + dx, y + dy) && {
                        let e = coarse.dir[(y + dy) as usize * w + (x + dx) as usize];
                        (d[0] * e[0] + d[1] * e[1]).abs() >= 0.8
                    }
                })
            })
        })
        .count();
    hits as f32 / chain.px.len().max(1) as f32
}

/// The lines of `ls` (§2.1 and §3, item 1).
pub(super) fn trace(photo: &Photo, ls: &Plane, how: &Trace) -> Vec<Traced> {
    let unit = photo.anchor.unit;
    let rank = mix(0.86, 0.6, how.detail);
    let floor = mix(0.03, 0.012, how.detail);
    let fine = canny(ls, &photo.alpha, photo.px(how.fine), unit, rank, floor);
    let coarse = canny(
        ls,
        &photo.alpha,
        photo.px(how.coarse),
        unit,
        0.8,
        0.6 * floor,
    );
    let found = bridge(chains(&fine), &fine, photo.px(4.0).max(3.0), 0.5 * fine.low);
    let reach = photo.px(2.0).round().max(1.0) as isize;
    let w = fine.w;
    let tolerance = photo.px(0.5).clamp(0.35, 0.75);
    let rms = (0.65 * unit).max(0.5) * mix(0.5, 2.0, how.straighten);
    let most = (1.4 * unit).max(0.9) * mix(0.5, 2.0, how.straighten);
    found
        .into_iter()
        .map(|chain| {
            let pts = chain.points(w);
            let long = (length(&pts) + 1.0) / unit;
            let mut mags: Vec<f32> = chain.px.iter().map(|i| fine.mag[*i]).collect();
            let mid = mags.len() / 2;
            let (_, median, _) = mags.select_nth_unstable_by(mid, f32::total_cmp);
            let e = smooth(fine.low, fine.high, *median);
            let p = persistence(&chain, &fine, &coarse, reach);
            let pts = match straight(&pts, 18.0 * unit, rms, most) {
                Some(line) if !chain.closed => line.to_vec(),
                _ => simplify(&pts, chain.closed, tolerance),
            };
            Traced {
                pts,
                p,
                q: smooth(8.0, 80.0, long),
                e,
                long,
            }
        })
        .collect()
}

/// A line width in reference pixels as a radius in pixels, never so thin
/// that a small preview loses it.
pub(super) fn radius(photo: &Photo, width: f32) -> f32 {
    (0.5 * photo.px(width)).max(0.3)
}

/// How the contours of a building are drawn.
struct Drawn {
    /// 0 to 1: more and shorter lines.
    detail: f32,
    /// The widths of a structural and of a lesser line, in reference pixels.
    heavy: f32,
    light: f32,
    /// How far a straight line runs past its ends, as a hand does at the
    /// corners; in reference pixels.
    past: f32,
}

/// The lightness with the texture of leaves, stone and grass smoothed
/// away, so that what is traced is the building and not its surfaces.
fn calm(photo: &Photo) -> Plane {
    bilateral(&photo.lab, &photo.alpha, photo.px(3.0).max(0.8), 0.09).l
}

/// The contours of architectural ink and blueprints (§3, items 1 and 2):
/// few, long and mostly straight, the structural ones heavier. Their
/// coverage.
fn drawn_lines(photo: &Photo, ls: &Plane, how: &Drawn) -> Plane {
    let traced = trace(
        photo,
        ls,
        &Trace {
            fine: 1.1,
            coarse: 2.6,
            detail: how.detail,
            straighten: 0.9,
        },
    );
    let shortest = mix(36.0, 11.0, how.detail);
    let least = mix(0.42, 0.2, how.detail);
    let past = photo.px(how.past);
    let kept: Vec<(Vec<Pt>, f32, f32)> = traced
        .iter()
        .filter_map(|t| {
            let worth = 0.5 * t.p + 0.3 * t.q + 0.2 * t.e;
            // A line that is not straight has to be long to be kept: the
            // short crooked ones are leaves and stones.
            let needed = if t.pts.len() == 2 { 1.0 } else { 2.2 };
            if t.long < needed * shortest || worth < least {
                return None;
            }
            let structural = t.p >= 0.5 && t.long >= 40.0;
            let width = if structural {
                how.heavy
            } else {
                mix(0.75, 1.0, smooth(least, 0.8, worth)) * how.light
            };
            let pts = match t.pts.as_slice() {
                [a, b] if past > 0.0 => {
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let len = dx.hypot(dy).max(EPS);
                    let (ux, uy) = (past * dx / len, past * dy / len);
                    vec![(a.0 - ux, a.1 - uy), (b.0 + ux, b.1 + uy)]
                }
                _ => t.pts.clone(),
            };
            Some((pts, width, t.long))
        })
        .collect();
    // A short line belongs to the drawing when long ones run near it, as a
    // window does in a wall; alone among other short ones it is a leaf or
    // a stone, and a pen leaves it out. What is near is line length per
    // area, in reference pixels.
    let (w, h) = (photo.w(), photo.h());
    let unit = photo.anchor.unit;
    let thin = (0.5 * unit).max(0.5);
    let short = 3.0 * shortest;
    let long: Vec<Stroke> = kept
        .iter()
        .filter(|(_, _, long)| *long >= short)
        .map(|(pts, _, _)| Stroke::line(pts, thin, 1.0))
        .collect();
    let near = gauss(&draw_strokes(w, h, &long), photo.px(18.0).max(2.0));
    let enough = mix(0.014, 0.003, how.detail);
    let strokes: Vec<Stroke> = kept
        .iter()
        .filter(|(pts, _, long)| {
            if *long >= short {
                return true;
            }
            let sum: f32 = pts
                .iter()
                .map(|p| {
                    // Inside the picture after the clamp.
                    let x = (p.0.round().max(0.0) as usize).min(w - 1);
                    let y = (p.1.round().max(0.0) as usize).min(h - 1);
                    near.v[y * w + x]
                })
                .sum();
            unit * sum / pts.len().max(1) as f32 / (2.0 * thin) >= enough
        })
        .map(|(pts, width, _)| Stroke::line(pts, radius(photo, *width), 1.0))
        .collect();
    draw_strokes(w, h, &strokes)
}

/// Shadows hatched with a pen.
struct Hatching<'a> {
    /// The tone to hatch: the smoothed lightness.
    masses: &'a Plane,
    /// The contours, which the hatching leaves room for and joins.
    lines: &'a Plane,
    /// How much of it: 1 is the plain amount.
    amount: f32,
    /// The distance between lines, in reference pixels.
    gap: f32,
    /// The widest a line gets, as a share of the gap.
    thick: f32,
    /// How much a shadow counts by standing out from its surroundings
    /// instead of by its own darkness: with 1 a photo dark all over is not
    /// hatched all over.
    local: f32,
    /// Each family of lines: its angle in degrees and the darkness at
    /// which it starts and is full.
    families: &'a [(f32, f32, f32)],
    /// The darkness at which the ink starts to fill in and is solid.
    fill: (f32, f32),
    /// The first of three noise seeds.
    salt: u64,
}

/// The ink of `how`: lines ruled by hand, so that they waver a little and
/// break at uneven ends; they thicken as the shadow deepens, further
/// families cross it, and the deepest is filled in.
fn hatched(photo: &Photo, art: &ImageArt, how: &Hatching) -> Plane {
    let (w, h) = (photo.w(), photo.h());
    let waver = [
        photo.noise(seeded(art, how.salt), &[46.0, 17.0]),
        photo.noise(seeded(art, how.salt + 1), &[46.0, 17.0]),
    ];
    let ends = photo.noise(seeded(art, how.salt + 2), &[14.0, 5.0]);
    let clear = gauss(how.lines, photo.px(0.8).max(0.5)).map(|c| 1.0 - sat(1.5 * c));
    // Never closer than the pixels can show apart.
    let gap = how.gap.max(4.5 / photo.anchor.unit);
    let around = if how.local > 0.0 {
        gauss_by(how.masses, &photo.alpha, photo.px(70.0).max(2.0))
    } else {
        Plane::from_fn(w, h, |_, _| 1.0)
    };
    Plane::from_fn(w, h, |x, y| {
        let i = y * w + x;
        let d = 1.0 - how.masses.v[i] - how.local * (0.58 - around.v[i]).max(0.0);
        let (rx, ry) = photo.anchor.at(x, y);
        let at = (
            rx + f64::from(3.0 * (waver[0].v[i] - 0.5)),
            ry + f64::from(3.0 * (waver[1].v[i] - 0.5)),
        );
        let jag = 0.22 * (ends.v[i] - 0.5);
        let open = how.families.iter().fold(1.0, |open, (angle, from, to)| {
            let t = sat(how.amount * smooth(*from, *to, d + jag));
            if t <= 0.0 {
                return open;
            }
            let width = (how.thick * t * gap).max(0.9);
            open * (1.0 - ruled(photo, at, *angle, gap, width) * smooth(0.0, 0.12, t))
        });
        let hatch = (1.0 - open) * clear.v[i].max(0.35);
        let filled = if how.amount > 0.0 {
            smooth(how.fill.0, how.fill.1, d + 0.5 * jag)
        } else {
            0.0
        };
        1.0 - (1.0 - how.lines.v[i]) * (1.0 - hatch) * (1.0 - filled)
    })
}

/// The contours of a pencil drawing: thin traced lines, the lasting ones
/// pressed harder. The thresholds are fixed, not ranked on the picture, so
/// a crop has the lines of the whole photo.
pub(super) fn pencil_lines(photo: &Photo, ls: &Plane, weight: f32) -> Plane {
    let unit = photo.anchor.unit;
    let floor = 0.022;
    let fine = canny(ls, &photo.alpha, photo.px(0.9), unit, 0.0, floor);
    let coarse = canny(ls, &photo.alpha, photo.px(2.2), unit, 0.0, 0.6 * floor);
    let reach = photo.px(2.0).round().max(1.0) as isize;
    let tolerance = photo.px(0.5).clamp(0.35, 0.75);
    let w = fine.w;
    let strokes: Vec<Stroke> = chains(&fine)
        .into_iter()
        .filter_map(|chain| {
            let pts = chain.points(w);
            let long = (length(&pts) + 1.0) / unit;
            if long < 12.0 {
                return None;
            }
            let strength =
                chain.px.iter().map(|i| fine.mag[*i]).sum::<f32>() / chain.px.len().max(1) as f32;
            let p = persistence(&chain, &fine, &coarse, reach);
            let worth = 0.5 * p
                + 0.25 * smooth(8.0, 80.0, long)
                + 0.25 * smooth(floor, 4.0 * floor, strength);
            if worth < 0.42 {
                return None;
            }
            let pts = simplify(&pts, chain.closed, tolerance);
            let width = mix(0.55, 1.5, smooth(0.42, 0.9, worth)) * weight;
            let press = mix(0.45, 1.0, smooth(0.42, 0.85, worth));
            Some(Stroke::line(&pts, radius(photo, width), press))
        })
        .collect();
    draw_strokes(photo.w(), photo.h(), &strokes)
}

/// Architectural ink (§3), as a pen sketch of a building: few firm
/// lines that run past the corners, shadows in upright hatching crossed by
/// a slanted one, the openings and the deepest shade in solid black, and
/// the paper left white.
pub(super) fn architectural_ink(photo: &Photo, art: &ImageArt) -> Rgb {
    let weight = 0.5 + share(art.primary);
    let ls = calm(photo);
    let lines = drawn_lines(
        photo,
        &ls,
        &Drawn {
            detail: share(art.secondary),
            heavy: 2.0 * weight,
            light: 1.1 * weight,
            past: 3.0,
        },
    );
    let masses = gauss_by(&ls, &photo.alpha, photo.px(2.5).max(0.7));
    let ink = hatched(
        photo,
        art,
        &Hatching {
            masses: &masses,
            lines: &lines,
            amount: 2.4 * share(art.grain),
            gap: 6.0,
            thick: 0.34,
            local: 0.85,
            families: &[(90.0, 0.52, 0.8), (32.0, 0.68, 0.9)],
            fill: (0.8, 0.9),
            salt: 31,
        },
    );
    paint(PAPER, INK, &ink)
}

/// Technical illustration (§4), as drawn with a fine black pen: firm
/// contours, the structural ones heavier, shadows hatched along the form
/// and crossed where they deepen, the deepest filled in, and the paper left
/// clean in the lights.
pub(super) fn illustration(photo: &Photo, art: &ImageArt) -> Rgb {
    let precision = share(art.primary);
    let detail = share(art.secondary);
    let weight = share(art.grain);
    let (w, h) = (photo.w(), photo.h());
    let ls = base(photo);
    let traced = trace(
        photo,
        &ls,
        &Trace {
            fine: 0.8,
            coarse: 1.4,
            detail,
            straighten: precision,
        },
    );
    let shortest = mix(9.0, 4.0, detail);
    let strokes: Vec<Stroke> = traced
        .iter()
        .filter(|t| t.long >= 3.0 && (t.long >= shortest || t.e >= 0.5))
        .map(|t| {
            let structural = t.p >= 0.5 && t.long >= 30.0;
            let width = if structural {
                mix(1.3, 2.6, weight)
            } else {
                mix(0.6, 1.4, weight)
            };
            Stroke::line(&t.pts, radius(photo, width), 1.0)
        })
        .collect();
    let lines = draw_strokes(w, h, &strokes);
    let masses = gauss_by(&ls, &photo.alpha, photo.px(2.0).max(0.7));
    let ink = hatched(
        photo,
        art,
        &Hatching {
            masses: &masses,
            lines: &lines,
            amount: mix(0.6, 1.3, detail),
            gap: 6.0,
            thick: 0.62,
            local: 0.0,
            families: &[(38.0, 0.34, 0.86), (128.0, 0.55, 0.92), (83.0, 0.72, 0.96)],
            fill: (0.87, 0.95),
            salt: 21,
        },
    );
    paint(PAPER, INK, &ink)
}

/// The palettes of a blueprint, by number: the sheet, the lines and the
/// grid.
const SHEETS: [[u32; 3]; 7] = [
    // Classic blue.
    [0x123463, 0xEDF7FF, 0x77A6CA],
    // Black on white.
    [0xFFFFFF, 0x151515, 0x687686],
    // Navy.
    [0x0A1B3A, 0xE6F1FF, 0x4F74A6],
    // Black sheet.
    [0x121416, 0xF2F4F5, 0x5C666E],
    // Green.
    [0x0E3B33, 0xE8F6EE, 0x5FA08C],
    // Sepia print.
    [0xEFE3CB, 0x4A2E18, 0xB89A72],
    // Blue line on white.
    [0xF3F5FA, 0x23408F, 0x9FB0D8],
];

/// Blueprint (§5): the contours of a building in even drafted lines, the
/// structural ones heavier, over a grid anchored to the photo.
pub(super) fn blueprint(photo: &Photo, art: &ImageArt) -> Rgb {
    let grid = 0.3 * share(art.primary);
    let weight = 0.5 + share(art.secondary);
    let sheet = SHEETS[(art.palette as usize).min(SHEETS.len() - 1)];
    let (paper, ink, rule) = (linear(sheet[0]), linear(sheet[1]), linear(sheet[2]));
    let ls = calm(photo);
    let lines = drawn_lines(
        photo,
        &ls,
        &Drawn {
            detail: 0.5,
            heavy: 1.7 * weight,
            light: 0.9 * weight,
            past: 0.0,
        },
    );
    let ruled = Plane::from_fn(photo.w(), photo.h(), |x, y| {
        if grid <= 0.0 {
            return 0.0;
        }
        let minor = family(photo, x, y, 0.0, 40.0, 0.8).max(family(photo, x, y, 90.0, 40.0, 0.8));
        let major = family(photo, x, y, 0.0, 160.0, 1.6).max(family(photo, x, y, 90.0, 160.0, 1.6));
        grid * (0.6 * minor).max(major)
    });
    [0, 1, 2].map(|c| {
        lines.zip(&ruled, |a, g| {
            let under = mix(paper[c], rule[c], g * (1.0 - 0.65 * a));
            mix(under, ink[c], a)
        })
    })
}

/// The segments of a marching-squares cell with corners `h00` (top left),
/// `h10`, `h01` and `h11` at level `t`, as pairs of edges: 0 top, 1 right,
/// 2 bottom, 3 left. A value equal to the level counts as above it; a
/// saddle is resolved by the bilinear interpolant (§6, item 3).
fn cell_edges(h00: f32, h10: f32, h01: f32, h11: f32, t: f32) -> ([(u8, u8); 2], usize) {
    let up = |v: f32| v >= t;
    let crossed = [
        up(h00) != up(h10),
        up(h10) != up(h11),
        up(h01) != up(h11),
        up(h00) != up(h01),
    ];
    let edges: Vec<u8> = (0..4).filter(|e| crossed[*e as usize]).collect();
    match edges.len() {
        2 => ([(edges[0], edges[1]), (0, 0)], 1),
        4 => {
            let (a, b, c, d) = (h00 - t, h10 - t, h01 - t, h11 - t);
            if a * d - b * c >= 0.0 {
                // The corners 00 and 11 are joined: cut off 10 and 01.
                ([(0, 1), (3, 2)], 2)
            } else {
                // The corners 10 and 01 are joined: cut off 00 and 11.
                ([(0, 3), (1, 2)], 2)
            }
        }
        _ => ([(0, 0); 2], 0),
    }
}

/// Topographic lines (§6): the lights and shadows as contour lines.
pub(super) fn topographic(photo: &Photo, art: &ImageArt) -> Rgb {
    let levels = mix(6.0, 26.0, share(art.primary)).round() as usize;
    let relief = 0.6 * share(art.secondary);
    let weight = share(art.grain);
    let (w, h) = (photo.w(), photo.h());
    let mass = bilateral(&photo.lab, &photo.alpha, photo.px(3.0).max(0.8), 0.08).l;
    let d = mass.map(|l| 1.0 - l);
    let wide = gauss_by(&d, &photo.alpha, photo.px(12.0));
    let height = gauss(
        &d.zip(&wide, |d, wd| sat(d + relief * (d - wd))),
        photo.px(1.5).max(0.5),
    );
    let (gx, gy) = gradient(&height, 1.0);
    let unit = photo.anchor.unit;
    let step = 2.0_f32.max(1.0 / unit);
    let cell = f64::from(step * unit);
    let origin = photo.anchor.origin;
    // Grid lines on the photo, from just before the picture to just after.
    let first = |o: f64| ((o - 1.0) / cell).floor() as i64;
    let last = |o: f64, n: usize| ((o + n as f64 + 1.0) / cell).ceil() as i64;
    let (i0, i1) = (first(origin.0), last(origin.0, w));
    let (j0, j1) = (first(origin.1), last(origin.1, h));
    let to_px = |k: i64, o: f64| (k as f64 * cell - o - 0.5) as f32;
    let k = levels as f32;
    let found: Vec<(usize, Seg)> = (j0..j1)
        .into_par_iter()
        .flat_map_iter(|j| {
            let mut row = Vec::new();
            let (ya, yb) = (to_px(j, origin.1), to_px(j + 1, origin.1));
            for i in i0..i1 {
                let (xa, xb) = (to_px(i, origin.0), to_px(i + 1, origin.0));
                let v = [
                    height.sample(xa, ya),
                    height.sample(xb, ya),
                    height.sample(xa, yb),
                    height.sample(xb, yb),
                ];
                let lo = v.iter().copied().fold(f32::MAX, f32::min);
                let hi = v.iter().copied().fold(f32::MIN, f32::max);
                let from = ((lo * k - 0.5).floor() + 1.0).max(0.0) as usize;
                let to = ((hi * k - 0.5).floor()).min(k - 1.0);
                if to < 0.0 {
                    continue;
                }
                for level in from..=to as usize {
                    let t = (level as f32 + 0.5) / k;
                    let at = |e: u8| {
                        let (p, q, a, b) = match e {
                            0 => ((xa, ya), (xb, ya), v[0], v[1]),
                            1 => ((xb, ya), (xb, yb), v[1], v[3]),
                            2 => ((xa, yb), (xb, yb), v[2], v[3]),
                            _ => ((xa, ya), (xa, yb), v[0], v[2]),
                        };
                        let s = sat((t - a) / (b - a).abs().max(EPS) * (b - a).signum());
                        (mix(p.0, q.0, s), mix(p.1, q.1, s))
                    };
                    let (pairs, n) = cell_edges(v[0], v[1], v[2], v[3], t);
                    for (e, f) in pairs.into_iter().take(n) {
                        let (a, b) = (at(e), at(f));
                        if (a.0 - b.0).abs() + (a.1 - b.1).abs() > EPS {
                            row.push((level, Seg { a, b, alpha: 1.0 }));
                        }
                    }
                }
            }
            row
        })
        .collect();
    let mut strokes: Vec<Stroke> = (0..levels)
        .map(|level| {
            let main = level % 5 == 4;
            let width = if main {
                mix(1.0, 2.0, weight)
            } else {
                mix(0.45, 1.2, weight)
            };
            Stroke {
                segs: Vec::new(),
                r: radius(photo, width),
            }
        })
        .collect();
    for (level, mut seg) in found {
        if level % 5 != 4 {
            // Thin the secondary lines where they crowd (§6, item 4).
            let mid = (0.5 * (seg.a.0 + seg.b.0), 0.5 * (seg.a.1 + seg.b.1));
            let slope = gx.sample(mid.0, mid.1).hypot(gy.sample(mid.0, mid.1));
            let apart = (1.0 / k) / slope.max(EPS);
            seg.alpha = smooth(0.5, 1.5, apart);
        }
        strokes[level].segs.push(seg);
    }
    let ink = draw_strokes(w, h, &strokes);
    paint(PAPER, INK, &ink)
}

/// A hash of a cell of the photo to `0..1`.
pub(super) fn hash(seed: u64, i: i64, j: i64, salt: u64) -> f32 {
    // SplitMix64 over the cell and the salt.
    let mut z = seed
        ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    // The top 24 bits: exact in `f32`.
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// The rounds of local selection that thin the candidates.
const ROUNDS: i64 = 4;

/// A candidate dot: where it is in reference pixels, its priority, and the
/// threshold that decides whether a tone takes it.
#[derive(Clone, Copy)]
struct Candidate {
    at: (f64, f64),
    rank: f32,
    take: f32,
}

/// Dots at least `apart` reference pixels from each other over the cells
/// `i0..i1` × `j0..j1` of `cell` reference pixels: one candidate per cell,
/// thinned by rounds in which a candidate is kept when no kept one is
/// within reach and it outranks every candidate still open within reach.
/// Each round only looks one reach away, so a dot depends only on the
/// cells near it: a crop has the same dots as the whole photo.
fn catalogue(
    seed: u64,
    apart: f64,
    cell: f64,
    (i0, i1): (i64, i64),
    (j0, j1): (i64, i64),
) -> Vec<Candidate> {
    let cols = (i1 - i0).max(0) as usize;
    let rows = (j1 - j0).max(0) as usize;
    let all: Vec<Candidate> = (0..rows * cols)
        .into_par_iter()
        .map(|k| {
            let (i, j) = (i0 + (k % cols) as i64, j0 + (k / cols) as i64);
            Candidate {
                at: (
                    (i as f64 + f64::from(hash(seed, i, j, 1))) * cell,
                    (j as f64 + f64::from(hash(seed, i, j, 2))) * cell,
                ),
                rank: hash(seed, i, j, 3),
                take: hash(seed, i, j, 4),
            }
        })
        .collect();
    // 0 open, 1 kept, 2 out.
    let mut state = vec![0_u8; all.len()];
    let near = 2_isize;
    let apart2 = apart * apart;
    let close = |a: &Candidate, b: &Candidate| {
        let (dx, dy) = (a.at.0 - b.at.0, a.at.1 - b.at.1);
        dx * dx + dy * dy < apart2
    };
    let around = |k: usize, f: &mut dyn FnMut(usize) -> bool| {
        let (c, r) = ((k % cols) as isize, (k / cols) as isize);
        for dr in -near..=near {
            for dc in -near..=near {
                let (nc, nr) = (c + dc, r + dr);
                if (dc, dr) == (0, 0)
                    || nc < 0
                    || nr < 0
                    || nc as usize >= cols
                    || nr as usize >= rows
                {
                    continue;
                }
                if !f(nr as usize * cols + nc as usize) {
                    return;
                }
            }
        }
    };
    for _ in 0..ROUNDS {
        let before = state.clone();
        state.par_iter_mut().enumerate().for_each(|(k, s)| {
            if before[k] != 0 {
                return;
            }
            let me = &all[k];
            let mut blocked = false;
            let mut best = true;
            around(k, &mut |n| {
                if before[n] == 2 || !close(me, &all[n]) {
                    return true;
                }
                if before[n] == 1 {
                    blocked = true;
                    return false;
                }
                if (all[n].rank, n) > (me.rank, k) {
                    best = false;
                }
                true
            });
            *s = if blocked {
                2
            } else if best {
                1
            } else {
                0
            };
        });
    }
    all.into_iter()
        .zip(state)
        .filter(|(_, s)| *s == 1)
        .map(|(c, _)| c)
        .collect()
}

/// Micro stippling (§7): dots of one size whose number follows the shadows,
/// with an optional fine outline.
pub(super) fn stipple(photo: &Photo, art: &ImageArt) -> Rgb {
    let size = share(art.primary);
    let density = share(art.secondary);
    let outline = share(art.grain);
    let (w, h) = (photo.w(), photo.h());
    let unit = photo.anchor.unit;
    let r = mix(0.45, 1.25, size);
    let apart = f64::from(2.0 * r + 0.1);
    let cell = 0.7 * apart;
    let seed = seeded(art, 17);
    let ls = base(photo);
    let dark = ls.map(|l| smooth(0.05, 0.93, 1.0 - l).powf(1.1));
    let edges = if outline > 0.0 {
        let traced = trace(
            photo,
            &ls,
            &Trace {
                fine: 0.9,
                coarse: 2.2,
                detail: 0.4,
                straighten: 0.3,
            },
        );
        let strokes: Vec<Stroke> = traced
            .iter()
            .filter(|t| t.long >= 12.0 && t.p >= 0.3)
            .map(|t| Stroke::line(&t.pts, radius(photo, 0.7), outline))
            .collect();
        draw_strokes(w, h, &strokes)
    } else {
        Plane::from_fn(w, h, |_, _| 0.0)
    };
    let fewer = gauss(&edges, photo.px(1.5).max(0.6));
    let most = 0.42 * mix(0.4, 1.6, density);
    // The density of the catalogue, measured once on a patch of the photo
    // far from its sides, so it is the same for any crop.
    let patch = (30.0 * apart / cell).ceil() as i64;
    let inner = (patch / 6, patch - patch / 6);
    let sample = catalogue(seed, apart, cell, (0, patch), (0, patch));
    let lo = inner.0 as f64 * cell;
    let hi = inner.1 as f64 * cell;
    let counted = sample
        .iter()
        .filter(|c| (lo..hi).contains(&c.at.0) && (lo..hi).contains(&c.at.1))
        .count();
    let per_area = counted as f64 / ((hi - lo) * (hi - lo));
    let area = std::f64::consts::PI * f64::from(r * r);
    // The cells over the picture, with room for the rounds around it.
    let origin = photo.anchor.origin;
    let u = f64::from(unit);
    let pad = (ROUNDS + 2) as f64 * apart;
    let span = |o: f64, n: usize| {
        (
            ((o / u - pad) / cell).floor() as i64,
            (((o + n as f64) / u + pad) / cell).ceil() as i64,
        )
    };
    let dots: Vec<Pt> = catalogue(seed, apart, cell, span(origin.0, w), span(origin.1, h))
        .into_par_iter()
        .filter_map(|c| {
            let x = (c.at.0 * u - origin.0 - 0.5) as f32;
            let y = (c.at.1 * u - origin.1 - 0.5) as f32;
            let reach = r * unit + 1.0;
            if x < -reach || y < -reach || x > w as f32 + reach || y > h as f32 + reach {
                return None;
            }
            let (cx, cy) = (x.clamp(0.0, w as f32 - 1.0), y.clamp(0.0, h as f32 - 1.0));
            if photo.alpha.nearest(cx, cy) < 0.02 {
                return None;
            }
            let want = most * dark.sample(cx, cy) * (1.0 - 0.4 * sat(2.0 * fewer.sample(cx, cy)));
            let rate = f64::from(want) / area / per_area.max(1e-9);
            (f64::from(c.take) < rate.min(1.0)).then_some((x, y))
        })
        .collect();
    let spots = draw_dots(w, h, &dots, r * unit);
    let ink = spots.zip(&edges, |a, b| 1.0 - (1.0 - a) * (1.0 - b));
    paint(PAPER, INK, &ink)
}

/// The coverage of dots of radius `r` pixels centred on `dots`: a dot
/// smaller than a pixel keeps its area, spread over the pixels around it;
/// a larger one is sampled 4 × 4 per pixel.
fn draw_dots(w: usize, h: usize, dots: &[Pt], r: f32) -> Plane {
    let mut v = vec![0.0_f32; w * h];
    if w == 0 || h == 0 {
        return Plane { w, h, v };
    }
    let mut sorted = dots.to_vec();
    sorted.sort_by(|a, b| a.1.total_cmp(&b.1));
    let reach = r + 1.0;
    const BAND: usize = 32;
    v.par_chunks_mut(BAND * w)
        .enumerate()
        .for_each(|(band, rows)| {
            let top = (band * BAND) as f32;
            let bottom = top + (rows.len() / w) as f32;
            let from = sorted.partition_point(|p| p.1 < top - reach);
            let mut add = |x: isize, y: isize, a: f32| {
                if x >= 0 && (x as usize) < w && y as f32 >= top && (y as f32) < bottom && y >= 0 {
                    let slot = &mut rows[(y as usize - band * BAND) * w + x as usize];
                    *slot = (*slot + a).min(1.0);
                }
            };
            for p in sorted[from..].iter().take_while(|p| p.1 < bottom + reach) {
                if r < 0.7 {
                    let area = std::f32::consts::PI * r * r;
                    let (fx, fy) = (p.0.floor(), p.1.floor());
                    let (tx, ty) = (p.0 - fx, p.1 - fy);
                    let (x, y) = (fx as isize, fy as isize);
                    add(x, y, area * (1.0 - tx) * (1.0 - ty));
                    add(x + 1, y, area * tx * (1.0 - ty));
                    add(x, y + 1, area * (1.0 - tx) * ty);
                    add(x + 1, y + 1, area * tx * ty);
                    continue;
                }
                let (x0, x1) = (
                    (p.0 - reach).floor() as isize,
                    (p.0 + reach).ceil() as isize,
                );
                let (y0, y1) = (
                    (p.1 - reach).floor() as isize,
                    (p.1 + reach).ceil() as isize,
                );
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let mut inside = 0;
                        for sy in 0..4 {
                            for sx in 0..4 {
                                let qx = x as f32 - 0.5 + (sx as f32 + 0.5) / 4.0 - p.0;
                                let qy = y as f32 - 0.5 + (sy as f32 + 0.5) / 4.0 - p.1;
                                if qx * qx + qy * qy <= r * r {
                                    inside += 1;
                                }
                            }
                        }
                        if inside > 0 {
                            add(x, y, inside as f32 / 16.0);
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

    // S138-06: a saddle is split by the sign of `a·d − b·c`.
    #[test]
    fn s138_06_saddles() {
        // 00 and 11 high, the centre high: they are joined.
        assert_eq!(cell_edges(1.0, 0.0, 0.0, 1.0, 0.4), ([(0, 1), (3, 2)], 2));
        // 00 and 11 high, the centre low: 10 and 01 are joined.
        assert_eq!(cell_edges(0.6, 0.0, 0.0, 0.6, 0.5), ([(0, 3), (1, 2)], 2));
        assert_eq!(cell_edges(0.5, 0.5, 0.5, 0.5, 0.5).1, 0);
        assert_eq!(cell_edges(0.0, 1.0, 0.0, 1.0, 0.5), ([(0, 2), (0, 0)], 1));
    }

    // S138-07: dots keep their distance and come out the same each time.
    #[test]
    fn s138_07_catalogue() {
        let dots = catalogue(5, 2.0, 1.4, (0, 60), (0, 60));
        assert!(dots.len() > 200, "{}", dots.len());
        for (i, a) in dots.iter().enumerate() {
            for b in &dots[i + 1..] {
                let d = (a.at.0 - b.at.0).hypot(a.at.1 - b.at.1);
                assert!(d >= 2.0, "{d}");
            }
        }
        let again = catalogue(5, 2.0, 1.4, (0, 60), (0, 60));
        assert_eq!(dots.len(), again.len());
        // A part of the field has the dots of the whole far from its sides.
        let part = catalogue(5, 2.0, 1.4, (15, 45), (15, 45));
        let far = 15.0 * 1.4 + 12.0..45.0 * 1.4 - 12.0;
        let inside = |c: &&Candidate| far.contains(&c.at.0) && far.contains(&c.at.1);
        let a: Vec<_> = dots.iter().filter(inside).map(|c| c.at).collect();
        let b: Vec<_> = part.iter().filter(inside).map(|c| c.at).collect();
        assert!(a.len() > 20, "{}", a.len());
        assert_eq!(a, b);
    }
}
