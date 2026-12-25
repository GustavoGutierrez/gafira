//! The images that move in the editor (spec 173): bringing them in, playing
//! them on the canvas, their controls in Propiedades and the questions that
//! come with them.
//!
//! A file is looked into off the interface thread. Until it is known to be
//! whole nothing enters the design: a card holds its place on the page.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use gafira_doc::{AssetEntry, AssetRef, AssetStorage, ImageNode, Motion, NodeKind, Plays};
use gafira_io_motion::{Blocker, Format, MotionError};

use super::*;
use crate::motions::{Arrival, Motions, Surface, Tools, moving};
use crate::vision::{Ask, Target};

/// Where a picture goes.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Spot {
    page: PageId,
    /// Its middle, in px of the page; the middle of the page without it.
    point: Option<(f64, f64)>,
    /// The frames it becomes the photo of.
    frames: Vec<NodeId>,
}

/// What a file turned out to be.
#[derive(Debug)]
enum Found {
    Moving(Box<Arrival>),
    /// A still image after all: its bytes and its size.
    Still(Vec<u8>, (u32, u32)),
    Refused(MotionError),
}

/// A file being looked into.
struct Coming {
    path: PathBuf,
    at: Option<Pos2>,
    spot: Spot,
    answer: Receiver<Found>,
}

/// A file that did not come in.
struct Refused {
    path: PathBuf,
    at: Option<Pos2>,
    why: &'static str,
    /// It can still come in without moving.
    still: bool,
}

/// What is being worked out for an element.
enum Then {
    /// The element plays it so.
    Set,
    /// A still copy next to it, and what was asked of it.
    Copy(Option<Box<Ask>>),
}

/// What the controls ask.
#[derive(Clone, Debug)]
pub(super) enum MotionAsk {
    Set(Target, Motion),
    /// A still copy of what it shows at this instant.
    Copy(Target, u64),
}

/// A change under the hand: how the element would play, and the instant to
/// show meanwhile.
#[derive(Clone, Debug)]
struct Draft {
    node: NodeId,
    motion: Motion,
    shown: Option<u64>,
}

/// What the editor keeps of the images that move.
#[derive(Default)]
pub(super) struct MotionState {
    motions: std::cell::RefCell<Motions>,
    cards: std::cell::RefCell<crate::motions::Cards>,
    draft: std::cell::RefCell<Option<Draft>>,
    coming: Vec<Coming>,
    refused: Vec<Refused>,
    /// The ones to bring in without moving.
    as_still: Vec<Refused>,
    /// A tool that works on a still image, asked for one that moves.
    wish: Option<Box<Ask>>,
    working: Option<(Target, Then, Receiver<Option<ImageNode>>)>,
    /// The design being drawn, and when.
    document: Option<Arc<Document>>,
    now: f64,
}

/// The extension of `path`, in small letters.
fn extension(path: &Path) -> String {
    let ext = path.extension().and_then(|e| e.to_str());
    ext.unwrap_or_default().to_ascii_lowercase()
}

/// Whether `path` has to be looked into before it comes in: one of the files
/// that move, or an image or a drawing that says it does.
pub(super) fn may_move(path: &Path) -> bool {
    let ext = extension(path);
    if gafira_io_motion::EXTENSIONS.contains(&ext.as_str()) {
        return true;
    }
    if !matches!(ext.as_str(), "png" | "webp" | "svg") {
        return false;
    }
    let Ok(bytes) = crate::motions::file_bytes(path) else {
        return false;
    };
    match gafira_io_motion::moves(&bytes) {
        Ok(moves) => moves,
        // A drawing that is wrong in another way is told so as before.
        Err(error) if ext == "svg" => matches!(error, MotionError::Unsupported(_)),
        Err(error) => error != MotionError::Unknown,
    }
}

/// Whether `file` can be one of those that move: its card asks.
pub(super) fn has_card(file: &Path) -> bool {
    let ext = extension(file);
    matches!(ext.as_str(), "png" | "webp" | "svg")
        || gafira_io_motion::EXTENSIONS.contains(&ext.as_str())
}

fn name_of(path: &Path) -> String {
    let name = path.file_name().and_then(|n| n.to_str());
    name.unwrap_or_default().to_owned()
}

/// Looks into the file at `path`, off the interface thread.
fn look(path: &Path) -> Found {
    let bytes = match crate::motions::file_bytes(path) {
        Ok(bytes) => bytes,
        Err(error) => return Found::Refused(error),
    };
    match Arrival::of(name_of(path), Arc::clone(&bytes)) {
        Ok(arrival) => Found::Moving(Box::new(arrival)),
        Err(MotionError::Unknown) => still(&bytes).unwrap_or(Found::Refused(MotionError::Unknown)),
        Err(error) => Found::Refused(error),
    }
}

/// `bytes` as an image that does not move.
fn still(bytes: &Arc<[u8]>) -> Option<Found> {
    if let Ok(picture) = gafira_io_motion::still_gif(bytes) {
        let size = (picture.width, picture.height);
        return Some(Found::Still(crate::motions::png(picture)?, size));
    }
    let reader = image::ImageReader::new(std::io::Cursor::new(&bytes[..]));
    let size = reader.with_guessed_format().ok()?.into_dimensions().ok()?;
    Some(Found::Still(bytes.to_vec(), size))
}

/// What the person reads of `error`.
fn why(error: &MotionError) -> &'static str {
    match error {
        MotionError::TooLarge => "motion.too_large",
        MotionError::Unknown => "motion.unknown",
        MotionError::Corrupt(_) => "motion.corrupt",
        MotionError::Unsupported(what) => match what {
            Blocker::Text => "motion.no_text",
            Blocker::Effects => "motion.no_effects",
            Blocker::Expressions => "motion.no_expressions",
            Blocker::ThreeD => "motion.no_3d",
            Blocker::External => "motion.no_external",
            Blocker::Shape => "motion.no_shape",
            Blocker::Active => "motion.no_active",
            Blocker::Timing => "motion.no_timing",
        },
    }
}

