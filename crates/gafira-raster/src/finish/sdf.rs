//! The signed distance to the edge of an element (spec 117): positive
//! inside, negative outside, in device px, with the antialias of the edge
//! kept in a band around it.
//!
//! The coverage is cut at one half; the exact Euclidean distance to the
//! nearest pixel of the other side (outside the layer is background)
//! comes from the transform of
//! Felzenszwalb and Huttenlocher, separable by columns and rows, `O(W·H)`.
//! The edge lies half way between an inside and an outside pixel, so each
//! side is shifted by half a pixel. A pixel partly covered, in the band of
//! 1.5 px, takes the distance its coverage implies instead.

/// Far beyond any image side: a plane with nothing to measure against.
const FAR: f32 = 1.0e20;

/// The signed distance of each pixel of the `width` × `height` coverage
/// `mask` (0 to 1) to the edge of the element.
#[must_use]
pub fn signed_distance(mask: &[f32], width: usize, height: usize) -> Vec<f32> {
    let len = width * height;
    if len == 0 || mask.len() != len {
        return vec![0.0; mask.len()];
    }
    // Outside the layer is background: the distances are measured on the
    // layer with a ring of one background pixel around it, so an element
    // that reaches the edge of its layer has its edge there.
    let (pw, ph) = (width + 2, height + 2);
    let mut inside = vec![false; pw * ph];
    for y in 0..height {
        for x in 0..width {
            inside[(y + 1) * pw + x + 1] = mask[y * width + x] >= 0.5;
        }
    }
    // Squared distance to the nearest outside pixel, and to the nearest
    // inside one.
    let to_out = squared(&inside, false, pw, ph);
    let to_in = squared(&inside, true, pw, ph);
    let cap = (width + height) as f32;
    let mut d: Vec<f32> = (0..len)
        .map(|i| {
            let p = (i / width + 1) * pw + i % width + 1;
            if inside[p] {
                far_or(to_out[p], cap) - 0.5
            } else {
                -(far_or(to_in[p], cap) - 0.5)
            }
        })
        .collect();
    // The band: a pixel partly covered is where its coverage says. The
    // gradient of a one-pixel antialiased edge is at most 1, so it only
    // stretches a steeper ramp.
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            let a = mask[i];
            if a <= 0.0 || a >= 1.0 || d[i].abs() > 1.5 {
                continue;
            }
            let at = |x: usize, y: usize| mask[y * width + x];
            let gx = (at((x + 1).min(width - 1), y) - at(x.saturating_sub(1), y)) / 2.0;
            let gy = (at(x, (y + 1).min(height - 1)) - at(x, y.saturating_sub(1))) / 2.0;
            let grad = gx.hypot(gy).max(1.0);
            d[i] = (a - 0.5) / grad;
        }
    }
    d
}

fn far_or(squared: f32, cap: f32) -> f32 {
    if squared >= FAR { cap } else { squared.sqrt() }
}

/// The squared distance of every pixel to the nearest pixel whose
/// `inside` is `target`.
fn squared(inside: &[bool], target: bool, width: usize, height: usize) -> Vec<f32> {
    let mut grid: Vec<f32> = inside
        .iter()
        .map(|i| if *i == target { 0.0 } else { FAR })
        .collect();
    let n = width.max(height);
    let mut line = vec![0.0; n];
    let mut out = vec![0.0; n];
    let mut v = vec![0usize; n];
    let mut z = vec![0.0f32; n + 1];
    for x in 0..width {
        for y in 0..height {
            line[y] = grid[y * width + x];
        }
        transform(&line[..height], &mut out[..height], &mut v, &mut z);
        for y in 0..height {
            grid[y * width + x] = out[y];
        }
    }
    for y in 0..height {
        line[..width].copy_from_slice(&grid[y * width..(y + 1) * width]);
        transform(&line[..width], &mut out[..width], &mut v, &mut z);
        grid[y * width..(y + 1) * width].copy_from_slice(&out[..width]);
    }
    grid
}

/// The 1D squared distance transform of `f` into `d` (lower envelope of
/// parabolas); `v` and `z` are scratch of at least `f.len()` and
/// `f.len() + 1`.
fn transform(f: &[f32], d: &mut [f32], v: &mut [usize], z: &mut [f32]) {
    let n = f.len();
    if n == 0 {
        return;
    }
    // Pixels at `FAR` are no parabola at all.
    let Some(first) = (0..n).find(|q| f[*q] < FAR) else {
        d.fill(FAR);
        return;
    };
    let mut k = 0usize;
    v[0] = first;
    z[0] = f32::NEG_INFINITY;
    z[1] = f32::INFINITY;
    for q in first + 1..n {
        if f[q] >= FAR {
            continue;
        }
        let qf = q as f32;
        loop {
            let p = v[k];
            let pf = p as f32;
            let s = ((f[q] + qf * qf) - (f[p] + pf * pf)) / (2.0 * qf - 2.0 * pf);
            if s <= z[k] && k > 0 {
                k -= 1;
                continue;
            }
            if s <= z[k] {
                // The new parabola is below the only one there is.
                v[0] = q;
                z[0] = f32::NEG_INFINITY;
                z[1] = f32::INFINITY;
                break;
            }
            k += 1;
            v[k] = q;
            z[k] = s;
            z[k + 1] = f32::INFINITY;
            break;
        }
    }
    let mut k = 0usize;
    for (q, out) in d.iter_mut().enumerate() {
        let qf = q as f32;
        while z[k + 1] < qf {
            k += 1;
        }
        let p = v[k];
        let dq = qf - p as f32;
        *out = dq * dq + f[p];
    }
}
