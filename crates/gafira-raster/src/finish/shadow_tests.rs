use gafira_doc::{ArtisticFinish, FinishShadowKind as K, ShadowFinish};

use super::*;

const N: usize = 240;
const LO: usize = 100;
const HI: usize = 140;
/// The middle of the square.
const C: usize = (LO + HI) / 2;

/// An opaque square 100..140 on a 240 px layer.
fn mask() -> Vec<f32> {
    let mut m = vec![0.0; N * N];
    for y in LO..HI {
        for x in LO..HI {
            m[y * N + x] = 1.0;
        }
    }
    m
}

fn cast_of(shadow: &ShadowFinish, artistic: Option<&ArtisticFinish>) -> Cast {
    let m = mask();
    let rgba: Vec<f32> = m
        .iter()
        .flat_map(|a| [0.2 * a, 0.4 * a, 0.8 * a, *a])
        .collect();
    let silhouette = Silhouette {
        rgba: &rgba,
        mask: &m,
        width: N,
        height: N,
        scale: 1.0,
        bounds: [LO as f32, LO as f32, HI as f32, HI as f32],
        origin: (-(LO as f64), -(LO as f64)),
        seed: 3,
    };
    cast(&silhouette, shadow, artistic)
}

fn alpha(plane: &[f32], x: usize, y: usize) -> f32 {
    plane[(y * N + x) * 4 + 3]
}

/// The centre of mass of the alpha of `plane`.
fn centroid(plane: &[f32]) -> (f32, f32) {
    let (mut sx, mut sy, mut total) = (0.0, 0.0, 0.0);
    for y in 0..N {
        for x in 0..N {
            let a = alpha(plane, x, y);
            sx += a * x as f32;
            sy += a * y as f32;
            total += a;
        }
    }
    (sx / total, sy / total)
}

fn kind(kind: K) -> ShadowFinish {
    ShadowFinish::for_kind(kind)
}

// S121-02: a soft shadow is the silhouette moved by its distance at its
// angle and blurred: its centre moves, its edge is soft, it has the opacity.
#[test]
fn s121_02_soft_shadow_is_offset_and_blurred() {
    let s = ShadowFinish {
        angle_deg: 0.0,
        distance: 10.0,
        blur: 9.0,
        ..kind(K::Soft)
    };
    let cast = cast_of(&s, None);
    let behind = cast.behind.expect("behind");
    assert!(cast.overlay.is_none() && cast.instead.is_none());
    let (cx, cy) = centroid(&behind);
    assert!(
        (cx - (C as f32 + 9.5)).abs() < 0.6 && (cy - (C as f32 - 0.5)).abs() < 0.6,
        "{cx},{cy}"
    );
    let middle = alpha(&behind, C + 10, C);
    assert!((middle - 0.45).abs() < 0.01, "opacity: {middle}");
    // The edge falls off over several pixels.
    let soft: Vec<f32> = (HI + 5..HI + 16).map(|x| alpha(&behind, x, C)).collect();
    assert!(soft.iter().filter(|a| **a > 0.02 && **a < 0.43).count() >= 4);
}

/// The pixels the shadow covers.
fn area(plane: &[f32]) -> usize {
    plane.chunks_exact(4).filter(|p| p[3] > 0.05).count()
}

// S121-02: the directional shadow is longer when the light comes lower.
#[test]
fn s121_02_directional_shadow_grows_at_low_elevation() {
    let at = |elevation: f64| {
        let s = ShadowFinish {
            elevation_deg: elevation,
            distance: 10.0,
            curve: 0.0,
            ..kind(K::Directional)
        };
        area(&cast_of(&s, None).behind.expect("behind"))
    };
    let (low, high) = (at(20.0), at(70.0));
    assert!(low > high + high / 4, "low {low} high {high}");
}