/// Whether the tool of `ask` needs an image that does not move.
fn needs_still(ask: &Ask) -> bool {
    match ask {
        Ask::Work(target, _)
        | Ask::Erase(target)
        | Ask::Fill(target, _)
        | Ask::Detect(target, _) => target.image.motion.is_some(),
        _ => false,
    }
}

/// `ask`, of the image of `target`.
fn on_target(ask: Ask, target: Target) -> Ask {
    match ask {
        Ask::Work(_, work) => Ask::Work(target, work),
        Ask::Erase(_) => Ask::Erase(target),
        // What was marked is of another picture: the tool opens again.
        Ask::Fill(..) => Ask::Erase(target),
        Ask::Detect(_, style) => Ask::Detect(target, style),
        other => other,
    }
}

/// `us` as seconds, for a label.
fn seconds(texts: &Texts, us: u64) -> String {
    // Below a day: the cast is exact.
    let value = format!("{:.2}", us as f64 / 1e6);
    texts.t(&gafira_doc::msg!("motion.seconds", value = Text(value)))
}

/// The name of a picture taken from the file called `name`: a PNG, whatever
/// the file is.
fn still_name(name: &str) -> String {
    let stem = Path::new(name).file_stem().and_then(|stem| stem.to_str());
    format!("{}.png", stem.unwrap_or("image"))
}

fn insert_asset(asset: AssetRef, name: &str) -> Box<dyn Command> {
    let entry = AssetEntry {
        name: name.to_owned(),
        storage: AssetStorage::Embedded,
    };
    Box::new(gafira_edit::InsertAsset::new(asset, entry))
}

impl Editor {
    /// Where a picture dropped at `at` (screen) goes: with `into_frame`, in
    /// the frame there; without `at`, in the middle of the current page.
    pub(super) fn spot(
        &self,
        document: &Document,
        at: Option<Pos2>,
        into_frame: bool,
    ) -> Option<Spot> {
        let dropped = at.and_then(|at| {
            let (page, point) = canvas::drop_point(&self.page_rects, self.zoom, at)?;
            Some((page, point, at))
        });
        let Some((page, point, screen)) = dropped else {
            return Some(Spot {
                page: self.current_page(document)?.id,
                point: None,
                frames: Vec::new(),
            });
        };
        // Only the frames are hit, as when an image is dragged: one under
        // the picture of a picture frame takes the photo too.
        let frame = || {
            let frames: Vec<Shape> = canvas::shapes(document.page(page)?)
                .into_iter()
                .filter(|s| s.frame.is_some())
                .collect();
            let (_, rect) = self.page_rects.iter().find(|(id, _)| *id == page)?;
            canvas::hit(&frames, *rect, self.zoom, screen)
        };
        Some(Spot {
            page,
            point: Some(point),
            frames: into_frame.then(frame).flatten().into_iter().collect(),
        })
    }

    /// Places `image`, `natural` px large, at `spot`, with what it needs, in
    /// one undo step; selected.
    pub(super) fn place_at(
        &mut self,
        engine: &mut Gafira,
        spot: &Spot,
        (image, natural): (ImageNode, (u32, u32)),
        mut commands: Vec<Box<dyn Command>>,
    ) {
        let Some(document) = engine.edit().document() else {
            return;
        };
        let Some(on) = document.page(spot.page) else {
            return;
        };
        let content = gafira_doc::FrameContent {
            asset: image.asset,
            natural,
        };
        let mut into = Vec::new();
        for node in &spot.frames {
            if let Some(held) = frame_of(&document, spot.page, *node) {
                let mut frame = held.holding(Some(content));
                frame.photo_motion.clone_from(&image.motion);
                into.push(*node);
                let property = photo_property(&frame);
                commands.push(Box::new(SetProperty::new(
                    spot.page,
                    vec![*node],
                    property,
                    None,
                )));
            }
        }
        let select = if into.is_empty() {
            let Ok(size) = on.size.to_px(document.dpi()) else {
                return;
            };
            let px = Vec2::new(size.width() as f32, size.height() as f32);
            let mut spec = canvas::new_image(px, natural, image.asset);
            spec.kind = NodeKind::Image(image);
            if let Some((x, y)) = spot.point {
                spec.placement.x = x - spec.placement.w / 2.0;
                spec.placement.y = y - spec.placement.h / 2.0;
            }
            commands.push(Box::new(InsertNodes::new(
                spot.page,
                None,
                on.roots.len(),
                vec![spec],
            )));
            NodeId::new(document.next_id())
        } else {
            into[0]
        };
        let command: Box<dyn Command> = if commands.len() == 1 {
            commands.remove(0)
        } else {
            Box::new(Transaction::new(MessageKey("edit.insert_nodes"), commands))
        };
        match engine.edit().execute(command) {
            Ok(_) => {
                self.selected = Selection::one(spot.page, select);
                self.active = Some(spot.page);
            }
            Err(error) => eprintln!("import image: {error}"),
        }
    }

    /// Looks into `files`, one after the other on a thread of their own; each
    /// comes in, or not, by itself.
    pub(super) fn bring_moving(
        &mut self,
        engine: &mut Gafira,
        files: Vec<(PathBuf, Option<Pos2>)>,
    ) {
        let Some(document) = engine.edit().document() else {
            return;
        };
        let spots = files.into_iter().filter_map(|(path, at)| {
            let into_frame = at.is_some();
            Some((path, at, self.spot(&document, at, into_frame)?))
        });
        let mut spots: Vec<_> = spots.collect();
        // Several with no place of their own go in rows, not one on another.
        let several = spots.len() > 1;
        for (i, (_, _, spot)) in spots.iter_mut().enumerate() {
            let size = document
                .page(spot.page)
                .and_then(|page| page.size.to_px(document.dpi()).ok());
            if let (true, None, Some(size)) = (several, spot.point, size) {
                let share = |k: usize| (k as f64 + 0.5) / 4.0;
                let row = share(i / 4 % 4);
                spot.point = Some((size.width() * share(i % 4), size.height() * row));
            }
        }
        self.look_into(spots);
    }

