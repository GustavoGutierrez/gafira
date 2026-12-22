//! A page cut into pieces along its guides (spec 156). Every guide cuts from
//! edge to edge; the edges of the page close the outer pieces.

use crate::Rect;

/// Two limits nearer than this (px of page) are the same one: what is left
/// of a unit conversion, far below any pixel.
const SAME: f64 = 1e-6;

/// The limits along a side `len` long cut at `cuts`, in order, with both
/// ends. A repeated cut, one outside or on an end and one that is not a
/// number are left out. Empty when the side has no length.
#[must_use]
pub fn bounds(len: f64, cuts: &[f64]) -> Vec<f64> {
    if !(len.is_finite() && len > 0.0) {
        return Vec::new();
    }
    let mut inner: Vec<f64> = cuts
        .iter()
        .copied()
        .filter(|c| c.is_finite() && *c > SAME && *c < len - SAME)
        .collect();
    inner.sort_by(f64::total_cmp);
    let mut out = vec![0.0];
    for cut in inner {
        if out.last().is_none_or(|last| cut - last > SAME) {
            out.push(cut);
        }
    }
    out.push(len);
    out
}

/// The pieces of a page `size` cut at the x of `vertical` guides and the y
/// of `horizontal` ones: left to right, then top to bottom.
#[must_use]
pub fn pieces(size: (f64, f64), vertical: &[f64], horizontal: &[f64]) -> Vec<Rect> {
    let (xs, ys) = (bounds(size.0, vertical), bounds(size.1, horizontal));
    ys.windows(2)
        .flat_map(|y| {
            xs.windows(2)
                .map(|x| Rect::new(x[0], y[0], x[1], y[1]))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whole pixels of a drawn page, half-open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelBounds {
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
}

impl PixelBounds {
    #[must_use]
    pub const fn width(self) -> u32 {
        self.x1 - self.x0
    }

    #[must_use]
    pub const fn height(self) -> u32 {
        self.y1 - self.y0
    }
}

/// The pixels of `piece` in a page drawn at `scale`, `full` pixels large.
/// Each limit is rounded on its own, so two pieces that share one share its
/// pixel and leave no gap or overlap. `None` when nothing is left.
#[must_use]
pub fn pixel_bounds(piece: Rect, scale: f64, full: (u32, u32)) -> Option<PixelBounds> {
    // Clamped to `[0, most]`: the cast is exact, and NaN reads as 0.
    let at = |v: f64, most: u32| (v * scale).round().clamp(0.0, f64::from(most)) as u32;
    let out = PixelBounds {
        x0: at(piece.x0, full.0),
        y0: at(piece.y0, full.1),
        x1: at(piece.x1, full.0),
        y1: at(piece.y1, full.1),
    };
    (out.x0 < out.x1 && out.y0 < out.y1).then_some(out)
}
