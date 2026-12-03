//! Oklab for the artistic effects of photos (spec 137 §3.1).

use gafira_color::Oklab;

fn close(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}

// S137-02: reference values of Oklab (Ottosson; CSS Color 4 §9).
#[test]
fn s137_02_oklab_known_values() {
    let white = Oklab::from_linear_srgb([1.0, 1.0, 1.0]);
    assert!(close(white.l, 1.0, 1e-4) && close(white.a, 0.0, 1e-4) && close(white.b, 0.0, 1e-4));
    let black = Oklab::from_linear_srgb([0.0, 0.0, 0.0]);
    assert!(close(black.l, 0.0, 1e-6));
    // sRGB red, green and blue (CSS Color 4 examples).
    let red = Oklab::from_linear_srgb([1.0, 0.0, 0.0]);
    assert!(close(red.l, 0.627_955, 1e-3) && close(red.a, 0.224_863, 1e-3));
    assert!(close(red.b, 0.125_846, 1e-3));
    let blue = Oklab::from_linear_srgb([0.0, 0.0, 1.0]);
    assert!(close(blue.l, 0.452_014, 1e-3) && close(blue.b, -0.311_528, 1e-3));
}

// S137-02: the round trip keeps every colour of the gamut.
#[test]
fn s137_02_oklab_round_trip() {
    for r in 0..=8 {
        for g in 0..=8 {
            for b in 0..=8 {
                let rgb = [r, g, b].map(|v| v as f32 / 8.0);
                let back = Oklab::from_linear_srgb(rgb).to_linear_srgb();
                for (x, y) in rgb.iter().zip(back) {
                    assert!(close(*x, y, 1e-4), "{rgb:?} {back:?}");
                }
            }
        }
    }
}

// S137-02: a colour out of the gamut loses chroma, keeping its lightness and
// hue, until it is inside; one inside stays as it is.
#[test]
fn s137_02_oklab_into_gamut() {
    let inside = Oklab::from_linear_srgb([0.2, 0.5, 0.3]);
    assert_eq!(inside.into_gamut(), inside);
    let wild = Oklab {
        l: 0.7,
        a: 0.4,
        b: 0.1,
    };
    let fixed = wild.into_gamut();
    assert!(close(fixed.l, wild.l, 1e-6));
    assert!(close(fixed.a / fixed.b, wild.a / wild.b, 1e-3));
    assert!(fixed.a.hypot(fixed.b) < wild.a.hypot(wild.b));
    for c in fixed.to_linear_srgb() {
        assert!((-1e-4..=1.0001).contains(&c), "{fixed:?}");
    }
    let dark = Oklab {
        l: 1.2,
        a: 0.0,
        b: 0.0,
    };
    for c in dark.into_gamut().to_linear_srgb() {
        assert!((0.0..=1.0).contains(&c));
    }
}
