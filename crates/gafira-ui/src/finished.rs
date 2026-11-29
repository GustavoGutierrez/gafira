//! Elements with a finish that draws (spec 118) on the canvas: drawn by the
//! same page renderer every export uses, the engine's, over the box of the
//! element and its bleed, so the canvas and the export give the same pixels.

use std::collections::BTreeSet;
use std::sync::Arc;

use gafira_doc::contract::CancelToken;
use gafira_doc::{Document, FinishStack, Node, NodeId, Page, PageId};
use gafira_geom::IRect;
use gafira_ports::export::{ImagePixels, PageRenderRequest, PageRenderers};
use gafira_raster::{ImageBuf, PixelBuf};

/// Whether `node` is drawn through its finish on the canvas.
pub(crate) fn drawn(node: &Node) -> bool {
    FinishStack::supports(&node.kind) && gafira_raster::finish::is_drawn(&node.base.finish)
}

/// The box `node` and its finish cover on the page, in document units:
/// `[x0, y0, x1, y1]`, the box of its turned outline grown by the bleed.
pub(crate) fn cover(node: &Node, scale: f32) -> [f64; 4] {
    let p = &node.base.placement;
    let t = p.to_transform();
    let corners =
        [(0.0, 0.0), (p.w, 0.0), (p.w, p.h), (0.0, p.h)].map(|(x, y)| t * kurbo::Point::new(x, y));
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for c in corners {
        x0 = x0.min(c.x);
        y0 = y0.min(c.y);
        x1 = x1.max(c.x);
        y1 = y1.max(c.y);
    }
    let bleed = gafira_raster::finish::bleed_of(&node.base.finish, scale);
    let px = f64::from(scale.max(f32::MIN_POSITIVE));
    [
        x0 - f64::from(bleed.left) / px,
        y0 - f64::from(bleed.top) / px,
        x1 + f64::from(bleed.right) / px,
        y1 + f64::from(bleed.bottom) / px,
    ]
}

/// The region of `cover` at `scale`, in device px, whole pixels around it.
pub(crate) fn region(cover: [f64; 4], scale: f32) -> IRect {
    let s = f64::from(scale);
    IRect::new(
        (cover[0] * s).floor() as i32,
        (cover[1] * s).floor() as i32,
        (cover[2] * s).ceil() as i32,
        (cover[3] * s).ceil() as i32,
    )
}

/// The document of `node` alone on its page: its subtree, no background,
/// the same assets, so the renderer draws nothing else.
fn alone(document: &Document, page: &Page, node: NodeId) -> Option<Document> {
    let mut keep = BTreeSet::new();
    let mut stack = vec![node];
    while let Some(id) = stack.pop() {
        if keep.insert(id) {
            stack.extend(page.node(id)?.children.iter().copied());
        }
    }
    let mut only = page.clone();
    only.nodes.retain(|id, _| keep.contains(id));
    only.roots = vec![node];
    only.background = None;
    Document::from_parts_with_assets(
        document.next_id(),
        document.dpi(),
        vec![Arc::new(only)],
        document.assets().clone(),
    )
    .ok()
}

/// `node` of `page` drawn with its finish at `scale` device px per
/// document unit, over [`cover`]: premultiplied sRGB, as an image the
/// canvas uploads.
pub(crate) fn render(
    pages: &dyn PageRenderers,
    document: &Document,
    (page, node): (PageId, NodeId),
    scale: f32,
    images: ImagePixels,
) -> Option<ImageBuf> {
    let on = document.page(page)?;
    let element = on.node(node)?;
    let only = alone(document, on, node)?;
    let renderer = pages.for_document(&only, images);
    let request = PageRenderRequest {
        page,
        time: Default::default(),
        scale,
        region: region(cover(element, scale), scale),
        transparent: true,
    };
    renderer.render(&request, &CancelToken::new()).ok()
}

/// `image` as an egui image: 8-bit premultiplied sRGB, or linear float
/// brought to it.
pub(crate) fn color_image(image: &ImageBuf) -> Option<egui::ColorImage> {
    let size = [image.width() as usize, image.height() as usize];
    match image.data() {
        PixelBuf::Rgba8(bytes) => Some(egui::ColorImage::from_rgba_premultiplied(size, bytes)),
        PixelBuf::RgbaF32(_) => {
            let straight = gafira_raster::straight_srgb8(image)?;
            Some(egui::ColorImage::from_rgba_unmultiplied(size, &straight))
        }
        PixelBuf::Alpha8(_) => None,
    }
}

/// The side of the canonical tile of the previews, in document units.
pub(crate) const TILE: f32 = 96.0;
/// The page and the element of the canonical tile.
pub(crate) const TILE_NODE: (PageId, NodeId) = (PageId::new(1), NodeId::new(2));

