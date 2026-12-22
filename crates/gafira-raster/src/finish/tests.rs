use std::sync::Arc;

use gafira_doc::{FinishStack, ReliefFinish, ShadowFinish};

use super::*;
use crate::{PixelBuf, PixelData};

/// An `n` × `n` coverage with a `side` × `side` square of ones at `at`.
fn square(n: usize, at: usize, side: usize) -> Vec<f32> {
    let mut mask = vec![0.0; n * n];
    for y in at..at + side {
        for x in at..at + side {
            mask[y * n + x] = 1.0;
        }
    }
    mask
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

// S117-03: the signed distance of a 7 × 7 square: positive inside, negative
// outside, the edge half way between pixels, Euclidean at the corners.
#[test]
fn s117_02_sdf_of_a_rectangle() {
    let n = 15;
    let mask = square(n, 4, 7);
    let d = signed_distance(&mask, n, n);
    let at = |x: usize, y: usize| d[y * n + x];
    // The centre (7, 7) is 4 px from the nearest background pixel.
    assert!(near(at(7, 7), 3.5), "{}", at(7, 7));
    // An edge pixel inside and its neighbour outside straddle the edge.
    assert!(near(at(4, 7), 0.5), "{}", at(4, 7));
    assert!(near(at(3, 7), -0.5), "{}", at(3, 7));
    // Three px right of the right edge (x = 10).
    assert!(near(at(13, 7), -2.5), "{}", at(13, 7));
    // Diagonally off the corner (4, 4): √2 from it.
    assert!(near(at(3, 3), -(2.0_f32.sqrt() - 0.5)), "{}", at(3, 3));
    assert!(near(at(1, 1), -(18.0_f32.sqrt() - 0.5)), "{}", at(1, 1));
    // Symmetric: every pixel and its mirror agree.
    for y in 0..n {
        for x in 0..n {
            assert!(near(at(x, y), at(n - 1 - x, y)), "({x}, {y})");
            assert!(near(at(x, y), at(y, x)), "({x}, {y})");
        }
    }
    // Antialias: an edge pixel three quarters covered sits a quarter inside.
    let mut soft = mask.clone();
    for y in 4..11 {
        soft[y * n + 11] = 0.75;
    }
    let d = signed_distance(&soft, n, n);
    assert!(near(d[7 * n + 11], 0.25), "{}", d[7 * n + 11]);
    assert!(
        near(d[7 * n + 7], 3.5),
        "the inside is not moved: {}",
        d[7 * n + 7]
    );
    // An empty mask is all outside, a full one all inside.
    assert!(signed_distance(&[0.0; 9], 3, 3).iter().all(|v| *v < 0.0));
    assert!(signed_distance(&[1.0; 9], 3, 3).iter().all(|v| *v > 0.0));
}

// S118-04 regression (owner report): an element that fills its layer up to
// the edges has its edge there on every side, not only where a row of
// background happens to be: outside the layer is background.
#[test]
fn s118_04_an_element_touching_the_layer_edges_has_its_edge_there() {
    let n = 9;
    let d = signed_distance(&vec![1.0; n * n], n, n);
    let at = |x: usize, y: usize| d[y * n + x];
    for i in 0..n {
        assert!(near(at(0, i), 0.5), "left {}", at(0, i));
        assert!(near(at(n - 1, i), 0.5), "right {}", at(n - 1, i));
        assert!(near(at(i, 0), 0.5), "top {}", at(i, 0));
        assert!(near(at(i, n - 1), 0.5), "bottom {}", at(i, n - 1));
    }
    assert!(near(at(4, 4), 4.5), "the middle {}", at(4, 4));
    // Touching on two sides only: the same distances on all four.
    let mut mask = vec![0.0; n * n];
    for y in 0..n - 2 {
        for x in 2..n {
            mask[y * n + x] = 1.0;
        }
    }
    let d = signed_distance(&mask, n, n);
    assert!(near(d[3 * n + 2], 0.5), "left edge {}", d[3 * n + 2]);
    assert!(
        near(d[3 * n + (n - 1)], 0.5),
        "right edge at the layer {}",
        d[3 * n + n - 1]
    );
    assert!(near(d[5], 0.5), "top edge at the layer {}", d[5]);
}

// S117-02: the shared blur keeps a constant field constant away from its
// edges, and keeps its energy.
#[test]
fn s117_02_blur_keeps_a_constant_field() {
    let (w, h) = (64, 64);
    let radius = 6.0;
    let blurred = crate::effects::blur_plane(&vec![0.5; w * h], w, h, radius);
    // The kernel reaches 3σ, σ = radius / 2.
    let k = (1.5_f64 * radius).ceil() as usize;
    for y in k..h - k {
        for x in k..w - k {
            assert!(
                near(blurred[y * w + x], 0.5),
                "({x}, {y}) {}",
                blurred[y * w + x]
            );
        }
    }
    let mut dot = vec![0.0; w * h];
    dot[32 * w + 32] = 1.0;
    let spread: f32 = crate::effects::blur_plane(&dot, w, h, radius).iter().sum();
    assert!((spread - 1.0).abs() < 1e-3, "{spread}");
}

// S117-02: the light of the upper left (225°) lights a slope rising to the
// lower right on its upper-left side: a relief whose normal sign is
// inverted fails here.
#[test]
fn s117_02_the_light_comes_from_the_upper_left() {
    let light = Light::new(225.0, 45.0);
    let [x, y, z] = light.dir;
    assert!(x < 0.0 && y < 0.0 && z > 0.0, "{:?}", light.dir);
    assert!(near((x * x + y * y + z * z).sqrt(), 1.0));
    // A dome: high in the middle, its upper-left side faces the light.
    let n = 21;
    let h: Vec<f32> = (0..n * n)
        .map(|i| {
            let (px, py) = ((i % n) as f32 - 10.0, (i / n) as f32 - 10.0);
            (100.0 - px * px - py * py).max(0.0) / 10.0
        })
        .collect();
    let upper_left = light.shade(normal_from_height(&h, n, n, 6, 6));
    let lower_right = light.shade(normal_from_height(&h, n, n, 14, 14));
    let flat = light.shade(normal_from_height(&h, n, n, 10, 10));
    assert!(
        upper_left > flat && flat > lower_right,
        "{upper_left} {flat} {lower_right}"
    );
    assert!(
        lower_right >= AMBIENT - 1e-6,
        "never below the ambient light"
    );
    // Straight up from a flat surface: diffuse is the elevation's sine.
    let up = light.shade([0.0, 0.0, 1.0]);
    let expected = AMBIENT + (1.0 - AMBIENT) * 45f32.to_radians().sin();
    assert!(near(up, expected), "{up} {expected}");
    // The specular light peaks on the half vector.
    assert!(light.specular([0.0, 0.0, 1.0], SHININESS) < light.specular(half(&light), SHININESS));
}

fn half(light: &Light) -> [f32; 3] {
    let [x, y, z] = light.dir;
    let (x, y, z) = (x, y, z + 1.0);
    let len = (x * x + y * y + z * z).sqrt();
    [x / len, y / len, z / len]
}

fn input_of(rgba: &[f32], mask: &[f32], w: u32, h: u32) -> FinishInput<'static> {
    let rgba: &'static [f32] = Box::leak(rgba.to_vec().into_boxed_slice());
    let mask: &'static [f32] = Box::leak(mask.to_vec().into_boxed_slice());
    FinishInput {
        rgba: ImageView::new(w, h, PixelData::RgbaF32(rgba)).expect("a view"),
        mask,
        origin: (0, 0),
        backdrop: None,
    }
}

