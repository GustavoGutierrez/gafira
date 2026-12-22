//! «Fusión» (spec 160): how much of an element is left at each pixel, along
//! a line, inside an ellipse and where a brush passed.

use gafira_doc::{FusionFinish, FusionKind, FusionStroke};

use super::soften::{Place, smoothstep};

/// How much of the element the line or the ellipse leaves at the unit-box
/// point `(u, v)`, 0 to 1.
fn zone(fusion: &FusionFinish, size: [f64; 2], (u, v): (f64, f64)) -> f64 {
    let (w, h) = (size[0], size[1]);
    let (x, y) = (u * w, v * h);
    // 0 where it is whole, 1 where it is gone.
    let along = match fusion.kind {
        FusionKind::Brush => return 1.0,
        FusionKind::Linear => {
            let (ax, ay) = (fusion.from[0] * w, fusion.from[1] * h);
            let (dx, dy) = (fusion.to[0] * w - ax, fusion.to[1] * h - ay);
            let length2 = dx * dx + dy * dy;
            if length2 <= 1e-12 {
                return if fusion.invert { 0.0 } else { 1.0 };
            }
            let t = ((x - ax) * dx + (y - ay) * dy) / length2;
            // About the middle of the line, as wide as the softness.
            (t - 0.5) / fusion.softness.max(1e-3) + 0.5
        }
        FusionKind::Radial => {
            let (rx, ry) = (fusion.radii[0] * w, fusion.radii[1] * h);
            if rx <= 1e-9 || ry <= 1e-9 {
                1.0
            } else {
                let (px, py) = (x - fusion.center[0] * w, y - fusion.center[1] * h);
                let (sin, cos) = fusion.angle_deg.to_radians().sin_cos();
                let (p, q) = (px * cos + py * sin, -px * sin + py * cos);
                // Gone at the edge; the softness reaches in from it.
                1.0 - (1.0 - (p / rx).hypot(q / ry)) / fusion.softness.max(1e-3)
            }
        }
    };
    let gone = smoothstep(along);
    if fusion.invert { gone } else { 1.0 - gone }
}

/// How strong the brush is `far` from the middle of its way, 0 to 1.
fn tip(stroke: &FusionStroke, radius: f64, far: f64, px: f64) -> f64 {
    // At least a pixel of transition, so a hard edge is not jagged.
    let soft = (radius * (1.0 - stroke.hardness)).max(px);
    smoothstep((radius + px / 2.0 - far) / soft)
}

