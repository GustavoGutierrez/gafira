//! Seeded noise in document space (spec 117): the same seed and point give
//! the same value at every resolution, so the preview and the export agree.
//! No clock, no global state: a lattice of hashed values, smoothly
//! interpolated.

/// The lattice value at `(ix, iy)` for `seed`, in `0..1`.
fn lattice(seed: u64, ix: i64, iy: i64) -> f32 {
    let h = mix(seed ^ mix(ix as u64 ^ mix(iy as u64 ^ 0x9E37_79B9_7F4A_7C15)));
    // 24 bits: exact in f32.
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// The finaliser of SplitMix64: every input bit reaches every output bit.
pub(super) fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// Value noise in `0..1` at the document point `(x, y)`, cells of 1 unit.
#[must_use]
pub fn value_noise(seed: u64, x: f64, y: f64) -> f32 {
    if !(x.is_finite() && y.is_finite()) {
        return 0.0;
    }
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i64, fy as i64);
    let (tx, ty) = (smooth(x - fx), smooth(y - fy));
    let v = |dx: i64, dy: i64| f64::from(lattice(seed, ix + dx, iy + dy));
    let top = v(0, 0) + (v(1, 0) - v(0, 0)) * tx;
    let bottom = v(0, 1) + (v(1, 1) - v(0, 1)) * tx;
    (top + (bottom - top) * ty) as f32
}

/// `octaves` of value noise, each twice as fine and half as strong, in
/// `0..1`; each octave has a seed of its own.
#[must_use]
pub fn fbm(seed: u64, x: f64, y: f64, octaves: u32) -> f32 {
    let (mut sum, mut total, mut amp, mut freq) = (0.0f64, 0.0f64, 1.0f64, 1.0f64);
    for octave in 0..octaves.max(1) {
        let s = mix(seed ^ u64::from(octave));
        sum += amp * f64::from(value_noise(s, x * freq, y * freq));
        total += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    (sum / total) as f32
}
