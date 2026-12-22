//! The finish step of a layer (spec 117): the open layer is the element,
//! its alpha the coverage; the plan's layers go behind it, over it (cut to
//! its silhouette) or instead of it. The tile grows by the plan's bleed so
//! a shadow near the edge of a tile sees the whole of what casts it.

use gafira_geom::IRect;
use gafira_ports::render::RenderError;
use gafira_raster::finish::{
    FinishError, FinishInput, FinishPlan, FinishQuality, FinishSpec, plan_finish, reach_of,
};
use gafira_raster::{ImageBuf, ImageView, PixelBuf, PixelData};

/// Where the element of `spec` and what its finish reads and draws can be
/// on the page, in device px: its box grown by the reach.
pub(crate) fn area(spec: &FinishSpec) -> IRect {
    let reach = reach_of(&spec.stack, spec.scale, spec.size, spec.extent());
    let [x0, y0, x1, y1] = spec.bounds;
    let side = |px: u32| px as f32;
    IRect::new(
        (x0 - side(reach.left)).floor() as i32,
        (y0 - side(reach.top)).floor() as i32,
        (x1 + side(reach.right)).ceil() as i32,
        (y1 + side(reach.bottom)).ceil() as i32,
    )
}

/// Whether the finish of `spec` reaches `rect` at all.
pub(crate) fn meets(spec: &FinishSpec, rect: IRect) -> bool {
    let a = area(spec);
    a.x0 < rect.x1 && rect.x0 < a.x1 && a.y0 < rect.y1 && rect.y0 < a.y1
}

/// `grown`, larger by the bleed `spec` needs on each side, when its
/// element reaches the tile at all; a finish far from the tile grows
/// nothing.
pub(crate) fn grow(spec: &FinishSpec, grown: IRect) -> IRect {
    if !meets(spec, grown) {
        return grown;
    }
    let bleed = reach_of(&spec.stack, spec.scale, spec.size, spec.extent());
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
/// Only what the element draws in this tile is finished: an empty layer is
/// left as it is, and the plan runs over the box of what is drawn grown by
/// the reach of the finish, not over the whole tile. The pixels are the same
/// as over the whole layer; a page of many finished elements stays cheap.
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
    run_over(spec, target, None, size, drawn)
}

/// [`run`], with what is drawn under the layer (`under`, the same size),
/// which glass shows through itself (spec 129).
pub(crate) fn run_over(
    spec: &FinishSpec,
    target: &mut [f32],
    under: Option<&[f32]>,
    size: (u32, u32),
    drawn: IRect,
) -> Result<(), RenderError> {
    let (w, h) = (size.0 as usize, size.1 as usize);
    // An element that does not reach this tile left its layer empty.
    if !meets(spec, drawn) {
        return Ok(());
    }
    let Some((x0, y0, x1, y1)) = filled(target, w, h) else {
        return Ok(());
    };
    let reach = reach_of(&spec.stack, spec.scale, spec.size, spec.extent());
    let grow = |v: usize, by: u32| v.saturating_sub(by as usize);
    let (cx0, cy0) = (grow(x0, reach.left), grow(y0, reach.top));
    let cx1 = (x1 + reach.right as usize).min(w);
    let cy1 = (y1 + reach.bottom as usize).min(h);
    let (cw, ch) = (cx1 - cx0, cy1 - cy0);
    let mut crop = vec![0.0f32; cw * ch * 4];
    for y in 0..ch {
        let from = ((cy0 + y) * w + cx0) * 4;
        crop[y * cw * 4..(y + 1) * cw * 4].copy_from_slice(&target[from..from + cw * 4]);
    }
    let mask: Vec<f32> = crop
        .chunks_exact(4)
        .map(|px| px[3].clamp(0.0, 1.0))
        .collect();
    // What is under the same crop, for glass.
    let backdrop: Option<Vec<f32>> = under.filter(|u| u.len() == target.len()).map(|u| {
        let mut out = vec![0.0f32; cw * ch * 4];
        for y in 0..ch {
            let from = ((cy0 + y) * w + cx0) * 4;
            out[y * cw * 4..(y + 1) * cw * 4].copy_from_slice(&u[from..from + cw * 4]);
        }
        out
    });
    let crop_size = (cw as u32, ch as u32);
    let plan = {
        let view = ImageView::new(crop_size.0, crop_size.1, PixelData::RgbaF32(&crop))
            .map_err(RenderError::Buffer)?;
        let input = FinishInput {
            rgba: view,
            mask: &mask,
            origin: (drawn.x0 + cx0 as i32, drawn.y0 + cy0 as i32),
            backdrop: backdrop.as_deref(),
        };
        plan_finish(&input, spec, FinishQuality::Export).map_err(|error| match error {
            FinishError::TooLarge { .. } => RenderError::OutOfMemory,
            _ => RenderError::DriverBlocked,
        })?
    };
    apply(&plan, &mut crop, &mask, crop_size)?;
    for y in 0..ch {
        let to = ((cy0 + y) * w + cx0) * 4;
        target[to..to + cw * 4].copy_from_slice(&crop[y * cw * 4..(y + 1) * cw * 4]);
    }
    Ok(())
}

