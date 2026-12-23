//! Image sampling: `RenderOp::DrawImage` (CB4, 02 §6.1; ARQ-121, ARQ-117).
//!
//! An image reaches the plan as an `ImageBuf` and an affine transform from
//! image space to **page** space; the op carries no opacity and no filter flag,
//! so the filter is this delivery's decision and it is bilinear (ARQ-121). The
//! result is composited into the tile-local premultiplied `f32` buffer the
//! fills draw into, with the same `blend_f32` and the same `Normal` blend, so a
//! group's backdrop and an image agree on the arithmetic (O11, ARQ-119).
//!
//! Sampling happens in **linear light, premultiplied**: the tile's own space,
//! and the only space where an edge against transparency can be interpolated —
//! interpolating straight-alpha sRGB would drag the edge towards black. Each
//! tap is therefore converted from its own texel, in the order ARQ-117 fixes,
//! **before** any weight is applied: an `Rgba8` texel is unpremultiplied,
//! decoded with the sRGB curve and premultiplied again, and an `RgbaF32` texel
//! is taken as it stands because it already is linear premultiplied. Reading
//! the 8-bit value in any other order — converting the premultiplied number, or
//! interpolating first — draws a plausible page with the wrong colours, which
//! is why the conversion is the critical code of this delivery. The price, not
//! hidden: no converted copy of the image is kept, so a texel converts once per
//! tap and an 8-bit source reads the sRGB curve, a table of its 256 values, up
//! to four times per output pixel. `CB6` measures frames; until then no document produces this op
//! (ARQ-134).
//!
//! The inverse of the transform maps the centre of a page pixel — offset by the
//! tile's origin, because the ops carry page coordinates (ARQ-149) — into image
//! space, where texel `i` covers `[i, i+1)` and its centre sits at `i + 0.5`.
//! A sample point outside the image is not covered by it: the destination is
//! clipped to the image's own quad (in image space, one range test per axis),
//! not to its bounding box, so a rotated image does not smear its edge colour
//! into the corners of its box. A *tap* outside the texel grid is clamped to
//! the edge texel, so a magnified edge repeats its last texel instead of fading
//! into transparency.
//!
//! An image drawn smaller than it is takes several of those samples per page
//! pixel, spread over the texels the pixel covers, and their mean (S165-04):
//! one alone would skip most of the image and leave jagged edges.

use rayon::prelude::*;

use gafira_doc::BlendMode;
use gafira_geom::{Affine, IRect, Point, Rect};
use gafira_ports::render::RenderError;
use gafira_raster::{ImageBuf, PixelBuf, blend_f32};

use crate::coverage;
use crate::surface::{decode_srgb8, not_rgba};

/// The page-space box of `image` under `transform`, from its four corners.
///
/// A transformed rectangle's box is the minimal box holding its four mapped
/// corners, which is what a cull may use (D6); the image is the rectangle
/// `(0, 0)-(width, height)` in its own space.
pub(crate) fn page_bounds(image: &ImageBuf, transform: Affine) -> Rect {
    coverage::transformed_bounds(
        Rect::new(
            0.0,
            0.0,
            f64::from(image.width()),
            f64::from(image.height()),
        ),
        transform,
    )
}

