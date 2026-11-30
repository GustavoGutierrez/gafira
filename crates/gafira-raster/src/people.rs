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
        band.inner + width + wander + fibres,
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
            let core0 = band.inner + n(0x11, tear, 4) * wander * 0.5;
            let core1 = band.inner + width + n(0x22, tear, 5) * wander;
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

/// «Hilo de lana»: a twisted yarn along the middle of the band, its plies
/// slanted across it, lit from the top left, with a fuzz of fibres.
#[must_use]
pub fn yarn(c: &Canvas<'_>, band: Band, px_per_unit: f32) -> Option<Patch> {
    let width = band.width.max(2.0);
    let fuzz = 0.22 * width;
    let reach = width * 0.6 + fuzz;
    let centre = band.inner + width / 2.0;
    let (bx, by, bw, bh) = bounds(c, centre - reach - 2.0, centre + reach + 2.0)?;
    let (w, h) = c.size;
    let curves = levels(c.d, w, h, -centre);
    if curves.is_empty() {
        return None;
    }
    let unit = f64::from(px_per_unit.max(1e-3));
    // Premultiplied colour and alpha, as floats, laid one ply over another.
    let mut acc = vec![[0.0f32; 4]; bw * bh];
    let [r, g, b, a] = c.color;
    let (sx, sy) = (f64::from(width) * 0.46, f64::from(width) * 0.2);
    let slant = 0.75_f64;
    let light = (-0.45_f32, -0.6_f32, 0.66_f32);
    for curve in &curves {
        for ((px, py), (tx, ty)) in along(curve, f64::from(width) * 0.3) {
            // The ply runs slanted across the yarn.
            let (cs, sn) = (slant.cos(), slant.sin());
            let (ax, ay) = (tx * cs - ty * sn, tx * sn + ty * cs);
            let (nx, ny) = (-ay, ax);
            let r_out = sx.max(sy) * 1.35;
            let (x0, x1) = ((px - r_out).floor().max(bx as f64), (px + r_out).ceil());
            let (y0, y1) = ((py - r_out).floor().max(by as f64), (py + r_out).ceil());
            let (x1, y1) = (x1.min((bx + bw) as f64), y1.min((by + bh) as f64));
            let mut gy = y0;
            while gy < y1 {
                let mut gx = x0;
                while gx < x1 {
                    let (dx, dy) = (gx + 0.5 - px, gy + 0.5 - py);
                    let (eu, ev) = ((dx * ax + dy * ay) / sx, (dx * nx + dy * ny) / sy);
                    let rr = (eu * eu + ev * ev) as f32;
                    let (ix, iy) = (gx as usize - bx, gy as usize - by);
                    let cell = &mut acc[iy * bw + ix];
                    if rr < 1.0 {
                        // The ply as a rounded cord: its normal, its light.
                        let hgt = (1.0 - rr).sqrt();
                        let (nu, nv) = (eu as f32, ev as f32);
                        let n = (
                            nu * ax as f32 + nv * nx as f32,
                            nu * ay as f32 + nv * ny as f32,
                            hgt,
                        );
                        let len = (n.0 * n.0 + n.1 * n.1 + n.2 * n.2).sqrt().max(1e-6);
                        let lambert =
                            ((n.0 * light.0 + n.1 * light.1 + n.2 * light.2) / len).max(0.0);
                        let (u, v) = (c.doc_at)(gx + 0.5, gy + 0.5);
                        let fibre =
                            fbm(c.seed ^ 0x66, u * unit / 1.5, v * unit / 1.5, 2) * 0.12 - 0.06;
                        let shade = (0.45 + 0.6 * lambert + fibre) * (0.7 + 0.3 * hgt);
                        let edge = smoothstep(1.0, 0.82, rr);
                        let src = [
                            (r * shade).min(1.0) * edge,
                            (g * shade).min(1.0) * edge,
                            (b * shade).min(1.0) * edge,
                            edge,
                        ];
                        for k in 0..4 {
                            cell[k] = src[k] + cell[k] * (1.0 - edge);
                        }
                    } else if rr < 1.8 {
                        // Fuzz: loose fibres around the ply.
                        let (u, v) = (c.doc_at)(gx + 0.5, gy + 0.5);
                        let hair = fbm(c.seed ^ 0x77, u * unit / 0.6, v * unit / 0.6, 2);
                        let f = smoothstep(0.6, 0.85, hair) * (1.8 - rr) / 0.8 * 0.45;
                        if f > 0.0 {
                            let src = [r * 0.95 * f, g * 0.95 * f, b * 0.95 * f, f];
                            for k in 0..4 {
                                cell[k] = src[k] + cell[k] * (1.0 - f);
                            }
                        }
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
        // The outer edge: where the paper ends varies around the disc.
        let ends: Vec<f64> = (0..72)
            .map(|k| {
                let t = k as f64 / 72.0 * std::f64::consts::TAU;
                let mut r = 46.0;
                while r < 90.0 {
                    let (x, y) = (100.0 + r * t.cos(), 100.0 + r * t.sin());
                    if alpha(&p, x as usize, y as usize) < 100 {
                        break;
                    }
                    r += 0.5;
                }
                r
            })
            .collect();
        let (lo, hi) = ends
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), r| (a.min(*r), b.max(*r)));
        assert!(hi - lo > 4.0, "{lo} {hi}");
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
