//! «Reflejo» (spec 158): the layer of an element mirrored at the edge of
//! what it shows, in the element's own axes, so the reflection of a skewed
//! one follows its slanted edge.

use gafira_doc::{ReflectionFinish, ReflectionSide};

use rayon::prelude::*;

use super::soften::{Place, blurred, sample, smoothstep};

/// The coverage from which a pixel counts as part of what shows.
const SHOWS: f32 = 0.05;

/// The direction in the element's box that points most to `side` on the
/// page: along x or y, and forward or back.
fn way(place: &Place, side: ReflectionSide) -> (bool, f64) {
    let (px, py) = match side {
        ReflectionSide::Below => (0.0, 1.0),
        ReflectionSide::Above => (0.0, -1.0),
        ReflectionSide::Left => (-1.0, 0.0),
        ReflectionSide::Right => (1.0, 0.0),
    };
    let o = place.pixel(0.0, 0.0);
    let ends = [
        (true, place.pixel(1.0, 0.0)),
        (false, place.pixel(0.0, 1.0)),
    ];
    let mut best = (false, 1.0, f64::MIN);
    for (across, end) in ends {
        let (dx, dy) = (end.0 - o.0, end.1 - o.1);
        let along = (dx * px + dy * py) / dx.hypot(dy).max(1e-12);
        if along.abs() > best.2 + 1e-9 {
            best = (across, along.signum(), along.abs());
        }
    }
    (best.0, best.1)
}

/// The reflection of `rgba` (premultiplied linear), to be drawn behind it.
/// `None` when the layer shows nothing.
pub(crate) fn reflect(rgba: &[f32], place: &Place, finish: &ReflectionFinish) -> Option<Vec<f32>> {
    let (w, h) = (place.width, place.height);
    let (across, sign) = way(place, finish.side);
    let axes = |place: &Place, x: usize, y: usize| {
        let (u, v) = place.unit(x, y);
        let (lx, ly) = (u * place.size[0], v * place.size[1]);
        if across {
            (lx * sign, ly)
        } else {
            (ly * sign, lx)
        }
    };
    // Where what shows begins and ends on that axis, half a pixel past the
    // middle of its last pixels.
    let (mut first, mut last) = (f64::MAX, f64::MIN);
    for (i, px) in rgba.chunks_exact(4).enumerate() {
        if px[3] > SHOWS {
            let (d, _) = axes(place, i % w, i / w);
            first = first.min(d);
            last = last.max(d);
        }
    }
    if first > last {
        return None;
    }
    let half = 0.5 / place.scale.max(1e-9);
    let (first, last) = (first - half, last + half);
    let length = (last - first) * finish.length;
    let start = last + finish.gap;
    let side = if across { place.size[1] } else { place.size[0] };
    // With a blur, drawn past the layer as far as the blur reads: where the
    // page cuts a reflection its end does not fade.
    let pad = if finish.blur > 0.0 {
        (1.5 * finish.blur * place.scale).ceil() as usize + 1
    } else {
        0
    };
    let (wide, high) = (w + 2 * pad, h + 2 * pad);
    let m = place.to_local;
    let aside = pad as f64;
    let around = Place {
        width: wide,
        height: high,
        to_local: [
            m[0],
            m[1],
            m[2],
            m[3],
            m[4] - aside * (m[0] + m[2]),
            m[5] - aside * (m[1] + m[3]),
        ],
        ..*place
    };
    let along = |x: usize, y: usize| axes(&around, x, y);
    let mut out = vec![0.0f32; wide * high * 4];
    out.par_chunks_mut(wide * 4)
        .enumerate()
        .for_each(|(y, row)| {
            for x in 0..wide {
                let (d, c) = along(x, y);
                let deep = d - start;
                if deep < -half || deep > length + half {
                    continue;
                }
                let t = (deep / length.max(1e-9)).clamp(0.0, 1.0);
                // Water: rows moved aside, longer and wider waves farther off.
                let c = if finish.ripple > 0.0 {
                    let wave = (t.max(0.0) + 0.04).sqrt() * 42.0;
                    c + side * 0.035 * finish.ripple * (0.15 + 0.85 * t) * wave.sin()
                } else {
                    c
                };
                let from = (last - deep.max(0.0)) * sign;
                let (u, v) = if across {
                    (from / place.size[0].max(1e-9), c / place.size[1].max(1e-9))
                } else {
                    (c / place.size[0].max(1e-9), from / place.size[1].max(1e-9))
                };
                let (sx, sy) = place.pixel(u, v);
                let ends =
                    ((deep + half) / (2.0 * half)).min((length + half - deep) / (2.0 * half));
                let k = finish.opacity * (1.0 - finish.fade * smoothstep(t)) * ends.clamp(0.0, 1.0);
                let px = sample(rgba, w, h, sx, sy);
                for j in 0..4 {
                    row[x * 4 + j] = px[j] * k as f32;
                }
            }
        });
    if finish.blur > 0.0 {
        // Sharp where it touches, soft at its end.
        let soft = blurred(&out, wide, high, finish.blur * place.scale);
        out.par_chunks_mut(wide * 4)
            .zip(soft.par_chunks(wide * 4))
            .enumerate()
            .for_each(|(y, (row, soft))| {
                for x in 0..wide {
                    let t = smoothstep((along(x, y).0 - start) / length.max(1e-9) * 1.6) as f32;
                    for j in x * 4..x * 4 + 4 {
                        row[j] += (soft[j] - row[j]) * t;
                    }
                }
            });
        out = (0..h)
            .flat_map(|y| {
                let from = ((y + pad) * wide + pad) * 4;
                out[from..from + w * 4].iter().copied()
            })
            .collect();
    }
    Some(out)
}