// S121-03: the hollow is drawn over the element, only inside it, darker on
// one side; with its outer shadow it also draws behind.
#[test]
fn s121_03_inset_is_clipped_to_the_mask() {
    let s = ShadowFinish {
        angle_deg: 0.0,
        ..kind(K::Inset)
    };
    let cast = cast_of(&s, None);
    assert!(cast.behind.is_none());
    let over = cast.overlay.expect("over the element");
    let m = mask();
    for (i, v) in m.iter().enumerate() {
        if *v == 0.0 {
            assert_eq!(over[i * 4 + 3], 0.0, "nothing outside");
        }
    }
    let (left, right) = (alpha(&over, LO + 1, C), alpha(&over, HI - 2, C));
    assert!((left - right).abs() > 0.1, "one side: {left} {right}");
    assert!(alpha(&over, C, C) < 0.05, "the middle is clear");
}

#[test]
fn s121_03_inset_draws_over_the_base() {
    let cast = cast_of(&kind(K::InsetAndOuter), None);
    assert!(cast.overlay.is_some() && cast.behind.is_some());
}

// S121-04: the halo is a ring: nothing inside, nothing at the edge, a
// ring at its radius.
#[test]
fn s121_04_halo_has_no_fill_inside() {
    let behind = cast_of(&kind(K::Halo), None).behind.expect("behind");
    assert!(alpha(&behind, C, C) < 1e-4, "no fill");
    assert!(alpha(&behind, LO + 2, C) < 1e-4, "no fill at the edge");
    assert!(alpha(&behind, LO - 12, C) > 0.3, "the ring at 12 px");
    assert!(alpha(&behind, LO - 30, C) < 1e-4, "nothing past it");
}

// S121-04: «Recorte» draws only outside the element and leaves it; «Sombra
// recortada» takes its place.
#[test]
fn s121_04_cutout_keeps_the_object_visible() {
    let cast = cast_of(&kind(K::Cutout), None);
    assert!(cast.instead.is_none());
    let behind = cast.behind.expect("behind");
    assert_eq!(alpha(&behind, C, C), 0.0, "not under the element");
    assert!(alpha(&behind, HI + 4, HI + 4) > 0.1, "outside");
}

#[test]
fn s121_04_knockout_hides_it() {
    let cast = cast_of(&kind(K::Knockout), None);
    assert!(cast.behind.is_none());
    let instead = cast.instead.expect("instead of the element");
    assert_eq!(alpha(&instead, C, C), 0.0, "the element is gone");
    assert!(alpha(&instead, HI + 4, HI + 4) > 0.1);
}

/// The width of the alpha of `plane` on row `y`, over `floor`.
fn width_at(plane: &[f32], y: usize, floor: f32) -> usize {
    (0..N).filter(|x| alpha(plane, *x, y) > floor).count()
}

// S121-04: the perspective shadow starts at the bottom edge and widens
// away from it.
#[test]
fn s121_04_perspective_widens_away_from_the_anchor() {
    let s = ShadowFinish {
        blur: 0.0,
        distance: 40.0,
        spread: 1.0,
        ..kind(K::Perspective)
    };
    let behind = cast_of(&s, None).behind.expect("behind");
    assert!(alpha(&behind, C, LO + 5) < 1e-4, "nothing above the bottom");
    let (near, far) = (
        width_at(&behind, HI + 2, 0.01),
        width_at(&behind, HI + 12, 0.01),
    );
    assert!(far > near, "near {near} far {far}");
}

// S121-04: ambient darkens around the element, without moving.
#[test]
fn s121_04_ambient_and_layered() {
    let ambient = cast_of(&kind(K::Ambient), None).behind.expect("behind");
    let (cx, cy) = centroid(&ambient);
    assert!((cx - (C as f32 - 0.5)).abs() < 0.6 && (cy - (C as f32 - 0.5)).abs() < 0.6);
    let layered = cast_of(&kind(K::Layered), None).behind.expect("behind");
    let one = ShadowFinish {
        layers: vec![kind(K::Layered).layers[0]],
        ..kind(K::Layered)
    };
    let single = cast_of(&one, None).behind.expect("behind");
    assert!(area(&layered) > area(&single), "three layers reach further");
}

