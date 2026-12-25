//! «Animar grupo» (spec 172): what two pages have in common, drawn apart from
//! the rest so each piece goes from one place to the other. Drawn on a thread
//! of its own.

use std::collections::BTreeSet;
use std::sync::{Arc, mpsc};

use egui::{Color32, ColorImage, Painter, Pos2, Rect, TextureHandle};
use gafira_doc::{Document, NodeId, NodeKind, Page, PageId};
use gafira_engine::ExportDesk;

use crate::transitions::{WHOLE, ease};

/// The pieces that move at most: each one is two pictures.
const MOST: usize = 12;

/// Whether `b` is `a` in another place or another size.
fn same(a: &NodeKind, b: &NodeKind) -> bool {
    match (a, b) {
        (NodeKind::Text(a), NodeKind::Text(b)) => {
            let words = a.content.plain_text();
            !words.trim().is_empty() && words == b.content.plain_text()
        }
        (NodeKind::Image(a), NodeKind::Image(b)) => a.asset == b.asset,
        (NodeKind::Frame(a), NodeKind::Frame(b)) => a.content.is_some() && a.content == b.content,
        (NodeKind::Shape(a), NodeKind::Shape(b)) => {
            let words = |s: &gafira_doc::ShapeNode| s.text.as_ref().map(|t| t.content.plain_text());
            let look = |s: &gafira_doc::ShapeNode| (s.fill, s.corner_radius);
            a.geometry == b.geometry && look(a) == look(b) && words(a) == words(b)
        }
        (NodeKind::Group(_), NodeKind::Group(_)) => false,
        _ => a == b,
    }
}

/// The elements of `a` that are in `b` too, each with its pair; one that is
/// exactly the same goes first.
pub(crate) fn matches(a: &Page, b: &Page) -> Vec<(NodeId, NodeId)> {
    let seen = |page: &Page, id: &NodeId| page.node(*id).is_some_and(|n| n.base.visible);
    let mut taken: BTreeSet<NodeId> = BTreeSet::new();
    let mut out = Vec::new();
    for id in a.roots.iter().filter(|id| seen(a, id)) {
        let Some(one) = a.node(*id) else { continue };
        let free = || {
            b.roots
                .iter()
                .filter(|id| !taken.contains(id) && seen(b, id))
                .filter_map(|id| b.node(*id))
        };
        let pair = free()
            .find(|n| n.kind == one.kind && same(&one.kind, &n.kind))
            .or_else(|| free().find(|n| same(&one.kind, &n.kind)))
            .map(|n| n.base.id);
        if let Some(pair) = pair {
            taken.insert(pair);
            out.push((*id, pair));
            if out.len() == MOST {
                break;
            }
        }
    }
    out
}

/// A picture and the part of the page it takes, 0 to 1.
pub(crate) type Piece<T> = (T, Rect);

/// The pages without what moves: what is under it, whole, and what is over it.
struct Drawn<T> {
    from: T,
    to: T,
    over: [Option<Piece<T>>; 2],
    pieces: Vec<(Piece<T>, Piece<T>)>,
}

enum State {
    Drawing(mpsc::Receiver<Option<Drawn<ColorImage>>>),
    Ready(Drawn<TextureHandle>),
    Nothing,
}

/// The pictures of a change between two pages.
pub(crate) struct Layers(State);

impl Layers {
    /// Starts drawing what goes from the page `a` to `b`, each to fit `fit`.
    pub(crate) fn start(
        ctx: &egui::Context,
        desk: &Arc<ExportDesk>,
        (a, b): (PageId, PageId),
        fit: (u32, u32),
    ) -> Self {
        let pairs = match (desk.document().page(a), desk.document().page(b)) {
            (Some(a), Some(b)) => matches(a, b),
            _ => Vec::new(),
        };
        if pairs.is_empty() {
            return Self(State::Nothing);
        }
        let (tx, rx) = mpsc::channel();
        let (desk, ctx) = (Arc::clone(desk), ctx.clone());
        let work = move || {
            let _ = tx.send(draw(&desk, (a, b), &pairs, fit));
            ctx.request_repaint();
        };
        match std::thread::Builder::new()
            .name("page-match".to_owned())
            .spawn(work)
        {
            Ok(_) => Self(State::Drawing(rx)),
            Err(_) => Self(State::Nothing),
        }
    }

    /// Whether the pictures are still on their way.
    pub(crate) fn drawing(&self) -> bool {
        matches!(self.0, State::Drawing(_))
    }

