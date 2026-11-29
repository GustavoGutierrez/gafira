use gafira_doc::{BuiltinTexture, TextureCorner, TextureFinish, TextureMode, TextureWrap};

use super::*;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

// S119-01: the homography takes the four corners of the unit square to the
// four corners given, exactly; its inverse brings a point back; a
// perspective that is not degenerate gives no NaN.
#[test]
fn s119_01_homography_maps_the_four_corners() {
    let from = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let to = [(10.0, 5.0), (90.0, 15.0), (100.0, 80.0), (0.0, 70.0)];
    let h = Homography::from_corners(from, to).expect("solvable");
    for (a, b) in from.iter().zip(&to) {
        let (x, y) = h.apply(*a).expect("finite");
        assert!(
            near(x, b.0) && near(y, b.1),
            "{a:?} -> ({x}, {y}) not {b:?}"
        );
    }
    // Three corners on a line: no homography.
    let flat = [(0.0, 0.0), (1.0, 1.0), (2.0, 2.0), (0.0, 1.0)];
    assert!(Homography::from_corners(from, flat).is_none());
}

#[test]
fn s119_01_inverse_recovers_the_point() {
    let from = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let to = [(10.0, 5.0), (90.0, 15.0), (100.0, 80.0), (0.0, 70.0)];
    let h = Homography::from_corners(from, to).expect("solvable");
    let inv = h.inverse().expect("invertible");
    for p in [(0.3, 0.7), (0.0, 0.0), (0.99, 0.01), (0.5, 0.5)] {
        let q = h.apply(p).expect("there");
        let (x, y) = inv.apply(q).expect("back");
        assert!(near(x, p.0) && near(y, p.1), "{p:?} -> {q:?} -> ({x}, {y})");
        assert!(x.is_finite() && y.is_finite());
    }
}

/// A 4 × 4 texture of straight linear colours: texel (i, j) is (i/3, j/3, 0, 1).
fn ramp() -> TexturePixels {
    let mut px = Vec::new();
    for j in 0..4 {
        for i in 0..4 {
            px.extend_from_slice(&[i as f32 / 3.0, j as f32 / 3.0, 0.0, 1.0]);
        }
    }
    TexturePixels::new(4, 4, px).expect("texture")
}

// S119-02: bilinear at the centre of a texel gives its colour; repeat and
// mirror wrap with no jump; the bicubic stays in range.
#[test]
fn s119_02_bilinear_at_a_texel_center() {
    let t = ramp();
    for (i, j) in [(0, 0), (1, 2), (3, 3)] {
        let u = (i as f64 + 0.5) / 4.0;
        let v = (j as f64 + 0.5) / 4.0;
        let c = t.bilinear(u, v, TextureWrap::Clamp, 0);
        assert!(
            (c[0] - i as f32 / 3.0).abs() < 1e-5 && (c[1] - j as f32 / 3.0).abs() < 1e-5,
            "{c:?}"
        );
    }
}

#[test]
fn s119_02_repeat_and_mirror_are_continuous() {
    let t = ramp();
    // Repeat: u and u + 1 are the same.
    for u in [0.1, 0.37, 0.8] {
        assert_eq!(
            t.bilinear(u, 0.4, TextureWrap::Repeat, 0),
            t.bilinear(u + 1.0, 0.4, TextureWrap::Repeat, 0)
        );
    }
    // Mirror: no jump across the edge.
    let a = t.bilinear(0.999, 0.5, TextureWrap::Mirror, 0);
    let b = t.bilinear(1.001, 0.5, TextureWrap::Mirror, 0);
    assert!((a[0] - b[0]).abs() < 0.01, "{a:?} {b:?}");
    // Bicubic: no halo past the range of the texels.
    for k in 0..40 {
        let u = k as f64 / 40.0;
        let c = t.bicubic(u, 0.5, TextureWrap::Clamp);
        assert!((-1e-4..=1.0 + 1e-4).contains(&c[0]), "{u}: {c:?}");
    }
}

fn layer(base: [f32; 4], n: usize) -> (Vec<f32>, Vec<f32>) {
    let mut rgba = Vec::new();
    for _ in 0..n * n {
        rgba.extend_from_slice(&base);
    }
    (rgba, vec![base[3]; n * n])
}

