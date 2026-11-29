use gafira_doc::{ReliefFinish, ReliefKind, ReliefProfile};

use super::*;

const N: usize = 48;
/// The square of the element: 12..36 on a 48 px layer.
const LO: usize = 12;
const HI: usize = 36;

/// An opaque grey square on a transparent layer, premultiplied linear.
fn square() -> (Vec<f32>, Vec<f32>) {
    let mut rgba = vec![0.0; N * N * 4];
    let mut mask = vec![0.0; N * N];
    for y in LO..HI {
        for x in LO..HI {
            let i = y * N + x;
            mask[i] = 1.0;
            rgba[i * 4..i * 4 + 4].copy_from_slice(&[0.5, 0.5, 0.5, 1.0]);
        }
    }
    (rgba, mask)
}

fn run(relief: &ReliefFinish) -> Relieved {
    let (rgba, mask) = square();
    let layer = Layer {
        rgba: &rgba,
        mask: &mask,
        width: N,
        height: N,
        scale: 1.0,
        bounds: [LO as f32, LO as f32, HI as f32, HI as f32],
        seed: 3,
    };
    relieve(&layer, relief, FinishQuality::Export)
}

fn kind(kind: ReliefKind) -> ReliefFinish {
    ReliefFinish {
        kind,
        width: 8.0,
        ..ReliefFinish::default()
    }
}

fn px(out: &[f32], x: usize, y: usize) -> [f32; 4] {
    let i = (y * N + x) * 4;
    [out[i], out[i + 1], out[i + 2], out[i + 3]]
}

fn lum(p: [f32; 4]) -> f32 {
    (p[0] + p[1] + p[2]) / 3.0
}

// S118-01: with no depth the base colour is left as it is.
#[test]
fn s118_01_a_flat_depth_keeps_the_base() {
    let (rgba, _) = square();
    for kind in [
        ReliefKind::Rounded,
        ReliefKind::Chamfered,
        ReliefKind::Frame,
    ] {
        let flat = ReliefFinish {
            depth: 0.0,
            ..self::kind(kind)
        };
        let out = run(&flat).layer;
        for (a, b) in out.iter().zip(&rgba) {
            assert!((a - b).abs() < 1e-5, "{kind:?}: {a} {b}");
        }
    }
    // With depth, the edge band changes and the flat middle keeps its colour
    // but for the ambient-free light straight above.
    let out = run(&kind(ReliefKind::Rounded)).layer;
    assert!(out != rgba, "a relief changes the pixels");
}

// S118-02: the light of the upper left lights the upper-left edge and
// darkens the lower-right one; turning the dial to 45° swaps them. This pins
// the sign of the normal.
#[test]
fn s118_02_top_left_light_brightens_the_top_left() {
    let out = run(&kind(ReliefKind::Rounded)).layer;
    let (upper_left, lower_right) = (px(&out, LO + 2, LO + 2), px(&out, HI - 3, HI - 3));
    assert!(
        lum(upper_left) > lum(lower_right),
        "{upper_left:?} {lower_right:?}"
    );
    let turned = ReliefFinish {
        light_azimuth_deg: 45.0,
        ..kind(ReliefKind::Rounded)
    };
    let out = run(&turned).layer;
    let (upper_left, lower_right) = (px(&out, LO + 2, LO + 2), px(&out, HI - 3, HI - 3));
    assert!(
        lum(upper_left) < lum(lower_right),
        "{upper_left:?} {lower_right:?}"
    );
    // The silhouette does not move.
    assert_eq!(px(&out, LO - 1, 20)[3], 0.0);
    assert_eq!(px(&out, LO, 20)[3], 1.0);
}

