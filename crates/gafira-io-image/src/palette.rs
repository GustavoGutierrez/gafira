//! An image in a palette of at most 256 colours (spec 164): exact when it
//! has no more than that, else the colours that stand for it best.

use std::collections::HashMap;

type Rgba = [u8; 4];

/// An image as the number of the colour of each pixel.
pub(crate) struct Indexed {
    colors: Vec<Rgba>,
    pixels: Vec<u8>,
}

impl Indexed {
    /// The bits each pixel needs: 1, 2, 4 or 8.
    pub(crate) fn bits(&self) -> usize {
        match self.colors.len() {
            0..=2 => 1,
            3..=4 => 2,
            5..=16 => 4,
            _ => 8,
        }
    }

    pub(crate) fn rgb(&self) -> Vec<u8> {
        let rgb = self.colors.iter().flat_map(|c| [c[0], c[1], c[2]]);
        rgb.collect()
    }

    /// The transparency of each colour, `None` when all are opaque.
    pub(crate) fn alpha(&self) -> Option<Vec<u8>> {
        let alpha: Vec<u8> = self.colors.iter().map(|c| c[3]).collect();
        alpha.iter().any(|a| *a < 255).then_some(alpha)
    }

    /// The rows of the file, `bits` a pixel, each starting on a byte.
    pub(crate) fn packed(&self, width: usize, bits: usize) -> Vec<u8> {
        if bits == 8 {
            return self.pixels.clone();
        }
        let each = 8 / bits;
        let rows = self.pixels.chunks(width.max(1));
        rows.flat_map(|row| {
            row.chunks(each).map(move |part| {
                let shifted = part.iter().enumerate();
                shifted.fold(0, |byte, (at, v)| byte | (v << (8 - bits * (at + 1))))
            })
        })
        .collect()
    }
}

/// A clear pixel has no colour.
fn seen(p: &[u8]) -> Rgba {
    match p[3] {
        0 => [0; 4],
        a => [p[0], p[1], p[2], a],
    }
}

/// `pixels` with no change at all, if they have at most `most` colours.
pub(crate) fn exact(pixels: &[u8], most: usize) -> Option<Indexed> {
    let mut numbers: HashMap<Rgba, u8> = HashMap::new();
    let mut colors = Vec::new();
    let mut out = Vec::with_capacity(pixels.len() / 4);
    let mut last: Option<(Rgba, u8)> = None;
    for p in pixels.chunks_exact(4) {
        let color = seen(p);
        // Designs are flat: most pixels are like the one before.
        if let Some((_, number)) = last.filter(|(same, _)| *same == color) {
            out.push(number);
            continue;
        }
        let number = match numbers.get(&color) {
            Some(number) => *number,
            None => {
                let number = u8::try_from(colors.len()).ok()?;
                if colors.len() >= most {
                    return None;
                }
                colors.push(color);
                numbers.insert(color, number);
                number
            }
        };
        last = Some((color, number));
        out.push(number);
    }
    Some(Indexed {
        colors,
        pixels: out,
    })
}

/// `pixels`, `width` across, in at most `most` colours, from 2 to 256; with
/// `dither`, dots of two colours stand for those between them.
pub(crate) fn indexed(pixels: &[u8], width: usize, most: usize, dither: bool) -> Indexed {
    let most = most.clamp(2, 256);
    if let Some(exact) = exact(pixels, most) {
        return exact;
    }
    let colors = choose(pixels, most);
    let pixels = if dither {
        spread(pixels, width, &colors)
    } else {
        let mut known: HashMap<Rgba, u8> = HashMap::new();
        let each = pixels.chunks_exact(4).map(seen);
        each.map(|c| {
            *known
                .entry(c)
                .or_insert_with(|| nearest(c.map(f32::from), &colors))
        })
        .collect()
    };
    Indexed { colors, pixels }
}

/// How far two colours look: a colour hardly seen matters as much as it is
/// seen, and its transparency always.
fn distance(a: [f32; 4], b: [f32; 4]) -> f32 {
    let seen = (a[3] + b[3]) / 510.0;
    let part = |i: usize, weight: f32| {
        let d = (a[i] - b[i]) * seen;
        d * d * weight
    };
    let alpha = a[3] - b[3];
    part(0, 0.9) + part(1, 1.4) + part(2, 0.7) + alpha * alpha * 2.0
}

fn nearest(color: [f32; 4], colors: &[Rgba]) -> u8 {
    let mut best = (f32::INFINITY, 0);
    for (at, c) in colors.iter().enumerate() {
        let d = distance(color, c.map(f32::from));
        if d < best.0 {
            best = (d, at);
        }
    }
    // At most 256 colours.
    best.1 as u8
}

/// Pixels of nearly the same colour: their mean and how many they are.
#[derive(Clone, Copy)]
struct Heap {
    color: [f32; 4],
    count: f32,
}

