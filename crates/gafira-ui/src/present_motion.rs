//! The images that move while a page is presented (spec 173): the page is
//! taken apart into what stays still, drawn once, and the elements that
//! move, drawn as time goes by between those pictures.

use std::sync::{Arc, mpsc};

use egui::{Color32, ColorImage, Rect, TextureHandle};
use gafira_doc::{Document, NodeId, PageId};
use gafira_engine::ExportDesk;

use crate::motions::{MOVERS, Motions, Surface, movers_in, moving};
use crate::page_match::{Piece, part_of, placed, trimmed};
use crate::transitions::WHOLE;

/// One of the layers of a page, from the back to the front.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Layer {
    /// These roots, drawn together once; the background goes with the first.
    Still(Vec<NodeId>),
    Moving(NodeId),
}

/// The layers of `page`; `None` when nothing in it moves, or when it cannot
/// be taken apart: an element that shows what is under it needs it whole.
fn layers(document: &Document, page: PageId) -> Option<Vec<Layer>> {
    let on = document.page(page)?;
    let mut out = vec![Layer::Still(Vec::new())];
    let mut count = 0;
    for root in &on.roots {
        let inside = movers_in(document, (page, *root));
        let under = crate::diagrams::below(on, *root)
            .iter()
            .filter_map(|id| on.node(*id))
            .any(crate::finished::sees_under);
        if under && (out.len() > 1 || !inside.is_empty()) {
            return None;
        }
        count += inside.len();
        if !inside.is_empty() {
            out.push(Layer::Moving(*root));
            continue;
        }
        match out.last_mut() {
            Some(Layer::Still(roots)) => roots.push(*root),
            _ => out.push(Layer::Still(vec![*root])),
        }
    }
    (count > 0 && count <= MOVERS).then_some(out)
}

enum Part<T> {
    Still(Option<Piece<T>>),
    Moving(NodeId),
}

enum State {
    Drawing(mpsc::Receiver<Option<Vec<Part<ColorImage>>>>),
    Ready(Vec<Part<TextureHandle>>),
    /// Nothing moves, or it could not be drawn: the page as it is.
    Nothing,
}

/// The page on the screen, moving.
pub(crate) struct Stage {
    pub(crate) of: (PageId, u32, u32),
    state: State,
    /// All its pictures are there: its time runs.
    started: bool,
}

impl Stage {
    pub(crate) fn new(
        ctx: &egui::Context,
        desk: &Arc<ExportDesk>,
        (page, w, h): (PageId, u32, u32),
    ) -> Self {
        let mut stage = Self {
            of: (page, w, h),
            state: State::Nothing,
            started: false,
        };
        let Some(layers) = layers(desk.document(), page) else {
            return stage;
        };
        let (tx, rx) = mpsc::channel();
        let (desk, ctx) = (Arc::clone(desk), ctx.clone());
        let work = move || {
            let parts = layers.iter().enumerate().map(|(i, layer)| match layer {
                Layer::Moving(root) => Some(Part::Moving(*root)),
                Layer::Still(roots) => {
                    let keep = |id| roots.contains(&id);
                    let image = part_of(&desk, page, &keep, i > 0, (w, h))?;
                    Some(Part::Still(trimmed(&image)))
                }
            });
            let _ = tx.send(parts.collect());
            ctx.request_repaint();
        };
        let thread = std::thread::Builder::new().name("present-motion".to_owned());
        if thread.spawn(work).is_ok() {
            stage.state = State::Drawing(rx);
        }
        stage
    }

