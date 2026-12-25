//! Elements with a finish that draws (spec 118) on the canvas: drawn by the
//! same page renderer every export uses, the engine's, over the box of the
//! element and its bleed, so the canvas and the export give the same pixels.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use gafira_doc::contract::CancelToken;
use gafira_doc::{Document, FinishStack, Node, NodeId, Page, PageId};
use gafira_geom::IRect;
use gafira_ports::export::{ImagePixels, PageRenderRequest, PageRenderers};
use gafira_raster::{ImageBuf, PixelBuf};

/// Whether `node` is drawn through its finish on the canvas.
pub(crate) fn drawn(node: &Node) -> bool {
    // The outline is drawn by the renderer too (spec 123).
    FinishStack::supports(&node.kind)
        && (gafira_raster::finish::is_drawn(&node.base.finish)
            // Its colours mix with what is under it (spec 160).
            || blends(node)
            || node.base.finish.outline.is_some()
            // And the people of a photo (spec 125).
            || node.base.finish.people.is_some())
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
    let bleed =
        gafira_raster::finish::bleed_of(&node.base.finish, scale, [p.w, p.h], [x1 - x0, y1 - y0]);
    let px = f64::from(scale.max(f32::MIN_POSITIVE));
    // The shadow of «Editar imagen» reaches past the box (spec 085), with a
    // pixel to spare for its rounding.
    let shadow = match &node.kind {
        gafira_doc::NodeKind::Image(image) => image
            .look
            .as_ref()
            .and_then(|look| look.shadow)
            .map_or(0.0, |shadow| shadow.reach() * p.w.max(p.h) + 1.0 / px),
        _ => 0.0,
    };
    // The element's own outline reaches past its box, and a finish such as
    // the outline effect is drawn around it (owner report: a circle's
    // outline effect was cut).
    let own = own_reach(node);
    [
        x0 - f64::from(bleed.left) / px - shadow - own,
        y0 - f64::from(bleed.top) / px - shadow - own,
        x1 + f64::from(bleed.right) / px + shadow + own,
        y1 + f64::from(bleed.bottom) / px + shadow + own,
    ]
}

