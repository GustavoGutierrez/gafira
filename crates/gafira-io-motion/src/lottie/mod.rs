//! Lottie drawings (spec 173, P1): shapes, fills, strokes, gradients,
//! transforms, masks, mattes and compositions inside others. What is not
//! drawn here is found while reading, before anything is drawn.

mod draw;
mod prop;
mod read;
mod shapes;

use crate::{MAX_PIXELS, MotionError, Picture, corrupt};

/// A Lottie file ready to be drawn.
pub(crate) struct Animation {
    width: f64,
    height: f64,
    rate: f64,
    first: f64,
    last: f64,
    layers: Vec<read::Layer>,
    comps: Vec<read::Comp>,
    pictures: Vec<read::Embedded>,
}

impl Animation {
    /// Reads `bytes`; a picture kept beside it is asked to `beside` by its
    /// name.
    pub(crate) fn read(
        bytes: &[u8],
        beside: &dyn Fn(&str) -> Option<Vec<u8>>,
    ) -> Result<Self, MotionError> {
        read::animation(bytes, beside)
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        // Checked on reading: at least one, within the limits.
        (self.width.round() as u32, self.height.round() as u32)
    }

    pub(crate) fn rate(&self) -> f64 {
        self.rate
    }

    pub(crate) fn cycle_us(&self) -> u64 {
        // Checked on reading: positive and finite.
        (((self.last - self.first) / self.rate * 1e6).round() as u64).max(1)
    }

    pub(crate) fn draw(&self, at_us: u64, (w, h): (u32, u32)) -> Result<Picture, MotionError> {
        if u64::from(w) * u64::from(h) > MAX_PIXELS.max(4096 * 4096) {
            return Err(MotionError::TooLarge);
        }
        // Up to its last frame, left out.
        let frame = self.first + at_us as f64 / 1e6 * self.rate;
        let frame = frame.min(self.last - 1e-6);
        let mut target = tiny_skia::Pixmap::new(w, h).ok_or_else(|| corrupt("it has no size"))?;
        let scale =
            kurbo::Affine::scale_non_uniform(f64::from(w) / self.width, f64::from(h) / self.height);
        draw::Stage {
            comps: &self.comps,
            pictures: &self.pictures,
            rate: self.rate,
        }
        .comp(&self.layers, frame, scale, &mut target, None);
        Ok(Picture {
            width: w,
            height: h,
            rgba: target.take(),
        })
    }
}