// S118-03: every profile runs from 0 at the edge to 1 inside, rising; the V
// profile is the one with a ridge in the middle.
#[test]
fn s118_03_the_profiles_are_monotonic() {
    use ReliefProfile::*;
    let mut seen = Vec::new();
    for p in [Rounded, Linear, Quadratic, Quartic, Hyperbolic] {
        assert!(profile(p, 0.0).abs() < 1e-6, "{p:?} at 0");
        assert!((profile(p, 1.0) - 1.0).abs() < 1e-5, "{p:?} at 1");
        let mut last = -1.0;
        for i in 0..=100 {
            let v = profile(p, i as f32 / 100.0);
            assert!(v >= last - 1e-6, "{p:?} falls at {i}");
            last = v;
        }
        seen.push(profile(p, 0.5).to_bits());
    }
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 5, "five different slopes");
}

#[test]
fn s118_03_v_profile_has_a_ridge() {
    let v = |t| profile(ReliefProfile::V, t);
    assert!((v(0.0) - 1.0).abs() < 1e-6 && (v(1.0) - 1.0).abs() < 1e-6);
    assert!(v(0.5).abs() < 1e-6, "the crease in the middle");
    // Out of 0..1 the profile clamps.
    assert_eq!(profile(ReliefProfile::Linear, 2.0), 1.0);
    assert_eq!(profile(ReliefProfile::Linear, -1.0), 0.0);
}

// S118-04: «Borde» paints a band inside the edge and leaves the middle and
// the outside; «Borde suave» and «Solo relieve» fade the alpha towards the
// edge; «Marco» rises off the edge and is flat in the middle.
#[test]
fn s118_04_edge_draws_a_band_inside_the_mask() {
    let edge = ReliefFinish {
        width: 4.0,
        light_color: Some(gafira_color::Color::Srgb(gafira_color::Rgba::new(
            1.0, 0.0, 0.0, 1.0,
        ))),
        ..kind(ReliefKind::Edge)
    };
    let out = run(&edge).layer;
    let band = px(&out, LO + 1, 24);
    assert!(band[0] > 0.9 && band[1] < 0.1, "red band: {band:?}");
    assert_eq!(
        px(&out, 24, 24),
        [0.5, 0.5, 0.5, 1.0],
        "the middle is untouched"
    );
    assert_eq!(px(&out, LO - 2, 24), [0.0; 4], "nothing outside");
    // With no light colour the band is the colour of the element, lighter:
    // it still shows (owner review of the twenty kinds).
    let plain = run(&ReliefFinish {
        width: 4.0,
        ..kind(ReliefKind::Edge)
    })
    .layer;
    let band = px(&plain, LO + 1, 24);
    assert!(
        band[0] > 0.6 && (band[0] - band[2]).abs() < 1e-5,
        "lighter grey: {band:?}"
    );
    assert_eq!(px(&plain, 24, 24), [0.5, 0.5, 0.5, 1.0]);
    for kind in [ReliefKind::SoftEdge, ReliefKind::ReliefOnly] {
        let out = run(&self::kind(kind)).layer;
        let (rim, middle) = (px(&out, LO, 24)[3], px(&out, 24, 24)[3]);
        assert!(
            rim < 0.2 && (middle - 1.0).abs() < 1e-5,
            "{kind:?}: {rim} {middle}"
        );
        assert_eq!(px(&out, LO - 1, 24)[3], 0.0, "{kind:?} stays inside");
    }
    // «Borde suave» keeps the colour of the fill.
    let soft = run(&kind(ReliefKind::SoftEdge)).layer;
    let p = px(&soft, LO + 2, 24);
    assert!((p[0] / p[3] - 0.5).abs() < 1e-4, "{p:?}");
    // «Marco»: with room for a flat middle (6 px on a 24 px square), the
    // middle keeps the colour; the band is lit.
    let frame = run(&ReliefFinish {
        width: 6.0,
        ..kind(ReliefKind::Frame)
    })
    .layer;
    let middle = px(&frame, 24, 24);
    assert!(
        (middle[0] - 0.5).abs() < 1e-3 && middle[3] == 1.0,
        "{middle:?}"
    );
    assert!(lum(px(&frame, LO + 2, LO + 4)) != lum(px(&frame, HI - 3, HI - 5)));
}

