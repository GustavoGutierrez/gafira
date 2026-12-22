//! The finish pipeline (spec 117): one plan for the canvas and every
//! export. A layer of an element (premultiplied linear RGBA and its
//! coverage) goes in; what to draw behind it, over it or instead of it, and
//! the margin it needs, come out.
//!
//! The order is fixed: texture, relief, artistic finish, shadow. The
//! algorithms of each finish are specs 118 to 121; this module holds what
//! they share: the signed distance, the light, the seeded noise, the cache
//! and the contract.

mod artistic;
mod cache;
mod fusion;
mod gem;
mod lighting;
mod noise;
mod reflection;
mod relief;
mod sdf;
mod shadow;
mod soften;
mod texture;

pub use artistic::{FinishTarget, SMALL_GLYPH_PX, small_text_warning};
pub use cache::{FinishCache, FinishKey};
pub use gem::{GemCut, cut as gem_cut, stamp as gem_stamp};
pub use lighting::{AMBIENT, Light, SHININESS, normal_from_height};
pub use noise::{fbm, value_noise};
pub use relief::{profile, relief_is_clamped};
pub use sdf::signed_distance;
pub use shadow::{directional_length, reach as shadow_reach};
pub use texture::{BUILTIN_SIDE, Geometry, Homography, TexturePixels, builtin};

use std::sync::Arc;

use gafira_doc::{FinishStack, TextureSource};

use crate::{ImageBuf, ImageView, PixelBuf, PixelData};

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
    /// The box of the element on the page, in device px: `[x0, y0, x1, y1]`
    /// (spec 118: the sphere, the bulge, the zoom and the gradient light are
    /// laid over it, whatever part of it a tile holds).
    pub bounds: [f32; 4],
    /// From the page, in device px, to the local box of the element, in
    /// document units: `[a, b, c, d, e, f]` (spec 119: a texture follows a
    /// turned element).
    pub to_local: [f64; 6],
    /// The size of the local box, document units.
    pub size: [f64; 2],
    /// The pixels of the user's image of a texture, or of a material's
    /// colour image, when it has one.
    pub texture: Option<Arc<TexturePixels>>,
    /// The height of a material, when it has one (D-134).
    pub texture_height: Option<Arc<TexturePixels>>,
    /// The kind of element, for the artistic finish (spec 120).
    pub target: FinishTarget,
    /// Only the shadow, the element left out: what a vector export lays
    /// under the vectors of an element with a shadow alone (spec 121 §7).
    pub shadow_only: bool,
}

