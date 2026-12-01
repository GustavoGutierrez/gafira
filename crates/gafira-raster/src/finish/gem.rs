//! «Gema»: any silhouette cut as a polished stone of its own colour.
//!
//! The facets come from two things every shape has: how deep a pixel lies
//! inside it (its distance to the edge, as a share of the deepest point),
//! which gives the rings of the cut, and the direction from its middle,
//! which gives the facets around each ring. A round shape comes out as a
//! round brilliant; a heart, a star or a drop keep their outline in every
//! ring. Each facet is flat: one tilt, one light, a little luck in how much
//! it shines, so the stone glitters without any texture.
//!
//! The same function draws the relief of an element and the stamps of the
//! gem brush, which are drawn once and kept.

use super::sdf::signed_distance;

/// How a gem is cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GemCut {
    /// A brilliant: a table in the middle, a ring of star facets around it,
    /// the main facets and the small ones along the edge.
    Brilliant,
    /// A step cut, as an emerald: bands that follow the outline down to a
    /// flat table.
    Step,
}

/// The borders of a brilliant from its middle (0) to its edge (1): the
/// table, the star facets and the main facets. The rest is the edge.
const TABLE: f32 = 0.42;
const STAR: f32 = 0.6;
const MAIN: f32 = 0.86;
/// The bands of a step cut from the edge in, and where the heart seen
/// through its table starts.
const STEP: [f32; 3] = [0.14, 0.30, 0.48];
const STEP_HEART: f32 = 0.74;