    /// The file at `path` as the photo of the frames `nodes` of `page`.
    pub(super) fn bring_photo(&mut self, page: PageId, nodes: &[NodeId], path: PathBuf) {
        let spot = Spot {
            page,
            point: None,
            frames: nodes.to_vec(),
        };
        self.look_into(vec![(path, None, spot)]);
    }

    fn look_into(&mut self, files: Vec<(PathBuf, Option<Pos2>, Spot)>) {
        let mut todo = Vec::new();
        for (path, at, spot) in files {
            let (tx, answer) = channel();
            todo.push((path.clone(), tx));
            self.motion.coming.push(Coming {
                path,
                at,
                spot,
                answer,
            });
        }
        let work = move || {
            for (path, tx) in todo {
                // Nobody waits for one that was taken back.
                let _ = tx.send(look(&path));
            }
        };
        let thread = std::thread::Builder::new().name("gafira-motion-import".to_owned());
        if let Err(error) = thread.spawn(work) {
            eprintln!("import: {error}");
        }
    }

    /// Takes back the last file still being looked into; whether there was
    /// one.
    pub(super) fn cancel_coming(&mut self) -> bool {
        self.motion.coming.pop().is_some()
    }

    /// Once a frame: what the threads made, and the files that arrived.
    pub(super) fn motion_turn(&mut self, ctx: &egui::Context, engine: &mut Gafira) {
        self.motion.now = ctx.input(|i| i.time);
        let motions = self.motion.motions.get_mut();
        motions.ready(ctx, || tools(engine));
        motions.pump(ctx);
        let mut done = Vec::new();
        let mut i = 0;
        while i < self.motion.coming.len() {
            let found = match self.motion.coming[i].answer.try_recv() {
                Ok(found) => found,
                Err(TryRecvError::Empty) => {
                    i += 1;
                    continue;
                }
                Err(TryRecvError::Disconnected) => {
                    Found::Refused(MotionError::Corrupt("the reader stopped".to_owned()))
                }
            };
            done.push((self.motion.coming.remove(i), found));
        }
        for (coming, found) in done {
            self.arrived(engine, coming, found);
        }
        if !self.motion.coming.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }
        self.worked(ctx, engine);
        for file in std::mem::take(&mut self.motion.as_still) {
            self.pending_svg = Some((vec![file.path], file.at));
            self.place_svgs(engine, true);
        }
    }

    /// The design drawn in this frame.
    pub(super) fn motion_draws(&mut self, document: Option<&Arc<Document>>) {
        self.motion.document = document.cloned();
    }

    fn arrived(&mut self, engine: &mut Gafira, coming: Coming, found: Found) {
        let Coming { path, at, spot, .. } = coming;
        let store = Arc::clone(&engine.ports().store);
        let keep = |bytes: &[u8]| {
            let kept = store.put(&mut std::io::Cursor::new(bytes));
            kept.map(AssetRef::new)
                .inspect_err(|error| eprintln!("import: {error}"))
                .ok()
        };
        match found {
            Found::Moving(arrival) => {
                let kept = keep(&arrival.bytes).zip(keep(&arrival.poster));
                let Some((source, poster)) = kept else { return };
                self.remember(&path, false);
                self.library_follow(true);
                let image = ImageNode::new(poster).moving(poster, Some(arrival.motion(source)));
                let commands = vec![
                    insert_asset(source, &arrival.name),
                    insert_asset(poster, &still_name(&arrival.name)),
                ];
                self.place_at(engine, &spot, (image, arrival.natural), commands);
            }
            Found::Still(bytes, natural) => {
                let Some(asset) = keep(&bytes) else { return };
                self.remember(&path, false);
                self.library_follow(false);
                let commands = vec![insert_asset(asset, &name_of(&path))];
                self.place_at(engine, &spot, (ImageNode::new(asset), natural), commands);
            }
            Found::Refused(error) => {
                eprintln!("import: {error}");
                let unsupported = matches!(error, MotionError::Unsupported(_));
                self.motion.refused.push(Refused {
                    still: unsupported && extension(&path) == "svg",
                    why: why(&error),
                    path,
                    at,
                });
            }
        }
    }

    /// The change or the copy being worked out, once it is.
    fn worked(&mut self, ctx: &egui::Context, engine: &mut Gafira) {
        let Some((target, then, answer)) = self.motion.working.take() else {
            return;
        };
        let made = match answer.try_recv() {
            Err(TryRecvError::Empty) => {
                self.motion.working = Some((target, then, answer));
                ctx.request_repaint_after(std::time::Duration::from_millis(30));
                return;
            }
            Ok(made) => made,
            Err(TryRecvError::Disconnected) => None,
        };
        self.motion.draft.replace(None);
        let Some(made) = made else {
            eprintln!("animation: its file could not be read");
            return;
        };
        let now = engine
            .edit()
            .document()
            .and_then(|d| photo_of(&d, target.page, target.node));
        match then {
            // Only if it still is what it was made from.
            Then::Set if now.as_ref() == Some(&target.image) => {
                set_image(engine, &target, made);
            }
            Then::Set => {}
            Then::Copy(ask) => {
                let copied = self.insert_still(engine, &target, &made);
                if let (Some(node), Some(ask)) = (copied, ask) {
                    let page = target.page;
                    let image = made;
                    let asked = Asked {
                        vision: Some(on_target(*ask, Target { page, node, image })),
                        ..Asked::default()
                    };
                    self.images(engine, &asked);
                }
            }
        }
    }

    /// Puts a copy of the element of `target` showing `image` over it, a
    /// little apart; selected.
    fn insert_still(
        &mut self,
        engine: &mut Gafira,
        target: &Target,
        image: &ImageNode,
    ) -> Option<NodeId> {
        let document = engine.edit().document()?;
        let on = document.page(target.page)?;
        let spec = group::copies(on, &[target.node]).pop()?;
        let step = clipboard::COPY_OFFSET;
        let mut spec = group::translated(&spec, step, step);
        spec.kind = match spec.kind {
            NodeKind::Frame(frame) => NodeKind::Frame(frame.with_photo(image)),
            _ => NodeKind::Image(image.clone()),
        };
        let parent = *group::parents(on).get(&target.node)?;
        let beside = match parent {
            Some(parent) => &on.node(parent)?.children,
            None => &on.roots,
        };
        let index = beside.iter().position(|id| *id == target.node)? + 1;
        let mut commands: Vec<Box<dyn Command>> = Vec::new();
        if document.asset(&image.asset).is_none() {
            let name = document.asset(&target.image.asset);
            let name = name.map(|entry| entry.name.clone()).unwrap_or_default();
            commands.push(insert_asset(image.asset, &still_name(&name)));
        }
        let made = NodeId::new(document.next_id());
        let insert = InsertNodes::new(target.page, parent, index, vec![spec]);
        commands.push(Box::new(insert));
        let step = Transaction::new(MessageKey("edit.insert_nodes"), commands);
        if let Err(error) = engine.edit().execute(Box::new(step)) {
            eprintln!("still copy: {error}");
            return None;
        }
        self.selected = Selection::one(target.page, made);
        Some(made)
    }

    /// Works `made` out on a thread of its own.
    fn work_out(
        &mut self,
        (target, then): (Target, Then),
        made: impl FnOnce() -> Option<ImageNode> + Send + 'static,
    ) {
        let (tx, answer) = channel();
        let work = move || {
            let _ = tx.send(made());
        };
        let thread = std::thread::Builder::new().name("gafira-motion-edit".to_owned());
        match thread.spawn(work) {
            Ok(_) => self.motion.working = Some((target, then, answer)),
            Err(error) => eprintln!("animation: {error}"),
        }
    }

    /// Does what the controls ask.
    pub(super) fn motion_act(&mut self, engine: &mut Gafira, ask: &MotionAsk) {
        if self.motion.working.is_some() {
            return;
        }
        let store = Arc::clone(&engine.ports().store);
        match ask.clone() {
            MotionAsk::Set(target, motion) => {
                let image = target.image.clone();
                self.work_out((target, Then::Set), move || {
                    crate::motions::changed(&*store, &image, motion)
                });
            }
            MotionAsk::Copy(target, at) => {
                let image = target.image.clone();
                self.work_out((target, Then::Copy(None)), move || {
                    crate::motions::stopped(&*store, &image, at)
                });
            }
        }
    }

    /// Whether `ask` waits for the person to say what to do with an image
    /// that moves.
    pub(super) fn motion_first(&mut self, ask: Option<&Ask>) -> bool {
        let Some(ask) = ask.filter(|ask| needs_still(ask)) else {
            return false;
        };
        self.motion.wish = Some(Box::new(ask.clone()));
        true
    }

    /// The questions about images that move, over the window.
    pub(super) fn motion_dialogs(
        &mut self,
        ctx: &egui::Context,
        engine: &mut Gafira,
        (theme, texts): (&Theme, &Texts),
    ) {
        if let Some(ask) = self.motion.wish.take() {
            match still_dialog(ctx, theme, texts) {
                Some(true) => self.copy_for(engine, ask),
                Some(false) => {}
                None => self.motion.wish = Some(ask),
            }
        }
        if self.motion.refused.is_empty() {
            return;
        }
        match refused_dialog(ctx, theme, texts, &self.motion.refused) {
            Some(true) => {
                let refused = std::mem::take(&mut self.motion.refused);
                self.motion.as_still = refused.into_iter().filter(|file| file.still).collect();
                ctx.request_repaint();
            }
            Some(false) => self.motion.refused.clear(),
            None => {}
        }
    }

    /// A still copy of the image of `ask`, for `ask` to work on.
    fn copy_for(&mut self, engine: &mut Gafira, ask: Box<Ask>) {
        let (Ask::Work(target, _)
        | Ask::Erase(target)
        | Ask::Fill(target, _)
        | Ask::Detect(target, _)) = &*ask
        else {
            return;
        };
        if self.motion.working.is_some() {
            return;
        }
        let target = target.clone();
        let Some(motion) = target.image.motion.as_deref() else {
            return;
        };
        let motions = self.motion.motions.get_mut();
        let at = motions
            .left_at(target.node, self.motion.now)
            .unwrap_or_else(|| motion.resting());
        let store = Arc::clone(&engine.ports().store);
        let image = target.image.clone();
        self.work_out((target, Then::Copy(Some(ask))), move || {
            crate::motions::stopped(&*store, &image, at)
        });
    }

    /// Draws the element of `shape` as it moves; whether it did.
    pub(super) fn paint_moving(
        &self,
        (ctx, painter): (&egui::Context, &egui::Painter),
        (page, zoom): (Rect, f32),
        shape: &Shape,
    ) -> bool {
        let Some(document) = &self.motion.document else {
            return false;
        };
        let Some(node) = document.page(shape.page).and_then(|p| p.node(shape.node)) else {
            return false;
        };
        if moving(node).is_none() && !crate::finished::drawn(node) {
            return false;
        }
        // What works on its pixels shows the still picture.
        let id = shape.node;
        let busy = self.cropping.as_ref().is_some_and(|c| c.node == id)
            || self.looks.compare.is_some_and(|(node, _)| node == id)
            || self.editing.as_ref().is_some_and(|e| e.node == id)
            || self.studio.scanning(id).is_some();
        if busy {
            return false;
        }
        // Out of sight it asks for nothing (§5).
        let turn = rotation::to_screen(page, zoom, &shape.placement);
        let corners = rotation::corners(turn, &shape.placement);
        if !Rect::from_points(&corners)
            .expand(64.0)
            .intersects(painter.clip_rect())
        {
            return false;
        }
        let now = ctx.input(|i| i.time);
        // With less motion asked of the system they wait (RF-05).
        let still = ctx.style().animation_time <= 0.0;
        let draft = self.motion.draft.borrow();
        let shown = |node: NodeId| {
            let draft = draft.as_ref().filter(|draft| draft.node == node)?;
            draft.shown
        };
        let own = node.base.opacity.max(0.001);
        let surface = Surface {
            ctx,
            painter,
            document,
            page,
            zoom,
            tint: Color32::WHITE,
            // What its groups fade it by.
            fade: (shape.opacity / own).clamp(0.0, 1.0),
        };
        let slot = (shape.page, shape.node);
        let mut motions = self.motion.motions.borrow_mut();
        motions.paint(&surface, slot, (now, still), &shown)
    }

    /// The cards of the files being looked into, on `page` at `rect`.
    pub(super) fn paint_coming(
        &self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        (theme, texts): (&Theme, &Texts),
        (page, rect, zoom): (PageId, Rect, f32),
    ) {
        let still = ctx.style().animation_time <= 0.0;
        for coming in self.motion.coming.iter().filter(|c| c.spot.page == page) {
            let middle = coming.spot.point.map_or(rect.center(), |(x, y)| {
                rect.min + Vec2::new(x as f32, y as f32) * zoom
            });
            let card = Rect::from_center_size(middle, Vec2::new(220.0, 96.0));
            painter.rect(
                card,
                theme.radius_md(),
                theme.c("surface"),
                Stroke::new(1.0, theme.c("border")),
                egui::StrokeKind::Inside,
            );
            let time = if still { 0.0 } else { ctx.input(|i| i.time) };
            for i in 0..3 {
                let phase = (time * 5.0 - f64::from(i) * 0.7).sin() as f32;
                let at = card.center_top() + Vec2::new((i as f32 - 1.0) * 14.0, 30.0);
                let ink = theme.c("accent").gamma_multiply(0.6 + 0.4 * phase);
                painter.circle_filled(at, 4.0, ink);
            }
            let line = |text: String, font: &str, ink: &str, y: f32| {
                let mut job =
                    egui::text::LayoutJob::simple_singleline(text, theme.font(font), theme.c(ink));
                job.wrap = egui::text::TextWrapping::truncate_at_width(card.width() - 24.0);
                let galley = painter.layout_job(job);
                let at = card.center_top() + Vec2::new(-galley.size().x / 2.0, y);
                painter.galley(at, galley, theme.c(ink));
            };
            line(plain(texts, "motion.reading"), "ui-label", "text", 44.0);
            line(name_of(&coming.path), "caption", "text.secondary", 66.0);
        }
    }

    /// «Animación» in Propiedades (RF-03): playing it, where it is, its
    /// speed, its laps, the part that is played and what stops it.
    pub(super) fn motion_fields(
        &self,
        ui: &mut egui::Ui,
        (theme, texts): (&Theme, &Texts),
        target: &Target,
        asked: &mut Asked,
    ) {
        use crate::slider::Slider;
        use crate::widgets::IconButton;
        let Some(kept) = target.image.motion.as_deref() else {
            return;
        };
        let node = target.node;
        let now = ui.input(|i| i.time);
        let still = ui.style().animation_time <= 0.0;
        let mut motions = self.motion.motions.borrow_mut();
        let mut draft = self.motion.draft.borrow_mut();
        let mut motion = draft
            .as_ref()
            .filter(|draft| draft.node == node)
            .map_or_else(|| kept.clone(), |draft| draft.motion.clone());
        let before = motion.clone();
        let mut edge = None;
        widgets::section_heading(ui, theme, plain(texts, "motion.title"));
        let facts = motions.facts(kept).cloned();
        let at = motions.instant(node, kept, now, still);
        let frozen = kept.still.is_some();
        ui.add_enabled_ui(!frozen, |ui| {
            ui.horizontal(|ui| {
                let playing = motions.is_playing(node, now);
                let (icon, name) = if playing {
                    (Icon::Pause, "motion.pause")
                } else {
                    (Icon::Play, "motion.play")
                };
                if IconButton::new(icon, plain(texts, name))
                    .show(ui, theme)
                    .clicked()
                {
                    motions.play(node, !playing, now);
                }
                if IconButton::new(Icon::Restart, plain(texts, "motion.restart"))
                    .show(ui, theme)
                    .clicked()
                {
                    motions.restart(node, now);
                }
                let (start, end) = kept.segment();
                let length = seconds(texts, end - start);
                let gone = seconds(texts, at.saturating_sub(start));
                ui.label(
                    RichText::new(format!("{gone} / {length}"))
                        .font(theme.font("body-sm"))
                        .color(theme.c("text.secondary")),
                );
            });
            let (start, end) = kept.segment();
            // Below a day: the casts are exact.
            let mut place = at as f64;
            let name = plain(texts, "motion.position");
            let moved = Slider::new(name, &mut place, (start as f64, (end - 1) as f64))
                .compact()
                .show(ui, theme);
            if moved {
                let (back, on) = ui.input(|i| {
                    let key = |key| i.key_pressed(key);
                    (
                        key(Key::ArrowLeft) || key(Key::ArrowDown),
                        key(Key::ArrowRight) || key(Key::ArrowUp),
                    )
                });
                // The arrows go to the next change of the picture.
                let to = match &facts {
                    Some(facts) if back => facts.before(at),
                    Some(facts) if on => facts.next(at),
                    _ => place as u64,
                };
                motions.seek(node, to, now);
            }
        });
        ui.add_space(8.0);
        if let Some(facts) = facts.as_ref().filter(|f| f.info.animations.len() > 1) {
            ui.label(plain(texts, "motion.animation"));
            let current = motion.animation.clone().or(facts.info.animation.clone());
            let mut chosen = current.clone().unwrap_or_default();
            egui::ComboBox::from_id_salt("motion.animation")
                .width(ui.available_width())
                .selected_text(chosen.clone())
                .show_ui(ui, |ui| {
                    for name in &facts.info.animations {
                        ui.selectable_value(&mut chosen, name.clone(), name);
                    }
                });
            if Some(&chosen) != current.as_ref() {
                motion.animation = Some(chosen);
            }
            ui.add_space(8.0);
        }
        let mut speed = f64::from(motion.speed) / 1000.0;
        if Slider::new(plain(texts, "motion.speed"), &mut speed, (0.25, 4.0))
            .rest(1.0)
            .step(0.05, 2)
            .logarithmic()
            .suffix("×")
            .show(ui, theme)
        {
            // Within the limits of a motion: the cast is exact.
            motion.speed =
                ((speed * 1000.0).round() as u32).clamp(Motion::MIN_SPEED, Motion::MAX_SPEED);
        }
        ui.add_space(4.0);
        plays_field(ui, texts, &mut motion);
        ui.add_space(8.0);
        // The part that is played, in seconds, its end left out.
        let (start, end) = motion.segment();
        let whole = motion.cycle_us as f64 / 1e6;
        let least = 0.01_f64.min(whole);
        let (mut from, mut to) = (start as f64 / 1e6, end as f64 / 1e6);
        let unit = plain(texts, "motion.seconds_unit");
        let first = Slider::new(plain(texts, "motion.from"), &mut from, (0.0, whole))
            .step(0.01, 2)
            .suffix(unit.as_str())
            .show(ui, theme);
        let last = Slider::new(plain(texts, "motion.to"), &mut to, (0.0, whole))
            .rest(whole)
            .step(0.01, 2)
            .suffix(unit.as_str())
            .show(ui, theme);
        if first || last {
            if first {
                from = from.min(to - least).max(0.0);
            } else {
                to = to.max(from + least).min(whole);
            }
            let us = |v: f64| (v * 1e6).round() as u64;
            let end = us(to).min(motion.cycle_us);
            let start = us(from).min(end - 1);
            motion.trim = (start > 0 || end < motion.cycle_us).then_some((start, end));
            edge = Some(if first { start } else { end - 1 });
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let mut on = motion.still.is_some();
            if widgets::toggle(ui, theme, &mut on).clicked() {
                motion.still = on.then_some(at);
            }
            ui.label(plain(texts, "motion.freeze"));
        });
        ui.add_space(8.0);
        let wide = Vec2::new(ui.available_width(), 36.0);
        let copy = egui::Button::new(plain(texts, "motion.still_copy"));
        if ui.add_sized(wide, copy).clicked() {
            asked.motion = Some(MotionAsk::Copy(target.clone(), at));
        }
        ui.add_space(16.0);
        if motion != before {
            let shown = edge;
            *draft = Some(Draft {
                node,
                motion: motion.clone(),
                shown,
            });
        }
        // One step for the whole of a drag: once the hand rests.
        let rests = !ui.input(|i| i.pointer.any_down());
        if rests
            && self.motion.working.is_none()
            && asked.motion.is_none()
            && let Some(ready) = draft.as_ref().filter(|draft| draft.node == node)
        {
            if ready.motion == *kept {
                *draft = None;
            } else {
                asked.motion = Some(MotionAsk::Set(target.clone(), ready.motion.clone()));
            }
        }
    }

    /// The menu item that stops, or starts again, all that moves (RF-05).
    pub(super) fn motion_hold_key(&self) -> &'static str {
        if self.motion.motions.borrow().is_held() {
            "view.play_motion"
        } else {
            "view.pause_motion"
        }
    }

    pub(super) fn motion_hold(&self, now: f64) {
        let mut motions = self.motion.motions.borrow_mut();
        let held = motions.is_held();
        motions.hold(!held, now);
    }

    /// Whether anything in `document` moves.
    pub(super) fn has_motion(document: &Document) -> bool {
        let moves = |page: &Arc<Page>| page.nodes.values().any(|node| moving(node).is_some());
        document.pages().iter().any(moves)
    }

    /// The instants an export opened now shows, by element (§7).
    pub(crate) fn motion_instants(
        &self,
        engine: &mut Gafira,
    ) -> Option<std::collections::BTreeMap<NodeId, u64>> {
        let document = engine.edit().document()?;
        let motions = self.motion.motions.borrow();
        let mut out = std::collections::BTreeMap::new();
        for (id, node) in document.pages().iter().flat_map(|page| &page.nodes) {
            if let Some((_, motion)) = moving(node) {
                let at = motion
                    .still
                    .or_else(|| motions.left_at(*id, self.motion.now));
                out.insert(*id, at.unwrap_or_else(|| motion.resting()));
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// The card of a file of Biblioteca that moves, playing under the
    /// pointer; `None` for any other.
    pub(super) fn library_motion(
        &self,
        ctx: &egui::Context,
        file: &Path,
        on: bool,
    ) -> Option<crate::motions::CardView> {
        if !has_card(file) {
            return None;
        }
        self.motion.cards.borrow_mut().show(ctx, file, on)
    }

    /// The format a file of Biblioteca moves in; `None` for one that does
    /// not, and for a design.
    pub(super) fn library_format(
        &self,
        ctx: &egui::Context,
        entry: &crate::LibraryEntry,
    ) -> Option<Format> {
        let file = entry.path.as_path();
        if entry.design || !has_card(file) {
            return None;
        }
        self.motion
            .cards
            .borrow_mut()
            .format(ctx, (file, entry.added))
    }

    /// Biblioteca shows the tab a file just brought in went to.
    fn library_follow(&self, moves: bool) {
        use crate::library::Tab;
        let view = &mut self.library_view.borrow_mut().0;
        view.tab = match (view.tab, moves) {
            (Tab::Images, true) => Tab::Motions,
            (Tab::Motions, false) => Tab::Images,
            (tab, _) => tab,
        };
    }
}

/// The marks of a file that moves: its format, and how long it lasts beside
/// a triangle.
pub(super) fn paint_lap(
    painter: &egui::Painter,
    theme: &Theme,
    texts: &Texts,
    at: Rect,
    (format, lap): (Option<Format>, u64),
) {
    let galley = |text: String| painter.layout_no_wrap(text, theme.font("caption"), Color32::WHITE);
    let mark = |size: Vec2, right: bool| {
        let low = at.bottom() - size.y - 6.0;
        let x = if right {
            at.right() - size.x - 6.0
        } else {
            at.left() + 6.0
        };
        let mark = Rect::from_min_size(Pos2::new(x, low), size);
        painter.rect_filled(mark, 8.0, Color32::from_black_alpha(170));
        mark
    };
    if let Some(format) = format {
        let name = galley(format.name().to_owned());
        let mark = mark(name.size() + Vec2::new(12.0, 6.0), false);
        painter.galley(mark.min + Vec2::new(6.0, 3.0), name, Color32::WHITE);
    }
    let lap = galley(seconds(texts, lap));
    let mark = mark(lap.size() + Vec2::new(20.0, 6.0), true);
    let c = mark.left_center() + Vec2::new(5.0, 0.0);
    let triangle = vec![
        c + Vec2::new(0.0, -4.0),
        c + Vec2::new(7.0, 0.0),
        c + Vec2::new(0.0, 4.0),
    ];
    painter.add(egui::Shape::convex_polygon(
        triangle,
        Color32::WHITE,
        Stroke::NONE,
    ));
    painter.galley(mark.min + Vec2::new(15.0, 3.0), lap, Color32::WHITE);
}

/// What the threads that draw need of `engine`.
pub(super) fn tools(engine: &Gafira) -> Tools {
    let ports = engine.ports();
    Tools::new(
        Arc::clone(&ports.pages),
        Arc::clone(&ports.images),
        Arc::clone(&ports.store),
    )
}

/// «Repetir»: as the file says, once, some laps or without end.
fn plays_field(ui: &mut egui::Ui, texts: &Texts, motion: &mut Motion) {
    let one = std::num::NonZeroU32::MIN;
    let two = one.saturating_add(1);
    let name = |plays: Plays| match plays {
        Plays::Original => plain(texts, "motion.plays_file"),
        Plays::Times(n) if n == one => plain(texts, "motion.plays_once"),
        Plays::Times(_) => plain(texts, "motion.plays_times"),
        Plays::Forever => plain(texts, "motion.plays_forever"),
    };
    ui.label(plain(texts, "motion.plays"));
    let several = match motion.plays {
        Plays::Times(n) if n != one => n,
        _ => two,
    };
    ui.horizontal(|ui| {
        let counted = matches!(motion.plays, Plays::Times(n) if n != one);
        let room = if counted { 72.0 } else { 0.0 };
        egui::ComboBox::from_id_salt("motion.plays")
            .width(ui.available_width() - room)
            .selected_text(name(motion.plays))
            .show_ui(ui, |ui| {
                for plays in [
                    Plays::Original,
                    Plays::Times(one),
                    Plays::Times(several),
                    Plays::Forever,
                ] {
                    ui.selectable_value(&mut motion.plays, plays, name(plays));
                }
            });
        if counted {
            let mut laps = several.get();
            let field = egui::DragValue::new(&mut laps).range(2..=999);
            if ui.add(field).changed()
                && let Some(laps) = std::num::NonZeroU32::new(laps)
            {
                motion.plays = Plays::Times(laps);
            }
        }
    });
}

/// «Esta herramienta trabaja sobre una imagen fija»: whether to make a still
/// copy; `None` while it waits.
fn still_dialog(ctx: &egui::Context, theme: &Theme, texts: &Texts) -> Option<bool> {
    let mut answer = None;
    let response = widgets::dialog(ctx, theme, "motion_still").show(ctx, |ui| {
        ui.set_width(440.0);
        ui.label(
            RichText::new(plain(texts, "motion.still_title")).font(theme.bold_font("body-lg")),
        );
        ui.add_space(8.0);
        ui.label(plain(texts, "motion.still_body"));
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            if widgets::primary(ui, theme, plain(texts, "motion.still_copy")).clicked() {
                answer = Some(true);
            }
            if widgets::secondary(ui, theme, plain(texts, "motion.cancel")).clicked() {
                answer = Some(false);
            }
        });
    });
    if response.should_close() && answer.is_none() {
        answer = Some(false);
    }
    answer
}