fn shadow_stack() -> FinishStack {
    FinishStack {
        shadow: Some(ShadowFinish {
            distance: 10.0,
            spread: 2.0,
            blur: 8.0,
            ..ShadowFinish::default()
        }),
        ..FinishStack::default()
    }
}

// S117-02: an empty stack plans nothing; a shadow asks for its reach as
// bleed and keeps the vector (no flattened layer); bad inputs are refused.
#[test]
fn s117_02_plan_of_an_empty_stack_and_its_bleed() {
    let (w, h) = (8, 8);
    let input = input_of(&vec![0.5; w * h * 4], &vec![1.0; w * h], w as u32, h as u32);
    let spec = |stack, scale| FinishSpec {
        stack,
        scale,
        seed: 1,
        bounds: [0.0, 0.0, 8.0, 8.0],
        to_local: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        size: [1.0, 1.0],
        texture: None,
        texture_height: None,
        target: FinishTarget::Shape,
        shadow_only: false,
    };
    let empty = plan_finish(
        &input,
        &spec(FinishStack::default(), 1.0),
        FinishQuality::Export,
    )
    .expect("a plan");
    assert!(empty.is_empty());
    assert_eq!(empty.bleed, Bleed::default());
    let shadow =
        plan_finish(&input, &spec(shadow_stack(), 2.0), FinishQuality::Export).expect("a plan");
    assert!(
        shadow.flattened.is_none(),
        "a shadow alone keeps the vector"
    );
    // Spec 121 §5: distance, spread and blur, and a pixel to spare.
    assert_eq!(shadow.bleed, Bleed::even(42.0), "(10 + 2 + 8 + 1) × 2");
    assert_eq!(
        bleed_of(&shadow_stack(), 1.0, [1.0, 1.0], [1.0, 1.0]),
        Bleed::even(21.0)
    );
    let huge = FinishStack {
        shadow: Some(ShadowFinish {
            distance: 500.0,
            spread: 200.0,
            blur: 200.0,
            ..ShadowFinish::default()
        }),
        ..FinishStack::default()
    };
    assert_eq!(
        bleed_of(&huge, 32.0, [1.0, 1.0], [1.0, 1.0]).left,
        Bleed::MAX,
        "capped"
    );
    assert_eq!(
        plan_finish(
            &input,
            &spec(FinishStack::default(), 0.0),
            FinishQuality::Preview
        ),
        Err(FinishError::BadScale)
    );
    let short = FinishInput {
        mask: &input.mask[..10],
        ..input
    };
    assert_eq!(
        plan_finish(
            &short,
            &spec(FinishStack::default(), 1.0),
            FinishQuality::Preview
        ),
        Err(FinishError::MaskSize {
            expected: 64,
            actual: 10
        })
    );
    let bytes = vec![0u8; w * h * 4];
    let srgb = FinishInput {
        rgba: ImageView::new(w as u32, h as u32, PixelData::Rgba8(&bytes)).expect("a view"),
        ..input
    };
    assert_eq!(
        plan_finish(
            &srgb,
            &spec(FinishStack::default(), 1.0),
            FinishQuality::Preview
        ),
        Err(FinishError::NotLinear)
    );
}