/// The canonical tile of the previews (spec 117): a rounded square with
/// `relief`, on a transparent page of [`TILE`] units.
pub(crate) fn tile(relief: &gafira_doc::ReliefFinish) -> Document {
    use gafira_doc::{Dpi, ElementBase, NodeKind, PageSize, Placement, ShapeGeometry, ShapeNode};
    use gafira_geom::{Length, Unit};
    let (page_id, node) = TILE_NODE;
    let side = f64::from(TILE);
    let size = PageSize {
        width: Length::new(side, Unit::Px),
        height: Length::new(side, Unit::Px),
    };
    let mut page = Page::new(page_id, String::new(), size);
    let mut base = ElementBase::new(node, Placement::new(16.0, 16.0, side - 32.0, side - 32.0));
    base.finish.relief = Some(relief.clone());
    let mut shape = ShapeNode::new(ShapeGeometry::Rect);
    shape.corner_radius = 14.0;
    shape.fill = Some(gafira_color::Color::Srgb(gafira_color::Rgba::new(
        0.36, 0.55, 0.85, 1.0,
    )));
    page.nodes
        .insert(node, Arc::new(Node::new(base, NodeKind::Shape(shape))));
    page.roots = vec![node];
    Document::from_parts(3, Dpi::new(96), vec![Arc::new(page)])
        .unwrap_or_else(|_| Document::default())
}

/// The key of the drawn element: everything of it and the scale.
pub(crate) fn key(node: &Node, scale: f32, images: usize) -> u64 {
    format!("{node:?} {} {images}", scale.to_bits())
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
}

#[cfg(test)]
mod tests {
    use gafira_doc::{
        Dpi, ElementBase, NodeKind, PageSize, Placement, ReliefFinish, ReliefKind, ShapeGeometry,
        ShapeNode,
    };
    use gafira_geom::{Length, Unit};
    use gafira_ports::export::PageRenderRequest;

    use super::*;

    fn document(relief: bool) -> (Document, PageId, NodeId) {
        let size = PageSize {
            width: Length::new(200.0, Unit::Px),
            height: Length::new(120.0, Unit::Px),
        };
        let page_id = PageId::new(1);
        let mut page = Page::new(page_id, String::new(), size);
        let node = NodeId::new(2);
        let mut base = ElementBase::new(node, Placement::new(30.0, 20.0, 90.0, 60.0));
        if relief {
            base.finish.relief = Some(ReliefFinish::for_kind(ReliefKind::Rounded));
        }
        let mut shape = ShapeNode::new(ShapeGeometry::Rect);
        shape.fill = Some(gafira_color::Color::Srgb(gafira_color::Rgba::new(
            0.2, 0.5, 0.8, 1.0,
        )));
        page.nodes
            .insert(node, Arc::new(Node::new(base, NodeKind::Shape(shape))));
        page.roots = vec![node];
        let doc = Document::from_parts(3, Dpi::new(96), vec![Arc::new(page)]).expect("valid");
        (doc, page_id, node)
    }

    fn bytes(image: &ImageBuf) -> Vec<u8> {
        match image.data() {
            PixelBuf::Rgba8(b) => b.clone(),
            _ => gafira_raster::straight_srgb8(image).expect("rgba"),
        }
    }

    // S118-11: the canvas draws an element with a relief with the renderer of
    // the exports, alone on its page over its box: the same pixels as the
    // export of the page over the same region (1/255).
    #[test]
    fn s118_11_canvas_and_export_match() {
        let pages = crate::export::tests::pages();
        let (doc, page, node) = document(true);
        let element = doc
            .page(page)
            .and_then(|p| p.node(node))
            .expect("node")
            .clone();
        assert!(drawn(&element));
        for scale in [1.0_f32, 2.0] {
            let canvas = render(
                pages.as_ref(),
                &doc,
                (page, node),
                scale,
                ImagePixels::new(),
            )
            .expect("drawn");
            let request = PageRenderRequest {
                page,
                time: Default::default(),
                scale,
                region: region(cover(&element, scale), scale),
                transparent: true,
            };
            let export = pages
                .for_document(&doc, ImagePixels::new())
                .render(&request, &CancelToken::new())
                .expect("exported");
            assert_eq!(
                (canvas.width(), canvas.height()),
                (export.width(), export.height())
            );
            let (a, b) = (bytes(&canvas), bytes(&export));
            let worst = a
                .iter()
                .zip(&b)
                .map(|(x, y)| x.abs_diff(*y))
                .max()
                .unwrap_or(0);
            assert!(worst <= 1, "scale {scale}: worst difference {worst}/255");
        }
        // The relief changes the pixels: the same shape without it differs.
        let (plain, _, _) = document(false);
        let plain_node = plain
            .page(page)
            .and_then(|p| p.node(node))
            .expect("node")
            .clone();
        assert!(!drawn(&plain_node));
        let plain_pixels = pages
            .for_document(&plain, ImagePixels::new())
            .render(
                &PageRenderRequest {
                    page,
                    time: Default::default(),
                    scale: 1.0,
                    region: region(cover(&element, 1.0), 1.0),
                    transparent: true,
                },
                &CancelToken::new(),
            )
            .expect("plain");
        let relief =
            render(pages.as_ref(), &doc, (page, node), 1.0, ImagePixels::new()).expect("drawn");
        assert_ne!(bytes(&plain_pixels), bytes(&relief), "the relief shows");
        // The key changes with the scale and with the element.
        assert_ne!(key(&element, 1.0, 0), key(&element, 2.0, 0));
        assert_ne!(key(&element, 1.0, 0), key(&plain_node, 1.0, 0));
    }
}