    /// Takes the pictures once they are drawn.
    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        let State::Drawing(rx) = &self.0 else { return };
        let drawn = match rx.try_recv() {
            Ok(drawn) => drawn,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => None,
        };
        let load = |image| ctx.load_texture("page-match", image, egui::TextureOptions::LINEAR);
        self.0 = drawn.map_or(State::Nothing, |drawn| {
            State::Ready(Drawn {
                from: load(drawn.from),
                to: load(drawn.to),
                over: drawn.over.map(|o| o.map(|(image, at)| (load(image), at))),
                pieces: drawn
                    .pieces
                    .into_iter()
                    .map(|(a, b)| ((load(a.0), a.1), (load(b.0), b.1)))
                    .collect(),
            })
        });
    }

    /// The change `t` of the way through, between the page at `from` and the
    /// one at `to`. Whether there was something to draw.
    pub(crate) fn paint(&self, painter: &Painter, t: f32, (from, to): (Rect, Rect)) -> bool {
        let State::Ready(drawn) = &self.0 else {
            return false;
        };
        let e = ease(t);
        let tint = |alpha: f32| Color32::WHITE.gamma_multiply(alpha.clamp(0.0, 1.0));
        let covered = to.expand(0.5).contains_rect(from);
        let under = if covered { 1.0 } else { 1.0 - e };
        painter.image(drawn.from.id(), from, WHOLE, tint(under));
        painter.image(drawn.to.id(), to, WHOLE, tint(e));
        for ((a, at), (b, bt)) in &drawn.pieces {
            let now = placed(*at, from).lerp_towards(&placed(*bt, to), e);
            // Never both faint at once, so the piece does not blink.
            painter.image(a.id(), now, WHOLE, tint(2.0 * (1.0 - e)));
            painter.image(b.id(), now, WHOLE, tint(2.0 * e));
        }
        for (over, page, alpha) in [(&drawn.over[0], from, 1.0 - e), (&drawn.over[1], to, e)] {
            if let Some((image, at)) = over {
                painter.image(image.id(), placed(*at, page), WHOLE, tint(alpha));
            }
        }
        true
    }
}

/// The part `share` of the page at `page`.
pub(crate) fn placed(share: Rect, page: Rect) -> Rect {
    let at = |p: Pos2| page.min + p.to_vec2() * page.size();
    Rect::from_min_max(at(share.min), at(share.max))
}

/// The page with only the roots `keep` says, `clear` without its background.
pub(crate) fn part_of(
    desk: &ExportDesk,
    page: PageId,
    keep: &dyn Fn(NodeId) -> bool,
    clear: bool,
    fit: (u32, u32),
) -> Option<ColorImage> {
    let document = desk.document();
    let mut only = Page::clone(document.page(page)?);
    only.roots.retain(|id| keep(*id));
    if clear {
        only.background = None;
    }
    // Nor are the pictures of the rest read.
    let mut left = only.roots.clone();
    let mut kept = BTreeSet::new();
    while let Some(id) = left.pop() {
        if kept.insert(id)
            && let Some(node) = only.node(id)
        {
            left.extend(&node.children);
        }
    }
    only.nodes.retain(|id, _| kept.contains(id));
    let document = Document::from_parts_with_assets(
        document.next_id(),
        document.dpi(),
        vec![Arc::new(only)],
        document.assets().clone(),
    )
    .ok()?;
    let made = desk.picture_document(&document, page, clear, fit).ok()?;
    Some(ColorImage::from_rgba_unmultiplied(
        [made.width as usize, made.height as usize],
        &made.rgba,
    ))
}

fn draw(
    desk: &ExportDesk,
    (a, b): (PageId, PageId),
    pairs: &[(NodeId, NodeId)],
    fit: (u32, u32),
) -> Option<Drawn<ColorImage>> {
    let picture =
        |page, keep: &dyn Fn(NodeId) -> bool, clear| part_of(desk, page, keep, clear, fit);
    // What stays is under the first of what moves, or over it.
    let split = |page: PageId, moves: &dyn Fn(NodeId) -> bool| {
        let roots = &desk.document().page(page)?.roots;
        let first = roots.iter().position(|id| moves(*id))?;
        let under = picture(page, &|id| roots[..first].contains(&id), false)?;
        let above = |id: NodeId| roots[first..].contains(&id) && !moves(id);
        let over = if roots.iter().any(|id| above(*id)) {
            trimmed(&picture(page, &above, true)?)
        } else {
            None
        };
        Some((under, over))
    };
    let (from, over_a) = split(a, &|id| pairs.iter().any(|p| p.0 == id))?;
    let (to, over_b) = split(b, &|id| pairs.iter().any(|p| p.1 == id))?;
    let pieces = pairs
        .iter()
        .map(|(one, other)| {
            let a = trimmed(&picture(a, &|id| id == *one, true)?);
            let b = trimmed(&picture(b, &|id| id == *other, true)?);
            Some(a.zip(b))
        })
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();
    Some(Drawn {
        from,
        to,
        over: [over_a, over_b],
        pieces,
    })
}

