use gafira_doc::{OutlineFinish, OutlineKind, OutlinePosition};

use super::*;

const N: usize = 120;
const C: f64 = 60.0;

/// A disc of radius `r` in the middle of the grid, as a cut-out image's
/// alpha would be: the rest transparent.
fn disc(r: f64) -> Vec<f32> {
    let mut m = vec![0.0; N * N];
    for y in 0..N {
        for x in 0..N {
            let d = (x as f64 + 0.5 - C).hypot(y as f64 + 0.5 - C);
            m[y * N + x] = (r - d + 0.5).clamp(0.0, 1.0) as f32;
        }
    }
    m
}

/// The coverage of all the pieces of `o` around a disc of radius 30.
fn drawn(o: &OutlineFinish) -> Vec<f32> {
    let d = distance(&disc(30.0), N, N);
    let all: Vec<Vec<Pt>> = pieces(&d, (N, N), o, 1.0)
        .into_iter()
        .flat_map(|p| p.polygons)
        .collect();
    fill(&all, N, N)
}

/// The coverage at `r` from the centre, to the right.
fn at(cov: &[f32], r: f64) -> f32 {
    let x = (C + r) as usize;
    cov[N / 2 * N + x]
}

fn solid(width: f64, position: OutlinePosition, distance: f64) -> OutlineFinish {
    OutlineFinish {
        width,
        position,
        distance,
        ..OutlineFinish::default()
    }
}

// The fill counts what a polygon covers, non-zero.
#[test]
fn fill_covers_a_square() {
    let square = vec![(10.0, 10.0), (30.0, 10.0), (30.0, 30.0), (10.0, 30.0)];
    let cov = fill(&[square], 40, 40);
    let area: f32 = cov.iter().sum();
    assert!((area - 400.0).abs() < 1.0, "{area}");
}

// S123-01: a cut-out image is outlined by its shape: a ring around the
// disc, and nothing at the corners of its box.
#[test]
fn s123_01_a_cutout_image_is_outlined_by_its_shape() {
    let cov = drawn(&solid(4.0, OutlinePosition::Outside, 0.0));
    assert!(at(&cov, 31.5) > 0.9, "the ring: {}", at(&cov, 31.5));
    assert!(at(&cov, 20.0) < 0.01, "not inside");
    assert!(at(&cov, 40.0) < 0.01, "not past it");
    // The corner of the box of the disc is 30·√2 − 30 ≈ 12 px off the
    // disc: no line there.
    let corner = cov[(C as usize + 28) * N + C as usize + 28];
    assert!(corner < 0.01, "not the rectangle: {corner}");
    let area: f32 = cov.iter().sum();
    let ring = std::f32::consts::PI * (34.0f32.powi(2) - 30.0f32.powi(2));
    assert!((area - ring).abs() < ring * 0.05, "{area} vs {ring}");
}

// S123-02: outside, centred and inside, and a distance out or in.
#[test]
fn s123_02_positions_and_distance() {
    let outside = drawn(&solid(4.0, OutlinePosition::Outside, 0.0));
    let centre = drawn(&solid(4.0, OutlinePosition::Center, 0.0));
    let inside = drawn(&solid(4.0, OutlinePosition::Inside, 0.0));
    assert!(at(&outside, 32.0) > 0.9 && at(&outside, 28.0) < 0.05);
    assert!(at(&centre, 29.0) > 0.9 && at(&centre, 31.0) > 0.9);
    assert!(at(&inside, 28.0) > 0.9 && at(&inside, 32.0) < 0.05);
    let away = drawn(&solid(4.0, OutlinePosition::Outside, 10.0));
    assert!(at(&away, 35.0) < 0.05 && at(&away, 42.0) > 0.9, "10 px out");
    let within = drawn(&solid(3.0, OutlinePosition::Outside, -10.0));
    assert!(
        at(&within, 21.5) > 0.9 && at(&within, 28.0) < 0.05,
        "10 px in"
    );
}

/// How many separate runs of ink a circle of radius `r` around the centre
/// crosses.
fn runs(cov: &[f32], r: f64) -> usize {
    let mut count = 0;
    let mut last = false;
    for k in 0..720 {
        let a = f64::from(k) / 720.0 * std::f64::consts::TAU;
        let (x, y) = (C + r * a.cos(), C + r * a.sin());
        let on = cov[y as usize * N + x as usize] > 0.5;
        if on && !last {
            count += 1;
        }
        last = on;
    }
    count
}