/// The mean of `heaps`, and how far they are from it along each channel.
fn mean(heaps: &[Heap]) -> ([f32; 4], [f64; 4]) {
    let mut total = 0.0_f64;
    let (mut sum, mut squares) = ([0.0_f64; 4], [0.0_f64; 4]);
    for heap in heaps {
        let n = f64::from(heap.count);
        total += n;
        for i in 0..4 {
            let v = f64::from(heap.color[i]);
            sum[i] += v * n;
            squares[i] += v * v * n;
        }
    }
    let total = total.max(1.0);
    let center = sum.map(|s| s / total);
    let far = std::array::from_fn(|i| (squares[i] - center[i] * center[i] * total).max(0.0));
    (center.map(|c| c as f32), far)
}

/// The `most` colours that stand for `pixels`.
fn choose(pixels: &[u8], most: usize) -> Vec<Rgba> {
    let mut exact: HashMap<Rgba, u32> = HashMap::new();
    for p in pixels.chunks_exact(4) {
        *exact.entry(seen(p)).or_default() += 1;
    }
    // Sorted, so the same image always gets the same palette.
    let mut exact: Vec<(Rgba, u32)> = exact.into_iter().collect();
    exact.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let mut near: HashMap<Rgba, ([f64; 4], f64)> = HashMap::new();
    for (color, count) in &exact {
        let n = f64::from(*count);
        let (sum, total) = near.entry(color.map(|c| c >> 3)).or_default();
        for i in 0..4 {
            sum[i] += f64::from(color[i]) * n;
        }
        *total += n;
    }
    let mut near: Vec<_> = near.into_iter().collect();
    near.sort_unstable_by_key(|(key, _)| *key);
    let heaps: Vec<Heap> = near
        .into_iter()
        .map(|(_, (sum, total))| Heap {
            color: sum.map(|s| (s / total) as f32),
            count: total as f32,
        })
        .collect();

    // Cut in two, again and again, the group whose colours differ most.
    let mut groups = vec![(mean(&heaps), heaps.clone())];
    while groups.len() < most {
        let widest = |far: &[f64; 4]| {
            let channels = (0..4).max_by(|a, b| far[*a].total_cmp(&far[*b]));
            channels.unwrap_or(0)
        };
        let worst = groups
            .iter()
            .enumerate()
            .filter(|(_, (_, group))| group.len() > 1)
            .max_by(|(_, a), (_, b)| {
                let spread = |far: &[f64; 4]| far[widest(far)];
                spread(&a.0.1).total_cmp(&spread(&b.0.1))
            })
            .map(|(at, _)| at);
        let Some(at) = worst else { break };
        let ((center, far), group) = groups.swap_remove(at);
        let channel = widest(&far);
        let (low, high): (Vec<Heap>, Vec<Heap>) = group
            .iter()
            .partition(|heap| heap.color[channel] <= center[channel]);
        if low.is_empty() || high.is_empty() {
            // All alike but for rounding: never cut again.
            groups.push(((center, [0.0; 4]), vec![group[0]]));
            continue;
        }
        groups.push((mean(&low), low));
        groups.push((mean(&high), high));
    }
    let mut centers: Vec<[f32; 4]> = groups.iter().map(|((center, _), _)| *center).collect();

    // Each colour to the middle of the pixels it stands for.
    for _ in 0..3 {
        let mut sums = vec![([0.0_f64; 4], 0.0_f64); centers.len()];
        for heap in &heaps {
            let far = |c: &[f32; 4]| distance(heap.color, *c);
            let best = (0..centers.len())
                .min_by(|a, b| far(&centers[*a]).total_cmp(&far(&centers[*b])))
                .unwrap_or(0);
            let n = f64::from(heap.count);
            for (sum, v) in sums[best].0.iter_mut().zip(heap.color) {
                *sum += f64::from(v) * n;
            }
            sums[best].1 += n;
        }
        for (center, (sum, total)) in centers.iter_mut().zip(sums) {
            if total > 0.0 {
                *center = sum.map(|s| (s / total) as f32);
            }
        }
    }
    let mut colors: Vec<Rgba> = centers
        .iter()
        .map(|c| {
            let mut color = c.map(|v| v.round().clamp(0.0, 255.0) as u8);
            // Averages never leave an opaque page slightly see-through.
            color[3] = match color[3] {
                0..=3 => 0,
                252.. => 255,
                a => a,
            };
            seen(&color)
        })
        .collect();

    // A flat background or a brand colour stays exactly what it is.
    let many = (pixels.len() / 4 / 200).max(1) as u32;
    let mut pinned = vec![false; colors.len()];
    for (color, _) in exact.iter().take(most / 2).filter(|(_, n)| *n >= many) {
        let at = usize::from(nearest(color.map(f32::from), &colors));
        if !pinned[at] {
            colors[at] = *color;
            pinned[at] = true;
        }
    }
    colors.sort_unstable_by_key(|c| (c[3], *c));
    colors.dedup();
    colors
}