/// `image` without the empty room round what it shows, and the part of it
/// that is; `None` when it shows nothing.
pub(crate) fn trimmed(image: &ColorImage) -> Option<Piece<ColorImage>> {
    let [w, h] = image.size;
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for (i, pixel) in image.pixels.iter().enumerate() {
        if pixel.a() > 0 {
            let (x, y) = (i % w, i / w);
            (x0, y0) = (x0.min(x), y0.min(y));
            (x1, y1) = (x1.max(x + 1), y1.max(y + 1));
        }
    }
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let mut pixels = Vec::with_capacity((x1 - x0) * (y1 - y0));
    for y in y0..y1 {
        pixels.extend_from_slice(&image.pixels[y * w + x0..y * w + x1]);
    }
    let share = |x: usize, y: usize| Pos2::new(x as f32 / w as f32, y as f32 / h as f32);
    Some((
        ColorImage::new([x1 - x0, y1 - y0], pixels),
        Rect::from_min_max(share(x0, y0), share(x1, y1)),
    ))
}

/// Where each piece is on both pages.
#[cfg(test)]
pub(crate) fn places(
    desk: &ExportDesk,
    (a, b): (PageId, PageId),
    fit: (u32, u32),
) -> Vec<(Rect, Rect)> {
    let page = |id| desk.document().page(id).expect("the page");
    let pairs = matches(page(a), page(b));
    let drawn = draw(desk, (a, b), &pairs, fit).expect("drawn");
    drawn.pieces.iter().map(|(a, b)| (a.1, b.1)).collect()
}

#[cfg(test)]
mod tests {
    use egui::Vec2;
    use gafira_color::{Color, Rgba};
    use gafira_doc::{
        ElementBase, Node, PageSize, Placement, ShapeGeometry, ShapeNode, SpanStyle, TextNode,
    };
    use gafira_geom::{Length, Unit};

    use super::*;

    fn text(words: &str, size: f64) -> NodeKind {
        let style = SpanStyle {
            font: "Inter".to_owned(),
            size,
            color: Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0)),
            bold: false,
            italic: false,
            gradient: None,
        };
        NodeKind::Text(TextNode::plain(words, &style))
    }

    fn page(id: u64, kinds: Vec<NodeKind>) -> Page {
        let side = Length::new(100.0, Unit::Px);
        let size = PageSize {
            width: side,
            height: side,
        };
        let mut page = Page::new(PageId::new(id), String::new(), size);
        for (k, kind) in kinds.into_iter().enumerate() {
            let node = NodeId::new(id * 100 + k as u64);
            let base = ElementBase::new(node, Placement::new(0.0, 0.0, 10.0, 10.0));
            page.roots.push(node);
            page.nodes.insert(
                node,
                Arc::new(Node {
                    base,
                    kind,
                    children: Vec::new(),
                }),
            );
        }
        page
    }

    #[test]
    fn s172_05_what_both_pages_have_is_paired_once() {
        let square = || NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect));
        let a = page(
            1,
            vec![text("Hola", 40.0), square(), text("Solo aquí", 20.0)],
        );
        let b = page(2, vec![square(), text("Hola", 80.0), text("Hola", 40.0)]);
        let id = NodeId::new;
        // The text just the same goes before the larger one.
        assert_eq!(matches(&a, &b), [(id(100), id(202)), (id(101), id(200))]);
        assert!(matches(&a, &page(3, vec![text("Otro", 40.0)])).is_empty());
        // A shape of another colour is another one.
        let mut red = ShapeNode::new(ShapeGeometry::Rect);
        red.fill = Some(Color::Srgb(Rgba::new(1.0, 0.0, 0.0, 1.0)));
        let red = page(6, vec![NodeKind::Shape(red)]);
        assert!(matches(&red, &page(7, vec![square()])).is_empty());
        let many = |id| page(id, (0..20).map(|_| square()).collect());
        assert_eq!(matches(&many(4), &many(5)).len(), MOST);
    }

    #[test]
    fn s172_05_a_piece_is_cut_to_what_it_shows() {
        let mut image = ColorImage::filled([10, 5], Color32::TRANSPARENT);
        assert!(trimmed(&image).is_none());
        image.pixels[2 * 10 + 3] = Color32::RED;
        image.pixels[3 * 10 + 5] = Color32::RED;
        let (cut, share) = trimmed(&image).expect("a piece");
        assert_eq!(cut.size, [3, 2]);
        assert_eq!(
            placed(share, Rect::from_min_size(Pos2::ZERO, Vec2::new(10.0, 5.0))).min,
            Pos2::new(3.0, 2.0)
        );
    }
}
