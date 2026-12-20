//! «Copiar como imagen»: the selection drawn as a picture for the system
//! clipboard, so it pastes as an image in other applications (a document,
//! a chat).

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use gafira_doc::{Document, NodeId, PageId};
use gafira_engine::Gafira;

/// How many times its size on the page the picture is drawn: sharp on a
/// high-density screen; the engine keeps the long side at most 4096 px.
const SHARPNESS: f64 = 2.0;

/// `nodes` of `page` alone on a page of their size, without the page
/// background; `None` when they have no area.
pub(crate) fn selection_document(
    document: &Document,
    page: PageId,
    nodes: &[NodeId],
) -> Option<Document> {
    let mut source = document.page(page)?.clone();
    // A locked page is still copied: the copy changes nothing.
    source.locked = false;
    let fitted = crate::design_fit::fit_to_nodes(&source, document.dpi(), nodes, 0.0)?;
    let alone = Document::from_parts_with_assets(
        document.next_id(),
        document.dpi(),
        vec![Arc::new(fitted)],
        document.assets().clone(),
    )
    .ok()?;
    crate::poster::selection_only(&alone, page, nodes)
}

/// The picture of `nodes` of `page`, with its transparency.
pub(crate) fn render(
    engine: &Gafira,
    document: &Document,
    page: PageId,
    nodes: &[NodeId],
) -> Option<Picture> {
    let alone = selection_document(document, page, nodes)?;
    let target = alone.pages().first()?;
    let px = target.size.to_px(alone.dpi()).ok()?;
    let side = |v: f64| (v * SHARPNESS).round().clamp(1.0, f64::from(u32::MAX)) as u32;
    let fit = (side(px.width()), side(px.height()));
    match engine
        .export()
        .picture_document(&alone, target.id, true, fit)
    {
        Ok(p) => Some(Picture {
            width: p.width as usize,
            height: p.height as usize,
            rgba: p.rgba,
        }),
        Err(error) => {
            eprintln!("copy as image: {error}");
            None
        }
    }
}

/// Unpremultiplied RGBA pixels.
pub(crate) struct Picture {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) rgba: Vec<u8>,
}

/// What tells a picture that came back from the clipboard: its size and
/// pixels.
pub(crate) fn mark(width: usize, height: usize, rgba: &[u8]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (width, height).hash(&mut hasher);
    rgba.hash(&mut hasher);
    hasher.finish()
}

/// Put `picture` on the system clipboard through `clipboard`, made the
/// first time and kept: on Linux the picture is served while it lives.
/// Its mark when it went.
pub(crate) fn put(clipboard: &mut Option<arboard::Clipboard>, picture: Picture) -> Option<u64> {
    if clipboard.is_none() {
        *clipboard = arboard::Clipboard::new()
            .map_err(|error| eprintln!("copy as image: {error}"))
            .ok();
    }
    let clipboard = clipboard.as_mut()?;
    let mark = mark(picture.width, picture.height, &picture.rgba);
    let data = arboard::ImageData {
        width: picture.width,
        height: picture.height,
        bytes: picture.rgba.into(),
    };
    match clipboard.set_image(data) {
        Ok(()) => Some(mark),
        Err(error) => {
            eprintln!("copy as image: {error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_doc::{
        ElementBase, Node, NodeKind, Page, PageSize, Placement, ShapeGeometry, ShapeNode,
    };
    use gafira_geom::{Length, Unit};

    fn page_of(nodes: &[(u64, Placement)]) -> Document {
        let px = |v| Length::new(v, Unit::Px);
        let mut page = Page::new(
            PageId::new(1),
            String::new(),
            PageSize {
                width: px(1000.0),
                height: px(800.0),
            },
        );
        for (id, at) in nodes {
            let id = NodeId::new(*id);
            page.nodes.insert(
                id,
                Arc::new(Node::new(
                    ElementBase::new(id, *at),
                    NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect)),
                )),
            );
            page.roots.push(id);
        }
        page.locked = true;
        Document::from_parts(10, gafira_doc::Dpi::new(96), vec![Arc::new(page)]).expect("doc")
    }

    // The picture holds the chosen elements alone, on a page of their box,
    // even on a locked page.
    #[test]
    fn the_selection_alone_on_a_page_of_its_size() {
        let doc = page_of(&[
            (2, Placement::new(100.0, 100.0, 200.0, 100.0)),
            (3, Placement::new(400.0, 300.0, 100.0, 100.0)),
            (4, Placement::new(700.0, 700.0, 50.0, 50.0)),
        ]);
        let alone = selection_document(&doc, PageId::new(1), &[NodeId::new(2), NodeId::new(3)])
            .expect("alone");
        let page = &alone.pages()[0];
        let px = page.size.to_px(alone.dpi()).expect("px");
        assert_eq!((px.width(), px.height()), (400.0, 300.0));
        assert_eq!(page.roots, vec![NodeId::new(2), NodeId::new(3)]);
        assert!(page.node(NodeId::new(4)).is_none());
        assert!(page.background.is_none());
    }

    #[test]
    fn the_mark_tells_pictures_apart() {
        assert_eq!(mark(1, 1, &[1, 2, 3, 4]), mark(1, 1, &[1, 2, 3, 4]));
        assert_ne!(mark(1, 1, &[1, 2, 3, 4]), mark(1, 1, &[1, 2, 3, 5]));
    }
}
