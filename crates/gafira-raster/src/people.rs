//! The strokes of «Contorno de personas» that Gafira draws itself (spec
//! 125): torn paper and wool yarn, along the band of a line around a
//! silhouette. Both read the signed distance of the silhouette on a grid
//! (positive inside) and give a patch of premultiplied sRGB pixels on that
//! grid. Their noise is taken in document units, so the same photo gives
//! the same paper and the same yarn at every zoom and in every export.

use crate::finish::fbm;
use crate::outline::{Pt, levels};

/// The band of a line: from `inner` to `inner + width` outside the edge,
/// in grid px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub inner: f32,
    pub width: f32,
}

/// Pixels over a part of the grid: `w` × `h` from `(x, y)`, premultiplied
/// sRGB bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}

/// What the strokes are drawn with: the grid, where a grid point is in
/// document units, and the straight sRGB colour.
pub struct Canvas<'a> {
    pub d: &'a [f32],
    pub size: (usize, usize),
    pub doc_at: &'a dyn Fn(f64, f64) -> (f64, f64),
    pub color: [f32; 4],
    pub seed: u64,
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The box of the grid px whose distance outside the edge is in
/// `from..=to`; none when there are none.
fn bounds(c: &Canvas<'_>, from: f32, to: f32) -> Option<(usize, usize, usize, usize)> {
    let (w, h) = c.size;
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for y in 0..h {
        for x in 0..w {
            let o = -c.d[y * w + x];
            if (from..=to).contains(&o) {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    (x0 < x1).then(|| (x0, y0, x1 - x0, y1 - y0))
}

fn byte(v: f32) -> u8 {
    // Clamped first: the cast is exact.
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// «Papel rasgado»: a strip of paper whose two edges are torn, each its
/// own way, with a grey layer where it tore, loose fibres past its outer
/// edge and the grain of paper.
#[must_use]
pub fn torn_paper(c: &Canvas<'_>, band: Band, px_per_unit: f32) -> Option<Patch> {
    let width = band.width.max(1.0);
    // How far an edge wanders, and how far the fibres reach.
    let wander = 0.4 * width;
    let fibres = 0.35 * width;
    let (bx, by, bw, bh) = bounds(
        c,
        band.inner - wander - 2.0,
        band.inner + width * 1.6 + wander + fibres,
    )?;
    let unit = f64::from(px_per_unit.max(1e-3));
    // The scale of the tears, in document units: about the width.
    let tear = f64::from(width) / unit * 1.6;
    let mut rgba = vec![0u8; bw * bh * 4];
    let [r, g, b, a] = c.color;
    for y in 0..bh {
        for x in 0..bw {
            let (gx, gy) = (bx + x, by + y);
            let o = -c.d[gy * c.size.0 + gx];
            let (u, v) = (c.doc_at)(gx as f64 + 0.5, gy as f64 + 0.5);
            let n = |seed: u64, scale: f64, octaves: u32| {
                fbm(c.seed ^ seed, u / scale, v / scale, octaves) * 2.0 - 1.0
            };
            // Two layers, each torn its own way: the grey core of the paper
            // underneath, the white face on top, a little narrower.
            let edge = |o: f32, e0: f32, e1: f32| {
                smoothstep(e0 - 0.6, e0 + 0.6, o) * (1.0 - smoothstep(e1 - 0.6, e1 + 0.6, o))
            };
            // The strip swells and thins slowly along its length, has deep
            // bites torn out of it here and there, and a fine jagged edge.
            let swell = n(0x88, tear * 4.0, 2);
            let bite = smoothstep(0.58, 0.72, fbm(c.seed ^ 0x99, u / tear, v / tear, 3));
            let jag = n(0xAA, tear * 0.12, 2) * 0.1 * width;
            let core0 = band.inner
                + n(0x11, tear, 4) * wander * 0.5
                + swell.max(0.0) * 0.2 * width
                + jag * 0.6;
            let core1 = band.inner + width * (1.0 + 0.55 * swell) + n(0x22, tear, 5) * wander
                - bite * 0.55 * width
                + jag;
            let core1 = core1.max(core0 + 0.15 * width);
            let face0 = core0 + 0.06 * width + n(0x33, tear * 0.7, 4).abs() * wander * 0.5;
            let face1 = core1 - 0.12 * width - n(0x44, tear * 0.7, 5).abs() * wander * 0.7;
            let core = edge(o, core0, core1);
            let face = edge(o, face0, face1);
            // The grain: soft paper with flecks; the core is rougher.
            let grain = 0.94 + 0.06 * n(0x55, tear * 0.08, 3);
            let rough = 0.74 + 0.1 * n(0x66, tear * 0.05, 3);
            // Loose fibres past the outer edge, fading out.
            let past = o - core1;
            let fibre = if past > 0.0 && past < fibres {
                let strands = fbm(c.seed ^ 0x77, u / (tear * 0.05), v / (tear * 0.05), 2);
                smoothstep(0.62, 0.8, strands) * (1.0 - past / fibres) * 0.85
            } else {
                0.0
            };
            // A soft shadow just past the paper.
            let under = if core < 0.5 && (-0.5..2.0).contains(&past) {
                0.22 * (1.0 - past.max(0.0) / 2.0)
            } else {
                0.0
            };
            // The face over the core over the fibres over the shadow.
            let mut out = [0.0f32; 4];
            if under > 0.0 {
                out = [0.25 * under, 0.25 * under, 0.25 * under, under];
            }
            for (colour, cover) in [(0.97, fibre), (rough, core), (grain, face)] {
                for (k, ch) in [r, g, b].into_iter().enumerate() {
                    out[k] = ch * colour * cover + out[k] * (1.0 - cover);
                }
                out[3] = cover + out[3] * (1.0 - cover);
            }
            if out[3] <= 0.0 {
                continue;
            }
            let at = (y * bw + x) * 4;
            rgba[at..at + 4].copy_from_slice(&[
                byte(out[0] * a),
                byte(out[1] * a),
                byte(out[2] * a),
                byte(out[3] * a),
            ]);
        }
    }
    Some(Patch {
        x: bx,
        y: by,
        w: bw,
        h: bh,
        rgba,
    })
}

/// The points along `curve` every `step` grid px, with the way it runs.
fn along(curve: &[Pt], step: f64) -> Vec<(Pt, Pt)> {
    let mut out = Vec::new();
    let n = curve.len();
    if n < 2 {
        return out;
    }
    let mut carried = 0.0;
    for i in 0..n {
        let (a, b) = (curve[i], curve[(i + 1) % n]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = dx.hypot(dy);
        if len <= 1e-9 {
            continue;
        }
        let dir = (dx / len, dy / len);
        let mut t = step - carried;
        while t <= len {
            out.push(((a.0 + dir.0 * t, a.1 + dir.1 * t), dir));
            t += step;
        }
        carried = (carried + len) % step;
    }
    out
}

/// A photo of a yarn, as a strip: its columns run along the yarn and repeat
/// without a seam; `core` is the share of its height the yarn itself takes,
/// the rest is fuzz. Premultiplied grey bytes, white where it is lit.
pub struct Strip<'a> {
    pub size: (usize, usize),
    pub rgba: &'a [u8],
    pub core: f32,
}

/// «Hilo de lana» from a photo: `strip` laid along the middle of the band,
/// bent with the curve, tinted with the colour.
#[must_use]
pub fn yarn_strip(c: &Canvas<'_>, band: Band, strip: &Strip<'_>) -> Option<Patch> {
    let (sw, sh) = strip.size;
    if sw == 0 || sh == 0 || strip.rgba.len() < sw * sh * 4 {
        return None;
    }
    let width = band.width.max(2.0);
    let centre = band.inner + width / 2.0;
    // The height of the strip on the grid: the yarn is its core.
    let tall = width / strip.core.clamp(0.1, 1.0);
    let (bx, by, bw, bh) = bounds(c, centre - tall / 2.0 - 1.0, centre + tall / 2.0 + 1.0)?;
    let (w, h) = c.size;
    let curves = levels(c.d, w, h, -centre);
    // The segments of the middle line, with how far along their curve they
    // start and the length the strip repeats over on it, so a closed curve
    // takes a whole number of repeats and closes without a jump.
    let repeat = f64::from(tall) * sw as f64 / sh as f64;
    let mut segments: Vec<(Pt, Pt, f64, f64)> = Vec::new();
    for curve in &curves {
        let n = curve.len();
        if n < 2 {
            continue;
        }
        let total: f64 = (0..n)
            .map(|i| {
                let (a, b) = (curve[i], curve[(i + 1) % n]);
                (b.0 - a.0).hypot(b.1 - a.1)
            })
            .sum();
        let times = (total / repeat).round().max(1.0);
        let period = total / times;
        let mut along = 0.0;
        for i in 0..n {
            let (a, b) = (curve[i], curve[(i + 1) % n]);
            segments.push((a, b, along, period));
            along += (b.0 - a.0).hypot(b.1 - a.1);
        }
    }
    if segments.is_empty() {
        return None;
    }
    // Buckets of segments, a strip's height a side, to find the nearest.
    let cell = f64::from(tall).max(4.0);
    let (cw, ch) = (
        (w as f64 / cell).ceil() as usize + 1,
        (h as f64 / cell).ceil() as usize + 1,
    );
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); cw * ch];
    for (k, (a, b, _, _)) in segments.iter().enumerate() {
        let (x0, x1) = (a.0.min(b.0) / cell, a.0.max(b.0) / cell);
        let (y0, y1) = (a.1.min(b.1) / cell, a.1.max(b.1) / cell);
        for gy in (y0.floor().max(0.0) as usize)..=(y1.floor().max(0.0) as usize).min(ch - 1) {
            for gx in (x0.floor().max(0.0) as usize)..=(x1.floor().max(0.0) as usize).min(cw - 1) {
                buckets[gy * cw + gx].push(k);
            }
        }
    }
    let texel = |x: usize, y: usize| -> [f32; 2] {
        let i = (y * sw + x) * 4;
        [
            f32::from(strip.rgba[i]) / 255.0,
            f32::from(strip.rgba[i + 3]) / 255.0,
        ]
    };
    let [r, g, b, a] = c.color;
    let mut rgba = vec![0u8; bw * bh * 4];
    for y in 0..bh {
        for x in 0..bw {
            let (gx, gy) = (bx + x, by + y);
            let across = -c.d[gy * w + gx] - centre;
            if across.abs() > tall / 2.0 {
                continue;
            }
            let p = (gx as f64 + 0.5, gy as f64 + 0.5);
            let (cx, cy) = ((p.0 / cell) as usize, (p.1 / cell) as usize);
            let mut best = (f64::MAX, 0.0);
            for ny in cy.saturating_sub(1)..=(cy + 1).min(ch - 1) {
                for nx in cx.saturating_sub(1)..=(cx + 1).min(cw - 1) {
                    for &k in &buckets[ny * cw + nx] {
                        let (sa, sb, from, period) = segments[k];
                        let (dx, dy) = (sb.0 - sa.0, sb.1 - sa.1);
                        let len2 = dx * dx + dy * dy;
                        let t = if len2 > 0.0 {
                            (((p.0 - sa.0) * dx + (p.1 - sa.1) * dy) / len2).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let (qx, qy) = (sa.0 + dx * t, sa.1 + dy * t);
                        let dist = (p.0 - qx).hypot(p.1 - qy);
                        if dist < best.0 {
                            let u = (from + t * len2.sqrt()) / period;
                            best = (dist, u);
                        }
                    }
                }
            }
            if best.0 == f64::MAX {
                continue;
            }
            // Along: wraps; across: from the top of the strip to its bottom.
            let u = best.1.rem_euclid(1.0) * sw as f64 - 0.5;
            let v = (f64::from(across / tall) + 0.5) * sh as f64 - 0.5;
            let (u0, v0) = (u.floor(), v.floor().clamp(0.0, (sh - 1) as f64));
            let (tu, tv) = ((u - u0) as f32, (v - v0).clamp(0.0, 1.0) as f32);
            let ux = |k: f64| (k.rem_euclid(sw as f64)) as usize;
            let vy = |k: f64| (k.clamp(0.0, (sh - 1) as f64)) as usize;
            let mix = |p: [f32; 2], q: [f32; 2], t: f32| {
                [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]
            };
            let top = mix(texel(ux(u0), vy(v0)), texel(ux(u0 + 1.0), vy(v0)), tu);
            let bottom = mix(
                texel(ux(u0), vy(v0 + 1.0)),
                texel(ux(u0 + 1.0), vy(v0 + 1.0)),
                tu,
            );
            let [lit, cover] = mix(top, bottom, tv);
            if cover <= 0.0 {
                continue;
            }
            let at = (y * bw + x) * 4;
            rgba[at..at + 4].copy_from_slice(&[
                byte(r * lit * a),
                byte(g * lit * a),
                byte(b * lit * a),
                byte(cover * a),
            ]);
        }
    }
    Some(Patch {
        x: bx,
        y: by,
        w: bw,
        h: bh,
        rgba,
    })
}

/// Lays `src` (premultiplied) over `cell`.
fn over(cell: &mut [f32; 4], src: [f32; 4]) {
    for k in 0..4 {
        cell[k] = src[k] + cell[k] * (1.0 - src[3]);
    }
}

/// «Hilo de lana»: a plump braided cord along the middle of the band, its
/// loops leaning left and right in turn like a chain of stitches, matte and
/// softly lit, with dark creases between the loops and a halo of fuzz.
#[must_use]
pub fn yarn(c: &Canvas<'_>, band: Band, px_per_unit: f32) -> Option<Patch> {
    let width = band.width.max(2.0);
    let fuzz = 0.3 * width;
    let reach = width * 0.6 + fuzz;
    let centre = band.inner + width / 2.0;
    let (bx, by, bw, bh) = bounds(c, centre - reach - 2.0, centre + reach + 2.0)?;
    let (w, h) = c.size;
    let curves = levels(c.d, w, h, -centre);
    if curves.is_empty() {
        return None;
    }
    let unit = f64::from(px_per_unit.max(1e-3));
    let mut acc = vec![[0.0f32; 4]; bw * bh];
    let [r, g, b, a] = c.color;
    let tint = |shade: f32, alpha: f32| {
        [
            (r * shade).min(1.0) * alpha,
            (g * shade).min(1.0) * alpha,
            (b * shade).min(1.0) * alpha,
            alpha,
        ]
    };
    // The halo of fuzz around the cord: fine loose fibres, lighter than it.
    for y in 0..bh {
        for x in 0..bw {
            let (gx, gy) = (bx + x, by + y);
            let across = (-c.d[gy * w + gx] - centre).abs();
            // The body of the cord, in the shade of its creases, so no
            // ground shows between the loops.
            let body = smoothstep(width * 0.44, width * 0.36, across);
            if body > 0.0 {
                over(&mut acc[y * bw + x], tint(0.62, body));
            }
            let off = across - width * 0.45;
            if off <= 0.0 || off >= fuzz {
                continue;
            }
            let (u, v) = (c.doc_at)(gx as f64 + 0.5, gy as f64 + 0.5);
            let hair = fbm(c.seed ^ 0x77, u * unit / 0.5, v * unit / 0.5, 3);
            let fade = 1.0 - off / fuzz;
            let f = smoothstep(0.4, 0.68, hair) * fade * fade.sqrt() * 0.75;
            if f > 0.0 {
                over(&mut acc[y * bw + x], tint(1.12, f));
            }
        }
    }
    let wd = f64::from(width);
    // Each loop: an elongated rounded lobe, leaning away from the middle.
    let (sx, sy) = (wd * 0.42, wd * 0.24);
    let light = (-0.4_f32, -0.65_f32, 0.65_f32);
    for curve in &curves {
        for (k, ((px, py), (tx, ty))) in along(curve, wd * 0.22).into_iter().enumerate() {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let (nx, ny) = (-ty, tx);
            // The lobe sits on its side of the cord and leans forwards.
            let (cx, cy) = (px + nx * side * wd * 0.16, py + ny * side * wd * 0.16);
            let lean = side * 0.7;
            let (cs, sn) = (lean.cos(), lean.sin());
            let (ax, ay) = (tx * cs - ty * sn, tx * sn + ty * cs);
            let (mx, my) = (-ay, ax);
            let r_out = sx * 1.1;
            let x0 = (cx - r_out).floor().max(bx as f64);
            let y0 = (cy - r_out).floor().max(by as f64);
            let x1 = (cx + r_out).ceil().min((bx + bw) as f64);
            let y1 = (cy + r_out).ceil().min((by + bh) as f64);
            let mut gy = y0;
            while gy < y1 {
                let mut gx = x0;
                while gx < x1 {
                    let (dx, dy) = (gx + 0.5 - cx, gy + 0.5 - cy);
                    let (eu, ev) = ((dx * ax + dy * ay) / sx, (dx * mx + dy * my) / sy);
                    let rr = (eu * eu + ev * ev) as f32;
                    if rr < 1.0 {
                        let hgt = (1.0 - rr).sqrt();
                        let (nu, nv) = (eu as f32, ev as f32);
                        let nrm = (
                            nu * 0.6 * ax as f32 + nv * mx as f32,
                            nu * 0.6 * ay as f32 + nv * my as f32,
                            hgt,
                        );
                        let len = (nrm.0 * nrm.0 + nrm.1 * nrm.1 + nrm.2 * nrm.2)
                            .sqrt()
                            .max(1e-6);
                        let lambert =
                            ((nrm.0 * light.0 + nrm.1 * light.1 + nrm.2 * light.2) / len).max(0.0);
                        // Fine fibres along the lobe, and its matte grain.
                        let (u, v) = (c.doc_at)(gx + 0.5, gy + 0.5);
                        let grain = fbm(c.seed ^ 0x66, u * unit / 1.2, v * unit / 1.2, 2) - 0.5;
                        let strands = (ev as f32 * 9.0 + grain * 3.0).sin() * 0.04;
                        // Soft light, and a dark crease where lobes meet.
                        let crease = 0.62 + 0.38 * smoothstep(0.0, 0.55, hgt);
                        let shade = (0.7 + 0.42 * lambert + strands + grain * 0.08) * crease;
                        let edge = smoothstep(1.0, 0.86, rr);
                        let (ix, iy) = (gx as usize - bx, gy as usize - by);
                        over(&mut acc[iy * bw + ix], tint(shade, edge));
                    }
                    gx += 1.0;
                }
                gy += 1.0;
            }
        }
    }
    let mut rgba = vec![0u8; bw * bh * 4];
    for (px, cell) in rgba.chunks_exact_mut(4).zip(&acc) {
        px.copy_from_slice(&[
            byte(cell[0] * a),
            byte(cell[1] * a),
            byte(cell[2] * a),
            byte(cell[3] * a),
        ]);
    }
    Some(Patch {
        x: bx,
        y: by,
        w: bw,
        h: bh,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The signed distance of a disc of radius `r` at the middle of an
    /// `n` grid, positive inside.
    fn disc(n: usize, r: f32) -> Vec<f32> {
        let c = n as f32 / 2.0;
        (0..n * n)
            .map(|i| {
                let (x, y) = ((i % n) as f32 + 0.5 - c, (i / n) as f32 + 0.5 - c);
                r - x.hypot(y)
            })
            .collect()
    }

    fn canvas<'a>(
        d: &'a [f32],
        n: usize,
        doc_at: &'a dyn Fn(f64, f64) -> (f64, f64),
    ) -> Canvas<'a> {
        Canvas {
            d,
            size: (n, n),
            doc_at,
            color: [1.0, 1.0, 1.0, 1.0],
            seed: 7,
        }
    }

    fn alpha(p: &Patch, x: usize, y: usize) -> u8 {
        p.rgba[((y - p.y) * p.w + (x - p.x)) * 4 + 3]
    }

    // S125-20: torn paper covers its band, leaves the person and the far
    // ground clear, and its outer edge is torn: not at one distance.
    #[test]
    fn s125_20_torn_paper() {
        let n = 200;
        let d = disc(n, 40.0);
        let at = |x: f64, y: f64| (x, y);
        let c = canvas(&d, n, &at);
        let band = Band {
            inner: 6.0,
            width: 20.0,
        };
        let p = torn_paper(&c, band, 1.0).expect("a patch");
        // Inside the person, and far out: nothing.
        assert_eq!(alpha(&p, 100, 75), 0);
        // In the middle of the band, all around: paper.
        let mut covered = 0;
        for k in 0..36 {
            let t = k as f64 / 36.0 * std::f64::consts::TAU;
            let r = 40.0 + 6.0 + 10.0;
            let (x, y) = (100.0 + r * t.cos(), 100.0 + r * t.sin());
            covered += usize::from(alpha(&p, x as usize, y as usize) > 200);
        }
        assert!(covered >= 30, "{covered}");
        // Irregular, not a ripple: the solid strip is far wider in some
        // parts than in others, by more than half its width.
        let widths: Vec<f64> = (0..180)
            .map(|k| {
                let t = k as f64 / 180.0 * std::f64::consts::TAU;
                let at = |r: f64| {
                    let (x, y) = (100.0 + r * t.cos(), 100.0 + r * t.sin());
                    alpha(&p, x as usize, y as usize)
                };
                let mut r = 40.0;
                while r < 95.0 && at(r) <= 240 {
                    r += 0.25;
                }
                let start = r;
                while r < 95.0 && at(r) > 240 {
                    r += 0.25;
                }
                r - start
            })
            .collect();
        let (lo, hi) = widths
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), r| (a.min(*r), b.max(*r)));
        assert!(hi - lo > 12.0, "{lo} {hi}");
        // The same paper again.
        assert_eq!(torn_paper(&c, band, 1.0), Some(p));
    }

    // S125-21: the yarn runs along the middle of its band, with light and
    // shade, and leaves the person clear.
    #[test]
    fn s125_21_yarn() {
        let n = 200;
        let d = disc(n, 40.0);
        let at = |x: f64, y: f64| (x, y);
        let mut c = canvas(&d, n, &at);
        c.color = [0.78, 0.67, 0.91, 1.0];
        let band = Band {
            inner: 6.0,
            width: 16.0,
        };
        let p = yarn(&c, band, 1.0).expect("a patch");
        assert_eq!(alpha(&p, 100, 70), 0);
        // On the middle of the band, all around: yarn.
        let mut covered = 0;
        let mut lights = Vec::new();
        for k in 0..36 {
            let t = k as f64 / 36.0 * std::f64::consts::TAU;
            let (x, y) = (100.0 + 54.0 * t.cos(), 100.0 + 54.0 * t.sin());
            let (x, y) = (x as usize, y as usize);
            if alpha(&p, x, y) > 200 {
                covered += 1;
                lights.push(p.rgba[((y - p.y) * p.w + (x - p.x)) * 4]);
            }
        }
        assert!(covered >= 30, "{covered}");
        let (lo, hi) = (lights.iter().min().unwrap(), lights.iter().max().unwrap());
        assert!(hi - lo > 30, "shaded plies: {lo} {hi}");
    }

    // S125-24: the photo of a yarn is laid along the middle of the band:
    // across it, its rows follow the distance from the edge; along it, its
    // columns follow the curve, and the ring closes without a jump.
    #[test]
    fn s125_24_a_yarn_strip_along_the_line() {
        let n = 200;
        let d = disc(n, 40.0);
        let at = |x: f64, y: f64| (x, y);
        let c = canvas(&d, n, &at);
        // A strip of 8 × 4: opaque, its columns black and white in turn,
        // its top and bottom rows clear (the fuzz).
        let (sw, sh) = (8usize, 4usize);
        let mut px = vec![0u8; sw * sh * 4];
        for y in 1..3 {
            for x in 0..sw {
                let v = if x % 2 == 0 { 255 } else { 0 };
                px[(y * sw + x) * 4..][..4].copy_from_slice(&[v, v, v, 255]);
            }
        }
        let strip = Strip {
            size: (sw, sh),
            rgba: &px,
            core: 0.5,
        };
        let band = Band {
            inner: 6.0,
            width: 16.0,
        };
        let p = yarn_strip(&c, band, &strip).expect("a patch");
        // The middle of the band all around is yarn; the person is clear.
        let mut lights = Vec::new();
        for k in 0..360 {
            let t = f64::from(k) / 360.0 * std::f64::consts::TAU;
            let (x, y) = (100.0 + 54.0 * t.cos(), 100.0 + 54.0 * t.sin());
            let (x, y) = (x as usize, y as usize);
            assert!(alpha(&p, x, y) > 200, "{k}");
            lights.push(p.rgba[((y - p.y) * p.w + (x - p.x)) * 4]);
        }
        assert_eq!(alpha(&p, 100, 75), 0);
        // Along it, light and dark in turn: the columns follow the curve.
        let flips = lights
            .windows(2)
            .filter(|w| (w[0] > 128) != (w[1] > 128))
            .count();
        assert!(flips > 20, "{flips}");
    }

    // A silhouette with nothing on the grid gives no patch.
    #[test]
    fn nothing_to_draw() {
        let d = vec![-500.0f32; 16];
        let at = |x: f64, y: f64| (x, y);
        let c = canvas(&d, 4, &at);
        let band = Band {
            inner: 2.0,
            width: 4.0,
        };
        assert_eq!(torn_paper(&c, band, 1.0), None);
        assert_eq!(yarn(&c, band, 1.0), None);
    }
}