// S121-05: every kind stays inside its reach past the box.
#[test]
fn s121_05_reach_covers_every_kind() {
    for k in ShadowFinish::KINDS {
        let s = kind(k);
        let reach = reach(&s, [(HI - LO) as f64, (HI - LO) as f64]);
        assert!(reach < (LO as f64), "{k:?}: reach {reach} fits the layer");
        let cast = cast_of(&s, None);
        for plane in [cast.behind, cast.overlay, cast.instead]
            .into_iter()
            .flatten()
        {
            for y in 0..N {
                for x in 0..N {
                    let out_x = (LO as f64 - x as f64 - 0.5).max(x as f64 + 0.5 - HI as f64);
                    let out_y = (LO as f64 - y as f64 - 0.5).max(y as f64 + 0.5 - HI as f64);
                    if out_x.max(out_y) > reach {
                        let a = alpha(&plane, x, y);
                        assert!(a < 1.0 / 255.0, "{k:?} at {x},{y}: {a} past {reach}");
                    }
                }
            }
        }
    }
}

// S120-08: a drawn shadow: «Endurecer» leaves fewer soft pixels, «Ondular»
// moves its edge, «Texturizar» breaks it with strokes and paper.
#[test]
fn s120_08_clamped_shadow_is_harder() {
    let s = kind(K::Soft);
    let plain = cast_of(&s, None).behind.expect("behind");
    let soft_px = |p: &[f32]| {
        p.chunks_exact(4)
            .filter(|px| px[3] > 0.05 && px[3] < 0.40)
            .count()
    };
    let hard = ArtisticFinish {
        shadow_clamp: true,
        ..ArtisticFinish::default()
    };
    let clamped = cast_of(&s, Some(&hard)).behind.expect("behind");
    assert!(soft_px(&clamped) * 3 < soft_px(&plain), "harder");
    let waved = ArtisticFinish {
        shadow_wave: true,
        wave: 60.0,
        ..ArtisticFinish::default()
    };
    assert_ne!(cast_of(&s, Some(&waved)).behind.expect("behind"), plain);
    let textured = ArtisticFinish {
        shadow_texturize: true,
        ..ArtisticFinish::default()
    };
    let t = cast_of(&s, Some(&textured)).behind.expect("behind");
    assert!(alpha(&t, C + 10, C + 10) < alpha(&plain, C + 10, C + 10) + 1e-6);
    assert_ne!(t, plain);
    // Without its switches, an artistic finish leaves the shadow alone.
    let none = ArtisticFinish::default();
    assert_eq!(cast_of(&s, Some(&none)).behind.expect("behind"), plain);
}

// Owner request: «Eco» draws three copies along the light, fainter away;
// «Distorsión» two copies of two colours on opposite sides.
#[test]
fn s121_echo_and_split_draw_their_copies() {
    let echo = ShadowFinish {
        angle_deg: 0.0,
        distance: 30.0,
        ..kind(K::Echo)
    };
    let b = cast_of(&echo, None).behind.expect("behind");
    // Past the element on the right: the copies reach 30 px, fainter.
    let (near, far) = (alpha(&b, HI + 5, C), alpha(&b, HI + 25, C));
    assert!(near > far && far > 0.05, "near {near} far {far}");
    let split = ShadowFinish {
        angle_deg: 0.0,
        distance: 10.0,
        ..kind(K::Split)
    };
    let s = cast_of(&split, None).behind.expect("behind");
    let px = |x: usize| {
        let i = (C * N + x) * 4;
        [s[i], s[i + 1], s[i + 2], s[i + 3]]
    };
    let (right, left) = (px(HI + 5), px(LO - 5));
    assert!(right[3] > 0.5 && left[3] > 0.5, "both sides");
    // Magenta on the right (more red than green), cyan on the left.
    assert!(right[0] > right[1] && left[1] > left[0]);
}