/// How far a reflection reaches past the box of the element on the page,
/// `extent` wide and high, document units.
pub(crate) fn reach(finish: &ReflectionFinish, extent: [f64; 2]) -> [f64; 2] {
    let past = finish.gap.max(0.0) + 1.5 * finish.blur + 2.0;
    // A slanted element carries its reflection aside too, no farther than
    // its own box reaches.
    extent.map(|side| side * finish.length + past)
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = 60;

    /// A layer of 60 × 60 with what `shows`, each row of its own colour.
    fn layer(shows: impl Fn(usize, usize) -> bool) -> Vec<f32> {
        (0..N * N)
            .flat_map(|i| {
                let (x, y) = (i % N, i / N);
                if shows(x, y) {
                    [y as f32 / 60.0, 0.0, x as f32 / 60.0, 1.0]
                } else {
                    [0.0; 4]
                }
            })
            .collect()
    }

    /// The box is 20 × 20 at (20, 5) of the layer.
    fn place(flip: bool) -> Place {
        let to_local = if flip {
            [1.0, 0.0, 0.0, -1.0, -20.0, 25.0]
        } else {
            [1.0, 0.0, 0.0, 1.0, -20.0, -5.0]
        };
        Place {
            width: N,
            height: N,
            scale: 1.0,
            to_local,
            size: [20.0, 20.0],
        }
    }

    fn plain() -> ReflectionFinish {
        ReflectionFinish {
            length: 1.0,
            opacity: 1.0,
            fade: 0.0,
            ..ReflectionFinish::default()
        }
    }

    fn px(layer: &[f32], x: usize, y: usize) -> &[f32] {
        &layer[(y * N + x) * 4..][..4]
    }

    // S158-02: the reflection starts where what shows ends, not at the box,
    // and mirrors it row by row.
    #[test]
    fn s158_02_it_touches_what_shows() {
        // Five clear rows at the bottom of the box.
        let shown = layer(|x, y| (20..40).contains(&x) && (5..20).contains(&y));
        for flip in [false, true] {
            // S158-04: below on the page, turned over or not.
            let r = reflect(&shown, &place(flip), &plain()).expect("shows");
            for k in 0..15 {
                let (a, b) = (px(&shown, 30, 19 - k), px(&r, 30, 20 + k));
                assert!((a[0] - b[0]).abs() < 1e-4, "{flip} {k}: {a:?} {b:?}");
                assert!((b[3] - 1.0).abs() < 1e-4);
            }
            assert_eq!(px(&r, 30, 19)[3], 0.0, "nothing over the element");
            assert_eq!(px(&r, 30, 36)[3], 0.0, "and it ends");
        }
        let clear = layer(|_, _| false);
        assert!(reflect(&clear, &place(false), &plain()).is_none());
    }

    #[test]
    fn s158_03_it_fades_and_moves_off() {
        let shown = layer(|x, y| (20..40).contains(&x) && (5..25).contains(&y));
        let finish = ReflectionFinish {
            opacity: 0.6,
            fade: 1.0,
            gap: 4.0,
            ..plain()
        };
        let r = reflect(&shown, &place(false), &finish).expect("shows");
        assert_eq!(px(&r, 30, 26)[3], 0.0, "the gap");
        let alpha: Vec<f32> = (29..49).map(|y| px(&r, 30, y)[3]).collect();
        assert!((alpha[0] - 0.6).abs() < 0.02);
        assert!(alpha.windows(2).all(|p| p[0] >= p[1]));
        assert!(alpha[19] < 0.01);
        // To the right, the columns mirror.
        let right = ReflectionFinish {
            side: ReflectionSide::Right,
            ..plain()
        };
        let r = reflect(&shown, &place(false), &right).expect("shows");
        assert!((px(&r, 42, 10)[2] - px(&shown, 37, 10)[2]).abs() < 1e-4);
    }

    // S158-04: under a slanted edge the reflection starts at each column's
    // own edge.
    #[test]
    fn s158_04_it_follows_a_slanted_edge() {
        // Local (x, y) shows at the page (x + 20, y + 5 + x / 2).
        let place = Place {
            to_local: [1.0, -0.5, 0.0, 1.0, -20.0, 5.0],
            ..place(false)
        };
        let shown = layer(|x, y| {
            let (u, v) = place.unit(x, y);
            (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v)
        });
        let r = reflect(&shown, &place, &plain()).expect("shows");
        for x in [22, 30, 38] {
            let edge = (0..N)
                .rev()
                .find(|y| px(&shown, x, *y)[3] > 0.5)
                .expect("column");
            assert!(px(&r, x, edge + 2)[3] > 0.9, "column {x}");
        }
    }
}