/// The texture of `t` with `pixels` over an `n` × `n` element of side `n`.
fn textured(texture: &TextureFinish, pixels: &TexturePixels, n: usize, base: [f32; 4]) -> Vec<f32> {
    let (rgba, mask) = layer(base, n);
    let geometry = Geometry::upright(0.0, 0.0, n as f64, n as f64, 1.0);
    apply(
        &rgba,
        &mask,
        (n, n),
        texture,
        (pixels, None),
        &geometry,
        FinishQuality::Export,
    )
}

/// [`textured`] with the height of a material.
fn textured_with(
    texture: &TextureFinish,
    (pixels, heights): (&TexturePixels, &TexturePixels),
    n: usize,
    base: [f32; 4],
) -> Vec<f32> {
    let (rgba, mask) = layer(base, n);
    let geometry = Geometry::upright(0.0, 0.0, n as f64, n as f64, 1.0);
    apply(
        &rgba,
        &mask,
        (n, n),
        texture,
        (pixels, Some(heights)),
        &geometry,
        FinishQuality::Export,
    )
}

fn white_black() -> TexturePixels {
    // Left half white, right half black.
    let mut px = Vec::new();
    for _j in 0..8 {
        for i in 0..8 {
            let v = if i < 4 { 1.0 } else { 0.0 };
            px.extend_from_slice(&[v, v, v, 1.0]);
        }
    }
    TexturePixels::new(8, 8, px).expect("texture")
}

// S119-03: «Color»: no mix leaves the base, full mix replaces it; «Aclarar»
// never darkens.
#[test]
fn s119_03_mix_zero_keeps_the_base() {
    let base = [0.3, 0.4, 0.5, 1.0];
    let t = TextureFinish {
        mode: TextureMode::Color,
        mix: 0.0,
        ..TextureFinish::default()
    };
    let out = textured(&t, &white_black(), 8, base);
    for px in out.chunks(4) {
        assert!(
            (px[0] - 0.3).abs() < 1e-5 && (px[3] - 1.0).abs() < 1e-6,
            "{px:?}"
        );
    }
    let full = TextureFinish { mix: 1.0, ..t };
    let out = textured(&full, &white_black(), 8, base);
    assert!(
        out[0] > 0.9,
        "white where the texture is white: {:?}",
        &out[..4]
    );
}

#[test]
fn s119_03_screen_never_darkens() {
    let base = [0.3, 0.4, 0.5, 1.0];
    let t = TextureFinish {
        mode: TextureMode::Color,
        screen: true,
        mix: 1.0,
        ..TextureFinish::default()
    };
    let out = textured(&t, &white_black(), 8, base);
    for px in out.chunks(4) {
        assert!(
            px[0] >= 0.3 - 1e-5 && px[1] >= 0.4 - 1e-5 && px[2] >= 0.5 - 1e-5,
            "{px:?}"
        );
    }
}

/// A texture with a bright ridge down the middle: a height.
fn ridge() -> TexturePixels {
    let n = 32;
    let mut px = Vec::new();
    for _j in 0..n {
        for i in 0..n {
            let d = (i as f32 + 0.5 - n as f32 / 2.0).abs() / (n as f32 / 2.0);
            let v = (1.0 - d).max(0.0);
            px.extend_from_slice(&[v, v, v, 1.0]);
        }
    }
    TexturePixels::new(n, n, px).expect("texture")
}

// S119-04: «Relieve»: the brightness is a height; the two sides of a ridge
// are lit differently; no depth is flat.
#[test]
fn s119_04_relief_light_and_dark_sides() {
    let base = [0.5, 0.5, 0.5, 1.0];
    let t = TextureFinish {
        mode: TextureMode::Relief,
        depth: 40.0,
        wrap: TextureWrap::Clamp,
        ..TextureFinish::default()
    };
    let n = 32;
    let out = textured(&t, &ridge(), n, base);
    let at = |x: usize| out[(16 * n + x) * 4];
    // Light from the upper left: the left slope faces it.
    assert!(at(10) > at(22) + 0.02, "{} {}", at(10), at(22));
    let flat = TextureFinish { depth: 0.0, ..t };
    let out = textured(&flat, &ridge(), n, base);
    assert!(
        out.chunks(4).all(|p| (p[0] - 0.5).abs() < 1e-4),
        "no depth, no relief"
    );
}