/// The number of each pixel, what each one misses shared among the next
/// (Floyd–Steinberg). A pixel whose colour is in the palette takes it as it
/// is, so flat areas stay clean.
fn spread(pixels: &[u8], width: usize, colors: &[Rgba]) -> Vec<u8> {
    let exact: HashMap<Rgba, u8> = colors
        .iter()
        .enumerate()
        .map(|(at, color)| (*color, at as u8))
        .collect();
    let mut near: HashMap<Rgba, u8> = HashMap::new();
    let mut out = Vec::with_capacity(pixels.len() / 4);
    // The misses of this row and the next, with room at both ends.
    let mut now = vec![[0.0_f32; 3]; width + 2];
    let mut next = now.clone();
    for row in pixels.chunks_exact(width.max(1) * 4) {
        for (x, p) in row.chunks_exact(4).enumerate() {
            let color = seen(p);
            if let Some(number) = exact.get(&color) {
                out.push(*number);
                continue;
            }
            let missing = now[x + 1];
            let mut wanted = color;
            for i in 0..3 {
                wanted[i] = (f32::from(color[i]) + missing[i]).round().clamp(0.0, 255.0) as u8;
            }
            let number = *near
                .entry(wanted.map(|c| c >> 2))
                .or_insert_with(|| nearest(wanted.map(f32::from), colors));
            out.push(number);
            let got = colors[usize::from(number)];
            for i in 0..3 {
                let miss = f32::from(wanted[i]) - f32::from(got[i]);
                now[x + 2][i] += miss * 7.0 / 16.0;
                next[x][i] += miss * 3.0 / 16.0;
                next[x + 1][i] += miss * 5.0 / 16.0;
                next[x + 2][i] += miss / 16.0;
            }
        }
        std::mem::swap(&mut now, &mut next);
        next.fill([0.0; 3]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(image: &Indexed) -> Vec<u8> {
        let colors = image.pixels.iter().map(|n| image.colors[usize::from(*n)]);
        colors.flatten().collect()
    }

    /// A gradient of many colours over a flat half.
    fn scene(side: usize) -> Vec<u8> {
        let mut out = Vec::new();
        for y in 0..side {
            for x in 0..side {
                out.extend(if y < side / 2 {
                    [255, 107, 87, 255]
                } else {
                    [(x * 255 / side) as u8, (y * 255 / side) as u8, 90, 255]
                });
            }
        }
        out
    }

    // S164-09: an image that fits in the palette loses nothing.
    #[test]
    fn s164_09_few_colours_are_kept_exactly() {
        let pixels = [
            [1, 2, 3, 255],
            [200, 0, 0, 128],
            [1, 2, 3, 255],
            [0, 0, 0, 0],
        ]
        .concat();
        let image = indexed(&pixels, 2, 16, true);
        assert_eq!(drawn(&image), pixels);
        assert_eq!(image.bits(), 2);
        assert_eq!(image.alpha(), Some(vec![255, 128, 0]));
        assert!(
            exact(&pixels, 2).is_none(),
            "three colours do not fit in two"
        );
        // Two pixels of two bits, each row on its own byte.
        assert_eq!(image.packed(2, 2), [0b0001_0000, 0b0010_0000]);
    }

    // S164-09: never more colours than asked, the flat ones exact and the
    // rest close.
    #[test]
    fn s164_09_many_colours_become_the_ones_asked() {
        let side = 128;
        let pixels = scene(side);
        for (most, dither) in [(256, false), (64, true), (16, true), (16, false)] {
            let image = indexed(&pixels, side, most, dither);
            assert!(image.colors.len() <= most);
            assert_eq!(image.pixels.len(), side * side);
            let out = drawn(&image);
            assert_eq!(out[..side * side * 2], pixels[..side * side * 2], "flat");
            let miss: u64 = out
                .iter()
                .zip(&pixels)
                .map(|(a, b)| u64::from(a.abs_diff(*b)))
                .sum();
            let mean = miss as f64 / out.len() as f64;
            assert!(mean < if most == 16 { 14.0 } else { 6.0 }, "{most}: {mean}");
        }
    }

    // S164-09: what is clear stays clear.
    #[test]
    fn s164_09_the_transparency_is_kept() {
        let mut pixels = scene(64);
        for (at, p) in pixels.chunks_exact_mut(4).enumerate() {
            if at % 64 < 20 {
                p[3] = 0;
            }
        }
        let out = drawn(&indexed(&pixels, 64, 32, true));
        for (a, b) in out.chunks_exact(4).zip(pixels.chunks_exact(4)) {
            assert_eq!(a[3] == 0, b[3] == 0);
        }
    }
}
