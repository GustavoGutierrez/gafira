//! «Desenfoque» and «Vidrio líquido» (spec 129), on the layer of an element:
//! premultiplied linear RGBA, its coverage and, for glass, what is already
//! drawn under it.
//!
//! A gaussian blur that changes across the element is drawn from a few
//! blurred copies of it (σ of 0, ⅛, ¼, ½ and 1 of the strongest), mixed per
//! pixel by variance: a σ between two levels is a mix of the two. Where
//! the strength is zero the pixel is the element's own, exactly.

use gafira_doc::{BlurEdge, BlurFinish, BlurKind, GlassFinish};

use crate::effects::blur_plane;

/// Where a layer sits: its size in px and how a pixel maps to the element's
/// unit box (0,0 top left, 1,1 bottom right).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    pub(crate) width: usize,
    pub(crate) height: usize,
    /// Device px per document unit.
    pub(crate) scale: f64,
    /// From a pixel of the layer (its centre) to the element's local box,
    /// document units: `[a, b, c, d, e, f]`.
    pub(crate) to_local: [f64; 6],
    /// The size of the local box, document units.
    pub(crate) size: [f64; 2],
}

impl Place {
    /// The unit-box point of pixel `(x, y)`.
    pub(super) fn unit(&self, x: usize, y: usize) -> (f64, f64) {
        let [a, b, c, d, e, f] = self.to_local;
        let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
        let (lx, ly) = (a * px + c * py + e, b * px + d * py + f);
        (lx / self.size[0].max(1e-9), ly / self.size[1].max(1e-9))
    }

    /// The pixel (fractional) of the unit-box point `(u, v)`.
    pub(super) fn pixel(&self, u: f64, v: f64) -> (f64, f64) {
        let [a, b, c, d, e, f] = self.to_local;
        let (lx, ly) = (u * self.size[0], v * self.size[1]);
        // Invert the 2 × 2 and the shift.
        let det = a * d - b * c;
        if det.abs() < 1e-12 {
            return (0.0, 0.0);
        }
        let (rx, ry) = (lx - e, ly - f);
        (
            (d * rx - c * ry) / det - 0.5,
            (-b * rx + a * ry) / det - 0.5,
        )
    }
}

/// The four planes of `rgba`, each blurred by `radius` device px.
pub(super) fn blurred(rgba: &[f32], w: usize, h: usize, radius: f64) -> Vec<f32> {
    if radius <= 0.25 {
        return rgba.to_vec();
    }
    let mut out = vec![0.0; rgba.len()];
    for channel in 0..4 {
        let plane: Vec<f32> = rgba.iter().skip(channel).step_by(4).copied().collect();
        let soft = blur_plane(&plane, w, h, radius);
        for (i, v) in soft.into_iter().enumerate() {
            out[i * 4 + channel] = v;
        }
    }
    out
}

pub(super) fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much of the full blur reaches pixel `(x, y)`, 0 to 1.
fn strength(finish: &BlurFinish, place: &Place, x: usize, y: usize) -> f64 {
    let (u, v) = place.unit(x, y);
    let (w, h) = (place.size[0], place.size[1]);
    let s = match finish.kind {
        BlurKind::Linear => {
            // Along the line from sharp to soft, in the element's px.
            let (ax, ay) = (finish.from[0] * w, finish.from[1] * h);
            let (bx, by) = (finish.to[0] * w, finish.to[1] * h);
            let (dx, dy) = (bx - ax, by - ay);
            let length2 = dx * dx + dy * dy;
            if length2 <= 1e-12 {
                1.0
            } else {
                smoothstep(((u * w - ax) * dx + (v * h - ay) * dy) / length2)
            }
        }
        BlurKind::Radial => {
            let (rx, ry) = (finish.radii[0] * w, finish.radii[1] * h);
            if rx <= 1e-9 || ry <= 1e-9 {
                1.0
            } else {
                let (px, py) = (u * w - finish.center[0] * w, v * h - finish.center[1] * h);
                let (sin, cos) = finish.angle_deg.to_radians().sin_cos();
                let (p, q) = (px * cos + py * sin, -px * sin + py * cos);
                // Sharp inside its inner share of the ellipse, full at its
                // edge.
                let r = (p / rx).hypot(q / ry);
                let inner = finish.inner.clamp(0.0, 0.95);
                smoothstep((r - inner) / (1.0 - inner))
            }
        }
        _ => 1.0,
    };
    if finish.invert { 1.0 - s } else { s }
}