/// Draws `image` into one tile (ARQ-121, ARQ-117).
///
/// `pixels` is `size`-sized, tile-local and premultiplied; `region` is the
/// tile's page-space rectangle (ARQ-149), so page pixel
/// `(region.x0 + column, region.y0 + row)` lands at the buffer's
/// `(column, row)` — the same placement the coverage of a fill uses.
///
/// # Errors
/// [`RenderError::Effect`] for an `Alpha8` image, which has no colour to draw,
/// and [`RenderError::Buffer`] when a texel or the composite is not finite.
pub(crate) fn draw(
    image: &ImageBuf,
    transform: Affine,
    pixels: &mut [f32],
    size: (u32, u32),
    region: IRect,
) -> Result<(), RenderError> {
    let source = Source::of(image)?;
    let inverse = transform.inverse();
    // A transform with no area has no sample point inside the image, and one
    // that is not finite cannot place a sample at all: both draw nothing.
    if !inverse.is_finite() {
        return Ok(());
    }
    let bounds = (f64::from(image.width()), f64::from(image.height()));
    let width = usize::try_from(size.0).unwrap_or(0);
    if width == 0 {
        return Ok(());
    }
    let footprint = Footprint::of(inverse);
    // Each row on any thread: a large photo is drawn in one piece.
    let rows = pixels.par_chunks_mut(width * 4).take(size.1 as usize);
    rows.enumerate().try_for_each(|(row, line)| {
        for column in 0..size.0 {
            let page = Point::new(
                f64::from(region.x0) + f64::from(column) + 0.5,
                f64::from(region.y0) + row as f64 + 0.5,
            );
            let sample = inverse * page;
            let Some(colour) = footprint.mean(&source, sample, bounds) else {
                continue;
            };
            let at = usize::try_from(column).unwrap_or(0) * 4;
            if at + 4 > line.len() {
                continue;
            }
            let backdrop = [line[at], line[at + 1], line[at + 2], line[at + 3]];
            let out = blend_f32(BlendMode::Normal, backdrop, colour)?;
            line[at..at + 4].copy_from_slice(&out);
        }
        Ok(())
    })
}

/// Most samples along one side of a page pixel.
const MOST_SAMPLES: f64 = 64.0;

/// What one page pixel covers of the image.
struct Footprint {
    /// The steps in the image of one page pixel to the right and down.
    steps: [(f64, f64); 2],
    /// How many samples it takes along each one.
    counts: [u32; 2],
}

impl Footprint {
    fn of(inverse: Affine) -> Self {
        let [a, b, c, d, ..] = inverse.as_coeffs();
        let steps = [(a, b), (c, d)];
        Self {
            steps,
            counts: steps.map(|(x, y)| x.hypot(y).round().clamp(1.0, MOST_SAMPLES) as u32),
        }
    }

    /// The colour of the pixel whose centre is at `at` in the image, `None`
    /// when it does not reach it. What falls outside counts as clear.
    fn mean(&self, source: &Source<'_>, at: Point, bounds: (f64, f64)) -> Option<[f32; 4]> {
        let inside = |p: Point| (0.0..bounds.0).contains(&p.x) && (0.0..bounds.1).contains(&p.y);
        let [across, down] = self.counts;
        if across * down == 1 {
            return inside(at).then(|| source.sample(at));
        }
        let mut sum = [0.0_f32; 4];
        let mut any = false;
        for row in 0..down {
            let v = (f64::from(row) + 0.5) / f64::from(down) - 0.5;
            for column in 0..across {
                let u = (f64::from(column) + 0.5) / f64::from(across) - 0.5;
                let point = Point::new(
                    at.x + self.steps[0].0 * u + self.steps[1].0 * v,
                    at.y + self.steps[0].1 * u + self.steps[1].1 * v,
                );
                if inside(point) {
                    any = true;
                    let colour = source.sample(point);
                    for (total, value) in sum.iter_mut().zip(colour) {
                        *total += value;
                    }
                }
            }
        }
        any.then(|| sum.map(|total| total / (across * down) as f32))
    }
}

/// One image's texels, in the space the tile composites in.
enum Source<'a> {
    /// Premultiplied sRGB bytes: converted per texel, in ARQ-117's order.
    Srgb8 {
        data: &'a [u8],
        grid: (usize, usize),
    },
    /// Linear-light premultiplied values, taken as they stand (ARQ-117).
    Linear32 {
        data: &'a [f32],
        grid: (usize, usize),
    },
}

impl<'a> Source<'a> {
    /// Reads `image` as a sampling source.
    ///
    /// # Errors
    /// [`RenderError::Effect`] for an `Alpha8` image, which carries no colour.
    fn of(image: &'a ImageBuf) -> Result<Self, RenderError> {
        let grid = (
            usize::try_from(image.width()).unwrap_or(0),
            usize::try_from(image.height()).unwrap_or(0),
        );
        match image.data() {
            PixelBuf::Rgba8(data) => Ok(Self::Srgb8 { data, grid }),
            PixelBuf::RgbaF32(data) => Ok(Self::Linear32 { data, grid }),
            PixelBuf::Alpha8(_) => Err(not_rgba()),
        }
    }