/// The files that did not come in and why: whether to bring in, still, the
/// ones that can; `None` while it waits.
fn refused_dialog(
    ctx: &egui::Context,
    theme: &Theme,
    texts: &Texts,
    files: &[Refused],
) -> Option<bool> {
    let mut answer = None;
    let still = files.iter().any(|file| file.still);
    let response = widgets::dialog(ctx, theme, "motion_refused").show(ctx, |ui| {
        ui.set_width(460.0);
        let title = if still {
            "motion.refused_title"
        } else {
            "motion.failed_title"
        };
        ui.label(RichText::new(plain(texts, title)).font(theme.bold_font("body-lg")));
        ui.add_space(8.0);
        egui::ScrollArea::vertical()
            .max_height(260.0)
            .show(ui, |ui| {
                for file in files {
                    let name = RichText::new(name_of(&file.path)).font(theme.font("ui-label"));
                    ui.add(egui::Label::new(name).truncate());
                    ui.label(
                        RichText::new(plain(texts, file.why)).color(theme.c("text.secondary")),
                    );
                    ui.add_space(8.0);
                }
            });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if still {
                if widgets::primary(ui, theme, plain(texts, "motion.import_still")).clicked() {
                    answer = Some(true);
                }
                if widgets::secondary(ui, theme, plain(texts, "motion.cancel")).clicked() {
                    answer = Some(false);
                }
            } else if widgets::primary(ui, theme, plain(texts, "motion.understood")).clicked() {
                answer = Some(false);
            }
        });
    });
    if response.should_close() && answer.is_none() {
        answer = Some(false);
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Nothing, TestEngine, engine_with};
    use super::*;
    use crate::vision::Work;

    fn sample(name: &str) -> PathBuf {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        here.join("../gafira-io-motion/tests/files").join(name)
    }

    fn design() -> (TestEngine, Editor) {
        let store = Arc::new(crate::vision::tests::Contents::default());
        let mut engine = engine_with(Arc::new(Nothing), store);
        let page = crate::shell::start(&mut engine, crate::format::StartFormat::Social);
        page.expect("a design");
        (engine, Editor::default())
    }

    /// Frames of the window until nothing is on its way.
    fn wait(engine: &mut Gafira, editor: &mut Editor) {
        let ctx = egui::Context::default();
        for _ in 0..4000 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                editor.motion_turn(ctx, engine)
            });
            if editor.motion.coming.is_empty() && editor.motion.working.is_none() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("it never arrived");
    }

    fn count(engine: &mut Gafira) -> usize {
        let document = engine.edit().document().expect("a design");
        document.pages().iter().map(|p| p.nodes.len()).sum()
    }

    fn target(engine: &mut Gafira, editor: &Editor) -> Target {
        let (page, node) = editor.selected.single().expect("the one placed");
        let document = engine.edit().document().expect("a design");
        let image = photo_of(&document, page, node).expect("an image");
        Target { page, node, image }
    }

    // RF-01, RF-06: each file by itself, with its reason; no layer is left.
    #[test]
    fn s173_rf01_a_batch_comes_in_one_by_one() {
        let (mut engine, mut editor) = design();
        let names = [
            "orbita.gif",
            "datos.json",
            "incompleto.webp",
            "orbita.json",
            "estatica.png",
        ];
        for name in ["estatica.png", "estatica.webp"] {
            assert!(!may_move(&sample(name)), "{name}");
        }
        let files: Vec<PathBuf> = names.iter().map(|name| sample(name)).collect();
        editor.place_images(&mut engine, &files, None);
        wait(&mut engine, &mut editor);
        let refused: Vec<_> = editor.motion.refused.iter().map(|r| r.why).collect();
        assert_eq!(refused, ["motion.unknown", "motion.corrupt"]);
        assert_eq!(count(&mut engine), 3);
        let document = engine.edit().document().expect("a design");
        let nodes = document.pages()[0].nodes.values();
        assert_eq!(nodes.filter(|n| moving(n).is_some()).count(), 2);
    }

    // RF-01, §6: one undo takes it all back, and one still being looked into
    // is cancelled by it.
    #[test]
    fn s173_rf01_undo_takes_back_an_import() {
        let (mut engine, mut editor) = design();
        editor.place_images(&mut engine, &[sample("orbita.gif")], None);
        assert_eq!(count(&mut engine), 0);
        let asked = Asked {
            undo: true,
            ..Asked::default()
        };
        let document = engine.edit().document();
        let theme = super::super::tests::theme();
        editor.apply(&mut engine, &document, &asked, &theme, None);
        wait(&mut engine, &mut editor);
        assert_eq!(count(&mut engine), 0, "cancelled");
        editor.place_images(&mut engine, &[sample("orbita.gif")], None);
        wait(&mut engine, &mut editor);
        assert_eq!(count(&mut engine), 1);
        engine.edit().undo().expect("an undo");
        assert_eq!(count(&mut engine), 0);
        engine.edit().redo().expect("a redo");
        assert_eq!(count(&mut engine), 1);
    }

    // RF-03: holding it still changes its picture at rest in one step, and
    // undoing gives both back.
    #[test]
    fn s173_rf03_freezing_goes_back_and_forth() {
        let (mut engine, mut editor) = design();
        editor.place_images(&mut engine, &[sample("orbita.gif")], None);
        wait(&mut engine, &mut editor);
        let before = target(&mut engine, &editor);
        let mut motion = *before.image.motion.clone().expect("it moves");
        motion.still = Some(500_000);
        let ask = MotionAsk::Set(before.clone(), motion.clone());
        editor.motion_act(&mut engine, &ask);
        wait(&mut engine, &mut editor);
        let frozen = target(&mut engine, &editor);
        assert_eq!(frozen.image.motion.as_deref(), Some(&motion));
        assert_ne!(frozen.image.asset, before.image.asset);
        engine.edit().undo().expect("an undo");
        assert_eq!(target(&mut engine, &editor), before);
    }

    // RF-04: a tool of pixels asks first, and works on a still copy.
    #[test]
    fn s173_rf04_a_tool_of_pixels_gets_a_still_copy() {
        let (mut engine, mut editor) = design();
        editor.place_images(&mut engine, &[sample("orbita.gif")], None);
        wait(&mut engine, &mut editor);
        let moving = target(&mut engine, &editor);
        let ask = Ask::Work(moving.clone(), Work::Cut);
        assert!(editor.motion_first(Some(&ask)));
        let wish = editor.motion.wish.take().expect("it asks");
        editor.copy_for(&mut engine, wish);
        wait(&mut engine, &mut editor);
        let copy = target(&mut engine, &editor);
        assert_ne!(copy.node, moving.node);
        assert!(copy.image.motion.is_none());
        assert!(!editor.motion_first(Some(&Ask::Work(copy, Work::Cut))));
        let document = engine.edit().document().expect("a design");
        let kept = photo_of(&document, moving.page, moving.node);
        assert_eq!(kept.as_ref(), Some(&moving.image));
    }

    // §7: what goes out shows the instant it was left at.
    #[test]
    fn s173_ca04_an_export_shows_the_instant() {
        let (mut engine, mut editor) = design();
        editor.place_images(&mut engine, &[sample("orbita.gif")], None);
        wait(&mut engine, &mut editor);
        let moving = target(&mut engine, &editor);
        let store = Arc::clone(&engine.ports().store);
        let document = engine.edit().document().expect("a design");
        let shown = |at: u64| {
            let (posed, store) = Motions::pose(&document, &store, |_, _| at).expect("it moves");
            let image = photo_of(&posed, moving.page, moving.node).expect("an image");
            assert!(image.motion.is_none());
            let mut bytes = Vec::new();
            let mut source = store.open(image.asset.as_hash()).expect("a frame");
            std::io::Read::read_to_end(&mut source, &mut bytes).expect("read");
            image::load_from_memory(&bytes).expect("a PNG").to_rgba8()
        };
        let mut rest = Vec::new();
        let mut source = store.open(moving.image.asset.as_hash()).expect("at rest");
        std::io::Read::read_to_end(&mut source, &mut rest).expect("read");
        let rest = image::load_from_memory(&rest).expect("a PNG").to_rgba8();
        assert_eq!(shown(0), rest);
        assert_ne!(shown(500_000), rest);
        assert_eq!(shown(500_000), shown(500_001));
    }
}