/// A hash of a facet to `0..1`, the same on every machine.
fn luck(ring: u32, facet: u32, seed: u64) -> f32 {
    let mut x =
        seed ^ (u64::from(ring) << 32 | u64::from(facet)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// The layer of `rgba` (premultiplied linear, `w` × `h`, coverage `mask`)
/// cut as a gem: each pixel keeps its own colour, made lighter or deeper by
/// the facet it falls on. `azimuth_deg` is where the light comes from
/// (clockwise from the right) and `strength` (0–1) how much the facets
/// differ.
#[must_use]
pub fn cut(
    rgba: &[f32],
    mask: &[f32],
    (w, h): (usize, usize),
    cut: GemCut,
    (azimuth_deg, strength): (f64, f32),
    seed: u64,
) -> Vec<f32> {
    let len = w * h;
    let mut out = rgba.to_vec();
    if len == 0 || mask.len() != len || rgba.len() != len * 4 {
        return out;
    }
    let d = signed_distance(mask, w, h);
    let deepest = d.iter().copied().fold(0.0f32, f32::max);
    if deepest <= 0.5 {
        return out;
    }
    // The middle of the stone: where its coverage balances.
    let (mut sx, mut sy, mut sm) = (0.0f64, 0.0f64, 0.0f64);
    for y in 0..h {
        for x in 0..w {
            let m = f64::from(mask[y * w + x]);
            sx += m * (x as f64 + 0.5);
            sy += m * (y as f64 + 0.5);
            sm += m;
        }
    }
    if sm <= 0.0 {
        return out;
    }
    let (cx, cy) = ((sx / sm) as f32, (sy / sm) as f32);
    // The direction to the light: where its azimuth points, above the page
    // (225° is the upper left, as in every finish).
    let (ls, lc) = (azimuth_deg as f32).to_radians().sin_cos();
    let light = normalize([lc * 0.62, ls * 0.62, 0.78]);
    let strength = strength.clamp(0.0, 1.0);
    let at = |x: i64, y: i64| -> f32 {
        let x = x.clamp(0, w as i64 - 1) as usize;
        let y = y.clamp(0, h as i64 - 1) as usize;
        d[y * w + x]
    };
    let tau = std::f32::consts::TAU;
    // The depth between pixel middles.
    let depth = |fx: f32, fy: f32| -> f32 {
        let (gx, gy) = (fx - 0.5, fy - 0.5);
        let (x0, y0) = (gx.floor(), gy.floor());
        let (tx, ty) = (gx - x0, gy - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let top = at(x0, y0) * (1.0 - tx) + at(x0 + 1, y0) * tx;
        let low = at(x0, y0 + 1) * (1.0 - tx) + at(x0 + 1, y0 + 1) * tx;
        top * (1.0 - ty) + low * ty
    };
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let alpha = out[i * 4 + 3];
            if mask[i] <= 0.0 || alpha <= 0.0 {
                continue;
            }
            // How light (above 0) or deep (below) the stone is at a point
            // of the layer.
            let level_at = |fx: f32, fy: f32| -> f32 {
                let t = (depth(fx, fy).max(0.0) / deepest).clamp(0.0, 1.0);
                let (px, py) = (fx - cx, fy - cy);
                let angle = py.atan2(px).rem_euclid(tau);
                // From the deepest point (0) to the edge (1).
                let u = 1.0 - t;
                // How far out the pixel is, measured in a polygon of `n` sides
                // turned by `turn` sides: its borders come out straight, as the
                // edges between the facets of a cut stone.
                let poly = |n: f32, turn: f32| -> f32 {
                    let side = tau / n;
                    let delta = (angle - turn * side).rem_euclid(side) - side / 2.0;
                    u * delta.cos() / (side / 2.0).cos()
                };
                // Which of `n` places around the middle, and where it points.
                let sector = |n: f32, turn: f32| -> (u32, (f32, f32)) {
                    let k = (angle / tau * n + turn).floor().rem_euclid(n);
                    let mid = (k + 0.5 - turn) / n * tau;
                    (k as u32, (mid.cos(), mid.sin()))
                };
                // The facet: its ring, its place around it, its tilt outward and
                // how much its neighbours differ from it.
                let (ring, facet, tilt, away, contrast) = match cut {
                    GemCut::Brilliant => {
                        if poly(8.0, 0.0) < TABLE {
                            // The table: flat, the pavilion showing through it.
                            let (k, away) = sector(8.0, 0.5);
                            (0, k, 0.0, away, 0.0)
                        } else if poly(8.0, 0.5) < STAR {
                            // The star facets, one on each side of the table.
                            let (k, away) = sector(8.0, 0.0);
                            (1, k, 0.30, away, 0.24)
                        } else if poly(16.0, 0.5) < MAIN {
                            // The main facets, one on each corner of the table.
                            let (k, away) = sector(8.0, 0.5);
                            (2, k, 0.62, away, 0.32)
                        } else {
                            // The small facets along the edge.
                            let (k, away) = sector(16.0, 0.0);
                            (3, k, 0.95, away, 0.44)
                        }
                    }
                    GemCut::Step => {
                        // The bands slope along the outline's own normal, so a
                        // rectangle has four sides of four lights.
                        let (xi, yi) = (fx as i64, fy as i64);
                        let gx = at(xi + 2, yi) - at(xi - 2, yi);
                        let gy = at(xi, yi + 2) - at(xi, yi - 2);
                        let g = gx.hypot(gy).max(1e-6);
                        let away = (-gx / g, -gy / g);
                        // The side of the stone the band is on, in eight.
                        let side = (away.1.atan2(away.0).rem_euclid(tau) / tau * 8.0)
                            .round()
                            .rem_euclid(8.0);
                        let mid = side / 8.0 * tau;
                        let away = (mid.cos(), mid.sin());
                        match STEP.iter().position(|end| t < *end) {
                            Some(r) => (
                                r as u32 + 1,
                                side as u32 + 8 * r as u32,
                                [0.95, 0.7, 0.45][r],
                                away,
                                // Light and deep bands, one after the other.
                                if r % 2 == 0 { 0.2 } else { -0.2 },
                            ),
                            // The table, and the deeper heart seen through it.
                            None if t > STEP_HEART => (0, side as u32, 0.12, away, -0.1),
                            None => (0, 0, 0.0, (0.0, 0.0), 0.0),
                        }
                    }
                };
                // One flat facet: its normal, its light.
                let normal = normalize([away.0 * tilt, away.1 * tilt, 1.0]);
                let facing =
                    (normal[0] * light[0] + normal[1] * light[1] + normal[2] * light[2]).max(0.0);
                let chance = luck(ring, facet, seed);
                // How light (above 0) or deep (below) the facet is: by the light
                // it faces, by its place (neighbours alternate) and by luck.
                let turn_about = match cut {
                    GemCut::Brilliant if facet % 2 == 0 => contrast,
                    GemCut::Brilliant => -contrast,
                    GemCut::Step => contrast,
                };
                let mut level = (facing - light[2]) * 1.5 + turn_about + (chance - 0.5) * 0.5;
                if ring == 0 {
                    level = 0.1 + turn_about;
                }
                // A few facets flash; the whole stone has a faint gloss toward
                // the light.
                if ring != 0 && chance > 0.9 {
                    // A flash is the palest tint of the stone, not grey.
                    level = 0.8;
                }
                level.clamp(-0.85, 0.8)
            };
            // Four samples a pixel, so the borders between facets are clean.
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let level = (level_at(fx - 0.25, fy - 0.25)
                + level_at(fx + 0.25, fy - 0.25)
                + level_at(fx - 0.25, fy + 0.25)
                + level_at(fx + 0.25, fy + 0.25))
                / 4.0
                * strength;
            let (px, py) = (fx - cx, fy - cy);
            let reach = deepest * 1.6;
            let (hx, hy) = (px - light[0] * reach * 0.55, py - light[1] * reach * 0.55);
            let gloss = (-(hx * hx + hy * hy) / (reach * reach * 0.2)).exp() * 0.08;
            let white = gloss * strength;
            // The rim: a dark seat around the stone, so it reads on white.
            let rim = (1.0 - (d[i] / 1.4).clamp(0.0, 1.0)) * 0.3 * strength;
            let px4 = &mut out[i * 4..i * 4 + 4];
            for c in px4.iter_mut().take(3) {
                let straight = *c / alpha;
                // Deep facets keep the hue and lose light; light ones go
                // toward a paler tint of the same colour.
                let lit = if level < 0.0 {
                    straight * (1.0 + level)
                } else {
                    straight + (1.0 - straight) * level * 0.62
                };
                let lit = lit + (1.0 - lit) * white.min(1.0);
                *c = (lit * (1.0 - rim)).clamp(0.0, 1.0) * alpha;
            }
        }
    }
    out
}

fn normalize([x, y, z]: [f32; 3]) -> [f32; 3] {
    let n = (x * x + y * y + z * z).sqrt().max(1e-6);
    [x / n, y / n, z / n]
}

/// A gem of `color` (straight linear RGB) on the coverage `mask` of
/// `side` × `side` px: premultiplied linear RGBA, for the stamps of the gem
/// brush, drawn once and kept.
#[must_use]
pub fn stamp(mask: &[f32], side: usize, color: [f32; 3], cut_as: GemCut, seed: u64) -> Vec<f32> {
    let mut rgba = vec![0.0f32; side * side * 4];
    for (i, m) in mask.iter().enumerate().take(side * side) {
        let a = m.clamp(0.0, 1.0);
        rgba[i * 4] = color[0] * a;
        rgba[i * 4 + 1] = color[1] * a;
        rgba[i * 4 + 2] = color[2] * a;
        rgba[i * 4 + 3] = a;
    }
    cut(&rgba, mask, (side, side), cut_as, (225.0, 1.0), seed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A disc of radius `r` in a `side` px layer, of one colour.
    fn disc(side: usize, r: f32) -> (Vec<f32>, Vec<f32>) {
        let c = side as f32 / 2.0;
        let mut mask = vec![0.0; side * side];
        let mut rgba = vec![0.0; side * side * 4];
        for y in 0..side {
            for x in 0..side {
                let d = (x as f32 + 0.5 - c).hypot(y as f32 + 0.5 - c);
                let a = (r - d + 0.5).clamp(0.0, 1.0);
                let i = y * side + x;
                mask[i] = a;
                rgba[i * 4..i * 4 + 4].copy_from_slice(&[0.1 * a, 0.3 * a, 0.8 * a, a]);
            }
        }
        (rgba, mask)
    }

    fn blue_of(px: &[f32], side: usize, x: usize, y: usize) -> f32 {
        px[(y * side + x) * 4 + 2]
    }

    #[test]
    fn s130_01_a_gem_keeps_its_silhouette_and_its_hue() {
        let (rgba, mask) = disc(96, 40.0);
        for kind in [GemCut::Brilliant, GemCut::Step] {
            let out = cut(&rgba, &mask, (96, 96), kind, (225.0, 1.0), 7);
            for i in 0..96 * 96 {
                // The coverage is untouched: only the colour changes.
                assert_eq!(out[i * 4 + 3], rgba[i * 4 + 3], "{kind:?}");
                // Blue stays the strongest channel wherever it is not a
                // white flash.
                let (r, b) = (out[i * 4], out[i * 4 + 2]);
                assert!(b + 1e-6 >= r, "{kind:?} at {i}: {r} {b}");
            }
        }
    }

    #[test]
    fn s130_01_a_brilliant_has_facets_of_different_light() {
        let (rgba, mask) = disc(96, 40.0);
        let out = cut(&rgba, &mask, (96, 96), GemCut::Brilliant, (225.0, 1.0), 7);
        // Around the main ring, the facets differ: many distinct levels.
        let mut levels: Vec<u32> = (0..64)
            .map(|k| {
                let a = k as f32 / 64.0 * std::f32::consts::TAU;
                let (x, y) = (48.0 + 28.0 * a.cos(), 48.0 + 28.0 * a.sin());
                (blue_of(&out, 96, x as usize, y as usize) * 100.0).round() as u32
            })
            .collect();
        levels.sort_unstable();
        levels.dedup();
        assert!(levels.len() >= 5, "{levels:?}");
        // The half toward the light (upper left) is lighter than the far one.
        let (mut toward, mut away) = (0.0f32, 0.0f32);
        for y in 0..96usize {
            for x in 0..96usize {
                if x + y < 92 {
                    toward += blue_of(&out, 96, x, y);
                } else if x + y > 100 {
                    away += blue_of(&out, 96, x, y);
                }
            }
        }
        assert!(toward > away, "{toward} {away}");
        // The table, in the middle, is nearly even.
        let (a, b) = (blue_of(&out, 96, 48, 46), blue_of(&out, 96, 46, 48));
        assert!((a - b).abs() < 0.2, "{a} {b}");
    }

    #[test]
    fn s130_01_no_strength_leaves_the_element_and_the_same_seed_the_same_gem() {
        let (rgba, mask) = disc(64, 26.0);
        let flat = cut(&rgba, &mask, (64, 64), GemCut::Brilliant, (225.0, 0.0), 3);
        assert_eq!(flat, rgba);
        let a = cut(&rgba, &mask, (64, 64), GemCut::Step, (225.0, 1.0), 3);
        let b = cut(&rgba, &mask, (64, 64), GemCut::Step, (225.0, 1.0), 3);
        assert_eq!(a, b);
        let c = cut(&rgba, &mask, (64, 64), GemCut::Brilliant, (225.0, 1.0), 4);
        let d = cut(&rgba, &mask, (64, 64), GemCut::Brilliant, (225.0, 1.0), 3);
        assert_ne!(c, d, "another seed, another sparkle");
    }

    #[test]
    fn s130_01_a_stamp_is_a_gem_of_the_colour_asked() {
        let (_, mask) = disc(48, 20.0);
        let out = stamp(&mask, 48, [0.8, 0.05, 0.1], GemCut::Brilliant, 1);
        let i = (24 * 48 + 24) * 4;
        assert!(out[i] > out[i + 2], "red in the middle");
        assert!((out[i + 3] - 1.0).abs() < 1e-6);
        assert_eq!(out[3], 0.0, "clear outside");
    }
}
