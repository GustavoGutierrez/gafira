//! The finish step of a layer (spec 117): the open layer is the element,
//! its alpha the coverage; the plan's layers go behind it, over it (cut to
//! its silhouette) or instead of it. The tile grows by the plan's bleed so
//! a shadow near the edge of a tile sees the whole of what casts it.

use gafira_geom::IRect;
use gafira_ports::render::RenderError;
use gafira_raster::finish::{
    FinishError, FinishInput, FinishPlan, FinishQuality, FinishSpec, bleed_of, plan_finish,
};
use gafira_raster::{ImageBuf, ImageView, PixelBuf, PixelData};

/// `grown`, larger by the bleed `spec` needs on each side.
pub(crate) fn grow(spec: &FinishSpec, grown: IRect) -> IRect {
    let bleed = bleed_of(&spec.stack, spec.scale);
    let side = |px: u32| i32::try_from(px).unwrap_or(i32::MAX);
    IRect::new(
        grown.x0.saturating_sub(side(bleed.left)),
        grown.y0.saturating_sub(side(bleed.top)),
        grown.x1.saturating_add(side(bleed.right)),
        grown.y1.saturating_add(side(bleed.bottom)),
    )
}

/// Plans the finish of the layer `target` (`size`, covering `drawn` on the
/// page) and writes the finished layer back.
///
/// # Errors
/// [`RenderError::OutOfMemory`] for a layer too large to finish,
/// [`RenderError::Buffer`] for a buffer that does not fit its size and
/// [`RenderError::DriverBlocked`] for a plan that does not fit the layer.
pub(crate) fn run(
    spec: &FinishSpec,
    target: &mut [f32],
    size: (u32, u32),
    drawn: IRect,
) -> Result<(), RenderError> {
    let mask: Vec<f32> = target
        .chunks_exact(4)
        .map(|px| px[3].clamp(0.0, 1.0))
        .collect();
    let plan = {
        let view = ImageView::new(size.0, size.1, PixelData::RgbaF32(target))
            .map_err(RenderError::Buffer)?;
        let input = FinishInput {
            rgba: view,
            mask: &mask,
            origin: (drawn.x0, drawn.y0),
        };
        plan_finish(&input, spec, FinishQuality::Export).map_err(|error| match error {
            FinishError::TooLarge { .. } => RenderError::OutOfMemory,
            _ => RenderError::DriverBlocked,
        })?
    };
    apply(&plan, target, &mask, size)
}

/// Writes `plan` over the layer `target` of `size` whose coverage is
/// `mask`: the flattened element replaces it, the overlay goes on top cut
/// to the coverage, and the layer goes over what is behind. Premultiplied.
pub(crate) fn apply(
    plan: &FinishPlan,
    target: &mut [f32],
    mask: &[f32],
    size: (u32, u32),
) -> Result<(), RenderError> {
    if let Some(flat) = &plan.flattened {
        target.copy_from_slice(pixels(flat, size)?);
    }
    if let Some(overlay) = &plan.overlay {
        let over = pixels(overlay, size)?;
        for ((px, o), m) in target
            .chunks_exact_mut(4)
            .zip(over.chunks_exact(4))
            .zip(mask)
        {
            let keep = 1.0 - o[3] * m;
            for c in 0..4 {
                px[c] = o[c] * m + px[c] * keep;
            }
        }
    }
    if let Some(behind) = &plan.behind {
        let under = pixels(behind, size)?;
        for (px, b) in target.chunks_exact_mut(4).zip(under.chunks_exact(4)) {
            let keep = 1.0 - px[3];
            for c in 0..4 {
                px[c] += b[c] * keep;
            }
        }
    }
    Ok(())
}

/// The linear pixels of a plan layer of the layer's own size.
fn pixels(image: &ImageBuf, size: (u32, u32)) -> Result<&[f32], RenderError> {
    match image.data() {
        PixelBuf::RgbaF32(px) if (image.width(), image.height()) == size => Ok(px),
        _ => Err(RenderError::DriverBlocked),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(px: [f32; 4]) -> ImageBuf {
        ImageBuf::new(1, 1, PixelBuf::RgbaF32(px.to_vec())).expect("buf")
    }

    // S117-02: the plan composes in a fixed way: the flattened element
    // replaces the layer, the overlay goes on top cut to the coverage and the
    // layer goes over what is behind, all premultiplied.
    #[test]
    fn s117_02_the_plan_layers_compose_in_order() {
        // Half-covered red over an opaque blue shadow.
        let mut target = vec![0.5, 0.0, 0.0, 0.5];
        let plan = FinishPlan {
            behind: Some(layer([0.0, 0.0, 1.0, 1.0])),
            ..FinishPlan::default()
        };
        apply(&plan, &mut target, &[0.5], (1, 1)).expect("applied");
        assert_eq!(target, vec![0.5, 0.0, 0.5, 1.0]);
        // An overlay is cut to the coverage: half of it on a half-covered pixel.
        let mut target = vec![0.5, 0.0, 0.0, 0.5];
        let plan = FinishPlan {
            overlay: Some(layer([0.0, 1.0, 0.0, 1.0])),
            ..FinishPlan::default()
        };
        apply(&plan, &mut target, &[0.5], (1, 1)).expect("applied");
        assert_eq!(target, vec![0.25, 0.5, 0.0, 0.75]);
        // The flattened element replaces the layer, then the shadow goes under.
        let mut target = vec![0.5, 0.0, 0.0, 0.5];
        let plan = FinishPlan {
            flattened: Some(layer([0.0, 0.0, 0.0, 0.0])),
            behind: Some(layer([0.0, 0.0, 0.2, 0.2])),
            ..FinishPlan::default()
        };
        apply(&plan, &mut target, &[0.5], (1, 1)).expect("applied");
        assert_eq!(target, vec![0.0, 0.0, 0.2, 0.2]);
        // An empty plan leaves the layer as it was.
        let mut target = vec![0.5, 0.0, 0.0, 0.5];
        apply(&FinishPlan::default(), &mut target, &[0.5], (1, 1)).expect("applied");
        assert_eq!(target, vec![0.5, 0.0, 0.0, 0.5]);
        // A plan layer of another size is refused.
        let two = ImageBuf::new(2, 1, PixelBuf::RgbaF32(vec![0.0; 8])).expect("buf");
        let plan = FinishPlan {
            behind: Some(two),
            ..FinishPlan::default()
        };
        assert!(matches!(
            apply(&plan, &mut target, &[0.5], (1, 1)),
            Err(RenderError::DriverBlocked)
        ));
    }
}