// D-134: a material lights its own height, not the brightness of its
// colour: a flat height gives no relief over a ridged colour, and the ridge
// as height lights its sides like the brightness did.
#[test]
fn s119_material_relief_follows_its_height() {
    let base = [0.5, 0.5, 0.5, 1.0];
    let t = TextureFinish {
        mode: TextureMode::Relief,
        depth: 40.0,
        wrap: TextureWrap::Clamp,
        ..TextureFinish::default()
    };
    let n = 32;
    let flat = TexturePixels::new(1, 1, vec![0.5, 0.5, 0.5, 1.0]).expect("flat");
    let out = textured_with(&t, (&ridge(), &flat), n, base);
    assert!(
        out.chunks(4).all(|p| (p[0] - 0.5).abs() < 1e-4),
        "a flat height is flat"
    );
    let uniform = TexturePixels::new(1, 1, vec![0.5, 0.5, 0.5, 1.0]).expect("uniform");
    let out = textured_with(&t, (&uniform, &ridge()), n, base);
    let at = |x: usize| out[(16 * n + x) * 4];
    assert!(at(10) > at(22) + 0.02, "{} {}", at(10), at(22));
}

// S119-05: «Relieve suave» lowers the spread of the normals.
#[test]
fn s119_05_soft_relief_is_smoother() {
    let base = [0.5, 0.5, 0.5, 1.0];
    let n = 32;
    let noisy = {
        let mut px = Vec::new();
        for j in 0..n {
            for i in 0..n {
                let v = if (i + j) % 2 == 0 { 0.8 } else { 0.2 };
                px.extend_from_slice(&[v, v, v, 1.0]);
            }
        }
        TexturePixels::new(n, n, px).expect("texture")
    };
    let spread = |mode| {
        let t = TextureFinish {
            mode,
            depth: 30.0,
            ..TextureFinish::default()
        };
        let out = textured(&t, &noisy, n, base);
        let lums: Vec<f32> = out.chunks(4).map(|p| p[0]).collect();
        let mean = lums.iter().sum::<f32>() / lums.len() as f32;
        lums.iter().map(|l| (l - mean).powi(2)).sum::<f32>() / lums.len() as f32
    };
    assert!(spread(TextureMode::ReliefSoft) < spread(TextureMode::Relief) * 0.5);
}

// S119-06: «Altura»: the seamless height lowers the step where the texture
// repeats.
#[test]
fn s119_06_seamless_height_reduces_the_edge_step() {
    // A ramp: 0 on the left, 1 on the right; repeated, a hard step.
    let n = 32;
    let mut px = Vec::new();
    for _j in 0..n {
        for i in 0..n {
            let v = i as f32 / (n - 1) as f32;
            px.extend_from_slice(&[v, v, v, 1.0]);
        }
    }
    let t = TexturePixels::new(n, n, px).expect("texture");
    let raw = t.luma_plane();
    let seamless = t.seamless_height();
    let step = |h: &[f32]| {
        (0..n)
            .map(|j| (h[j * n + n - 1] - h[j * n]).abs())
            .sum::<f32>()
    };
    assert!(
        step(&seamless) < step(&raw) * 0.5,
        "{} {}",
        step(&seamless),
        step(&raw)
    );
    assert!(seamless.iter().all(|v| (0.0..=1.0).contains(v)));
}

// S119-07: «Relieve de imagen»: a flat map changes nothing; «Voltear verde»
// turns the green over.
#[test]
fn s119_07_flat_normal_map_changes_nothing() {
    let base = [0.4, 0.3, 0.2, 1.0];
    let flat = TexturePixels::from_srgb8(1, 1, &[128, 128, 255, 255]).expect("texture");
    let t = TextureFinish {
        mode: TextureMode::ImageRelief,
        depth: 50.0,
        mix: 0.0,
        ..TextureFinish::default()
    };
    let out = textured(&t, &flat, 8, base);
    for px in out.chunks(4) {
        assert!(
            (px[0] - 0.4).abs() < 0.01 && (px[1] - 0.3).abs() < 0.01,
            "{px:?}"
        );
    }
}