// S118-05: «Esfera» keeps the silhouette and has a highlight towards the
// light; «Bloque» extends the silhouette along the light; «Abombado» keeps
// the silhouette; «Cristal» has a varying alpha.
#[test]
fn s118_05_sphere_keeps_the_silhouette() {
    let (_, mask) = square();
    let sphere = run(&ReliefFinish {
        depth: 60.0,
        ..kind(ReliefKind::Sphere)
    })
    .layer;
    for (i, m) in mask.iter().enumerate() {
        assert!((sphere[i * 4 + 3] - m).abs() < 1e-6, "alpha at {i}");
    }
    let (upper_left, lower_right) = (px(&sphere, LO + 5, LO + 5), px(&sphere, HI - 6, HI - 6));
    assert!(
        lum(upper_left) > lum(lower_right) + 0.05,
        "{upper_left:?} {lower_right:?}"
    );
    let bulged = run(&ReliefFinish {
        depth: 30.0,
        ..kind(ReliefKind::Bulged)
    })
    .layer;
    for (i, m) in mask.iter().enumerate() {
        assert!((bulged[i * 4 + 3] - m).abs() < 1e-6, "bulge alpha at {i}");
    }
    let glass = run(&kind(ReliefKind::Glass)).layer;
    let (rim, middle) = (px(&glass, LO, 24)[3], px(&glass, 24, 24)[3]);
    assert!(rim > middle + 0.1 && middle >= 0.34, "{rim} {middle}");
}

#[test]
fn s118_05_block_extends_along_the_light() {
    let block = run(&ReliefFinish {
        depth: 6.0,
        light_azimuth_deg: 0.0,
        ..kind(ReliefKind::Block)
    })
    .layer;
    // Light from the right: the block grows to the right, not to the left.
    assert!(
        px(&block, HI + 3, 24)[3] > 0.9,
        "{:?}",
        px(&block, HI + 3, 24)
    );
    assert_eq!(px(&block, LO - 3, 24)[3], 0.0);
}

// S118-06: «Estela» trails behind the direction; «Zoom» keeps its focus on
// the edge sharp; «Contraluz» glows outside, behind; «Desenfoque» spreads by
// σ = width / 3.
#[test]
fn s118_06_trail_goes_opposite_the_angle() {
    let trail = run(&ReliefFinish {
        width: 8.0,
        light_azimuth_deg: 0.0,
        ..kind(ReliefKind::Trail)
    })
    .layer;
    // Moving right: the trail is on the left, outside the square.
    assert!(
        px(&trail, LO - 3, 24)[3] > 0.05,
        "{:?}",
        px(&trail, LO - 3, 24)
    );
    assert_eq!(px(&trail, HI + 3, 24)[3], 0.0);
    let backlight = run(&kind(ReliefKind::Backlight));
    let behind = backlight.behind.expect("a glow behind");
    assert!(behind[(24 * N + LO - 2) * 4 + 3] > 0.0, "it glows outside");
    let blur = run(&ReliefFinish {
        width: 9.0,
        intensity: 1.0,
        ..kind(ReliefKind::Blur)
    })
    .layer;
    assert!(px(&blur, LO - 2, 24)[3] > 0.05 && px(&blur, LO - 2, 24)[3] < 0.5);
    assert!(px(&blur, 24, 24)[3] > 0.99, "the middle stays");
}

#[test]
fn s118_06_zoom_focus_is_on_the_edge() {
    let zoom = run(&ReliefFinish {
        width: 30.0,
        intensity: 1.0,
        light_azimuth_deg: 0.0,
        ..kind(ReliefKind::Zoom)
    })
    .layer;
    let (rgba, _) = square();
    // The focus is the middle of the right side: it stays as it was (the
    // last pixel column sits half a pixel inside it).
    let focus = px(&zoom, HI - 1, 24);
    assert!(
        (focus[3] - px(&rgba, HI - 1, 24)[3]).abs() < 0.1,
        "{focus:?}"
    );
    // The far side opens up: alpha spreads past the left edge.
    assert!(px(&zoom, LO - 2, 24)[3] > 0.0);
}