    /// The bilinear sample at the image-space point `sample` (ARQ-121).
    ///
    /// The caller guarantees the point is inside the image, so the taps bracket
    /// it; they are clamped all the same, because the probe of an edge pixel
    /// reaches half a texel outside the grid.
    fn sample(&self, sample: Point) -> [f32; 4] {
        let (columns, rows) = self.grid();
        let (left, right, across) = taps(sample.x - 0.5, columns);
        let (top, bottom, down) = taps(sample.y - 0.5, rows);
        let upper = mix(self.texel(left, top), self.texel(right, top), across);
        let lower = mix(self.texel(left, bottom), self.texel(right, bottom), across);
        mix(upper, lower, down)
    }

    /// The texel at `(column, row)`, in linear light and premultiplied.
    fn texel(&self, column: usize, row: usize) -> [f32; 4] {
        let at = (row * self.grid().0 + column) * 4;
        match self {
            // ARQ-117: unpremultiply, decode with the sRGB curve, premultiply.
            Self::Srgb8 { data, .. } => {
                decode_srgb8([data[at], data[at + 1], data[at + 2], data[at + 3]])
            }
            Self::Linear32 { data, .. } => data[at..at + 4].try_into().unwrap_or([0.0; 4]),
        }
    }

    /// The columns and rows of the texel grid.
    const fn grid(&self) -> (usize, usize) {
        match self {
            Self::Srgb8 { grid, .. } | Self::Linear32 { grid, .. } => *grid,
        }
    }
}

/// The two texel indices the sample coordinate `t` falls between, and the
/// weight of the second, clamped to the grid (ARQ-121).
///
/// A coordinate outside the grid resolves to the edge texel on both sides, so
/// the pair repeats it and the weight cannot move the value.
fn taps(t: f64, count: usize) -> (usize, usize, f32) {
    let base = t.floor();
    let weight = (t - base) as f32;
    (
        clamp_index(base, count),
        clamp_index(base + 1.0, count),
        weight,
    )
}

/// `index` clamped into `[0, count)`.
fn clamp_index(index: f64, count: usize) -> usize {
    let last = i64::try_from(count).unwrap_or(0) - 1;
    let clamped = (index as i64).clamp(0, last.max(0));
    usize::try_from(clamped).unwrap_or(0)
}

/// `a + f × (b − a)`: exact when both taps are the same texel, which is what
/// keeps a clamped edge and a one-texel image free of filter artefacts.
fn mix(a: [f32; 4], b: [f32; 4], f: f32) -> [f32; 4] {
    [
        a[0] + f * (b[0] - a[0]),
        a[1] + f * (b[1] - a[1]),
        a[2] + f * (b[2] - a[2]),
        a[3] + f * (b[3] - a[3]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A white image of `side` px with one black column in seven.
    fn striped(side: u32) -> ImageBuf {
        let data = (0..side * side)
            .flat_map(|i| {
                let v = if (i % side).is_multiple_of(7) {
                    0.0
                } else {
                    1.0
                };
                [v, v, v, 1.0]
            })
            .collect();
        ImageBuf::new(side, side, PixelBuf::RgbaF32(data)).expect("an image")
    }

    fn drawn(image: &ImageBuf, scale: f64, side: u32) -> Vec<f32> {
        let mut out = vec![0.0; (side * side * 4) as usize];
        let region = IRect::new(0, 0, side as i32, side as i32);
        draw(image, Affine::scale(scale), &mut out, (side, side), region).expect("drawn");
        out
    }

    // S165-04: an image made small keeps the share of every one of its
    // pixels, so its edges are smooth and thin strokes are not lost.
    #[test]
    fn s165_04_a_small_image_keeps_all_its_pixels() {
        for value in drawn(&striped(70), 1.0 / 7.0, 10).chunks(4) {
            assert!((value[0] - 6.0 / 7.0).abs() < 1e-3, "{value:?}");
            assert!((value[3] - 1.0).abs() < 1e-6);
        }
    }

    // ARQ-121: at its own size it is not touched.
    #[test]
    fn s165_04_an_image_at_its_size_is_exact() {
        let PixelBuf::RgbaF32(wanted) = striped(14).data().clone() else {
            panic!("linear");
        };
        assert_eq!(drawn(&striped(14), 1.0, 14), wanted);
    }
}