// S123-03: each kind makes its geometry.
#[test]
fn s123_03_kinds_make_their_geometry() {
    // Double: two rings with a gap between.
    let double = drawn(&OutlineFinish {
        width: 3.0,
        gap: 4.0,
        ..OutlineFinish::for_kind(OutlineKind::Double)
    });
    assert!(at(&double, 31.5) > 0.9 && at(&double, 35.0) < 0.1 && at(&double, 38.5) > 0.9);
    // Dashed: about one dash per two dash lengths of the perimeter.
    let dashed = drawn(&OutlineFinish {
        dash: 20.0,
        ..OutlineFinish::for_kind(OutlineKind::Dashed)
    });
    let n = runs(&dashed, 32.0);
    let expected = (2.0 * std::f64::consts::PI * 32.0 / 20.0).round() as usize;
    assert!(n.abs_diff(expected) <= 1, "{n} dashes, about {expected}");
    // Wavy: the line goes out and in by its amplitude.
    let wavy = drawn(&OutlineFinish {
        amplitude: 6.0,
        width: 2.0,
        ..OutlineFinish::for_kind(OutlineKind::Wavy)
    });
    let reached: Vec<f64> = (0..360)
        .filter_map(|k| {
            let a = f64::from(k).to_radians();
            (25..50)
                .map(f64::from)
                .filter(|r| {
                    let (x, y) = (C + r * a.cos(), C + r * a.sin());
                    wavy[y as usize * N + x as usize] > 0.5
                })
                .reduce(f64::max)
        })
        .collect();
    let (lo, hi) = reached
        .iter()
        .fold((f64::MAX, f64::MIN), |(l, h), r| (l.min(*r), h.max(*r)));
    assert!(hi - lo >= 9.0, "the wave spans {lo}..{hi}");
    // Shapes: stars along it, apart.
    let stars = drawn(&OutlineFinish {
        dash: 30.0,
        size: 10.0,
        ..OutlineFinish::for_kind(OutlineKind::Shapes)
    });
    let r = 30.0 + 10.0 + 2.0;
    let count = runs(&stars, r);
    let expected = (2.0 * std::f64::consts::PI * r / 30.0).round() as usize;
    assert!(
        count.abs_diff(expected) <= 2,
        "{count} stars, about {expected}"
    );
    // Sticker: the wide band in the first ink, the fine line in the second.
    let d = distance(&disc(30.0), N, N);
    let sticker = pieces(
        &d,
        (N, N),
        &OutlineFinish::for_kind(OutlineKind::Sticker),
        1.0,
    );
    assert_eq!(
        sticker.iter().map(|p| p.ink).collect::<Vec<_>>(),
        vec![Ink::First, Ink::Second]
    );
    // Every kind draws something and stays inside its reach.
    for kind in OutlineFinish::KINDS {
        let o = OutlineFinish::for_kind(kind);
        let cov = drawn(&o);
        assert!(cov.iter().any(|v| *v > 0.5), "{kind:?} draws");
        let far = 30.0 + reach(&o) + 1.0;
        for y in 0..N {
            for x in 0..N {
                let r = (x as f64 + 0.5 - C).hypot(y as f64 + 0.5 - C);
                if r > far {
                    assert!(cov[y * N + x] < 0.05, "{kind:?} past its reach at {r}");
                }
            }
        }
    }
}

// A straight edge whose distances fall on the level exactly still gives a
// whole curve: dots on every side of a rectangle.
#[test]
fn dots_go_round_a_rectangle() {
    let (w, h) = (100usize, 80usize);
    let mut m = vec![0.0f32; w * h];
    for y in 10..70 {
        for x in 10..90 {
            m[y * w + x] = 1.0;
        }
    }
    let d = distance(&m, w, h);
    let ps = pieces(
        &d,
        (w, h),
        &OutlineFinish::for_kind(OutlineKind::Dotted),
        1.0,
    );
    let cov = fill(&ps[0].polygons, w, h);
    let side = |x: usize| (20..60).map(|y| cov[y * w + x]).fold(0.0f32, f32::max);
    assert!(
        side(7) > 0.5 && side(92) > 0.5,
        "dots on the left and the right"
    );
    assert_eq!(levels(&d, w, h, -2.5).len(), 1, "one closed curve");
}