/// The element blurred (spec 129): the same size as its layer.
pub(crate) fn blur(rgba: &[f32], mask: &[f32], place: &Place, finish: &BlurFinish) -> Vec<f32> {
    let (w, h) = (place.width, place.height);
    let mut out = match finish.kind {
        BlurKind::Uniform => blurred(rgba, w, h, finish.amount * place.scale),
        BlurKind::Linear | BlurKind::Radial => varied(rgba, place, finish),
        BlurKind::Motion | BlurKind::Spin | BlurKind::Zoom => moved(rgba, place, finish),
    };
    if finish.edge == BlurEdge::Clip {
        for (i, px) in out.chunks_exact_mut(4).enumerate() {
            let keep = mask.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
            for c in px {
                *c *= keep;
            }
        }
    }
    out
}

/// A blur whose strength changes over the element, from blurred levels
/// mixed by variance.
fn varied(rgba: &[f32], place: &Place, finish: &BlurFinish) -> Vec<f32> {
    let (w, h) = (place.width, place.height);
    let top = finish.amount * place.scale;
    // The share of the blur the sharp zone keeps.
    let least = if finish.amount > 0.0 {
        (finish.base / finish.amount).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let fade = finish.fade.clamp(0.0, 1.0) as f32;
    let shares = [0.0, 0.125, 0.25, 0.5, 1.0];
    let levels: Vec<Vec<f32>> = shares
        .iter()
        .map(|k| blurred(rgba, w, h, top * k))
        .collect();
    let mut out = vec![0.0; rgba.len()];
    for y in 0..h {
        for x in 0..w {
            let s = strength(finish, place, x, y);
            let i = (y * w + x) * 4;
            // The σ asked for, as a share of the top one; its variance falls
            // between two levels'.
            let s = s.clamp(0.0, 1.0);
            let k = least + (1.0 - least) * s;
            let mut lo = 0;
            while lo + 1 < shares.len() - 1 && shares[lo + 1] < k {
                lo += 1;
            }
            let hi = (lo + 1).min(shares.len() - 1);
            let (vl, vh) = (shares[lo] * shares[lo], shares[hi] * shares[hi]);
            let t = if vh - vl <= 1e-12 {
                0.0
            } else {
                ((k * k - vl) / (vh - vl)).clamp(0.0, 1.0)
            } as f32;
            // «Desvanecer»: fainter the stronger the blur is there.
            let keep = 1.0 - fade * s as f32;
            for c in 0..4 {
                let (a, b) = (levels[lo][i + c], levels[hi][i + c]);
                out[i + c] = (a + (b - a) * t) * keep;
            }
        }
    }
    out
}

/// The colour of `rgba` at the fractional pixel `(x, y)`, bilinear; clear
/// outside the layer.
pub(super) fn sample(rgba: &[f32], w: usize, h: usize, x: f64, y: f64) -> [f32; 4] {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = ((x - x0) as f32, (y - y0) as f32);
    let mut out = [0.0; 4];
    for (dx, dy, k) in [
        (0, 0, (1.0 - fx) * (1.0 - fy)),
        (1, 0, fx * (1.0 - fy)),
        (0, 1, (1.0 - fx) * fy),
        (1, 1, fx * fy),
    ] {
        let (px, py) = (x0 as i64 + dx, y0 as i64 + dy);
        if px < 0 || py < 0 || px >= w as i64 || py >= h as i64 || k == 0.0 {
            continue;
        }
        let i = (py as usize * w + px as usize) * 4;
        for c in 0..4 {
            out[c] += rgba[i + c] * k;
        }
    }
    out
}

/// «Movimiento», «Giro» and «Zoom»: the average of the element moved along
/// the motion, a sample per px of the longest path, at most 64.
fn moved(rgba: &[f32], place: &Place, finish: &BlurFinish) -> Vec<f32> {
    let (w, h) = (place.width, place.height);
    let (cx, cy) = place.pixel(finish.center[0], finish.center[1]);
    let (dx, dy) = {
        let (sin, cos) = finish.angle_deg.to_radians().sin_cos();
        (
            cos * finish.amount * place.scale,
            sin * finish.amount * place.scale,
        )
    };
    let angle = finish.amount.to_radians();
    let zoom = finish.amount / 100.0;
    let reach = match finish.kind {
        BlurKind::Motion => dx.hypot(dy),
        BlurKind::Spin => (w.max(h) as f64) * angle,
        _ => (w.max(h) as f64) * zoom,
    };
    let count = (reach.ceil() as usize).clamp(1, 64);
    let mut out = vec![0.0; rgba.len()];
    for y in 0..h {
        for x in 0..w {
            let (px, py) = (x as f64, y as f64);
            let mut sum = [0.0f32; 4];
            for k in 0..count {
                // −½ to +½ of the motion, evenly.
                let t = if count == 1 {
                    0.0
                } else {
                    k as f64 / (count - 1) as f64 - 0.5
                };
                let (sx, sy) = match finish.kind {
                    BlurKind::Motion => (px + dx * t, py + dy * t),
                    BlurKind::Spin => {
                        let (sin, cos) = (angle * t).sin_cos();
                        let (rx, ry) = (px - cx, py - cy);
                        (cx + rx * cos - ry * sin, cy + rx * sin + ry * cos)
                    }
                    _ => {
                        let s = 1.0 + zoom * t;
                        (cx + (px - cx) * s, cy + (py - cy) * s)
                    }
                };
                let c = sample(rgba, w, h, sx, sy);
                for j in 0..4 {
                    sum[j] += c[j];
                }
            }
            let i = (y * w + x) * 4;
            for j in 0..4 {
                out[i + j] = sum[j] / count as f32;
            }
        }
    }
    out
}

/// How far a blur reaches past the element, document units.
pub(crate) fn blur_reach(finish: &BlurFinish, size: [f64; 2]) -> f64 {
    if finish.edge == BlurEdge::Clip {
        return 0.0;
    }
    match finish.kind {
        // Three σ, σ a half of the radius.
        BlurKind::Uniform | BlurKind::Linear | BlurKind::Radial => 1.5 * finish.amount,
        BlurKind::Motion => finish.amount / 2.0,
        BlurKind::Spin => size[0].max(size[1]) * finish.amount.to_radians() / 2.0,
        BlurKind::Zoom => size[0].max(size[1]) * finish.amount / 200.0,
    }
}

/// How far glass reads what is under it past its edge, document units.
pub(crate) fn glass_reach(glass: &GlassFinish) -> f64 {
    1.12 * glass.distortion + 1.5 * glass.frost + 2.0
}

/// «Vidrio líquido» (spec 129): inside the silhouette, what is under the
/// element (`backdrop`, premultiplied linear, the layer's size), softened
/// by `frost`, bent near the edge as through a thick pane, tinted and lit
/// along the rim. Laid over the backdrop by coverage, the result is the
/// backdrop outside and the glass inside, with no doubled background.
pub(crate) fn glass(
    mask: &[f32],
    backdrop: Option<&[f32]>,
    place: &Place,
    glass: &GlassFinish,
) -> Vec<f32> {
    let (w, h) = (place.width, place.height);
    let len = w * h;
    let clear = vec![0.0f32; len * 4];
    let under = backdrop.filter(|b| b.len() == len * 4).unwrap_or(&clear);
    let soft = blurred(under, w, h, glass.frost * place.scale);
    let d = super::signed_distance(mask, w, h);
    let edge = (glass.edge_width * place.scale).max(1.0);
    let bend = glass.distortion * place.scale;
    let (ls, lc) = glass.light_angle_deg.to_radians().sin_cos();
    let tint = glass.tint.to_linear_srgb();
    let [tr, tg, tb, ta] = [tint.r, tint.g, tint.b, tint.a];
    let at = |x: i64, y: i64| -> f32 {
        let x = x.clamp(0, w as i64 - 1) as usize;
        let y = y.clamp(0, h as i64 - 1) as usize;
        d[y * w + x]
    };
    let light = glass.edge_light;
    // The crisp line of light along the rim, about 1.5 units wide.
    let line_width = (1.5 * place.scale).max(1.0);
    let mut out = vec![0.0f32; len * 4];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let cover = mask[i].clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            // Inward normal from the distance field, over two px so the
            // staircase of the field does not show.
            let (xi, yi) = (x as i64, y as i64);
            let gx = f64::from(at(xi + 2, yi) - at(xi - 2, yi)) / 4.0;
            let gy = f64::from(at(xi, yi + 2) - at(xi, yi - 2)) / 4.0;
            let length = gx.hypot(gy);
            let (nx, ny) = if length > 1e-6 {
                (gx / length, gy / length)
            } else {
                (0.0, 0.0)
            };
            // A rounded bevel: flat past the edge width, its slope growing
            // toward the rim as on a quarter circle (0 inside, 1 at the rim).
            let inside = f64::from(d[i]).max(0.0);
            let t = (inside / edge).clamp(0.0, 1.0);
            let slope = ((1.0 - t) / (1.0 - (1.0 - t) * (1.0 - t) + 0.08).sqrt()) / 3.535;
            // Refraction: the bevel bends in what lies around the glass, most
            // at the rim. Each colour bends a little differently, which
            // fringes the rim as real glass does.
            let mut c = [0.0f32; 4];
            for (j, spread) in [0.88, 1.0, 1.12].into_iter().enumerate() {
                let k = bend * slope * spread;
                let s = sample(&soft, w, h, x as f64 - nx * k, y as f64 - ny * k);
                c[j] = s[j];
                if j == 1 {
                    c[3] = s[3];
                }
            }
            // Reflection: the bevel also mirrors what is inside the glass,
            // more the steeper it is (Schlick), as strong as the light.
            let fresnel = 0.04 + 0.96 * slope.powi(2);
            let mirror = sample(
                &soft,
                w,
                h,
                x as f64 + nx * edge * 1.5 * slope,
                y as f64 + ny * edge * 1.5 * slope,
            );
            let mix = (0.5 * light * fresnel) as f32;
            for j in 0..4 {
                c[j] += (mirror[j] - c[j]) * mix;
            }
            // Light: a crisp line on the rim, bright where it faces the
            // light and fainter on the far side; a soft glow on the bevel;
            // and a shade inside the rim away from the light, for depth.
            let facing = -(nx * lc + ny * ls);
            let line = (-(inside / line_width).powi(2)).exp();
            let lit = facing.max(0.0).powf(1.5);
            let far = (-facing).max(0.0).powi(2);
            let rim = (light
                * (line * (0.35 + 0.9 * lit + 0.5 * far) + 0.55 * slope * lit + 0.1 * slope))
                as f32;
            let shade = (1.0 - 0.35 * light * slope * (-facing).max(0.0)) as f32;
            // What is seen, tinted: the tint laid over it by its alpha;
            // where nothing is under the glass, the tint and the light alone.
            let o = i * 4;
            let seen_alpha = c[3] * (1.0 - ta) + ta;
            for (j, tint) in [tr, tg, tb].into_iter().enumerate() {
                let seen = (c[j] * (1.0 - ta) + tint * ta) * shade;
                out[o + j] = (seen + rim) * cover;
            }
            out[o + 3] = (seen_alpha + rim).min(1.0) * cover;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A layer of `side` px, one px per unit, the box the whole layer.
    fn place(side: usize) -> Place {
        Place {
            width: side,
            height: side,
            scale: 1.0,
            to_local: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            size: [side as f64, side as f64],
        }
    }

    /// A white square in the middle of a clear layer.
    fn square(side: usize, inset: usize) -> (Vec<f32>, Vec<f32>) {
        let mut rgba = vec![0.0; side * side * 4];
        let mut mask = vec![0.0; side * side];
        for y in inset..side - inset {
            for x in inset..side - inset {
                let i = y * side + x;
                mask[i] = 1.0;
                rgba[i * 4..i * 4 + 4].copy_from_slice(&[1.0, 1.0, 1.0, 1.0]);
            }
        }
        (rgba, mask)
    }

    fn alpha(rgba: &[f32], side: usize, x: usize, y: usize) -> f32 {
        rgba[(y * side + x) * 4 + 3]
    }

    #[test]
    fn s129_04_a_uniform_blur_softens_the_edge_and_keeps_the_amount() {
        let (rgba, mask) = square(64, 16);
        let finish = BlurFinish {
            amount: 8.0,
            ..BlurFinish::default()
        };
        let out = blur(&rgba, &mask, &place(64), &finish);
        // Soft across the edge, the inside and far outside as they were.
        let edge = alpha(&out, 64, 16, 32);
        assert!(edge > 0.3 && edge < 0.7, "{edge}");
        assert!(alpha(&out, 64, 32, 32) > 0.99);
        assert!(alpha(&out, 64, 2, 2) < 0.01);
        let before: f32 = rgba.iter().skip(3).step_by(4).sum();
        let after: f32 = out.iter().skip(3).step_by(4).sum();
        assert!((before - after).abs() / before < 0.01);
        // Cut to the silhouette, nothing spreads outside.
        let clipped = blur(
            &rgba,
            &mask,
            &place(64),
            &BlurFinish {
                edge: BlurEdge::Clip,
                ..finish
            },
        );
        assert_eq!(alpha(&clipped, 64, 14, 32), 0.0);
    }

    #[test]
    fn s129_04_a_progressive_blur_is_exact_where_it_is_sharp() {
        let (rgba, mask) = square(64, 8);
        // Sharp at the top, soft at the bottom.
        let finish = BlurFinish {
            kind: BlurKind::Linear,
            amount: 10.0,
            from: [0.5, 0.0],
            to: [0.5, 1.0],
            ..BlurFinish::default()
        };
        let out = blur(&rgba, &mask, &place(64), &finish);
        // At the top edge the pixels are the element's own.
        for x in 0..64 {
            let i = (2 * 64 + x) * 4;
            assert_eq!(&out[i..i + 4], &rgba[i..i + 4], "x {x}");
        }
        // Near the bottom the edge is soft.
        let low = alpha(&out, 64, 8, 52);
        assert!(low > 0.2 && low < 0.8, "{low}");
        // Inverted, the top is the soft one.
        let flipped = blur(
            &rgba,
            &mask,
            &place(64),
            &BlurFinish {
                invert: true,
                ..finish
            },
        );
        let i = (2 * 64 + 8) * 4;
        assert_ne!(&flipped[i..i + 4], &rgba[i..i + 4]);
    }

    #[test]
    fn s129_04_a_radial_blur_keeps_its_centre_sharp() {
        let (rgba, mask) = square(64, 0);
        let mut rgba = rgba;
        // A stripe to blur: every other column dark.
        for y in 0..64 {
            for x in (0..64).step_by(2) {
                let i = (y * 64 + x) * 4;
                rgba[i..i + 3].copy_from_slice(&[0.0, 0.0, 0.0]);
            }
        }
        let finish = BlurFinish {
            kind: BlurKind::Radial,
            amount: 6.0,
            center: [0.5, 0.5],
            radii: [0.4, 0.4],
            ..BlurFinish::default()
        };
        let out = blur(&rgba, &mask, &place(64), &finish);
        let centre = (32 * 64 + 32) * 4;
        assert_eq!(&out[centre..centre + 4], &rgba[centre..centre + 4]);
        let corner = (2 * 64 + 2) * 4;
        assert!((out[corner] - 0.5).abs() < 0.2, "{}", out[corner]);
    }

    #[test]
    fn s129_04_motion_smears_along_its_direction_only() {
        let (rgba, mask) = square(64, 24);
        let finish = BlurFinish {
            kind: BlurKind::Motion,
            amount: 20.0,
            angle_deg: 0.0,
            ..BlurFinish::default()
        };
        let out = blur(&rgba, &mask, &place(64), &finish);
        // Spread across, not up and down.
        assert!(alpha(&out, 64, 18, 32) > 0.1);
        assert!(alpha(&out, 64, 32, 20) < 0.01);
    }

    #[test]
    fn s129_05_glass_shows_what_is_under_it_bent_at_the_edge() {
        let side = 64;
        let (_, mask) = square(side, 16);
        // Under the glass: left half red, right half blue.
        let mut under = vec![0.0f32; side * side * 4];
        for y in 0..side {
            for x in 0..side {
                let i = (y * side + x) * 4;
                let c = if x < 32 {
                    [1.0, 0.0, 0.0, 1.0]
                } else {
                    [0.0, 0.0, 1.0, 1.0]
                };
                under[i..i + 4].copy_from_slice(&c);
            }
        }
        let flat = GlassFinish {
            distortion: 0.0,
            frost: 0.0,
            edge_light: 0.0,
            tint: gafira_color::Color::Srgb(gafira_color::Rgba::new(1.0, 1.0, 1.0, 0.0)),
            ..GlassFinish::default()
        };
        let out = glass(&mask, Some(&under), &place(side), &flat);
        // Clear glass shows exactly what is under it, only inside.
        let i = (32 * side + 20) * 4;
        assert!((out[i] - 1.0).abs() < 1e-4 && out[i + 2].abs() < 1e-4);
        assert_eq!(out[(2 * side + 2) * 4 + 3], 0.0);
        // Bent, the rim samples from around it: near the right edge of the
        // glass what is outside there, blue; the middle stays as it is.
        let bent = glass(
            &mask,
            Some(&under),
            &place(side),
            &GlassFinish {
                distortion: 12.0,
                edge_width: 10.0,
                ..flat.clone()
            },
        );
        let rim = (32 * side + 47) * 4;
        assert!(bent[rim + 2] > 0.9, "blue at the right rim");
        // Without anything under it, glass is its tint and light alone,
        // nearly clear in the middle.
        let lone = glass(&mask, None, &place(side), &GlassFinish::default());
        let middle = lone[(32 * side + 32) * 4 + 3];
        assert!(middle > 0.05 && middle < 0.3, "{middle}");
    }

    #[test]
    fn s129_05_distortion_pulls_in_what_is_around_the_rim() {
        let side = 64;
        let (_, mask) = square(side, 16);
        // Red around the glass, blue under it.
        let mut under = vec![0.0f32; side * side * 4];
        for (i, m) in mask.iter().enumerate() {
            let c = if *m > 0.5 {
                [0.0, 0.0, 1.0, 1.0]
            } else {
                [1.0, 0.0, 0.0, 1.0]
            };
            under[i * 4..i * 4 + 4].copy_from_slice(&c);
        }
        let clear = GlassFinish {
            distortion: 0.0,
            frost: 0.0,
            edge_light: 0.0,
            edge_width: 12.0,
            tint: gafira_color::Color::Srgb(gafira_color::Rgba::new(1.0, 1.0, 1.0, 0.0)),
            ..GlassFinish::default()
        };
        let rim = (32 * side + 17) * 4;
        let flat = glass(&mask, Some(&under), &place(side), &clear);
        assert!(flat[rim] < 0.01, "no distortion: blue at the rim");
        let bent = glass(
            &mask,
            Some(&under),
            &place(side),
            &GlassFinish {
                distortion: 10.0,
                ..clear
            },
        );
        assert!(bent[rim] > 0.9, "distortion: the red around it at the rim");
        // The middle, past the edge width, is not moved.
        let middle = (32 * side + 32) * 4;
        assert_eq!(&bent[middle..middle + 4], &flat[middle..middle + 4]);
    }

    #[test]
    fn s129_05_the_rim_catches_the_light_and_mirrors_the_inside() {
        let side = 64;
        let (_, mask) = square(side, 16);
        let under = vec![0.2f32; side * side * 4]
            .chunks_exact(4)
            .flat_map(|_| [0.2, 0.2, 0.2, 1.0])
            .collect::<Vec<f32>>();
        // Light from the left.
        let lit = GlassFinish {
            distortion: 0.0,
            frost: 0.0,
            edge_light: 1.0,
            light_angle_deg: 180.0,
            tint: gafira_color::Color::Srgb(gafira_color::Rgba::new(1.0, 1.0, 1.0, 0.0)),
            ..GlassFinish::default()
        };
        let out = glass(&mask, Some(&under), &place(side), &lit);
        let (left, right, middle) = (
            out[(32 * side + 16) * 4],
            out[(32 * side + 47) * 4],
            out[(32 * side + 32) * 4],
        );
        // Brightest on the rim that faces the light, a fainter line on the
        // far one, and the flat middle as what is under it.
        assert!(left > right && right > middle, "{left} {right} {middle}");
        assert!((middle - 0.2).abs() < 0.03, "{middle}");
    }

    #[test]
    fn s129_07_more_control_of_a_progressive_blur() {
        let (rgba, mask) = square(64, 0);
        let radial = BlurFinish {
            kind: BlurKind::Radial,
            amount: 8.0,
            center: [0.5, 0.5],
            radii: [0.5, 0.5],
            ..BlurFinish::default()
        };
        let strength_at = |finish: &BlurFinish, x: usize| strength(finish, &place(64), x, 32);
        // A wider sharp zone: a point at 0.6 of the radius is sharp with
        // an inner share of 0.8 and soft with 0.2.
        let wide = BlurFinish {
            inner: 0.8,
            ..radial.clone()
        };
        let narrow = BlurFinish {
            inner: 0.2,
            ..radial.clone()
        };
        assert_eq!(strength_at(&wide, 51), 0.0);
        assert!(strength_at(&narrow, 51) > 0.3);
        // «Desvanecer»: clear where the blur is strongest, whole where it
        // is sharp.
        let faded = blur(
            &rgba,
            &mask,
            &place(64),
            &BlurFinish {
                kind: BlurKind::Linear,
                from: [0.5, 0.0],
                to: [0.5, 1.0],
                fade: 1.0,
                edge: BlurEdge::Clip,
                ..radial.clone()
            },
        );
        assert!(alpha(&faded, 64, 32, 2) > 0.95);
        assert!(alpha(&faded, 64, 32, 62) < 0.05);
        // «Desenfoque mínimo»: the sharp zone is no longer the element's
        // own pixels.
        let (edged, edged_mask) = square(64, 16);
        let based = BlurFinish {
            kind: BlurKind::Linear,
            from: [0.5, 0.0],
            to: [0.5, 1.0],
            base: 8.0,
            ..radial
        };
        let out = blur(&edged, &edged_mask, &place(64), &based);
        let top_edge = alpha(&out, 64, 32, 16);
        assert!(top_edge > 0.2 && top_edge < 0.8, "{top_edge}");
    }
}