impl FinishSpec {
    /// The size of the box of the element on the page, document units.
    #[must_use]
    pub fn extent(&self) -> [f64; 2] {
        let [x0, y0, x1, y1] = self.bounds.map(f64::from);
        let k = f64::from(self.scale).max(1e-9);
        [(x1 - x0) / k, (y1 - y0) / k]
    }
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
    /// What is already drawn under the layer, the same size and format:
    /// what glass shows through itself (spec 129). `None` where it cannot
    /// be read, and glass shows its tint and light alone.
    pub backdrop: Option<&'a [f32]>,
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

/// The margin `stack` needs at `scale` around a box of `size` document
/// units that covers `extent` of the page, turned and skewed: the reach of its shadow (spec 121 §5), of the reliefs that reach
/// past the box and of the artistic finish.
#[must_use]
pub fn bleed_of(stack: &FinishStack, scale: f32, size: [f64; 2], extent: [f64; 2]) -> Bleed {
    let shadow = stack.shadow.as_ref().map_or_else(Bleed::default, |shadow| {
        Bleed::even(shadow::reach(shadow, size) * f64::from(scale))
    });
    // The reliefs that reach past the box (spec 118).
    let relief = stack.relief.as_ref().map_or_else(Bleed::default, |relief| {
        use gafira_doc::ReliefKind::*;
        let px = f64::from(scale);
        Bleed::even(match relief.kind {
            Trail | Zoom | Blur => relief.width * px,
            // The band around the edge (2 widths) and its blur (1.5).
            Backlight => 4.0 * relief.width * px,
            Block => relief.depth * px,
            _ => 0.0,
        })
    });
    // The outline and the wave of the artistic finish (spec 120).
    let artistic = stack.artistic.as_ref().map_or_else(Bleed::default, |a| {
        Bleed::even(f64::from(artistic::reach(a, scale)))
    });
    // The outline, past the box (spec 123).
    let outline = stack.outline.as_ref().map_or_else(Bleed::default, |o| {
        Bleed::even(crate::outline::reach(o) * f64::from(scale))
    });
    // A blur spreading past the silhouette (spec 129).
    let blur = stack.blur.as_ref().map_or_else(Bleed::default, |b| {
        Bleed::even(soften::blur_reach(b, size) * f64::from(scale))
    });
    // A reflection, as long as the element at most (spec 158).
    let reflection = stack.reflection.as_ref().map_or_else(Bleed::default, |r| {
        let [x, y] = reflection::reach(r, extent).map(|v| Bleed::even(v * f64::from(scale)));
        Bleed {
            left: x.left,
            right: x.right,
            top: y.top,
            bottom: y.bottom,
        }
    });
    shadow
        .max(relief)
        .max(artistic)
        .max(outline)
        .max(blur)
        .max(reflection)
}

/// How far around a tile the pixels a finish reads reach: its bleed, and
/// for a relief the width it measures the edge over inside the box, so
/// every tile sees the same distances (spec 118).
#[must_use]
pub fn reach_of(stack: &FinishStack, scale: f32, size: [f64; 2], extent: [f64; 2]) -> Bleed {
    let inside = stack.relief.as_ref().map_or(0.0, |relief| {
        (relief.width * (1.0 + relief.softness) + 2.0) * f64::from(scale)
    });
    // A shadow reads the silhouette as far as it moves and blurs it, inside
    // the box too: a hollow near the edge of a tile must see the element
    // beyond it (owner report: a seam in «Hundido»).
    let read = stack.shadow.as_ref().map_or(0.0, |s| {
        (s.distance + s.spread + s.blur + 2.0) * f64::from(scale)
    });
    // Glass reads what is under it past its edge (spec 129).
    let glass = stack
        .glass
        .as_ref()
        .map_or(0.0, |g| soften::glass_reach(g) * f64::from(scale));
    // A reflection starts where the element ends: every tile it is drawn on
    // sees the whole of it (spec 158).
    let whole = stack.reflection.as_ref().map_or_else(Bleed::default, |r| {
        let past = [r.gap.abs(), 1.5 * r.blur + 2.0].iter().sum::<f64>();
        let [x, y] = extent.map(|v| Bleed::even((v * (1.0 + r.length) + past) * f64::from(scale)));
        Bleed {
            left: x.left,
            right: x.right,
            top: y.top,
            bottom: y.bottom,
        }
    });
    bleed_of(stack, scale, size, extent)
        .max(Bleed::even(inside))
        .max(Bleed::even(read))
        .max(Bleed::even(glass))
        .max(whole)
}

/// A linear premultiplied image of `width` × `height` from `px`.
fn linear_image(width: u32, height: u32, px: Vec<f32>) -> Option<ImageBuf> {
    ImageBuf::new(width, height, PixelBuf::RgbaF32(px)).ok()
}

/// Whether `stack` draws anything yet. A finish turns this on when its
/// algorithm lands (specs 118 to 121); until then the graph emits no
/// finish step and exports keep their vectors.
#[must_use]
pub fn is_drawn(stack: &FinishStack) -> bool {
    // Spec 118: the relief; spec 119: the texture; spec 120: the
    // artistic finish.
    // The shadow, spec 121.
    stack.relief.is_some()
        || stack.texture.is_some()
        || stack.artistic.is_some()
        || stack.shadow.is_some()
        || stack.blur.is_some()
        || stack.glass.is_some()
        || stack.reflection.is_some()
        || stack.fusion.is_some()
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
    let mut plan = FinishPlan {
        bleed: bleed_of(&spec.stack, spec.scale, spec.size, spec.extent()),
        ..FinishPlan::default()
    };
    // Specs 118 to 121 add each finish here, in pipeline order: texture,
    // relief, artistic finish, shadow.
    let PixelData::RgbaF32(source) = input.rgba.data() else {
        return Ok(plan);
    };
    // The texture first (spec 119).
    let mut surface: Option<Vec<f32>> = None;
    if let Some(texture) = &spec.stack.texture {
        let (pixels, heights) = match texture.source {
            TextureSource::Builtin(kind) => (Some(texture::builtin(kind)), None),
            TextureSource::Asset(_) => (spec.texture.clone(), None),
            TextureSource::Material(_) => (spec.texture.clone(), spec.texture_height.clone()),
        };
        if let Some(pixels) = pixels {
            let [a, b, c, d, e, f] = spec.to_local;
            let (ox, oy) = (f64::from(input.origin.0), f64::from(input.origin.1));
            let geometry = texture::Geometry {
                to_local: [a, b, c, d, a * ox + c * oy + e, b * ox + d * oy + f],
                width: spec.size[0],
                height: spec.size[1],
                scale: f64::from(spec.scale),
            };
            let size = (width as usize, height as usize);
            surface = Some(texture::apply(
                source,
                input.mask,
                size,
                texture,
                (&pixels, heights.as_deref()),
                &geometry,
                quality,
            ));
        }
    }
    let rgba: &[f32] = surface.as_deref().unwrap_or(source);
    if let Some(relief) = &spec.stack.relief {
        let (ox, oy) = (input.origin.0 as f32, input.origin.1 as f32);
        let [x0, y0, x1, y1] = spec.bounds;
        let layer = relief::Layer {
            rgba,
            mask: input.mask,
            width: width as usize,
            height: height as usize,
            scale: spec.scale,
            bounds: [x0 - ox, y0 - oy, x1 - ox, y1 - oy],
            seed: effective_seed(spec.seed, &FinishStack::default(), 0),
        };
        let done = relief::relieve(&layer, relief, quality);
        surface = Some(done.layer);
        plan.behind = done.behind.and_then(|px| linear_image(width, height, px));
    }
    // The artistic finish over the texture and the relief (spec 120).
    if let Some(a) = &spec.stack.artistic {
        let [x0, y0, x1, y1] = spec.bounds;
        let rgba: &[f32] = surface.as_deref().unwrap_or(source);
        let layer = artistic::Layer {
            rgba,
            mask: input.mask,
            width: width as usize,
            height: height as usize,
            scale: spec.scale,
            origin: (
                f64::from(input.origin.0) - f64::from(x0),
                f64::from(input.origin.1) - f64::from(y0),
            ),
            box_size: (x1 - x0, y1 - y0),
            seed: effective_seed(spec.seed, &FinishStack::default(), a.seed),
            target: spec.target,
        };
        surface = Some(artistic::draw(&layer, a, quality));
    }
    // Glass, then the blur, over the surface (spec 129).
    if spec.stack.glass.is_some() || spec.stack.blur.is_some() {
        let [a, b, c, d, e, f] = spec.to_local;
        let (ox, oy) = (f64::from(input.origin.0), f64::from(input.origin.1));
        let place = soften::Place {
            width: width as usize,
            height: height as usize,
            scale: f64::from(spec.scale),
            to_local: [a, b, c, d, a * ox + c * oy + e, b * ox + d * oy + f],
            size: spec.size,
        };
        if let Some(glass) = &spec.stack.glass {
            surface = Some(soften::glass(input.mask, input.backdrop, &place, glass));
        }
        if let Some(blur) = &spec.stack.blur {
            let rgba: &[f32] = surface.as_deref().unwrap_or(source);
            surface = Some(soften::blur(rgba, input.mask, &place, blur));
        }
    }
    // Where the element fades (spec 160): what is left of it at each pixel,
    // taken from its surface now and from its shadow below.
    let place = soften::Place {
        width: width as usize,
        height: height as usize,
        scale: f64::from(spec.scale),
        to_local: {
            let [a, b, c, d, e, f] = spec.to_local;
            let (ox, oy) = (f64::from(input.origin.0), f64::from(input.origin.1));
            [a, b, c, d, a * ox + c * oy + e, b * ox + d * oy + f]
        },
        size: spec.size,
    };
    let left = spec.stack.fusion.as_ref().map(|f| fusion::left(f, &place));
    // The shadow, of the element as it is drawn (spec 121): the
    // silhouette of the artistic finish when it follows it.
    if let Some(shadow) = &spec.stack.shadow {
        let [x0, y0, x1, y1] = spec.bounds;
        let (ox, oy) = (input.origin.0 as f32, input.origin.1 as f32);
        let drawn: Option<Vec<f32>> = surface
            .as_ref()
            .filter(|_| shadow.follows_artistic && spec.stack.artistic.is_some())
            .map(|px| px.chunks_exact(4).map(|p| p[3].clamp(0.0, 1.0)).collect());
        let silhouette = shadow::Silhouette {
            rgba: surface.as_deref().unwrap_or(source),
            mask: drawn.as_deref().unwrap_or(input.mask),
            width: width as usize,
            height: height as usize,
            scale: spec.scale,
            bounds: [x0 - ox, y0 - oy, x1 - ox, y1 - oy],
            origin: (
                f64::from(input.origin.0) - f64::from(x0),
                f64::from(input.origin.1) - f64::from(y0),
            ),
            seed: effective_seed(spec.seed, &FinishStack::default(), 0),
        };
        let cast = shadow::cast(&silhouette, shadow, spec.stack.artistic.as_ref());
        if let Some(under) = cast.behind {
            // Under what a relief already puts behind.
            plan.behind = Some(match plan.behind.take() {
                Some(glow) => over_planes(pixels_of(&glow), &under),
                None => under,
            })
            .and_then(|px| linear_image(width, height, px));
        }
        plan.overlay = cast.overlay.and_then(|px| linear_image(width, height, px));
        if let Some(instead) = cast.instead {
            surface = Some(instead);
        }
    }
    if let Some(left) = &left {
        let done = surface.get_or_insert_with(|| source.to_vec());
        fusion::keep(done, left);
        for plane in [&mut plan.behind, &mut plan.overlay] {
            if let Some(image) = plane.take() {
                let mut px = pixels_of(&image).to_vec();
                fusion::keep(&mut px, left);
                *plane = linear_image(width, height, px);
            }
        }
    }
    // The reflection last, of what shows, under all of it (spec 158).
    if let Some(finish) = &spec.stack.reflection {
        let shown: &[f32] = surface.as_deref().unwrap_or(source);
        if let Some(mirrored) = reflection::reflect(shown, &place, finish) {
            plan.behind = Some(match plan.behind.take() {
                Some(under) => over_planes(pixels_of(&under), &mirrored),
                None => mirrored,
            })
            .and_then(|px| linear_image(width, height, px));
        }
    }
    if spec.shadow_only {
        // The shadow alone takes the place of the element.
        let empty = || {
            linear_image(
                width,
                height,
                vec![0.0; width as usize * height as usize * 4],
            )
        };
        plan.flattened = plan.behind.take().or_else(empty);
        plan.overlay = None;
        return Ok(plan);
    }
    if let Some(done) = surface {
        plan.flattened = linear_image(width, height, done);
    }
    Ok(plan)
}

/// Whether a vector export keeps the vectors of an element with `stack`,
/// its shadow drawn as an image under them (spec 121 §7): a shadow alone,
/// of a kind that only draws behind the element.
#[must_use]
pub fn shadow_alone(stack: &FinishStack) -> bool {
    use gafira_doc::FinishShadowKind as K;
    stack.relief.is_none()
        && stack.texture.is_none()
        && stack.artistic.is_none()
        && stack.blur.is_none()
        && stack.glass.is_none()
        && stack.reflection.is_none()
        && stack.fusion.is_none()
        && stack
            .shadow
            .as_ref()
            .is_some_and(|s| !matches!(s.kind, K::Inset | K::InsetAndOuter | K::Knockout))
}

/// The linear pixels of a plan layer.
fn pixels_of(image: &ImageBuf) -> &[f32] {
    match image.data() {
        PixelBuf::RgbaF32(px) => px,
        _ => &[],
    }
}

/// `top` over `under`, premultiplied, of the same size.
fn over_planes(top: &[f32], under: &[f32]) -> Vec<f32> {
    if top.len() != under.len() {
        return under.to_vec();
    }
    top.chunks_exact(4)
        .zip(under.chunks_exact(4))
        .flat_map(|(t, u)| {
            let keep = 1.0 - t[3];
            [
                t[0] + u[0] * keep,
                t[1] + u[1] * keep,
                t[2] + u[2] * keep,
                t[3] + u[3] * keep,
            ]
        })
        .collect()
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