/// How far the element's own outline or line reaches past its box, in
/// document px: half of it, room for mitred corners, and the marks at the
/// ends of an open path or a line.
fn own_reach(node: &Node) -> f64 {
    use gafira_doc::{LineCap, NodeKind};
    let width = |w: f64| if w.is_finite() { w.max(0.0) } else { 0.0 };
    match &node.kind {
        NodeKind::Shape(shape) => shape.stroke.map_or(0.0, |s| {
            let w = width(s.width);
            let marks = s.start != LineCap::None || s.end != LineCap::None;
            // A mitre reaches at most twice the half width at the corners
            // the render draws; a mark about three widths.
            w + if marks {
                3.0 * w * width(s.mark_size)
            } else {
                0.0
            }
        }),
        NodeKind::Frame(frame) => frame.stroke.map_or(0.0, |s| width(s.width)),
        NodeKind::Line(line) => {
            let w = width(line.width);
            w / 2.0 + (w * 2.5).max(5.0)
        }
        _ => 0.0,
    }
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

/// The document of `node` alone on its page: its subtree moved by
/// `(-dx, -dy)`, no background, the same assets, so the renderer draws
/// nothing else and where the element is does not change its pixels.
fn alone(
    document: &Document,
    page: &Page,
    node: NodeId,
    (dx, dy): (f64, f64),
    (w, h): (f64, f64),
) -> Option<Document> {
    let mut keep = BTreeSet::new();
    let mut stack = vec![node];
    while let Some(id) = stack.pop() {
        if keep.insert(id) {
            stack.extend(page.node(id)?.children.iter().copied());
        }
    }
    let mut only = page.clone();
    only.nodes.retain(|id, _| keep.contains(id));
    for id in &keep {
        if let Some(n) = only.nodes.get(id) {
            let mut moved = (**n).clone();
            moved.base.placement.x -= dx;
            moved.base.placement.y -= dy;
            only.nodes.insert(*id, Arc::new(moved));
        }
    }
    only.roots = vec![node];
    only.background = None;
    // A page as large as the cover at least, so a long shadow is not cut by
    // the edge of the page the element came from (spec 121).
    if let Ok(px) = page.size.to_px(document.dpi()) {
        use gafira_geom::{Length, Unit};
        only.size = gafira_doc::PageSize {
            width: Length::new(px.width().max(w.ceil()), Unit::Px),
            height: Length::new(px.height().max(h.ceil()), Unit::Px),
        };
    }
    Document::from_parts_with_assets(
        document.next_id(),
        document.dpi(),
        vec![Arc::new(only)],
        document.assets().clone(),
    )
    .ok()
}

/// Whether `node` shows what is under it (spec 129: glass; spec 160: a
/// blend mode), so its preview draws the page under it too, where it is.
pub(crate) fn sees_under(node: &Node) -> bool {
    node.base.finish.glass.is_some() || (blends(node) && FinishStack::supports(&node.kind))
}

/// Whether the colours of `node` mix with what is under it (spec 160).
fn blends(node: &Node) -> bool {
    node.base.blend != gafira_doc::BlendMode::Normal
}

/// The page with only what is drawn up to `node`: the roots before it, it
/// and the background, in place.
fn up_to(page: &Page, node: NodeId) -> Page {
    let mut only = page.clone();
    // An element of a group: what comes after it goes at every level.
    let mut at = node;
    while let Some(parent) = page.nodes.values().find(|n| n.children.contains(&at)) {
        let mut cut = (**parent).clone();
        if let Some(i) = cut.children.iter().position(|c| *c == at) {
            cut.children.truncate(i + 1);
        }
        at = parent.base.id;
        only.nodes.insert(at, Arc::new(cut));
    }
    if let Some(i) = page.roots.iter().position(|r| *r == at) {
        only.roots.truncate(i + 1);
    }
    keep_reachable(&mut only);
    only
}

/// `page` without the nodes its roots no longer reach, which would make
/// the document invalid (orphans).
fn keep_reachable(page: &mut Page) {
    let mut keep = BTreeSet::new();
    let mut stack: Vec<NodeId> = page.roots.clone();
    while let Some(id) = stack.pop() {
        if keep.insert(id)
            && let Some(n) = page.nodes.get(&id)
        {
            stack.extend(n.children.iter().copied());
        }
    }
    page.nodes.retain(|id, _| keep.contains(id));
}

/// What a preview of glass depends on beyond the element: the elements
/// under it, by identity (an edited one is a new value), and the page's
/// background.
pub(crate) fn under_key(page: &Page, node: NodeId) -> u64 {
    let mut key = format!("{:?}", page.background);
    for id in up_to(page, node).nodes.keys().filter(|id| **id != node) {
        if let Some(n) = page.nodes.get(id) {
            key.push_str(&format!(" {:p}", Arc::as_ptr(n)));
        }
    }
    key.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The part of `document` that [`render`] draws for `slot`: its page with
/// the element and, when it shows what is under it, that too.
pub(crate) fn drawn_with(document: &Document, (page, node): Slot) -> Option<Document> {
    let on = document.page(page)?;
    let only = if sees_under(on.node(node)?) {
        up_to(on, node)
    } else {
        let mut only = Page::clone(on);
        only.roots = vec![node];
        only.background = None;
        keep_reachable(&mut only);
        only
    };
    Document::from_parts_with_assets(
        document.next_id(),
        document.dpi(),
        vec![Arc::new(only)],
        document.assets().clone(),
    )
    .ok()
}

/// Where the picture [`render`] makes of `node` at `scale` goes.
pub(crate) fn place(node: &Node, scale: f32) -> Drawn {
    let cover = cover(node, scale);
    let s = f64::from(scale);
    // Glass is rendered in place, its texture on whole device px.
    let cover = if sees_under(node) {
        let region = region(cover, scale);
        gafira_doc::Placement::new(
            f64::from(region.x0) / s,
            f64::from(region.y0) / s,
            f64::from(region.width()) / s,
            f64::from(region.height()) / s,
        )
    } else {
        let moved = [0.0, 0.0, cover[2] - cover[0], cover[3] - cover[1]];
        let region = region(moved, scale);
        gafira_doc::Placement::new(
            cover[0],
            cover[1],
            f64::from(region.width()) / s,
            f64::from(region.height()) / s,
        )
    };
    Drawn {
        element: node.base.placement,
        cover,
    }
}

/// `node` of `page` drawn with its finish at `scale` device px per
/// document unit, over [`cover`]: premultiplied sRGB, as an image the
/// canvas uploads. The element is drawn moved to the corner of its cover,
/// so the pixels are the same wherever it is: moving it redraws nothing.
pub(crate) fn render(
    pages: &dyn PageRenderers,
    document: &Document,
    (page, node): (PageId, NodeId),
    scale: f32,
    images: ImagePixels,
) -> Option<ImageBuf> {
    let on = document.page(page)?;
    let element = on.node(node)?;
    let cover = cover(element, scale);
    // Glass is drawn where it is, over what is under it (spec 129).
    if sees_under(element) {
        let only = Document::from_parts_with_assets(
            document.next_id(),
            document.dpi(),
            vec![Arc::new(up_to(on, node))],
            document.assets().clone(),
        )
        .ok()?;
        let request = PageRenderRequest {
            page,
            time: Default::default(),
            scale,
            region: region(cover, scale),
            // Colours mix with the page too, as in an export.
            transparent: !blends(element),
        };
        let whole = pages
            .for_document(&only, images.clone())
            .render(&request, &CancelToken::new())
            .ok()?;
        // Cut to the element's own silhouette, so the canvas shows itself
        // live around it: the element alone, without its glass, is its
        // coverage.
        let mut lone = up_to(on, node);
        lone.roots = vec![node];
        lone.background = None;
        keep_reachable(&mut lone);
        if let Some(n) = lone.nodes.get(&node) {
            let mut bare = (**n).clone();
            // Its shadow and blur stay: they draw past the silhouette.
            bare.base.finish.glass = None;
            bare.base.opacity = 1.0;
            bare.base.blend = gafira_doc::BlendMode::Normal;
            lone.nodes.insert(node, Arc::new(bare));
        }
        let only = Document::from_parts_with_assets(
            document.next_id(),
            document.dpi(),
            vec![Arc::new(lone)],
            document.assets().clone(),
        )
        .ok()?;
        let request = PageRenderRequest {
            transparent: true,
            ..request
        };
        let shape = pages
            .for_document(&only, images)
            .render(&request, &CancelToken::new())
            .ok()?;
        return if blends(element) {
            keep(&whole, &shape)
        } else {
            cut(&whole, &shape)
        };
    }
    let extent = (cover[2] - cover[0], cover[3] - cover[1]);
    let only = alone(document, on, node, (cover[0], cover[1]), extent)?;
    let renderer = pages.for_document(&only, images);
    let moved = [0.0, 0.0, cover[2] - cover[0], cover[3] - cover[1]];
    let request = PageRenderRequest {
        page,
        time: Default::default(),
        scale,
        region: region(moved, scale),
        transparent: true,
    };
    renderer.render(&request, &CancelToken::new()).ok()
}

/// `image` whole wherever `shape` has any coverage and nothing elsewhere:
/// its pixels hold what is under already, so an edge or a fade that let the
/// canvas through again would show it twice (S160-07). `None` when their
/// sizes or formats differ.
fn keep(image: &ImageBuf, shape: &ImageBuf) -> Option<ImageBuf> {
    fn kept<T: Copy + Default + PartialOrd>(px: &[T], mask: &[T]) -> Vec<T> {
        px.chunks_exact(4)
            .zip(mask.chunks_exact(4))
            .flat_map(|(p, m)| {
                let there = m[3] > T::default();
                p.iter().map(move |c| if there { *c } else { T::default() })
            })
            .collect()
    }
    if (image.width(), image.height()) != (shape.width(), shape.height()) {
        return None;
    }
    let data = match (image.data(), shape.data()) {
        (PixelBuf::Rgba8(px), PixelBuf::Rgba8(mask)) => PixelBuf::Rgba8(kept(px, mask)),
        (PixelBuf::RgbaF32(px), PixelBuf::RgbaF32(mask)) => PixelBuf::RgbaF32(kept(px, mask)),
        _ => return None,
    };
    ImageBuf::new(image.width(), image.height(), data).ok()
}

/// `image` kept only where `shape` has coverage: every channel of each
/// premultiplied pixel times the shape's alpha there. `None` when their
/// sizes or formats differ.
fn cut(image: &ImageBuf, shape: &ImageBuf) -> Option<ImageBuf> {
    if image.width() != shape.width() || image.height() != shape.height() {
        return None;
    }
    match (image.data(), shape.data()) {
        (PixelBuf::Rgba8(px), PixelBuf::Rgba8(mask)) => {
            let out: Vec<u8> = px
                .chunks_exact(4)
                .zip(mask.chunks_exact(4))
                .flat_map(|(p, m)| {
                    let k = u16::from(m[3]);
                    p.iter()
                        .map(move |c| ((u16::from(*c) * k + 127) / 255) as u8)
                        .collect::<Vec<u8>>()
                })
                .collect();
            ImageBuf::new(image.width(), image.height(), PixelBuf::Rgba8(out)).ok()
        }
        (PixelBuf::RgbaF32(px), PixelBuf::RgbaF32(mask)) => {
            let out: Vec<f32> = px
                .chunks_exact(4)
                .zip(mask.chunks_exact(4))
                .flat_map(|(p, m)| {
                    let k = m[3].clamp(0.0, 1.0);
                    p.iter().map(move |c| c * k).collect::<Vec<f32>>()
                })
                .collect();
            ImageBuf::new(image.width(), image.height(), PixelBuf::RgbaF32(out)).ok()
        }
        _ => None,
    }
}

/// The side of the tile the previews draw a variant on, in document units:
/// a common element, so a width shows in its true proportion (owner review).
pub(crate) const TILE: f32 = 240.0;
/// The page and the element of the tile.
pub(crate) const TILE_AT: (PageId, NodeId) = (PageId::new(1), NodeId::new(2));

/// The tile of the previews: a rounded square of 200 units with `finish`,
/// on a transparent page of [`TILE`] units.
pub(crate) fn tile(finish: &FinishStack) -> Option<Document> {
    use gafira_doc::{Dpi, ElementBase, NodeKind, PageSize, Placement, ShapeGeometry, ShapeNode};
    use gafira_geom::{Length, Unit};
    let (page_id, node) = TILE_AT;
    let side = f64::from(TILE);
    let size = PageSize {
        width: Length::new(side, Unit::Px),
        height: Length::new(side, Unit::Px),
    };
    let mut page = Page::new(page_id, String::new(), size);
    // A reflection needs room under the shape (spec 158).
    let place = if finish.reflection.is_some() {
        Placement::new(35.0, 10.0, side - 70.0, side / 2.0 - 10.0)
    } else {
        Placement::new(20.0, 20.0, side - 40.0, side - 40.0)
    };
    let mut base = ElementBase::new(node, place);
    base.finish = finish.clone();
    let mut shape = ShapeNode::new(ShapeGeometry::Rect);
    shape.corner_radius = 36.0;
    shape.fill = Some(gafira_color::Color::Srgb(gafira_color::Rgba::new(
        0.36, 0.55, 0.85, 1.0,
    )));
    page.nodes
        .insert(node, Arc::new(Node::new(base, NodeKind::Shape(shape))));
    page.roots = vec![node];
    // Glass shows what is under it: stripes of colour behind it, so a card
    // shows it bending them (spec 129).
    if finish.glass.is_some() {
        let colours = [
            (0.98, 0.72, 0.18),
            (0.88, 0.27, 0.48),
            (0.27, 0.62, 0.86),
            (0.40, 0.78, 0.47),
        ];
        let stripe = side / 6.0;
        let mut under = Vec::new();
        for i in 0..6 {
            let id = NodeId::new(10 + i);
            let (r, g, b) = colours[i as usize % colours.len()];
            let mut s = ShapeNode::new(ShapeGeometry::Rect);
            s.fill = Some(gafira_color::Color::Srgb(gafira_color::Rgba::new(
                r, g, b, 1.0,
            )));
            let base = ElementBase::new(id, Placement::new(stripe * i as f64, 0.0, stripe, side));
            page.nodes
                .insert(id, Arc::new(Node::new(base, NodeKind::Shape(s))));
            under.push(id);
        }
        under.push(node);
        page.roots = under;
    }
    let next = if finish.glass.is_some() { 20 } else { 3 };
    Document::from_parts(next, Dpi::new(96), vec![Arc::new(page)]).ok()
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

/// The key of the drawn element: everything of it but where it is, and the
/// scale.
pub(crate) fn key(node: &Node, scale: f32, images: usize) -> u64 {
    let mut still = node.clone();
    still.base.placement.x = 0.0;
    still.base.placement.y = 0.0;
    format!("{still:?} {} {images}", scale.to_bits())
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
}

/// The element a render is of.
pub(crate) type Slot = (PageId, NodeId);

/// A render that ended: of which look of the element, where the element
/// was then, and its picture, if it could be made.
pub(crate) struct Done {
    pub(crate) key: u64,
    pub(crate) at: Drawn,
    pub(crate) image: Option<egui::ColorImage>,
}

/// Where the element was when it was drawn, and what the picture covers.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Drawn {
    pub(crate) element: gafira_doc::Placement,
    pub(crate) cover: gafira_doc::Placement,
}

impl Drawn {
    /// From what the picture covers to the page, with the element now at
    /// `now`: turned, moved and sized with it.
    pub(crate) fn carried(&self, now: &gafira_doc::Placement) -> kurbo::Affine {
        let was = self.element.to_transform();
        let ratio = |to: f64, from: f64| if from > 0.0 { to / from } else { 1.0 };
        let sized = kurbo::Affine::scale_non_uniform(
            ratio(now.w, self.element.w),
            ratio(now.h, self.element.h),
        );
        let back = if was.determinant().abs() > 1e-12 {
            now.to_transform() * sized * was.inverse()
        } else {
            kurbo::Affine::IDENTITY
        };
        back * self.cover.to_transform()
    }
}

/// The last picture of an element, drawn while the next one is made, so a
/// finish does not go away while the element turns, grows or is adjusted
/// (owner report).
pub(crate) struct Last {
    pub(crate) texture: egui::TextureHandle,
    pub(crate) at: Drawn,
}

/// The renders of finished elements, made on threads of their own so the
/// canvas never waits for one (spec 118). Each element has one at a time:
/// while it turns, the looks it goes through in between are skipped.
#[derive(Default)]
pub(crate) struct Jobs {
    done: Arc<Mutex<BTreeMap<Slot, Done>>>,
    running: BTreeSet<Slot>,
    /// The threads still drawing: an element that is gone stays in
    /// `running`, but its thread ends.
    drawing: Arc<std::sync::atomic::AtomicUsize>,
}

impl Jobs {
    /// The render of `slot` that ended since the last time, of any key.
    /// Starts the one of `key` with `make`, unless it is the one that ended
    /// or another of the element is running.
    pub(crate) fn poll(
        &mut self,
        ctx: &egui::Context,
        slot: Slot,
        (key, at): (u64, Drawn),
        make: impl FnOnce() -> Option<egui::ColorImage> + Send + 'static,
    ) -> Option<Done> {
        let ended = self
            .done
            .lock()
            .ok()
            .and_then(|mut done| done.remove(&slot));
        if ended.is_some() {
            self.running.remove(&slot);
        }
        if ended.as_ref().is_none_or(|done| done.key != key) && self.running.insert(slot) {
            let done = Arc::clone(&self.done);
            let drawing = Arc::clone(&self.drawing);
            let ctx = ctx.clone();
            drawing.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
            std::thread::spawn(move || {
                let image = make();
                if let Ok(mut done) = done.lock() {
                    done.insert(slot, Done { key, at, image });
                }
                drawing.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
                ctx.request_repaint();
            });
        }
        ended
    }

    /// Whether a render is still running.
    pub(crate) fn busy(&self) -> bool {
        self.drawing.load(std::sync::atomic::Ordering::Acquire) > 0
    }
}

/// The cache of the textures the canvas uploads, by key.
pub(crate) type Textures = std::cell::RefCell<BTreeMap<u64, egui::TextureHandle>>;

/// The texture `key` names in `cache`, made by `make` the first time; `None`
/// when it cannot be made. The cache is emptied when it grows past 256, so
/// a resize or a zoom does not keep every size it went through.
pub(crate) fn cached(
    cache: &Textures,
    ctx: &egui::Context,
    key: u64,
    make: impl FnOnce() -> Option<egui::ColorImage>,
) -> Option<egui::TextureId> {
    let mut cache = cache.borrow_mut();
    if let Some(texture) = cache.get(&key) {
        return Some(texture.id());
    }
    if cache.len() > 256 {
        cache.clear();
    }
    let texture = ctx.load_texture(
        format!("path-{key:x}"),
        make()?,
        egui::TextureOptions::LINEAR,
    );
    let id = texture.id();
    cache.insert(key, texture);
    Some(id)
}

/// What draws the previews of the finishes (spec 119): the page renderer
/// of the exports and the cache of the canvas, borrowed apart from the rest
/// of the editor, so a panel that holds the editor can still draw them.
pub(crate) struct Tiles<'a> {
    pub(crate) pages: Option<&'a Arc<dyn PageRenderers>>,
    pub(crate) cache: &'a Textures,
    /// The decoded images a preview may show: the materials (D-134).
    pub(crate) images: ImagePixels,
}

impl Tiles<'_> {
    /// `finish` on the tile of the previews, `side` points wide, drawn once
    /// and kept for every element: its texture and its size.
    pub(crate) fn preview(
        &self,
        ctx: &egui::Context,
        finish: &FinishStack,
        side: f32,
    ) -> Option<(egui::TextureId, egui::Vec2)> {
        let pages = self.pages?;
        let tile = tile(finish)?;
        let (page, node) = TILE_AT;
        let element = tile.page(page)?.node(node)?;
        let scale = side * ctx.pixels_per_point() / TILE;
        // The images of its finish that are already decoded: the preview is
        // drawn again when the rest arrive.
        let images: ImagePixels = finish
            .pixels()
            .filter_map(|asset| self.images.get(&asset).map(|i| (asset, Arc::clone(i))))
            .collect();
        let key = key(element, scale, images.len());
        let texture = cached(self.cache, ctx, key, || {
            render(pages.as_ref(), &tile, (page, node), scale, images)
                .and_then(|image| color_image(&image))
        })?;
        Some((texture, egui::Vec2::splat(side)))
    }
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

    fn drawn_at(x: f64, turn: f64) -> Drawn {
        let mut element = Placement::new(x, 0.0, 100.0, 50.0);
        element.rotation_deg = turn;
        Drawn {
            element,
            cover: Placement::new(x, 0.0, 100.0, 90.0),
        }
    }

    // S125-18: a render no one asks for again (the element changed, or the
    // zoom) does not keep the canvas busy once its thread is done.
    #[test]
    fn s125_18_a_render_left_behind_is_not_busy() {
        let ctx = egui::Context::default();
        let mut jobs = Jobs::default();
        let slot = |n| (PageId::new(1), NodeId::new(n));
        let at = drawn_at(0.0, 0.0);
        assert!(jobs.poll(&ctx, slot(2), (1, at), || None).is_none());
        assert!(jobs.poll(&ctx, slot(3), (2, at), || None).is_none());
        // The first is never polled again; the second is.
        settle(&jobs);
        assert!(!jobs.busy());
        let done = jobs.poll(&ctx, slot(3), (2, at), || None).expect("ended");
        assert!(done.image.is_none(), "its image was none");
        assert!(!jobs.busy(), "and it is not made again at once");
    }

    fn settle(jobs: &Jobs) {
        let start = std::time::Instant::now();
        while jobs.busy() && start.elapsed() < std::time::Duration::from_secs(5) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    // S158-07: while an element changes, one render at a time, and the one
    // after it is of how the element is by then.
    #[test]
    fn s158_07_an_element_has_one_render_at_a_time() {
        let ctx = egui::Context::default();
        let mut jobs = Jobs::default();
        let slot = (PageId::new(1), NodeId::new(2));
        let at = drawn_at(0.0, 0.0);
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let first = jobs.poll(&ctx, slot, (1, at), move || {
            wait.recv().ok();
            None
        });
        assert!(first.is_none());
        for key in 2..20 {
            let skipped = jobs.poll(&ctx, slot, (key, at), || panic!("skipped"));
            assert!(skipped.is_none());
        }
        go.send(()).expect("sent");
        settle(&jobs);
        let done = jobs.poll(&ctx, slot, (20, at), || None).expect("the first");
        assert_eq!(done.key, 1);
        settle(&jobs);
        let done = jobs.poll(&ctx, slot, (20, at), || None).expect("the last");
        assert_eq!(done.key, 20);
    }

    // S158-07: the last picture goes where the element goes.
    #[test]
    fn s158_07_the_last_picture_follows_the_element() {
        let was = drawn_at(10.0, 0.0);
        let near = |a: kurbo::Point, b: (f64, f64)| {
            assert!((a.x - b.0).hypot(a.y - b.1) < 1e-9, "{a:?} {b:?}");
        };
        let corner = kurbo::Point::new(0.0, 90.0);
        // Still, moved and twice as large.
        near(was.carried(&was.element) * corner, (10.0, 90.0));
        let moved = Placement::new(30.0, 5.0, 100.0, 50.0);
        near(was.carried(&moved) * corner, (30.0, 95.0));
        let grown = Placement::new(10.0, 0.0, 200.0, 100.0);
        near(was.carried(&grown) * corner, (10.0, 180.0));
        // A quarter turn about its centre, (60, 25).
        let turned = drawn_at(10.0, 90.0).element;
        near(was.carried(&turned) * corner, (-5.0, -25.0));
    }

    fn document(relief: bool) -> (Document, PageId, NodeId) {
        let mut stack = FinishStack::default();
        if relief {
            stack.relief = Some(ReliefFinish::for_kind(ReliefKind::Rounded));
        }
        document_with(stack)
    }

    fn document_with(stack: FinishStack) -> (Document, PageId, NodeId) {
        document_in(
            stack,
            (200.0, 120.0),
            Placement::new(30.0, 20.0, 90.0, 60.0),
        )
    }

    fn document_in(
        stack: FinishStack,
        (pw, ph): (f64, f64),
        placement: Placement,
    ) -> (Document, PageId, NodeId) {
        let size = PageSize {
            width: Length::new(pw, Unit::Px),
            height: Length::new(ph, Unit::Px),
        };
        let page_id = PageId::new(1);
        let mut page = Page::new(page_id, String::new(), size);
        let node = NodeId::new(2);
        let mut base = ElementBase::new(node, placement);
        base.finish = stack;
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
        // A preview draws the variant on the tile through the same renderer.
        let tile = tile(&FinishStack {
            relief: Some(ReliefFinish::for_kind(ReliefKind::InnerFrame)),
            ..FinishStack::default()
        })
        .expect("the tile");
        let scale = 40.0 / TILE;
        let card = render(pages.as_ref(), &tile, TILE_AT, scale, ImagePixels::new()).expect("card");
        assert!(card.width() <= 41 && card.height() <= 41, "fits a card");
        assert!(bytes(&card).iter().any(|b| *b != 0), "it draws");
        // The key changes with the scale and with the element.
        assert_ne!(key(&element, 1.0, 0), key(&element, 2.0, 0));
        assert_ne!(key(&element, 1.0, 0), key(&plain_node, 1.0, 0));
    }

    // S123-09: an outline on the canvas has the pixels of the export of its
    // page over the same region (1/255).
    // Owner report: the outline effect of a circle with a thick outline
    // of its own was cut; the box the canvas draws in holds the shape's
    // outline, half of it past the box, and the effect around it.
    #[test]
    fn the_cover_holds_the_shapes_own_outline() {
        let outline = gafira_doc::OutlineFinish::for_kind(gafira_doc::OutlineKind::Solid);
        let reach = gafira_raster::outline::reach(&outline);
        let (doc, page, node) = document_in(
            FinishStack {
                outline: Some(outline),
                ..FinishStack::default()
            },
            (400.0, 300.0),
            Placement::new(150.0, 100.0, 90.0, 90.0),
        );
        let mut element = doc
            .page(page)
            .and_then(|p| p.node(node))
            .expect("node")
            .clone();
        if let NodeKind::Shape(shape) = &mut element.kind {
            shape.geometry = ShapeGeometry::Ellipse;
            shape.stroke = Some(gafira_doc::ShapeStroke::new(
                gafira_color::Color::Srgb(gafira_color::Rgba::new(0.1, 0.5, 0.5, 1.0)),
                20.0,
            ));
        }
        let [x0, y0, x1, y1] = cover(&element, 1.0);
        let need = 10.0 + reach;
        assert!(x0 <= 150.0 - need && y0 <= 100.0 - need, "{x0} {y0} {need}");
        assert!(x1 >= 240.0 + need && y1 >= 190.0 + need, "{x1} {y1} {need}");
    }

    #[test]
    fn s123_09_canvas_and_export_match() {
        let pages = crate::export::tests::pages();
        for kind in [
            gafira_doc::OutlineKind::Solid,
            gafira_doc::OutlineKind::Shapes,
            gafira_doc::OutlineKind::Wavy,
        ] {
            let (doc, page, node) = document_in(
                FinishStack {
                    outline: Some(gafira_doc::OutlineFinish::for_kind(kind)),
                    ..FinishStack::default()
                },
                (400.0, 300.0),
                Placement::new(150.0, 100.0, 90.0, 60.0),
            );
            let element = doc
                .page(page)
                .and_then(|p| p.node(node))
                .expect("node")
                .clone();
            assert!(drawn(&element), "{kind:?} is drawn by the renderer");
            let canvas =
                render(pages.as_ref(), &doc, (page, node), 1.0, ImagePixels::new()).expect("drawn");
            let request = PageRenderRequest {
                page,
                time: Default::default(),
                scale: 1.0,
                region: region(cover(&element, 1.0), 1.0),
                transparent: true,
            };
            let export = pages
                .for_document(&doc, ImagePixels::new())
                .render(&request, &CancelToken::new())
                .expect("exported");
            let (a, b) = (bytes(&canvas), bytes(&export));
            assert_eq!(a.len(), b.len());
            let worst = a
                .iter()
                .zip(&b)
                .map(|(x, y)| x.abs_diff(*y))
                .max()
                .unwrap_or(0);
            // A wave crosses itself in slivers at tight bends; there the
            // single precision of the rasteriser, at another place on the
            // page, can turn a px or two (spec 123, limitations).
            let off = a
                .iter()
                .zip(&b)
                .filter(|(x, y)| x.abs_diff(**y) > 1)
                .count();
            if kind == gafira_doc::OutlineKind::Wavy {
                assert!(off * 1000 <= a.len(), "{kind:?}: {off} bytes off");
            } else {
                assert!(worst <= 1, "{kind:?}: worst difference {worst}/255");
            }
        }
    }

    // S121-11: a shadow on the canvas has the pixels of the export of its
    // page over the same region (1/255), the far edge of the blur included.
    #[test]
    fn s121_11_canvas_and_export_match() {
        let pages = crate::export::tests::pages();
        for kind in [
            gafira_doc::FinishShadowKind::Soft,
            gafira_doc::FinishShadowKind::Directional,
            gafira_doc::FinishShadowKind::Inset,
        ] {
            // A page the shadow fits in: past its edge the export draws
            // nothing.
            let (doc, page, node) = document_in(
                FinishStack {
                    shadow: Some(gafira_doc::ShadowFinish::for_kind(kind)),
                    ..FinishStack::default()
                },
                (400.0, 300.0),
                Placement::new(150.0, 100.0, 90.0, 60.0),
            );
            let element = doc
                .page(page)
                .and_then(|p| p.node(node))
                .expect("node")
                .clone();
            assert!(drawn(&element));
            let canvas =
                render(pages.as_ref(), &doc, (page, node), 1.0, ImagePixels::new()).expect("drawn");
            let request = PageRenderRequest {
                page,
                time: Default::default(),
                scale: 1.0,
                region: region(cover(&element, 1.0), 1.0),
                transparent: true,
            };
            let export = pages
                .for_document(&doc, ImagePixels::new())
                .render(&request, &CancelToken::new())
                .expect("exported");
            let (a, b) = (bytes(&canvas), bytes(&export));
            assert_eq!(a.len(), b.len());
            let worst = a
                .iter()
                .zip(&b)
                .map(|(x, y)| x.abs_diff(*y))
                .max()
                .unwrap_or(0);
            assert!(worst <= 1, "{kind:?}: worst difference {worst}/255");
        }
    }

    // S120-12: an element drawn by hand on the canvas has the pixels of the
    // export of its page over the same region (1/255), at two scales.
    #[test]
    fn s120_12_canvas_and_export_match() {
        let pages = crate::export::tests::pages();
        let (doc, page, node) = document_with(FinishStack {
            artistic: Some(gafira_doc::ArtisticFinish::for_medium(
                gafira_doc::ArtisticMedium::Watercolor,
            )),
            ..FinishStack::default()
        });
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
            let (a, b) = (bytes(&canvas), bytes(&export));
            assert_eq!(a.len(), b.len());
            let worst = a
                .iter()
                .zip(&b)
                .map(|(x, y)| x.abs_diff(*y))
                .max()
                .unwrap_or(0);
            assert!(worst <= 1, "scale {scale}: worst difference {worst}/255");
        }
    }

    // Owner report (spec 118, 085): an image with a filter or a shadow and a
    // relief or a texture is drawn from its pixels with the look, kept under
    // their own key; given only the photo, the renderer draws nothing, so
    // the canvas hands it those pixels too.
    #[test]
    fn a_filtered_image_with_a_relief_is_drawn() {
        use gafira_doc::{
            AssetEntry, AssetRef, AssetStorage, ContentHash, Dpi, ElementBase, ImageLook,
            ImageNode, ImageShadow, NodeKind, PageSize, Placement,
        };
        use gafira_geom::{Length, Unit};
        let pages = crate::export::tests::pages();
        let photo = AssetRef::new(ContentHash([4; 32]));
        let mut look = ImageLook::default();
        look.adjust.contrast = 20.0;
        look.shadow = Some(ImageShadow::new(gafira_doc::ShadowKind::Drop));
        let image = ImageNode::new(photo).looking(look);
        let shown = image.shown();
        let size = PageSize {
            width: Length::new(120.0, Unit::Px),
            height: Length::new(120.0, Unit::Px),
        };
        let page_id = PageId::new(1);
        let mut page = Page::new(page_id, String::new(), size);
        let node = NodeId::new(2);
        let mut base = ElementBase::new(node, Placement::new(20.0, 20.0, 60.0, 60.0));
        base.finish.relief = Some(ReliefFinish::for_kind(ReliefKind::Rounded));
        page.nodes
            .insert(node, Arc::new(Node::new(base, NodeKind::Image(image))));
        page.roots = vec![node];
        let mut assets = gafira_doc::AssetTable::default();
        assets.insert(
            photo,
            AssetEntry {
                name: "photo.png".to_owned(),
                storage: AssetStorage::Embedded,
            },
        );
        let doc = Document::from_parts_with_assets(3, Dpi::new(96), vec![Arc::new(page)], assets)
            .expect("valid");
        let pixels = || {
            Arc::new(
                ImageBuf::new(8, 8, PixelBuf::Rgba8([200, 120, 40, 255].repeat(64))).expect("px"),
            )
        };
        let mut raw = ImagePixels::new();
        raw.insert(photo, pixels());
        let alone = render(pages.as_ref(), &doc, (page_id, node), 1.0, raw.clone()).expect("drawn");
        assert!(
            bytes(&alone).iter().all(|b| *b == 0),
            "the photo alone is not what it shows"
        );
        let mut looked = raw;
        looked.insert(shown, pixels());
        let drawn = render(pages.as_ref(), &doc, (page_id, node), 1.0, looked).expect("drawn");
        assert!(bytes(&drawn).iter().any(|b| *b != 0), "it is drawn");
    }

    /// The page under a glass that is not on top leaves out what is above
    /// it without orphans, so its preview renders (spec 129).
    #[test]
    fn s129_05_the_page_under_glass_has_no_orphans() {
        let mut doc = tile(&FinishStack {
            glass: Some(gafira_doc::GlassFinish::default()),
            ..FinishStack::default()
        })
        .expect("a tile");
        // Put the glass under the last stripe.
        let page = doc.pages()[0].clone();
        let mut page = (*page).clone();
        let glass = TILE_AT.1;
        page.roots.retain(|r| *r != glass);
        page.roots.insert(2, glass);
        let under = up_to(&page, glass);
        assert_eq!(under.roots.len(), 3);
        assert!(under.nodes.len() == 3, "{}", under.nodes.len());
        doc = Document::from_parts(20, gafira_doc::Dpi::new(96), vec![Arc::new(under)])
            .expect("valid: no orphans");
        assert_eq!(doc.pages().len(), 1);
    }

    // S160-07: the canvas shows a blend mode as an export of the page does:
    // drawn over what the canvas has already, its fades and edges included.
    #[test]
    fn s160_07_blending_on_the_canvas_is_the_export() {
        let pages = crate::export::tests::pages();
        let fusion = FinishStack {
            fusion: Some(gafira_doc::FusionFinish::default()),
            ..FinishStack::default()
        };
        // The stripes of colour under the tile of a glass.
        let doc = tile(&FinishStack {
            glass: Some(gafira_doc::GlassFinish::default()),
            ..FinishStack::default()
        })
        .expect("a tile");
        let (page_id, node) = TILE_AT;
        for mode in [
            gafira_doc::BlendMode::Multiply,
            gafira_doc::BlendMode::Difference,
            gafira_doc::BlendMode::Luminosity,
        ] {
            let mut page = (*doc.pages()[0]).clone();
            let mut element = (**page.nodes.get(&node).expect("node")).clone();
            element.base.blend = mode;
            element.base.finish = fusion.clone();
            page.nodes.insert(node, Arc::new(element.clone()));
            let dpi = gafira_doc::Dpi::new(96);
            let mixed = Document::from_parts(20, dpi, vec![Arc::new(page.clone())]).expect("valid");
            assert!(drawn(&element) && sees_under(&element));
            let mut below = page.clone();
            below.roots.pop();
            below.nodes.remove(&node);
            let below = Document::from_parts(20, dpi, vec![Arc::new(below)]).expect("valid");
            let request = PageRenderRequest {
                page: page_id,
                time: Default::default(),
                scale: 1.0,
                region: region(cover(&element, 1.0), 1.0),
                transparent: false,
            };
            let draw = |doc: &Document| {
                let made = pages
                    .for_document(doc, ImagePixels::new())
                    .render(&request, &CancelToken::new());
                bytes(&made.expect("drawn"))
            };
            let (want, under) = (draw(&mixed), draw(&below));
            let canvas = render(
                pages.as_ref(),
                &mixed,
                (page_id, node),
                1.0,
                ImagePixels::new(),
            )
            .expect("drawn");
            let mut worst = 0;
            for ((c, u), w) in bytes(&canvas)
                .chunks_exact(4)
                .zip(under.chunks_exact(4))
                .zip(want.chunks_exact(4))
            {
                for i in 0..3 {
                    let over = u32::from(c[i]) + u32::from(u[i]) * (255 - u32::from(c[3])) / 255;
                    worst = worst.max(over.abs_diff(u32::from(w[i])));
                }
            }
            assert!(worst <= 2, "{mode:?}: {worst}");
            assert_ne!(want, under, "{mode:?} shows");
        }
    }

    // S160-07: in a group, only what is under the element is drawn with it.
    #[test]
    fn s160_07_what_is_under_an_element_of_a_group() {
        use gafira_doc::{ElementBase, GroupNode, NodeKind, Placement};
        let doc = tile(&FinishStack {
            glass: Some(gafira_doc::GlassFinish::default()),
            ..FinishStack::default()
        })
        .expect("a tile");
        let mut page = (*doc.pages()[0]).clone();
        let group = NodeId::new(19);
        let base = ElementBase::new(group, Placement::new(0.0, 0.0, 240.0, 240.0));
        let mut holder = Node::new(base, NodeKind::Group(GroupNode::default()));
        // Two stripes, the element, a stripe; then one more over the group.
        let last = page.roots[4];
        let glass = TILE_AT.1;
        holder.children = vec![page.roots[2], glass, page.roots[3]];
        page.roots = vec![page.roots[0], page.roots[1], group, last];
        page.nodes.insert(group, Arc::new(holder));
        let under = up_to(&page, glass);
        assert_eq!(under.roots.len(), 3);
        assert_eq!(
            under.nodes[&group].children,
            vec![NodeId::new(12), glass],
            "not what is over it"
        );
        assert!(!under.nodes.contains_key(&last));
        let before = under_key(&page, glass);
        let mut other = page.clone();
        let over = (*other.nodes[&last]).clone();
        other.nodes.insert(last, Arc::new(over));
        assert_eq!(
            under_key(&other, glass),
            before,
            "what is over changes nothing"
        );
    }
}
