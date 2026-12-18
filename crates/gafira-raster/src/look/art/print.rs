//! The print media of spec 139: engraving, scratchboard, woodcut,
//! editorial halftone and noir ink. Each one returns the drawing in
//! straight linear RGB.

use std::collections::VecDeque;

use gafira_doc::ImageArt;

use super::field::{
    EPS, Flow, Plane, bilateral, edges, flow, gauss, gauss_by, gradient, mix, sat, smooth,
};
use super::lines::{Mark, Pt, Stroke, draw_marks, draw_strokes};
use super::media::{Photo, Rgb, seeded, share};
use super::technical::{INK, PAPER, Trace, base, hash, paint, radius, trace};

/// The angle lines take where the photo shows no direction (§2).
const REST: f32 = 0.61; // 35°

/// The masses: the lightness with a wide edge-preserving smoothing, `B`
/// (§2).
fn masses(photo: &Photo) -> Plane {
    bilateral(&photo.lab, &photo.alpha, photo.px(6.0).max(0.8), 0.1).l
}

/// The direction lines follow, from the tangent of the edges of `ls`.
fn direction(photo: &Photo, ls: &Plane) -> Flow {
    flow(ls, photo.px(3.5).max(1.0), photo.anchor.unit, REST)
}

/// How lines are traced along a flow.
struct Tracing<'a> {
    field: &'a Flow,
    /// Turned from the flow by this many radians.
    turn: f32,
    /// The distance between lines, in pixels.
    gap: f32,
    /// How far a line runs each way from its seed, in pixels: the least and
    /// the most, each line taking its own between them.
    reach: (f32, f32),
    /// Where a line has to stop.
    stop: &'a (dyn Fn(f32, f32) -> bool + Sync),
    seed: u64,
}

/// A traced line: its points in pixels.
type Line = Vec<Pt>;

/// The points traced so far, in cells of a grid, for the distance checks.
struct Taken {
    cell: f32,
    cols: usize,
    rows: usize,
    /// Each point: its line, its place along the line and where it is.
    cells: Vec<Vec<(u32, i32, Pt)>>,
}

impl Taken {
    fn new(w: usize, h: usize, cell: f32) -> Self {
        // Whole cells over the picture: the casts keep the count.
        let cols = (w as f32 / cell).ceil() as usize + 2;
        let rows = (h as f32 / cell).ceil() as usize + 2;
        Self {
            cell,
            cols,
            rows,
            cells: vec![Vec::new(); cols * rows],
        }
    }

    fn slot(&self, p: Pt) -> (isize, isize) {
        // Points within a cell of the picture: the casts are small.
        (
            ((p.0 + 0.5) / self.cell).floor() as isize + 1,
            ((p.1 + 0.5) / self.cell).floor() as isize + 1,
        )
    }

    fn add(&mut self, line: u32, at: i32, p: Pt) {
        let (cx, cy) = self.slot(p);
        if cx >= 0 && cy >= 0 && (cx as usize) < self.cols && (cy as usize) < self.rows {
            self.cells[cy as usize * self.cols + cx as usize].push((line, at, p));
        }
    }

