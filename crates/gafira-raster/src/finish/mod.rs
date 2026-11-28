//! The finish pipeline (spec 117): one plan for the canvas and every
//! export. A layer of an element (premultiplied linear RGBA and its
//! coverage) goes in; what to draw behind it, over it or instead of it, and
//! the margin it needs, come out.
//!
//! The order is fixed: texture, relief, artistic finish, shadow. The
//! algorithms of each finish are specs 118 to 121; this module holds what
//! they share: the signed distance, the light, the seeded noise, the cache
//! and the contract.

mod cache;
mod lighting;
mod noise;
mod sdf;

pub use cache::{FinishCache, FinishKey};
pub use lighting::{AMBIENT, Light, SHININESS, normal_from_height};
pub use noise::{fbm, value_noise};
pub use sdf::signed_distance;

use gafira_doc::FinishStack;

use crate::{ImageBuf, ImageView, PixelData};

/// How carefully a plan is made: the preview takes fewer samples and
/// smaller kernels, never another geometry (spec 117).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FinishQuality {
    Preview,
    Export,
}

/// The margin a plan needs around the box of the element, in device px.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bleed {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

impl Bleed {
    /// The most a side can ask for (spec 117, «Validación y límites»).
    pub const MAX: u32 = 4096;

    /// The same margin on every side, capped at [`Self::MAX`].
    #[must_use]
    pub fn even(px: f64) -> Self {
        let side = if px.is_finite() && px > 0.0 {
            px.ceil().min(f64::from(Self::MAX)) as u32
        } else {
            0
        };
        Self {
            left: side,
            top: side,
            right: side,
            bottom: side,
        }
    }

    /// The larger margin of the two on each side.
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }
}

/// What to finish and at which scale.
#[derive(Clone, Debug, PartialEq)]
pub struct FinishSpec {
    pub stack: FinishStack,
    /// Device px per document unit.
    pub scale: f32,
    /// The stable seed of the node.
    pub seed: u64,
}

/// The layer of the element: premultiplied linear RGBA (`RgbaF32`) and its
/// coverage, 0 to 1, of the same size: the box of the element plus the
/// bleed of the plan.
#[derive(Clone, Copy, Debug)]
pub struct FinishInput<'a> {
    pub rgba: ImageView<'a>,
    pub mask: &'a [f32],
    /// Where the top-left pixel of the layer is on the page, in device px,
    /// so noise lands on the same document point in every tile.
    pub origin: (i32, i32),
}

/// What to draw for a finished element (spec 117, «Contrato de render»).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FinishPlan {
    /// Drawn before the element: shadow or glow.
    pub behind: Option<ImageBuf>,
    /// Drawn over the element, cut to its silhouette: inner shadow, inset.
    pub overlay: Option<ImageBuf>,
    /// The element with its surface finishes, drawn instead of it.
    pub flattened: Option<ImageBuf>,
    /// The margin the plan needs around the box.
    pub bleed: Bleed,
}

impl FinishPlan {
    /// Nothing to draw beyond the element itself.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.behind.is_none() && self.overlay.is_none() && self.flattened.is_none()
    }
}

/// Why a plan could not be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FinishError {
    /// The layer is not premultiplied linear RGBA.
    NotLinear,
    /// The coverage has another size than the layer.
    MaskSize { expected: usize, actual: usize },
    /// A side longer than [`MAX_SIDE`].
    TooLarge { width: u32, height: u32 },
    /// The scale is not a positive finite number.
    BadScale,
}

/// The longest side of a finished layer (spec 117).
pub const MAX_SIDE: u32 = 16_384;

/// The margin `stack` needs at `scale`: the reach of its shadow (distance,
/// spread and blur). Surface finishes stay inside the box in this version.
#[must_use]
pub fn bleed_of(stack: &FinishStack, scale: f32) -> Bleed {
    stack.shadow.as_ref().map_or_else(Bleed::default, |shadow| {
        Bleed::even((shadow.distance + shadow.spread + shadow.blur) * f64::from(scale))
    })
}

/// Whether `stack` draws anything yet. A finish turns this on when its
/// algorithm lands (specs 118 to 121); until then the graph emits no
/// finish step and exports keep their vectors.
#[must_use]
pub fn is_drawn(stack: &FinishStack) -> bool {
    let _ = stack;
    false
}

/// The plan for `input` (spec 117). The same input and spec give the same
/// bytes on the canvas and in every export.
///
/// # Errors
///
/// [`FinishError`] for a layer that is not linear RGBA, a coverage of
/// another size, a layer too large or a bad scale.
pub fn plan_finish(
    input: &FinishInput<'_>,
    spec: &FinishSpec,
    quality: FinishQuality,
) -> Result<FinishPlan, FinishError> {
    let _ = quality;
    if !(spec.scale.is_finite() && spec.scale > 0.0) {
        return Err(FinishError::BadScale);
    }
    let (width, height) = (input.rgba.width(), input.rgba.height());
    if width > MAX_SIDE || height > MAX_SIDE {
        return Err(FinishError::TooLarge { width, height });
    }
    if !matches!(input.rgba.data(), PixelData::RgbaF32(_)) {
        return Err(FinishError::NotLinear);
    }
    let expected = width as usize * height as usize;
    if input.mask.len() != expected {
        return Err(FinishError::MaskSize {
            expected,
            actual: input.mask.len(),
        });
    }
    // Specs 118 to 121 add each finish here, in pipeline order.
    Ok(FinishPlan {
        bleed: bleed_of(&spec.stack, spec.scale),
        ..FinishPlan::default()
    })
}

/// The seed a finish draws its noise with: the node's, mixed with the
/// stack and the finish's own seed (0 is the node's alone).
#[must_use]
pub fn effective_seed(node_seed: u64, stack: &FinishStack, own: u64) -> u64 {
    let base = noise::mix(node_seed ^ noise::mix(stack_hash(stack)));
    if own == 0 {
        base
    } else {
        noise::mix(base ^ noise::mix(own))
    }
}

/// A stable hash of `stack`, for cache keys and seeds: the same stack gives
/// the same number on every run and platform.
#[must_use]
pub fn stack_hash(stack: &FinishStack) -> u64 {
    // FNV-1a over the debug form: every field, in declaration order, with
    // the shortest round-trip form of each number.
    format!("{stack:?}")
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
}

#[cfg(test)]
mod tests;