#[test]
fn s119_07_flip_y() {
    // A normal leaning down (green low): lit from above it is darker; turned
    // over it leans up and is lighter.
    let base = [0.5, 0.5, 0.5, 1.0];
    let tilted = TexturePixels::from_srgb8(1, 1, &[128, 40, 230, 255]).expect("texture");
    let t = TextureFinish {
        mode: TextureMode::ImageRelief,
        depth: 50.0,
        mix: 0.0,
        light_azimuth_deg: 270.0,
        ..TextureFinish::default()
    };
    let plain = textured(&t, &tilted, 4, base)[0];
    let flipped = textured(&TextureFinish { flip_y: true, ..t }, &tilted, 4, base)[0];
    assert!((plain - flipped).abs() > 0.05, "{plain} {flipped}");
}

// S119-08: «Transparencia»: white is clear and black solid; «Invertir»
// swaps them.
#[test]
fn s119_08_white_is_transparent() {
    let base = [0.5, 0.5, 0.5, 1.0];
    let t = TextureFinish {
        mode: TextureMode::Transparency,
        mix: 1.0,
        wrap: TextureWrap::Clamp,
        ..TextureFinish::default()
    };
    let out = textured(&t, &white_black(), 8, base);
    let alpha = |x: usize| out[(4 * 8 + x) * 4 + 3];
    assert!(
        alpha(1) < 0.01 && alpha(6) > 0.99,
        "{} {}",
        alpha(1),
        alpha(6)
    );
    let swapped = textured(
        &TextureFinish { invert: true, ..t },
        &white_black(),
        8,
        base,
    );
    assert!(swapped[(4 * 8 + 1) * 4 + 3] > 0.99);
}

// S119: the twelve built-in textures are made here, the same every time,
// and repeat with no seam.
#[test]
fn s119_builtin_textures_are_seamless_and_stable() {
    use BuiltinTexture::*;
    for kind in [
        Paper, Canvas, Fabric, Stone, Wood, Metal, Clouds, Grain, Dots, Lines, Cracks, Noise,
    ] {
        let a = builtin(kind);
        let b = builtin(kind);
        assert_eq!(a.width, BUILTIN_SIDE);
        assert!(std::sync::Arc::ptr_eq(&a, &b), "made once");
        // The last column meets the first as two neighbours do.
        let luma = a.luma_plane();
        let n = a.width;
        let seam: f32 = (0..n)
            .map(|j| (luma[j * n + n - 1] - luma[j * n]).abs())
            .sum::<f32>()
            / n as f32;
        let inner: f32 = (0..n)
            .map(|j| (luma[j * n + n / 2] - luma[j * n + n / 2 - 1]).abs())
            .sum::<f32>()
            / n as f32;
        assert!(
            seam <= inner * 3.0 + 0.02,
            "{kind:?}: seam {seam} inner {inner}"
        );
    }
}

// S119-01: with a perspective the corners of the texture land on the four
// corners given.
#[test]
fn s119_01_perspective_moves_the_corners() {
    let corners = [
        TextureCorner { x: 0.0, y: 0.0 },
        TextureCorner { x: 0.5, y: 0.0 },
        TextureCorner { x: 0.5, y: 0.5 },
        TextureCorner { x: 0.0, y: 0.5 },
    ];
    let t = TextureFinish {
        mode: TextureMode::Color,
        mix: 1.0,
        wrap: TextureWrap::Clamp,
        perspective: Some(corners),
        ..TextureFinish::default()
    };
    // The texture is squeezed into the upper-left quarter: there its left
    // half is white; the right of the element is clamped to the black edge.
    let out = textured(&t, &white_black(), 16, [0.5, 0.5, 0.5, 1.0]);
    assert!(out[(2 * 16 + 1) * 4] > 0.9, "upper left white");
    assert!(out[(2 * 16 + 14) * 4] < 0.1, "right side black");
}