    /// Whether a point closer than `r` belongs to another line, or to line
    /// `line` more than `apart` steps from `at`.
    fn near(&self, p: Pt, r: f32, line: u32, at: i32, apart: i32) -> bool {
        let (cx, cy) = self.slot(p);
        let r2 = r * r;
        for y in cy - 1..=cy + 1 {
            for x in cx - 1..=cx + 1 {
                if x < 0 || y < 0 || x as usize >= self.cols || y as usize >= self.rows {
                    continue;
                }
                for (l, k, q) in &self.cells[y as usize * self.cols + x as usize] {
                    let d2 = (q.0 - p.0).powi(2) + (q.1 - p.1).powi(2);
                    if d2 < r2 && (*l != line || (k - at).abs() > apart) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

/// Evenly spaced lines along the flow (§3.1): seeds from a grid anchored to
/// the photo, in a fixed order, each one far enough from the lines already
/// traced; every line followed both ways by midpoint steps until it leaves
/// the picture, meets `stop`, comes near another line or itself, or is
/// long enough.
fn streamlines(photo: &Photo, how: &Tracing) -> Vec<Line> {
    let (w, h) = (photo.w(), photo.h());
    let unit = photo.anchor.unit;
    let step = (0.8 * unit).clamp(0.6, 2.0);
    let test = 0.5 * how.gap;
    let apart = (2.0 * test / step).ceil() as i32 + 2;
    let mut taken = Taken::new(w, h, (0.8 * how.gap).max(test));
    let dir = |x: f32, y: f32| {
        let c = how.field.c2.sample(x, y);
        let s = how.field.s2.sample(x, y);
        let theta = if c.hypot(s) > 1e-3 {
            0.5 * s.atan2(c)
        } else {
            REST
        } + how.turn;
        (theta.cos(), theta.sin())
    };
    let inside =
        |p: Pt| p.0 >= -0.5 && p.1 >= -0.5 && p.0 <= w as f32 - 0.5 && p.1 <= h as f32 - 0.5;
    // Candidate seeds on a grid of the photo, a third of the gap apart.
    let grid = f64::from(0.33 * how.gap / unit);
    let (ox, oy) = photo.anchor.origin;
    let u = f64::from(unit);
    let span = |o: f64, n: usize| {
        (
            ((o / u) / grid).floor() as i64 - 1,
            (((o + n as f64) / u) / grid).ceil() as i64 + 1,
        )
    };
    let (i0, i1) = span(ox, w);
    let (j0, j1) = span(oy, h);
    let mut lines: Vec<Line> = Vec::new();
    for j in j0..=j1 {
        for i in i0..=i1 {
            let jx = f64::from(hash(how.seed, i, j, 1));
            let jy = f64::from(hash(how.seed, i, j, 2));
            let seed = (
                ((i as f64 + jx) * grid * u - ox - 0.5) as f32,
                ((j as f64 + jy) * grid * u - oy - 0.5) as f32,
            );
            if !inside(seed) || (how.stop)(seed.0, seed.1) {
                continue;
            }
            let id = lines.len() as u32;
            if taken.near(seed, 0.8 * how.gap, u32::MAX, 0, 0) {
                continue;
            }
            let reach = mix(how.reach.0, how.reach.1, hash(how.seed, i, j, 3));
            let start = dir(seed.0, seed.1);
            let mut halves: [Vec<Pt>; 2] = [Vec::new(), Vec::new()];
            taken.add(id, 0, seed);
            for (side, sign) in [1.0_f32, -1.0].into_iter().enumerate() {
                let mut q = seed;
                let mut prev = (sign * start.0, sign * start.1);
                let mut run = 0.0;
                let mut at = 0_i32;
                while run < reach {
                    let orient = |v: (f32, f32), p: (f32, f32)| {
                        if v.0 * p.0 + v.1 * p.1 < 0.0 {
                            (-v.0, -v.1)
                        } else {
                            v
                        }
                    };
                    let v0 = orient(dir(q.0, q.1), prev);
                    let mid = (q.0 + 0.5 * step * v0.0, q.1 + 0.5 * step * v0.1);
                    let vm = orient(dir(mid.0, mid.1), v0);
                    let next = (q.0 + step * vm.0, q.1 + step * vm.1);
                    at += if side == 0 { 1 } else { -1 };
                    if !inside(next)
                        || (how.stop)(next.0, next.1)
                        || taken.near(next, test, id, at, apart)
                    {
                        break;
                    }
                    taken.add(id, at, next);
                    halves[side].push(next);
                    prev = vm;
                    q = next;
                    run += step;
                }
            }
            let [ahead, behind] = halves;
            let mut line: Line = behind.into_iter().rev().collect();
            line.push(seed);
            line.extend(ahead);
            lines.push(line);
        }
    }
    lines
}

/// The distance between the lines of `lines` around each pixel, in pixels:
/// measured from their length per area, so that the tone follows the
/// lines actually traced and not the gap asked for (§3.2).
fn spacing(w: usize, h: usize, lines: &[Line], gap: f32) -> Plane {
    let strokes: Vec<Stroke> = lines.iter().map(|l| Stroke::line(l, 0.5, 1.0)).collect();
    let length = gauss(&draw_strokes(w, h, &strokes), (1.5 * gap).max(1.0));
    length.map(move |per_px| (1.0 / per_px.max(EPS)).clamp(0.5 * gap, 2.5 * gap))
}

/// The share of a line from its nearer end, in pixels, for fading the ends.
fn from_end(k: usize, n: usize, step: f32) -> f32 {
    k.min(n.saturating_sub(1 + k)) as f32 * step
}

/// The length of each step of a traced line, in pixels.
fn step_of(line: &Line) -> f32 {
    match line.as_slice() {
        [a, b, ..] => (b.0 - a.0).hypot(b.1 - a.1),
        _ => 1.0,
    }
}

/// Where the lines of `photo` stop: off the photo, and across `wall`.
fn stops<'a>(
    photo: &'a Photo,
    wall: &'a Plane,
    most: f32,
) -> impl Fn(f32, f32) -> bool + Sync + 'a {
    let opaque = photo.alpha.v.iter().all(|a| *a >= 1.0);
    move |x, y| (!opaque && photo.alpha.nearest(x, y) < 0.05) || wall.nearest(x, y) > most
}

/// Engraving (§3): families of long curved lines that follow the picture,
/// one in the middle tones and the crossing ones in the shadows, as much
/// ink as the tone asks for, and a touch of the contours.
pub(super) fn engraving(photo: &Photo, art: &ImageArt) -> Rgb {
    let density = share(art.primary);
    let weight = share(art.secondary);
    let cross = 2.0 * share(art.grain);
    let (w, h) = (photo.w(), photo.h());
    let ls = base(photo);
    let b = masses(photo);
    let lift = mix(0.8, 1.2, density);
    let field = direction(photo, &ls);
    let e = edges(&ls, &photo.alpha, photo.px(1.0).max(0.6), &field.sure);
    // The ink each family lays (§3.2).
    let [a1, a2, a3] = super::field::planes(w, h, |i| {
        let target = 0.76 * smooth(0.09, 0.92, (1.0 - b.v[i]) * lift).powf(1.15);
        let first = target.min(0.32);
        let rest = sat((target - first) / (1.0 - first).max(EPS));
        let second = rest.min(0.42);
        let third = sat((rest - second) / (1.0 - second).max(EPS));
        [first, sat(second * cross), sat(third * cross)]
    });
    let gap = photo.px(mix(6.5, 4.5, density));
    let hatching = if gap < 2.5 {
        // Lines closer than the pixels show: their tone.
        Plane::from_fn(w, h, |x, y| {
            let i = y * w + x;
            1.0 - (1.0 - a1.v[i]) * (1.0 - a2.v[i]) * (1.0 - a3.v[i])
        })
    } else {
        let stop = stops(photo, &e, 0.85);
        // Up to the middle Grosor makes the thinnest lines finer; past it
        // lines widen and grow lighter, keeping the tone.
        let grow = 1.0 + 1.6 * (weight - 0.5).max(0.0);
        let thinnest = photo.px(mix(0.25, 0.6, weight)).max(0.35);
        let mut open = Plane::from_fn(w, h, |_, _| 1.0);
        let families = [(0.0_f32, &a1), (50.0, &a2), (-45.0, &a3)];
        for (k, (turn, a)) in families.into_iter().enumerate() {
            if a.v.iter().all(|v| *v <= 0.002) {
                continue;
            }
            let lines = streamlines(
                photo,
                &Tracing {
                    field: &field,
                    turn: turn.to_radians(),
                    gap,
                    reach: (photo.px(45.0), photo.px(70.0)),
                    stop: &stop,
                    seed: seeded(art, 61 + k as u64),
                },
            );
            let apart = spacing(w, h, &lines, gap);
            let fade = photo.px(3.0).max(1.0);
            let marks: Vec<Vec<Mark>> = lines
                .iter()
                .map(|line| {
                    let step = step_of(line);
                    line.iter()
                        .enumerate()
                        .map(|(n, p)| {
                            let s = apart.sample(p.0, p.1);
                            let want = s * a.sample(p.0, p.1);
                            let width = (grow * want).clamp(thinnest, 0.95 * s);
                            let ends = smooth(0.0, fade, from_end(n, line.len(), step));
                            Mark {
                                p: *p,
                                r: 0.5 * width,
                                a: sat(want / width.max(EPS)) * mix(0.35, 1.0, ends),
                            }
                        })
                        .collect()
                })
                .collect();
            let cover = draw_marks(w, h, &marks);
            open = open.zip(&cover, |o, c| o * (1.0 - c));
        }
        open.map(|o| 1.0 - o)
    };
    let ink = hatching.zip(&e, |a, e| 1.0 - (1.0 - a) * (1.0 - 0.25 * e));
    paint(PAPER, INK, &ink)
}

/// Light lines on the light side of the edges: the difference of two
/// Gaussians that is positive where a pixel is lighter than around it
/// (§4, item 1).
fn light_ridges(photo: &Photo, ls: &Plane) -> Plane {
    let ridge = |s: f32| {
        let near = gauss_by(ls, &photo.alpha, photo.px(s).max(0.5));
        let far = gauss_by(ls, &photo.alpha, photo.px(1.6 * s).max(0.8));
        near.zip(&far, |a, b| (a - b).max(0.0))
    };
    ridge(0.7)
        .zip(&ridge(1.4), |a, b| a.max(0.8 * b))
        .map(|v| smooth(0.006, 0.035, v))
}

/// Scratchboard (§4): black, with short white lines scraped along the
/// form where it is lit, light edges and a few large lights.
pub(super) fn scratchboard(photo: &Photo, art: &ImageArt) -> Rgb {
    let lit = share(art.primary);
    let scrape = share(art.secondary);
    let contrast = share(art.grain);
    let (w, h) = (photo.w(), photo.h());
    let ls = base(photo);
    let b = masses(photo);
    let gamma = mix(0.9, 1.6, contrast);
    let u = b.map(|b| smooth(0.22, 0.92, b).powf(gamma));
    let ridges = light_ridges(photo, &ls);
    let fibre = photo.noise(seeded(art, 41), &[9.0, 3.0]);
    let gap = photo.px(mix(7.0, 4.0, scrape));
    let amount = mix(0.35, 1.3, scrape);
    let scratches = if gap < 2.5 {
        u.map(|u| sat(mix(0.45, 1.4, u) / mix(7.0, 4.0, scrape)))
    } else {
        let field = direction(photo, &ls);
        let none = Plane::from_fn(w, h, |_, _| 0.0);
        let stop = stops(photo, &none, 1.0);
        let lines = streamlines(
            photo,
            &Tracing {
                field: &field,
                turn: 0.0,
                gap,
                reach: (photo.px(6.0), photo.px(20.0)),
                stop: &stop,
                seed: seeded(art, 42),
            },
        );
        let marks: Vec<Vec<Mark>> = lines
            .iter()
            .map(|line| {
                let step = step_of(line);
                let half = 0.5 * step * line.len() as f32;
                line.iter()
                    .enumerate()
                    .map(|(n, p)| {
                        let k = 0.65 + 0.35 * fibre.sample(p.0, p.1);
                        let width = photo.px(mix(0.45, 1.4, u.sample(p.0, p.1))) * k;
                        // A scratch is widest in its middle.
                        let taper = sat(from_end(n, line.len(), step) / (0.4 * half).max(EPS));
                        Mark {
                            p: *p,
                            r: 0.5 * width * mix(0.3, 1.0, taper),
                            a: 1.0,
                        }
                    })
                    .collect()
            })
            .collect();
        draw_marks(w, h, &marks)
    };
    let edge = mix(0.3, 1.2, lit);
    let start = (0.72 + 0.4 * (0.5 - lit) + 0.1 * (0.5 - contrast)).clamp(0.4, 0.92);
    let light = Plane::from_fn(w, h, |x, y| {
        let i = y * w + x;
        let u = u.v[i];
        let k = 0.65 + 0.35 * fibre.v[i];
        let lines = sat(amount * smooth(0.18, 0.82, u) * scratches.v[i] * k);
        let rim = sat(edge * smooth(0.08, 0.5, u) * ridges.v[i]);
        let shine = 0.9 * smooth(start, 0.98, u);
        1.0 - (1.0 - lines) * (1.0 - rim) * (1.0 - shine)
    });
    paint(INK, PAPER, &light)
}

/// Woodcut (§5): black masses cut at a slightly wandering threshold, with
/// broad white cuts along the form in the middle shadows; the deepest
/// black stays whole.
pub(super) fn woodcut(photo: &Photo, art: &ImageArt) -> Rgb {
    let blacks = share(art.primary);
    let carving = share(art.secondary);
    let texture = share(art.grain);
    let (w, h) = (photo.w(), photo.h());
    let ls = base(photo);
    // The masses with some of the detail back, so a face keeps its features.
    let d = masses(photo).zip(&ls, |b, l| 1.0 - mix(b, l, 0.4));
    let field = direction(photo, &ls);
    let outline = contours(photo, &ls, 0.35, 1.6);
    let wander = [
        photo.noise(seeded(art, 51), &[40.0, 14.0]),
        photo.noise(seeded(art, 52), &[40.0, 14.0]),
    ];
    let grain = photo.noise(seeded(art, 53), &[6.0, 2.5]);
    let contour = super::field::broad_edges(&ls, &photo.alpha, photo.px(1.5).max(0.6));
    let (gx, gy) = gradient(&d, 1.0);
    let amp = photo.px(1.0);
    let t = mix(0.62, 0.46, blacks);
    let printed = Plane::from_fn(w, h, |x, y| {
        let i = y * w + x;
        let keep = 1.0 - contour.v[i];
        let dx = amp * (2.0 * wander[0].v[i] - 1.0) * keep;
        let dy = amp * (2.0 * wander[1].v[i] - 1.0) * keep;
        let dv = d.sample(x as f32 + dx, y as f32 + dy);
        let xi = 0.14 * texture * (grain.v[i] - 0.5) * smooth(0.3, 0.7, dv);
        let delta = (0.8 * gx.v[i].hypot(gy.v[i])).clamp(0.002, 0.035);
        smooth(t - delta, t + delta, dv + xi)
    });
    let gap = photo.px(mix(16.0, 9.0, carving));
    let wide = mix(1.4, 4.0, carving);
    let cuts = if carving <= 0.0 {
        Plane::from_fn(w, h, |_, _| 0.0)
    } else if gap < 3.0 {
        Plane::from_fn(w, h, |_, _| 0.6 * wide / mix(16.0, 9.0, carving))
    } else {
        let stop = stops(photo, &contour, 0.9);
        let lines = streamlines(
            photo,
            &Tracing {
                field: &field,
                turn: 0.0,
                gap,
                reach: (photo.px(7.5), photo.px(27.5)),
                stop: &stop,
                seed: seeded(art, 54),
            },
        );
        let marks: Vec<Vec<Mark>> = lines
            .iter()
            .map(|line| {
                let step = step_of(line);
                let half = 0.5 * step * line.len() as f32;
                line.iter()
                    .enumerate()
                    .map(|(n, p)| {
                        let taper = sat(from_end(n, line.len(), step) / (0.5 * half).max(EPS));
                        let jag = 0.75 + 0.5 * grain.sample(p.0, p.1);
                        Mark {
                            p: *p,
                            r: 0.5 * photo.px(wide) * jag * taper.sqrt(),
                            a: 1.0,
                        }
                    })
                    .collect()
            })
            .collect();
        draw_marks(w, h, &marks)
    };
    let ink = Plane::from_fn(w, h, |x, y| {
        let i = y * w + x;
        let dv = d.v[i];
        let cut = cuts.v[i] * smooth(0.37, 0.58, dv) * (1.0 - 0.85 * smooth(0.73, 0.95, dv));
        // The contours stay black, as the knife leaves them.
        (printed.v[i] * (1.0 - sat(cut))).max(outline.v[i])
    });
    paint(PAPER, INK, &ink)
}

/// The share of the cell `[−½, ½]²` within `u² + v² ≤ z`.
fn disc_area(z: f32) -> f32 {
    if z <= 0.0 {
        return 0.0;
    }
    let r = z.sqrt();
    if r <= 0.5 {
        std::f32::consts::PI * z
    } else if r >= std::f32::consts::FRAC_1_SQRT_2 {
        1.0
    } else {
        // The disc less the four caps beyond the sides.
        let cap = z * (0.5 / r).acos() - 0.5 * (z - 0.25).sqrt();
        std::f32::consts::PI * z - 4.0 * cap
    }
}

/// The `z` whose disc covers `q` of the cell: a dot of area `q` (§6,
/// item 2).
fn dot_for(q: f32) -> f32 {
    if q <= 0.0 {
        return -1.0;
    }
    if q >= 1.0 {
        return 1.0;
    }
    let (mut lo, mut hi) = (0.0_f32, 0.5_f32);
    for _ in 0..30 {
        let mid = 0.5 * (lo + hi);
        if disc_area(mid) < q {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Editorial halftone (§6): a screen of round dots fixed to the photo, one
/// per cell, each of the area of the mean darkness of its cell.
pub(super) fn halftone(photo: &Photo, art: &ImageArt) -> Rgb {
    let cell = mix(5.0, 18.0, share(art.primary));
    let angle = (90.0 * share(art.secondary)).to_radians();
    let gain = 2.0_f32.powf(2.0 * (share(art.grain) - 0.5));
    let (w, h) = (photo.w(), photo.h());
    let ls = base(photo);
    let unit = f64::from(photo.anchor.unit);
    let (ox, oy) = photo.anchor.origin;
    let (ca, sa) = (f64::from(angle.cos()), f64::from(angle.sin()));
    let s = f64::from(cell);
    // Reference pixels to cells and back.
    let to_cell = |rx: f64, ry: f64| ((ca * rx + sa * ry) / s, (-sa * rx + ca * ry) / s);
    let to_ref = |cx: f64, cy: f64| (s * (ca * cx - sa * cy), s * (sa * cx + ca * cy));
    let corners = [
        (0.0, 0.0),
        (w as f64, 0.0),
        (0.0, h as f64),
        (w as f64, h as f64),
    ];
    let (mut i0, mut i1, mut j0, mut j1) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
    for (x, y) in corners {
        let (cx, cy) = to_cell((x + ox) / unit, (y + oy) / unit);
        i0 = i0.min(cx.floor() as i64 - 1);
        i1 = i1.max(cx.ceil() as i64 + 1);
        j0 = j0.min(cy.floor() as i64 - 1);
        j1 = j1.max(cy.ceil() as i64 + 1);
    }
    let cols = (i1 - i0 + 1) as usize;
    let rows = (j1 - j0 + 1) as usize;
    // The size of the dot of each cell, from 4 × 4 samples of its darkness.
    let [zs, qs, _] = super::field::planes(cols, rows, |k| {
        let (i, j) = ((k % cols) as i64 + i0, (k / cols) as i64 + j0);
        let (mut sum, mut weight) = (0.0_f32, 0.0_f32);
        for b in 0..4 {
            for a in 0..4 {
                let (rx, ry) = to_ref(
                    i as f64 + (f64::from(a) + 0.5) / 4.0,
                    j as f64 + (f64::from(b) + 0.5) / 4.0,
                );
                let x = (rx * unit - ox - 0.5) as f32;
                let y = (ry * unit - oy - 0.5) as f32;
                if x < -0.5 || y < -0.5 || x > w as f32 - 0.5 || y > h as f32 - 0.5 {
                    continue;
                }
                let al = photo.alpha.sample(x, y);
                sum += al * (1.0 - ls.sample(x, y));
                weight += al;
            }
        }
        let q = if weight > 0.02 {
            let q = smooth(0.03, 0.97, sum / weight);
            if q <= 0.0 || q >= 1.0 {
                q
            } else {
                sat(0.5 + (q - 0.5) * gain)
            }
        } else {
            0.0
        };
        [dot_for(q), q, 0.0]
    });
    let at = |i: i64, j: i64| {
        let i = (i - i0).clamp(0, cols as i64 - 1) as usize;
        let j = (j - j0).clamp(0, rows as i64 - 1) as usize;
        j * cols + i
    };
    let seen = smooth(2.0, 4.0, cell * photo.anchor.unit);
    let ink = Plane::from_fn(w, h, |x, y| {
        let (mut on, mut mean) = (0.0_f32, 0.0_f32);
        for b in 0..4 {
            for a in 0..4 {
                let rx = (x as f64 + (f64::from(a) + 0.5) / 4.0 + ox) / unit;
                let ry = (y as f64 + (f64::from(b) + 0.5) / 4.0 + oy) / unit;
                let (cx, cy) = to_cell(rx, ry);
                let (fi, fj) = (cx.floor(), cy.floor());
                let k = at(fi as i64, fj as i64);
                let (u, v) = ((cx - fi - 0.5) as f32, (cy - fj - 0.5) as f32);
                if u * u + v * v <= zs.v[k] {
                    on += 1.0;
                }
                mean += qs.v[k];
            }
        }
        mix(mean / 16.0, on / 16.0, seen)
    });
    paint(PAPER, INK, &ink)
}

/// The pixels of a shadow: those dark beyond `high`, and those dark beyond
/// `low` joined to them without a sharp change of lightness (§7, item 1).
fn shadow(photo: &Photo, d: &Plane, ls: &Plane, (high, low): (f32, f32)) -> Plane {
    let (w, h) = (photo.w(), photo.h());
    let mut on = vec![false; w * h];
    let mut queue = VecDeque::new();
    for (i, v) in d.v.iter().enumerate() {
        if *v >= high && photo.alpha.v[i] > 0.05 {
            on[i] = true;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        let (x, y) = (i % w, i / w);
        let near = [
            (x > 0).then(|| i - 1),
            (x + 1 < w).then(|| i + 1),
            (y > 0).then(|| i - w),
            (y + 1 < h).then(|| i + w),
        ];
        for j in near.into_iter().flatten() {
            if !on[j]
                && d.v[j] >= low
                && photo.alpha.v[j] > 0.05
                && (ls.v[j] - ls.v[i]).abs() <= 0.15
            {
                on[j] = true;
                queue.push_back(j);
            }
        }
    }
    let mask = Plane {
        w,
        h,
        v: on.into_iter().map(|o| if o { 1.0 } else { 0.0 }).collect(),
    };
    gauss(&mask, photo.px(0.6).max(0.5)).map(|m| smooth(0.25, 0.75, m))
}

/// Traced contours (spec 138 §2.1): the lasting ones `heavy` reference
/// pixels wide, the lesser ones thinner and, with less `detail`, fewer.
fn contours(photo: &Photo, ls: &Plane, detail: f32, heavy: f32) -> Plane {
    let traced = trace(
        photo,
        ls,
        &Trace {
            fine: 0.9,
            coarse: 2.4,
            detail,
            straighten: 0.2,
        },
    );
    let shortest = mix(24.0, 6.0, detail);
    let strokes: Vec<Stroke> = traced
        .iter()
        .filter_map(|t| {
            if t.p >= 0.5 && t.long >= 12.0 {
                Some(Stroke::line(&t.pts, radius(photo, heavy), 1.0))
            } else if t.long >= shortest && t.e >= mix(0.7, 0.3, detail) {
                let alpha = mix(0.55, 1.0, detail);
                Some(Stroke::line(&t.pts, radius(photo, 0.55 * heavy), alpha))
            } else {
                None
            }
        })
        .collect();
    draw_strokes(photo.w(), photo.h(), &strokes)
}

/// Noir comic ink (§7): shadows grouped into solid black, strong outlines,
/// and the lights near the shadows left white.
pub(super) fn noir(photo: &Photo, art: &ImageArt) -> Rgb {
    let shadows = share(art.primary);
    let detail = share(art.secondary);
    let weight = share(art.grain);
    let (w, h) = (photo.w(), photo.h());
    let ls = base(photo);
    let d = masses(photo).map(|b| 1.0 - b);
    let shift = mix(0.12, -0.12, shadows);
    let mass = shadow(photo, &d, &ls, (0.66 + shift, 0.5 + shift));
    let outline = contours(photo, &ls, detail, mix(1.3, 2.8, weight));
    let near = gauss(&mass, photo.px(4.0).max(0.7));
    let ink = Plane::from_fn(w, h, |x, y| {
        let i = y * w + x;
        let black = 1.0 - (1.0 - mass.v[i]) * (1.0 - outline.v[i]);
        let shine = smooth(0.78, 0.96, ls.v[i]) * smooth(0.08, 0.6, near.v[i]) * 0.9;
        black * (1.0 - shine)
    });
    paint(PAPER, INK, &ink)
}