// S118-07: «Luz degradada» lightens one side and darkens the other; 0° runs
// left to right, 90° top to bottom.
#[test]
fn s118_07_gradient_light_has_a_light_and_a_dark_side() {
    let gradient = |deg| {
        run(&ReliefFinish {
            light_azimuth_deg: deg,
            intensity: 0.5,
            ..kind(ReliefKind::GradientLight)
        })
        .layer
    };
    let across = gradient(0.0);
    assert!(lum(px(&across, HI - 1, 24)) > lum(px(&across, LO, 24)));
    let down = gradient(90.0);
    assert!(lum(px(&down, 24, HI - 1)) > lum(px(&down, 24, LO)));
    assert!((lum(px(&down, LO, 24)) - lum(px(&down, HI - 1, 24))).abs() < 1e-4);
}

// S118-08: the same seed gives the same noise; no noise is the clean relief.
#[test]
fn s118_08_noise_is_deterministic() {
    let noisy = ReliefFinish {
        noise: 0.35,
        ..kind(ReliefKind::Noise)
    };
    let a = run(&noisy).layer;
    assert_eq!(a, run(&noisy).layer, "same seed, same bytes");
    let other = ReliefFinish {
        seed: 99,
        ..noisy.clone()
    };
    assert_ne!(a, run(&other).layer, "another seed");
    let clean = ReliefFinish {
        noise: 0.0,
        ..kind(ReliefKind::Noise)
    };
    assert_eq!(run(&clean).layer, run(&kind(ReliefKind::Rounded)).layer);
}

// S118-09: a width over half the shorter side is cut to it, and the panel
// is told.
#[test]
fn s118_09_width_is_clamped_for_a_small_element() {
    assert!(relief_is_clamped(30.0, 40.0, 100.0));
    assert!(!relief_is_clamped(20.0, 40.0, 100.0));
    // 24 px is the shorter side: 12 and beyond give the same relief.
    let at = |width| {
        run(&ReliefFinish {
            width,
            ..kind(ReliefKind::Rounded)
        })
        .layer
    };
    assert_eq!(at(12.0), at(40.0));
    assert_ne!(at(6.0), at(12.0));
}

// S118-08 regression (a seam at a tile edge): the noise lies on the
// element, not on the layer: a layer cut lower, as a tile below holds it,
// gives the same pixels where the two overlap.
#[test]
fn s118_08_noise_is_the_same_in_every_tile() {
    let (rgba, mask) = square();
    let noisy = ReliefFinish {
        noise: 0.35,
        width: 6.0,
        ..kind(ReliefKind::Noise)
    };
    let whole = relieve(
        &Layer {
            rgba: &rgba,
            mask: &mask,
            width: N,
            height: N,
            scale: 1.0,
            bounds: [LO as f32, LO as f32, HI as f32, HI as f32],
            seed: 3,
        },
        &noisy,
        FinishQuality::Export,
    )
    .layer;
    // The rows from 8 down, as their own layer at page row 8.
    let cut = 8;
    let rows = N - cut;
    let lower = relieve(
        &Layer {
            rgba: &rgba[cut * N * 4..],
            mask: &mask[cut * N..],
            width: N,
            height: rows,
            scale: 1.0,
            bounds: [LO as f32, (LO - cut) as f32, HI as f32, (HI - cut) as f32],
            seed: 3,
        },
        &noisy,
        FinishQuality::Export,
    )
    .layer;
    for y in (LO + 8)..HI - 8 {
        for x in LO..HI {
            let a = px(&whole, x, y);
            let b = px(&lower, x, y - cut);
            for c in 0..4 {
                assert!((a[c] - b[c]).abs() < 1e-5, "({x}, {y}) {a:?} {b:?}");
            }
        }
    }
}