/// Takes `stroke` away from `mask`, or gives it back.
fn paint(mask: &mut [f32], place: &Place, stroke: &FusionStroke) {
    let [w, h] = place.size;
    let radius = stroke.size * w.min(h) / 2.0;
    let px = 1.0 / place.scale.max(1e-9);
    let reach = radius + px;
    let mut far = vec![f32::MAX; 0];
    let points: Vec<(f64, f64)> = stroke.points.iter().map(|p| (p[0] * w, p[1] * h)).collect();
    // The pixels a segment can touch: its box grown by the brush.
    let rows = |a: (f64, f64), b: (f64, f64)| {
        let (x0, x1) = (a.0.min(b.0) - reach, a.0.max(b.0) + reach);
        let (y0, y1) = (a.1.min(b.1) - reach, a.1.max(b.1) + reach);
        let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            .map(|(x, y)| place.pixel(x / w.max(1e-9), y / h.max(1e-9)));
        let span = |of: fn(&(f64, f64)) -> f64, most: usize| {
            let lo = corners.iter().map(of).fold(f64::MAX, f64::min);
            let hi = corners.iter().map(of).fold(f64::MIN, f64::max);
            let clip = |v: f64| v.clamp(0.0, most as f64) as usize;
            (clip(lo.floor()), clip(hi.ceil() + 1.0))
        };
        (span(|c| c.0, place.width), span(|c| c.1, place.height))
    };
    let single = [points[0], points[0]];
    let segments: Vec<[(f64, f64); 2]> = if points.len() == 1 {
        vec![single]
    } else {
        points.windows(2).map(|p| [p[0], p[1]]).collect()
    };
    for [a, b] in segments {
        let ((x0, x1), (y0, y1)) = rows(a, b);
        if x0 >= x1 || y0 >= y1 {
            continue;
        }
        if far.is_empty() {
            far = vec![f32::MAX; mask.len()];
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length2 = (dx * dx + dy * dy).max(1e-12);
        for y in y0..y1 {
            for x in x0..x1 {
                let (u, v) = place.unit(x, y);
                let (px, py) = (u * w - a.0, v * h - a.1);
                let t = ((px * dx + py * dy) / length2).clamp(0.0, 1.0);
                let d = (px - dx * t).hypot(py - dy * t) as f32;
                let at = &mut far[y * place.width + x];
                *at = at.min(d);
            }
        }
    }
    for (m, d) in mask.iter_mut().zip(&far) {
        if *d == f32::MAX {
            continue;
        }
        let k = (tip(stroke, radius, f64::from(*d), px) * stroke.strength) as f32;
        *m = if stroke.restore {
            *m + (1.0 - *m) * k
        } else {
            *m * (1.0 - k)
        };
    }
}

/// How much of the element is left at each pixel of the layer, 0 to 1.
pub(crate) fn left(fusion: &FusionFinish, place: &Place) -> Vec<f32> {
    let mut mask = Vec::with_capacity(place.width * place.height);
    for y in 0..place.height {
        for x in 0..place.width {
            mask.push(zone(fusion, place.size, place.unit(x, y)) as f32);
        }
    }
    for stroke in fusion.strokes.iter().filter(|s| !s.points.is_empty()) {
        paint(&mut mask, place, stroke);
    }
    mask
}

/// `rgba` (premultiplied) with only `mask` of it left.
pub(crate) fn keep(rgba: &mut [f32], mask: &[f32]) {
    for (px, m) in rgba.chunks_exact_mut(4).zip(mask) {
        for c in px {
            *c *= m;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = 101;

    fn place() -> Place {
        Place {
            width: N,
            height: N,
            scale: 1.0,
            to_local: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            size: [N as f64, N as f64],
        }
    }

    fn at(mask: &[f32], x: usize, y: usize) -> f32 {
        mask[y * N + x]
    }

    // S160-02: whole at one end, nothing at the other, never back up, and
    // «Invertir» is what is missing to one.
    #[test]
    fn s160_02_linear_and_radial() {
        let linear = FusionFinish {
            from: [0.2, 0.5],
            to: [0.8, 0.5],
            ..FusionFinish::default()
        };
        let m = left(&linear, &place());
        assert_eq!((at(&m, 5, 50), at(&m, 95, 50)), (1.0, 0.0));
        assert!((at(&m, 50, 50) - 0.5).abs() < 0.02);
        for x in 1..N {
            let step = at(&m, x - 1, 50) - at(&m, x, 50);
            assert!((0.0..0.04).contains(&step), "no steps: {x} {step}");
        }
        let radial = FusionFinish {
            kind: FusionKind::Radial,
            radii: [0.3, 0.3],
            ..FusionFinish::default()
        };
        let r = left(&radial, &place());
        assert!(at(&r, 50, 50) > 0.99 && at(&r, 50, 10) == 0.0 && at(&r, 0, 0) == 0.0);
        // A harder edge keeps more of the middle.
        let hard = left(
            &FusionFinish {
                softness: 0.1,
                ..radial.clone()
            },
            &place(),
        );
        assert_eq!(at(&hard, 50, 65), 1.0);
        assert!(at(&r, 50, 65) < 0.9);
        for f in [linear, radial] {
            let a = left(&f, &place());
            let b = left(&FusionFinish { invert: true, ..f }, &place());
            assert!(a.iter().zip(&b).all(|(a, b)| (a + b - 1.0).abs() < 1e-5));
        }
    }

    // S160-03: the brush hides where it passed, and brings back.
    #[test]
    fn s160_03_the_brush_hides_and_restores() {
        let stroke = |restore| FusionStroke {
            points: vec![[0.2, 0.5], [0.8, 0.5]],
            size: 0.2,
            hardness: 1.0,
            strength: 1.0,
            restore,
        };
        let mut f = FusionFinish {
            kind: FusionKind::Brush,
            strokes: vec![stroke(false)],
            ..FusionFinish::default()
        };
        let m = left(&f, &place());
        assert_eq!(
            (at(&m, 50, 50), at(&m, 50, 30), at(&m, 5, 50)),
            (0.0, 1.0, 1.0)
        );
        f.strokes[0].strength = 0.5;
        assert!((at(&left(&f, &place()), 50, 50) - 0.5).abs() < 1e-6);
        f.strokes[0].strength = 1.0;
        // A little wider, so the edge of the first pass is under it.
        f.strokes.push(FusionStroke {
            size: 0.24,
            ..stroke(true)
        });
        assert!(left(&f, &place()).iter().all(|v| *v > 0.999), "back whole");
        // A soft brush falls away from its middle.
        f.strokes = vec![FusionStroke {
            hardness: 0.0,
            ..stroke(false)
        }];
        let m = left(&f, &place());
        assert!(at(&m, 50, 50) < at(&m, 50, 54) && at(&m, 50, 54) < at(&m, 50, 58));
        // A click is a dot.
        f.strokes = vec![FusionStroke {
            points: vec![[0.5, 0.5]],
            ..stroke(false)
        }];
        let m = left(&f, &place());
        assert_eq!((at(&m, 50, 50), at(&m, 70, 50)), (0.0, 1.0));
    }
}