    /// Draws the page at `slide` as it is at `now`, on `painter`; whether it
    /// did. Until then the page at rest stays.
    pub(crate) fn paint(
        &mut self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        (motions, document): (&mut Motions, &Arc<Document>),
        (slide, tint): (Rect, Color32),
        now: f64,
    ) -> bool {
        if let State::Drawing(rx) = &self.state {
            let drawn = match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => return false,
                Ok(drawn) => drawn,
                Err(mpsc::TryRecvError::Disconnected) => None,
            };
            let load = |image| ctx.load_texture("present.part", image, Default::default());
            self.state = drawn.map_or(State::Nothing, |parts| {
                let loaded = parts.into_iter().map(|part| match part {
                    Part::Still(piece) => Part::Still(piece.map(|(image, at)| (load(image), at))),
                    Part::Moving(root) => Part::Moving(root),
                });
                State::Ready(loaded.collect())
            });
        }
        let State::Ready(parts) = &self.state else {
            return false;
        };
        let page = self.of.0;
        let Some(on) = document.page(page) else {
            return false;
        };
        let Ok(size) = on.size.to_px(document.dpi()) else {
            return false;
        };
        let clip = painter.with_clip_rect(slide);
        // Nobody sees this one: it only asks for the first pictures.
        let unseen = painter.with_clip_rect(Rect::NOTHING);
        let surface = |painter| Surface {
            ctx,
            painter,
            document,
            page: slide,
            // A page is not wide past what a f32 holds.
            zoom: slide.width() / size.width() as f32,
            tint,
            fade: 1.0,
        };
        let start = |id: NodeId| {
            let (_, motion) = moving(on.node(id)?)?;
            Some(motion.instant(0))
        };
        if !self.started {
            let mut all = true;
            for part in parts {
                if let Part::Moving(root) = part {
                    all &= motions.paint(&surface(&unseen), (page, *root), (now, false), &start);
                }
            }
            if !all {
                return false;
            }
            self.started = true;
            motions.rewind();
        }
        for part in parts {
            match part {
                Part::Still(Some((texture, at))) => {
                    clip.image(texture.id(), placed(*at, slide), WHOLE, tint);
                }
                Part::Still(None) => {}
                Part::Moving(root) => {
                    motions.paint(&surface(&clip), (page, *root), (now, false), &|_| None);
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use gafira_doc::{
        AssetEntry, AssetRef, AssetStorage, BlendMode, ContentHash, Dpi, ElementBase, ImageNode,
        Motion, Node, NodeKind, Page, PageSize, Placement, ShapeGeometry, ShapeNode,
    };
    use gafira_geom::{Length, Unit};

    use super::*;

    const PAGE: PageId = PageId::new(1);

    fn document(kinds: Vec<(NodeKind, BlendMode)>) -> Document {
        let side = Length::new(100.0, Unit::Px);
        let size = PageSize {
            width: side,
            height: side,
        };
        let mut page = Page::new(PAGE, String::new(), size);
        for (i, (kind, blend)) in kinds.into_iter().enumerate() {
            let id = NodeId::new(i as u64 + 2);
            let mut base = ElementBase::new(id, Placement::new(0.0, 0.0, 10.0, 10.0));
            base.blend = blend;
            let children = Vec::new();
            page.roots.push(id);
            let node = Node {
                base,
                kind,
                children,
            };
            page.nodes.insert(id, Arc::new(node));
        }
        let entry = AssetEntry {
            name: String::new(),
            storage: AssetStorage::Embedded,
        };
        let asset = |byte| (AssetRef::new(ContentHash([byte; 32])), entry.clone());
        let assets = [asset(1), asset(2)].into_iter().collect();
        let pages = vec![Arc::new(page)];
        Document::from_parts_with_assets(100, Dpi::new(96), pages, assets).expect("a document")
    }

    fn shape() -> NodeKind {
        NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect))
    }

    fn orbit() -> NodeKind {
        let asset = AssetRef::new(ContentHash([1; 32]));
        let motion = Motion::new(AssetRef::new(ContentHash([2; 32])), 1000, None);
        NodeKind::Image(ImageNode::new(asset).moving(asset, Some(motion)))
    }

    // §4: what is still between two that move is drawn once, in its place.
    #[test]
    fn s173_a_page_is_taken_apart_in_order() {
        let normal = BlendMode::Normal;
        let on = document(vec![
            (shape(), normal),
            (shape(), normal),
            (orbit(), normal),
            (shape(), normal),
            (orbit(), normal),
        ]);
        let id = NodeId::new;
        let want = vec![
            Layer::Still(vec![id(2), id(3)]),
            Layer::Moving(id(4)),
            Layer::Still(vec![id(5)]),
            Layer::Moving(id(6)),
        ];
        assert_eq!(layers(&on, PAGE), Some(want));
        assert_eq!(layers(&document(vec![(shape(), normal)]), PAGE), None);
        // One that mixes with what is under it needs the page whole.
        let mixed = vec![(orbit(), normal), (shape(), BlendMode::Multiply)];
        assert_eq!(layers(&document(mixed), PAGE), None);
        let under = vec![(shape(), BlendMode::Multiply), (orbit(), normal)];
        assert!(layers(&document(under), PAGE).is_some());
    }
}