fn key(node: u64, stack: u64) -> FinishKey {
    FinishKey {
        node,
        content: 7,
        stack,
        scale_milli: 1000,
        quality: FinishQuality::Preview,
    }
}

fn plan_of(bytes: usize) -> Arc<FinishPlan> {
    let px = bytes / 16;
    let image = ImageBuf::new(px as u32, 1, PixelBuf::RgbaF32(vec![0.0; px * 4])).expect("buf");
    Arc::new(FinishPlan {
        flattened: Some(image),
        ..FinishPlan::default()
    })
}

// S117-10: a plan is found again under the same key; any change of the key
// (stack, content, scale, quality) misses; the budget drops the least
// recently used first.
#[test]
fn s117_10_cache_invalidates_on_edit() {
    let mut cache = FinishCache::new(4096);
    let stack = stack_hash(&shadow_stack());
    let plan = plan_of(1024);
    cache.insert(key(1, stack), Arc::clone(&plan));
    assert!(Arc::ptr_eq(
        &cache.get(&key(1, stack)).expect("kept"),
        &plan
    ));
    let mut edited = shadow_stack();
    if let Some(s) = edited.shadow.as_mut() {
        s.blur = 9.0;
    }
    let changed = stack_hash(&edited);
    assert_ne!(changed, stack, "an edit changes the hash");
    assert!(cache.get(&key(1, changed)).is_none(), "an edit misses");
    assert!(
        cache
            .get(&FinishKey {
                scale_milli: 2000,
                ..key(1, stack)
            })
            .is_none()
    );
    assert!(
        cache
            .get(&FinishKey {
                content: 8,
                ..key(1, stack)
            })
            .is_none()
    );
    assert!(
        cache
            .get(&FinishKey {
                quality: FinishQuality::Export,
                ..key(1, stack)
            })
            .is_none()
    );
    assert_eq!(cache.bytes(), 1024);
    // Three more of 1 KB: the budget of 4 KB holds four, so all stay; a
    // fifth drops the least recently used, which is node 2 (node 1 was
    // just read).
    for node in 2..=4 {
        cache.insert(key(node, stack), plan_of(1024));
    }
    assert_eq!(cache.len(), 4);
    cache.get(&key(1, stack));
    cache.insert(key(5, stack), plan_of(1024));
    assert_eq!(cache.len(), 4);
    assert!(
        cache.get(&key(2, stack)).is_none(),
        "the least recently used went"
    );
    assert!(cache.get(&key(1, stack)).is_some());
    assert!(cache.bytes() <= 4096);
    // A plan larger than the budget is not kept.
    cache.insert(key(9, stack), plan_of(8192));
    assert!(cache.get(&key(9, stack)).is_none());
    // The same stack hashes the same every time.
    assert_eq!(stack_hash(&shadow_stack()), stack);
    assert_ne!(stack_hash(&FinishStack::default()), stack);
}

// S117-11: the same seed gives the same noise, bit for bit, at any
// resolution of the same document point; another seed changes it; the
// effective seed mixes the node, the stack and the finish's own seed.
#[test]
fn s117_11_same_seed_same_bytes() {
    let grid = |seed: u64| -> Vec<u32> {
        (0..64)
            .map(|i| fbm(seed, f64::from(i % 8) * 0.37, f64::from(i / 8) * 0.37, 4).to_bits())
            .collect()
    };
    assert_eq!(grid(42), grid(42));
    assert_ne!(grid(42), grid(43));
    let values: Vec<f32> = grid(42).into_iter().map(f32::from_bits).collect();
    assert!(values.iter().all(|v| (0.0..=1.0).contains(v)), "{values:?}");
    let spread = values.iter().copied().fold(f32::NEG_INFINITY, f32::max)
        - values.iter().copied().fold(f32::INFINITY, f32::min);
    assert!(spread > 0.1, "it varies: {spread}");
    // A document point is the same wherever it is sampled from.
    assert_eq!(
        value_noise(5, 3.25, 7.5).to_bits(),
        value_noise(5, 3.25, 7.5).to_bits()
    );
    let relief = FinishStack {
        relief: Some(ReliefFinish::default()),
        ..FinishStack::default()
    };
    let node = effective_seed(11, &relief, 0);
    assert_eq!(node, effective_seed(11, &relief, 0));
    assert_ne!(node, effective_seed(12, &relief, 0), "another node");
    assert_ne!(node, effective_seed(11, &relief, 9), "its own seed");
    assert_ne!(
        node,
        effective_seed(11, &shadow_stack(), 0),
        "another stack"
    );
}