/// The box of the pixels with some alpha: `(x0, y0, x1, y1)`, ends excluded.
fn filled(target: &[f32], w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let alpha = |x: usize, y: usize| target[(y * w + x) * 4 + 3] > 0.0;
    let y0 = (0..h).find(|y| (0..w).any(|x| alpha(x, *y)))?;
    let y1 = (0..h).rev().find(|y| (0..w).any(|x| alpha(x, *y)))? + 1;
    let x0 = (0..w).find(|x| (y0..y1).any(|y| alpha(*x, y)))?;
    let x1 = (0..w).rev().find(|x| (y0..y1).any(|y| alpha(*x, y)))? + 1;
    Some((x0, y0, x1, y1))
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

    // S118 (owner report: a page of many reliefs took 92 s): the step
    // finishes only the box of what is drawn, grown by its reach, and gives
    // the same pixels as over the whole layer; an empty layer is untouched.
    #[test]
    fn s118_the_finish_runs_over_what_is_drawn_only() {
        use gafira_doc::{FinishStack, ReliefFinish, ReliefKind};
        let (w, h) = (200usize, 160usize);
        let mut layer = vec![0.0f32; w * h * 4];
        for y in 60..100 {
            for x in 70..130 {
                layer[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&[0.2, 0.4, 0.6, 1.0]);
            }
        }
        for kind in [
            ReliefKind::Rounded,
            ReliefKind::Trail,
            ReliefKind::Backlight,
            ReliefKind::Block,
        ] {
            let spec = FinishSpec {
                stack: FinishStack {
                    relief: Some(ReliefFinish {
                        width: 12.0,
                        depth: 8.0,
                        ..ReliefFinish::for_kind(kind)
                    }),
                    ..FinishStack::default()
                },
                scale: 1.0,
                seed: 1,
                bounds: [70.0, 60.0, 130.0, 100.0],
                to_local: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
                size: [1.0, 1.0],
                texture: None,
                texture_height: None,
                target: gafira_raster::finish::FinishTarget::Shape,
                shadow_only: false,
            };
            let drawn = IRect::new(0, 0, w as i32, h as i32);
            let mut cropped = layer.clone();
            run(&spec, &mut cropped, (w as u32, h as u32), drawn).expect("run");
            // The plan over the whole layer.
            let mask: Vec<f32> = layer.chunks_exact(4).map(|p| p[3]).collect();
            let view =
                ImageView::new(w as u32, h as u32, PixelData::RgbaF32(&layer)).expect("view");
            let input = FinishInput {
                rgba: view,
                mask: &mask,
                origin: (0, 0),
                backdrop: None,
            };
            let plan = plan_finish(&input, &spec, FinishQuality::Export).expect("plan");
            let mut whole = layer.clone();
            apply(&plan, &mut whole, &mask, (w as u32, h as u32)).expect("apply");
            let worst = cropped
                .iter()
                .zip(&whole)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0f32, f32::max);
            assert!(worst < 1e-4, "{kind:?}: {worst}");
        }
        let mut empty = vec![0.0f32; 16 * 16 * 4];
        let spec = FinishSpec {
            stack: FinishStack {
                relief: Some(ReliefFinish::default()),
                ..FinishStack::default()
            },
            scale: 1.0,
            seed: 1,
            bounds: [0.0, 0.0, 16.0, 16.0],
            to_local: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            size: [1.0, 1.0],
            texture: None,
            texture_height: None,
            target: gafira_raster::finish::FinishTarget::Shape,
            shadow_only: false,
        };
        run(&spec, &mut empty, (16, 16), IRect::new(0, 0, 16, 16)).expect("run");
        assert!(empty.iter().all(|v| *v == 0.0));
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
