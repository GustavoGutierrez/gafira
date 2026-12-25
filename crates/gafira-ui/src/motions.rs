//! The images that move (spec 173) as the canvas and the presentation show
//! them. Each one has a clock; its pictures are drawn off the window thread
//! with what draws the exports, kept while there is room, and shown when
//! their time comes. A picture that is late is passed over: the next one
//! asked for is always the one of now.

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Cursor, Read};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::time::Duration;

use egui::{ColorImage, TextureHandle, TextureOptions};
use gafira_doc::{
    AssetRef, ContentHash, Document, ImageNode, Motion, Node, NodeId, NodeKind, PageId, Placement,
};
use gafira_io_motion::{Format, MotionError, Picture, Player};
use gafira_ports::export::{ImageDecoder, ImagePixels, PageRenderers};
use gafira_ports::store::{ContentStore, StoreError};
use gafira_ports::system::ReadSeek;
use gafira_raster::{ImageBuf, PixelBuf};

use crate::finished::{self, Drawn, Slot};

/// The most memory the pictures kept take (spec 173 §5).
const KEPT_BYTES: usize = 256 * 1024 * 1024;
/// The textures shown at once past which they are made smaller.
const TEXTURE_BYTES: usize = 128 * 1024 * 1024;
/// The longest side of a moving picture on the screen, and with little room.
const LARGEST: u32 = 2048;
const TIGHT: u32 = 512;
/// The moving pictures one element, or a page shown whole, plays at most.
pub(crate) const MOVERS: usize = 24;
/// The animations each thread keeps open.
const OPEN: usize = 32;
/// The longest side a drawing rests at, as the still picture of its element.
pub(crate) const REST_SIDE: u32 = 1024;

/// What draws the elements: the same as the exports.
pub(crate) struct Tools {
    pub(crate) pages: Arc<dyn PageRenderers>,
    pub(crate) decoder: Arc<dyn ImageDecoder>,
    pub(crate) store: Arc<dyn ContentStore>,
    /// The files being played, shared by those that play the same one.
    files: Mutex<BTreeMap<AssetRef, Weak<[u8]>>>,
}

impl Tools {
    pub(crate) fn new(
        pages: Arc<dyn PageRenderers>,
        decoder: Arc<dyn ImageDecoder>,
        store: Arc<dyn ContentStore>,
    ) -> Self {
        Self {
            pages,
            decoder,
            store,
            files: Mutex::default(),
        }
    }

    fn file(&self, asset: AssetRef) -> Option<Arc<[u8]>> {
        let lock = || self.files.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(bytes) = lock().get(&asset).and_then(Weak::upgrade) {
            return Some(bytes);
        }
        let bytes = read(&*self.store, asset)?;
        let mut files = lock();
        files.retain(|_, bytes| bytes.strong_count() > 0);
        files.insert(asset, Arc::downgrade(&bytes));
        Some(bytes)
    }
}

fn read(store: &dyn ContentStore, asset: AssetRef) -> Option<Arc<[u8]>> {
    let mut bytes = Vec::new();
    let source = store.open(asset.as_hash()).ok()?;
    // No more than what was let in.
    let most = gafira_io_motion::MAX_FILE as u64 + 1;
    source.take(most).read_to_end(&mut bytes).ok()?;
    Some(bytes.into())
}

/// The motion of `node` and the picture that has it.
pub(crate) fn moving(node: &Node) -> Option<(ImageNode, Motion)> {
    let image = match &node.kind {
        NodeKind::Image(image) => image.clone(),
        NodeKind::Frame(frame) => frame.photo()?,
        _ => return None,
    };
    let motion = image.motion.as_deref()?.clone();
    Some((image, motion))
}

/// What there is to know of a file to play it.
#[derive(Clone, Debug)]
pub(crate) struct Facts {
    pub(crate) info: gafira_io_motion::Info,
    /// When each picture of an image starts.
    starts: Option<Vec<u64>>,
    /// How long a drawing stays the same.
    step: u64,
}

impl Facts {
    fn of(player: &Player) -> Self {
        // At least 24 a second.
        let step = (1e6 / player.rate().max(1.0)).round() as u64;
        Self {
            info: player.info().clone(),
            starts: player.starts().map(<[u64]>::to_vec),
            step: step.max(1),
        }
    }

    /// The start of the picture shown at `at`.
    pub(crate) fn frame(&self, at: u64) -> u64 {
        match &self.starts {
            Some(starts) => {
                let next = starts.partition_point(|start| *start <= at);
                next.checked_sub(1).map_or(0, |i| starts[i])
            }
            None => at / self.step * self.step,
        }
    }

    /// When the picture after the one of `at` starts; the end of the lap
    /// after the last.
    pub(crate) fn next(&self, at: u64) -> u64 {
        let end = self.info.cycle_us;
        match &self.starts {
            Some(starts) => {
                let next = starts.partition_point(|start| *start <= at);
                starts.get(next).copied().unwrap_or(end)
            }
            None => ((at / self.step + 1) * self.step).min(end),
        }
    }

    /// The start of the picture before the one of `at`.
    pub(crate) fn before(&self, at: u64) -> u64 {
        self.frame(self.frame(at).saturating_sub(1))
    }

    /// The longest side worth drawing for `px` pixels of the screen.
    fn side(&self, px: f64, most: u32) -> u32 {
        // Within [64, most]: the cast is exact.
        let wanted = (px.clamp(64.0, f64::from(most)) as u32).next_power_of_two();
        let (w, h) = self.info.size;
        if self.info.scalable {
            wanted.min(most)
        } else {
            wanted.min(most).min(w.max(h))
        }
    }
}

/// Where a moving picture is in time: how far it had gone at an instant of
/// the window.
#[derive(Clone, Debug)]
struct Clock {
    motion: Motion,
    since: f64,
    run: u64,
    playing: bool,
}

impl Clock {
    fn run(&self, now: f64) -> u64 {
        if !self.playing {
            return self.run;
        }
        // Not negative, and a window is not open for centuries.
        let gone = ((now - self.since).max(0.0) * 1e6).round() as u64;
        self.run.saturating_add(self.motion.advanced(gone))
    }

    /// Takes the element as it is now. The instant shown stays when its
    /// speed, its laps or its part change.
    fn follow(&mut self, motion: &Motion, now: f64) {
        if self.motion == *motion {
            return;
        }
        let run = self.run(now);
        let old = &self.motion;
        self.run = if old.source != motion.source || old.animation != motion.animation {
            0
        } else if old.trim != motion.trim || old.plays != motion.plays || old.still != motion.still
        {
            into_run(motion, old.instant(run))
        } else {
            run
        };
        self.since = now;
        self.motion = motion.clone();
    }

    fn set(&mut self, run: u64, now: f64) {
        self.run = run;
        self.since = now;
    }
}

/// How far `motion` has gone when it shows `at` the first time.
fn into_run(motion: &Motion, at: u64) -> u64 {
    let (start, end) = motion.segment();
    at.clamp(start, end - 1) - start
}

/// Where the elements of a page are drawn.
pub(crate) struct Surface<'a> {
    pub(crate) ctx: &'a egui::Context,
    pub(crate) painter: &'a egui::Painter,
    pub(crate) document: &'a Arc<Document>,
    /// Where the page is on the screen, and its size there.
    pub(crate) page: egui::Rect,
    pub(crate) zoom: f32,
    pub(crate) tint: egui::Color32,
    /// How much an image alone is faded by what holds it.
    pub(crate) fade: f32,
}

/// What the picture is put into.
pub(crate) enum Dress {
    /// Nothing: the image as it is.
    Plain,
    /// The whole element, with its look, its finish and all it holds.
    Element {
        document: Arc<Document>,
        scale: f32,
        /// All its looks depend on, but the instants.
        key: u64,
        at: Drawn,
    },
}

/// A moving picture of an element at an instant of its file.
#[derive(Clone, Debug)]
pub(crate) struct Mover {
    pub(crate) node: NodeId,
    pub(crate) image: ImageNode,
    pub(crate) at: u64,
    /// How large it is on the screen, in pixels.
    pub(crate) px: f64,
}

struct Job {
    slot: Slot,
    key: u64,
    ahead: bool,
    /// Each with the side it is drawn at.
    movers: Vec<(Mover, u32)>,
    dress: Dress,
}

enum Work {
    Facts(FileKey),
    Draw(Box<Job>),
}

enum Done {
    Facts(FileKey, Option<Facts>),
    Drawn {
        slot: Slot,
        key: u64,
        ahead: bool,
        image: Option<Arc<ColorImage>>,
        at: Option<Drawn>,
    },
}

/// A file and the animation of it.
type FileKey = (AssetRef, Option<String>);

fn file_key(motion: &Motion) -> FileKey {
    (motion.source, motion.animation.clone())
}

/// The picture of an element shown now.
pub(crate) struct Shown {
    key: Option<u64>,
    texture: Option<TextureHandle>,
    pub(crate) at: Option<Drawn>,
    busy: bool,
    seen: u64,
}

impl Shown {
    pub(crate) fn texture(&self) -> Option<egui::TextureId> {
        self.texture.as_ref().map(TextureHandle::id)
    }
}

/// The pictures kept, the ones not used for longest let go first.
#[derive(Default)]
struct Kept {
    pictures: BTreeMap<u64, (Arc<ColorImage>, u64)>,
    bytes: usize,
    turn: u64,
}

fn bytes_of(image: &ColorImage) -> usize {
    image.pixels.len() * 4
}

impl Kept {
    fn get(&mut self, key: u64) -> Option<Arc<ColorImage>> {
        self.turn += 1;
        let (image, used) = self.pictures.get_mut(&key)?;
        *used = self.turn;
        Some(Arc::clone(image))
    }

    fn put(&mut self, key: u64, image: Arc<ColorImage>) {
        self.turn += 1;
        self.bytes += bytes_of(&image);
        if let Some((old, _)) = self.pictures.insert(key, (image, self.turn)) {
            self.bytes -= bytes_of(&old);
        }
        while self.bytes > KEPT_BYTES && self.pictures.len() > 1 {
            let oldest = self.pictures.iter().min_by_key(|(_, (_, used))| *used);
            let Some(oldest) = oldest.map(|(key, _)| *key) else {
                return;
            };
            if let Some((old, _)) = self.pictures.remove(&oldest) {
                self.bytes -= bytes_of(&old);
            }
        }
    }
}

/// The instant that follows the one an element shows.
type Next<'a> = dyn Fn(NodeId) -> Option<u64> + 'a;

/// The moving pictures of a window.
#[derive(Default)]
pub(crate) struct Motions {
    tools: Option<Arc<Tools>>,
    workers: Vec<Sender<Work>>,
    done: Option<Receiver<Done>>,
    clocks: BTreeMap<NodeId, Clock>,
    facts: BTreeMap<FileKey, Option<Facts>>,
    asked: BTreeSet<FileKey>,
    shown: BTreeMap<Slot, Shown>,
    kept: Kept,
    /// When the first one started: those without end go with it.
    epoch: Option<f64>,
    /// «Pausar todas».
    held: bool,
    turn: u64,
    tight: bool,
}

impl Motions {
    /// Starts the threads that draw, the first time.
    pub(crate) fn ready(&mut self, ctx: &egui::Context, tools: impl FnOnce() -> Tools) {
        if self.tools.is_some() {
            return;
        }
        let tools = Arc::new(tools());
        let (tx, rx) = channel();
        let cores = std::thread::available_parallelism().map_or(2, std::num::NonZeroUsize::get);
        for i in 0..(cores / 2).clamp(1, 4) {
            let (work, todo) = channel();
            let (tools, tx, ctx) = (Arc::clone(&tools), tx.clone(), ctx.clone());
            let run = move || Worker::new(tools).run(&todo, &tx, &ctx);
            let name = format!("gafira-motion-{i}");
            if std::thread::Builder::new().name(name).spawn(run).is_ok() {
                self.workers.push(work);
            }
        }
        self.done = Some(rx);
        self.tools = Some(tools);
    }

    /// Takes what the threads made; once a frame, before drawing.
    pub(crate) fn pump(&mut self, ctx: &egui::Context) {
        self.turn += 1;
        let done: Vec<Done> = self.done.iter().flat_map(Receiver::try_iter).collect();
        for done in done {
            match done {
                Done::Facts(key, facts) => {
                    self.facts.insert(key, facts);
                }
                Done::Drawn {
                    slot,
                    key,
                    ahead,
                    image,
                    at,
                } => {
                    let Some(shown) = self.shown.get_mut(&slot) else {
                        continue;
                    };
                    shown.busy = false;
                    if let Some(image) = image {
                        if !ahead {
                            put(ctx, slot, shown, key, &image);
                            shown.at = at;
                        }
                        self.kept.put(key, image);
                    } else if !ahead {
                        // Not tried again until it is another one.
                        shown.key = Some(key);
                    }
                }
            }
        }
        // What is out of sight lets its texture go.
        let turn = self.turn;
        self.shown
            .retain(|_, shown| shown.busy || shown.seen + 120 > turn);
        let bytes: usize = self
            .shown
            .values()
            .filter_map(|shown| shown.texture.as_ref())
            .map(|texture| texture.size()[0] * texture.size()[1] * 4)
            .sum();
        if bytes > TEXTURE_BYTES {
            self.tight = true;
        } else if bytes < TEXTURE_BYTES / 16 {
            self.tight = false;
        }
    }

    fn send(&self, spread: impl Hash, work: Work) -> bool {
        let mut hasher = DefaultHasher::new();
        spread.hash(&mut hasher);
        let count = self.workers.len().max(1) as u64;
        // Below the count of threads.
        let worker = self.workers.get((hasher.finish() % count) as usize);
        worker.is_some_and(|worker| worker.send(work).is_ok())
    }

    /// What is known of the file of `motion`; asked for the first time.
    pub(crate) fn facts(&mut self, motion: &Motion) -> Option<&Facts> {
        let key = file_key(motion);
        if !self.facts.contains_key(&key) {
            if self.asked.insert(key.clone()) {
                self.send(&key, Work::Facts(key.clone()));
            }
            return None;
        }
        self.facts.get(&key)?.as_ref()
    }

    /// The clock of `node`, as its element is at `now`. One without end goes
    /// with the others of the page; one with an end starts when it is first
    /// seen. With `still` they wait to be played.
    fn clock(&mut self, node: NodeId, motion: &Motion, now: f64, still: bool) -> &mut Clock {
        let epoch = *self.epoch.get_or_insert(now);
        let playing = !still && !self.held;
        let clock = self.clocks.entry(node).or_insert_with(|| Clock {
            motion: motion.clone(),
            since: if motion.laps().is_none() && playing {
                epoch
            } else {
                now
            },
            run: 0,
            playing,
        });
        clock.follow(motion, now);
        clock
    }

    /// The instant of its file `node` shows at `now`.
    pub(crate) fn instant(&mut self, node: NodeId, motion: &Motion, now: f64, still: bool) -> u64 {
        let run = self.clock(node, motion, now, still).run(now);
        motion.instant(run)
    }

    /// The instant `node` was left at, when it has been seen.
    pub(crate) fn left_at(&self, node: NodeId, now: f64) -> Option<u64> {
        let clock = self.clocks.get(&node)?;
        Some(clock.motion.instant(clock.run(now)))
    }

    /// Whether `node` is going on at `now`.
    pub(crate) fn is_playing(&self, node: NodeId, now: f64) -> bool {
        self.clocks.get(&node).is_some_and(|clock| {
            clock.playing && clock.motion.still.is_none() && !clock.motion.is_over(clock.run(now))
        })
    }

    pub(crate) fn play(&mut self, node: NodeId, on: bool, now: f64) {
        if let Some(clock) = self.clocks.get_mut(&node) {
            let run = clock.run(now);
            // One that is over starts again.
            let over = on && clock.motion.is_over(run);
            clock.set(if over { 0 } else { run }, now);
            clock.playing = on;
        }
    }

    pub(crate) fn restart(&mut self, node: NodeId, now: f64) {
        if let Some(clock) = self.clocks.get_mut(&node) {
            clock.set(0, now);
            clock.playing = true;
        }
    }

    /// Shows the instant `at` of `node`, stopped.
    pub(crate) fn seek(&mut self, node: NodeId, at: u64, now: f64) {
        if let Some(clock) = self.clocks.get_mut(&node) {
            let run = into_run(&clock.motion, at);
            clock.set(run, now);
            clock.playing = false;
        }
    }

    /// «Pausar todas», or all on again.
    pub(crate) fn hold(&mut self, held: bool, now: f64) {
        self.held = held;
        let nodes: Vec<NodeId> = self.clocks.keys().copied().collect();
        for node in nodes {
            self.play(node, !held, now);
        }
    }

    pub(crate) fn is_held(&self) -> bool {
        self.held
    }

    /// The moving pictures `movers` of the element `slot` in `dress`, as
    /// near to their instants as they are drawn already; what is missing is
    /// asked for. `None` until the first one is there.
    pub(crate) fn picture(
        &mut self,
        ctx: &egui::Context,
        slot: Slot,
        movers: Vec<Mover>,
        dress: impl Fn() -> Dress,
        ahead: Option<&Next<'_>>,
    ) -> Option<&Shown> {
        let most = if self.tight { TIGHT } else { LARGEST };
        let mut sized = Vec::with_capacity(movers.len());
        for mover in movers {
            let motion = mover.image.motion.as_deref()?.clone();
            let facts = self.facts(&motion)?;
            let side = facts.side(mover.px, most);
            let at = facts.frame(mover.at);
            sized.push((Mover { at, ..mover }, side));
        }
        let turn = self.turn;
        let made = dress();
        let key = key_of(&sized, &made);
        let shown = self.shown.entry(slot).or_insert(Shown {
            key: None,
            texture: None,
            at: None,
            busy: false,
            seen: turn,
        });
        shown.seen = turn;
        if shown.key != Some(key) {
            if let Some(image) = self.kept.get(key) {
                put(ctx, slot, shown, key, &image);
                shown.at = at_of(&made);
            } else if !shown.busy {
                shown.busy = true;
                let job = Job {
                    slot,
                    key,
                    ahead: false,
                    movers: sized,
                    dress: made,
                };
                self.send(slot, Work::Draw(Box::new(job)));
                return self.shown.get(&slot);
            }
        }
        // With the one of now there, the next one is made before its time.
        if let Some(next) = ahead
            && !self.shown.get(&slot).is_some_and(|shown| shown.busy)
        {
            for (mover, _) in &mut sized {
                if let Some(at) = next(mover.node) {
                    mover.at = at;
                }
            }
            let key = key_of(&sized, &made);
            if !self.kept.pictures.contains_key(&key) {
                if let Some(shown) = self.shown.get_mut(&slot) {
                    shown.busy = true;
                }
                let job = Job {
                    slot,
                    key,
                    ahead: true,
                    movers: sized,
                    dress: made,
                };
                self.send(slot, Work::Draw(Box::new(job)));
            }
        }
        self.shown.get(&slot)
    }

    /// Draws the element `slot` of `on` as it is at `now`; whether it could.
    /// `at` names the instant of those that do not follow their clock. While
    /// it answers no the element is drawn at rest.
    pub(crate) fn paint(
        &mut self,
        on: &Surface<'_>,
        slot: Slot,
        (now, still): (f64, bool),
        at: &dyn Fn(NodeId) -> Option<u64>,
    ) -> bool {
        let Some(page) = on.document.page(slot.0) else {
            return false;
        };
        let Some(node) = page.node(slot.1) else {
            return false;
        };
        let glass = finished::sees_under(node);
        let ids = if glass {
            let under = finished::drawn_with(on.document, slot);
            under.map_or_else(Vec::new, |d| {
                let roots = d.page(slot.0).map(|p| p.roots.clone()).unwrap_or_default();
                let in_each = |root: &NodeId| movers_in(&d, (slot.0, *root));
                roots.iter().flat_map(in_each).collect()
            })
        } else {
            movers_in(on.document, slot)
        };
        if ids.is_empty() || ids.len() > MOVERS {
            return false;
        }
        let scale = on.zoom * on.ctx.pixels_per_point();
        let plain = !finished::drawn(node)
            && matches!(&node.kind, NodeKind::Image(image) if image.is_plain());
        let mut movers = Vec::with_capacity(ids.len());
        let mut next = BTreeMap::new();
        for id in ids {
            let Some(mover) = page.node(id) else {
                return false;
            };
            let Some((image, motion)) = moving(mover) else {
                return false;
            };
            let shown = at(id);
            let instant = shown.unwrap_or_else(|| self.instant(id, &motion, now, still));
            if shown.is_none()
                && let Some(after) = self.follow_up(on.ctx, id, now)
            {
                next.insert(id, after);
            }
            let p = match &mover.kind {
                NodeKind::Frame(frame) => frame
                    .photo_placement(&mover.base.placement)
                    .unwrap_or(mover.base.placement),
                _ => mover.base.placement,
            };
            // A part of it is shown larger than the whole would be.
            let more = if plain { 1.0 } else { 2.0 };
            movers.push(Mover {
                node: id,
                image,
                at: instant,
                px: p.w.max(p.h) * f64::from(scale) * more,
            });
        }
        let dress = || {
            if plain {
                return Dress::Plain;
            }
            let mut hasher = DefaultHasher::new();
            finished::key(node, scale, 0).hash(&mut hasher);
            for id in crate::diagrams::below(page, slot.1) {
                if let Some(child) = page.nodes.get(&id).filter(|_| id != slot.1) {
                    (Arc::as_ptr(child) as usize).hash(&mut hasher);
                }
            }
            if glass {
                finished::under_key(page, slot.1).hash(&mut hasher);
                format!("{:?}", node.base.placement).hash(&mut hasher);
            }
            Dress::Element {
                document: Arc::clone(on.document),
                scale,
                key: hasher.finish(),
                at: finished::place(node, scale),
            }
        };
        let after = |id: NodeId| next.get(&id).copied();
        let ahead: Option<&Next<'_>> = if next.is_empty() { None } else { Some(&after) };
        let Some(shown) = self.picture(on.ctx, slot, movers, dress, ahead) else {
            return false;
        };
        let Some(texture) = shown.texture() else {
            return false;
        };
        let placement = &node.base.placement;
        let mesh = match shown.at {
            Some(at) => {
                let unit = Placement::new(0.0, 0.0, 1.0, 1.0);
                let to_page = crate::rotation::to_screen(on.page, on.zoom, &unit);
                let to = to_page * at.carried(placement);
                crate::canvas::image_mesh(texture, to, &at.cover, on.tint)
            }
            None => {
                let turn = crate::rotation::to_screen(on.page, on.zoom, placement);
                let tint = on
                    .tint
                    .gamma_multiply(node.base.opacity.clamp(0.0, 1.0) * on.fade);
                crate::canvas::image_mesh(texture, turn, placement, tint)
            }
        };
        on.painter.add(mesh);
        true
    }

    /// Forgets where each one was: the next time they start again.
    pub(crate) fn rewind(&mut self) {
        self.clocks.clear();
        self.epoch = None;
    }

    /// The start of the picture that follows what `node` shows at `now`,
    /// and wakes the window when it comes.
    pub(crate) fn follow_up(&mut self, ctx: &egui::Context, node: NodeId, now: f64) -> Option<u64> {
        if !self.is_playing(node, now) {
            return None;
        }
        let clock = self.clocks.get(&node)?;
        let motion = clock.motion.clone();
        let at = motion.instant(clock.run(now));
        let facts = self.facts(&motion)?;
        let (start, end) = motion.segment();
        let next = facts.next(at).min(end);
        let wait = Duration::from_micros(motion.takes(next - at).max(1000));
        ctx.request_repaint_after(wait);
        Some(if next >= end {
            facts.frame(start)
        } else {
            next
        })
    }

    /// What the document shows now, for an export: a copy of it whose
    /// moving pictures are the ones `at` says, drawn when they are read.
    /// `None` when nothing moves.
    pub(crate) fn pose(
        document: &Document,
        store: &Arc<dyn ContentStore>,
        mut at: impl FnMut(NodeId, &Motion) -> u64,
    ) -> Option<(Arc<Document>, Arc<dyn ContentStore>)> {
        let mut frames: BTreeMap<ContentHash, Recipe> = BTreeMap::new();
        let posed = document.posed(|node, motion| {
            let at = at(node.base.id, motion);
            let name = motion.frame(at);
            let p = node.base.placement;
            // Twice its box: sharp on paper too. A size of an element fits.
            let side = (p.w.max(p.h) * 2.0).clamp(f64::from(REST_SIDE), 4096.0) as u32;
            let recipe = frames.entry(name.as_hash()).or_insert_with(|| Recipe {
                file: file_key(motion),
                at,
                side,
                made: OnceLock::new(),
            });
            recipe.side = recipe.side.max(side);
            Some(name)
        })?;
        let store = Posed {
            store: Arc::clone(store),
            frames,
        };
        Some((Arc::new(posed), Arc::new(store)))
    }
}

fn put(ctx: &egui::Context, slot: Slot, shown: &mut Shown, key: u64, image: &Arc<ColorImage>) {
    let options = TextureOptions::LINEAR;
    shown.key = Some(key);
    match &mut shown.texture {
        Some(texture) => texture.set(Arc::clone(image), options),
        none => {
            let name = format!("motion-{slot:?}");
            *none = Some(ctx.load_texture(name, Arc::clone(image), options));
        }
    }
}

fn at_of(dress: &Dress) -> Option<Drawn> {
    match dress {
        Dress::Plain => None,
        Dress::Element { at, .. } => Some(*at),
    }
}

fn key_of(movers: &[(Mover, u32)], dress: &Dress) -> u64 {
    let mut hasher = DefaultHasher::new();
    for (mover, side) in movers {
        if let Some(motion) = &mover.image.motion {
            file_key(motion).hash(&mut hasher);
        }
        (mover.at, side).hash(&mut hasher);
    }
    match dress {
        Dress::Plain => 0.hash(&mut hasher),
        Dress::Element { key, .. } => (1, key).hash(&mut hasher),
    }
    hasher.finish()
}

/// The pixels of a drawn frame as an image.
fn buffer(picture: Picture) -> Option<ImageBuf> {
    ImageBuf::new(picture.width, picture.height, PixelBuf::Rgba8(picture.rgba)).ok()
}

/// One of the threads that draw.
struct Worker {
    tools: Arc<Tools>,
    /// The animations open, the last used at the end.
    open: Vec<((Slot, NodeId, FileKey), Player)>,
    /// The images of each element that do not move, by what it looks like.
    rest: Vec<(Slot, u64, ImagePixels)>,
}

impl Worker {
    fn new(tools: Arc<Tools>) -> Self {
        Self {
            tools,
            open: Vec::new(),
            rest: Vec::new(),
        }
    }

    fn run(mut self, todo: &Receiver<Work>, done: &Sender<Done>, ctx: &egui::Context) {
        while let Ok(work) = todo.recv() {
            let made = match work {
                Work::Facts(key) => {
                    let player = self
                        .tools
                        .file(key.0)
                        .and_then(|bytes| Player::open(&bytes, key.1.as_deref()).ok());
                    Done::Facts(key, player.as_ref().map(Facts::of))
                }
                Work::Draw(job) => Done::Drawn {
                    slot: job.slot,
                    key: job.key,
                    ahead: job.ahead,
                    image: self.draw(&job).map(Arc::new),
                    at: at_of(&job.dress),
                },
            };
            if done.send(made).is_err() {
                return;
            }
            ctx.request_repaint();
        }
    }

    fn frame(&mut self, slot: Slot, mover: &Mover, side: u32) -> Option<Picture> {
        let motion = mover.image.motion.as_deref()?;
        let key = (slot, mover.node, file_key(motion));
        let mut player = match self.open.iter().position(|(of, _)| *of == key) {
            Some(i) => self.open.remove(i).1,
            None => {
                let bytes = self.tools.file(motion.source)?;
                Player::open(&bytes, motion.animation.as_deref()).ok()?
            }
        };
        let picture = player.draw(mover.at, Some(side));
        self.open.push((key, player));
        if self.open.len() > OPEN {
            self.open.remove(0);
        }
        picture.ok()
    }

    fn draw(&mut self, job: &Job) -> Option<ColorImage> {
        let mut frames = ImagePixels::new();
        let mut names: BTreeMap<NodeId, AssetRef> = BTreeMap::new();
        for (mover, side) in &job.movers {
            let picture = self.frame(job.slot, mover, *side)?;
            if matches!(job.dress, Dress::Plain) {
                let size = [picture.width as usize, picture.height as usize];
                return Some(ColorImage::from_rgba_premultiplied(size, &picture.rgba));
            }
            let motion = mover.image.motion.as_deref()?;
            let name = motion.frame(mover.at);
            names.insert(mover.node, name);
            frames.insert(name, Arc::new(buffer(picture)?));
        }
        let Dress::Element {
            document,
            scale,
            key,
            ..
        } = &job.dress
        else {
            return None;
        };
        let only = finished::drawn_with(document, job.slot)?;
        let only = only.posed(|node, _| names.get(&node.base.id).copied())?;
        let known = self
            .rest
            .iter()
            .position(|(slot, of, _)| *slot == job.slot && of == key);
        if let Some(i) = known {
            let rest = &self.rest[i].2;
            frames.extend(rest.iter().map(|(a, i)| (*a, Arc::clone(i))));
        }
        let given: BTreeSet<AssetRef> = names.values().copied().collect();
        let ports = (&*self.tools.store, &*self.tools.decoder);
        let images =
            gafira_engine::page_images(&only, job.slot.0, ports, frames, Some(LARGEST)).ok()?;
        if known.is_none() {
            // Those of the frames, and their looks, go with each instant.
            let looks: BTreeSet<AssetRef> = only
                .page(job.slot.0)?
                .nodes
                .iter()
                .filter(|(id, _)| names.contains_key(id))
                .filter_map(|(_, node)| match &node.kind {
                    NodeKind::Image(image) => Some(image.shown()),
                    NodeKind::Frame(frame) => frame.photo().map(|photo| photo.shown()),
                    _ => None,
                })
                .collect();
            let rest = images
                .iter()
                .filter(|(asset, _)| !given.contains(asset) && !looks.contains(asset))
                .map(|(asset, image)| (*asset, Arc::clone(image)))
                .collect();
            self.rest.retain(|(slot, ..)| *slot != job.slot);
            self.rest.push((job.slot, *key, rest));
            if self.rest.len() > OPEN {
                self.rest.remove(0);
            }
        }
        let image = finished::render(&*self.tools.pages, &only, job.slot, *scale, images)?;
        finished::color_image(&image)
    }
}

/// A frame to be drawn when an export reads it.
struct Recipe {
    file: FileKey,
    at: u64,
    side: u32,
    made: OnceLock<Option<Arc<[u8]>>>,
}

/// The files of a document whose moving pictures are stopped: the frames
/// they show are drawn when they are read, each one once.
struct Posed {
    store: Arc<dyn ContentStore>,
    frames: BTreeMap<ContentHash, Recipe>,
}

impl ContentStore for Posed {
    fn put(&self, src: &mut dyn Read) -> Result<ContentHash, StoreError> {
        self.store.put(src)
    }

    fn open(&self, hash: ContentHash) -> Result<Box<dyn ReadSeek + Send>, StoreError> {
        let Some(recipe) = self.frames.get(&hash) else {
            return self.store.open(hash);
        };
        let made = recipe.made.get_or_init(|| {
            let bytes = read(&*self.store, recipe.file.0)?;
            let mut player = Player::open(&bytes, recipe.file.1.as_deref()).ok()?;
            let side = player.info().scalable.then_some(recipe.side);
            png(player.draw(recipe.at, side).ok()?).map(Into::into)
        });
        let bytes = made.clone().ok_or(StoreError::NotFound { hash })?;
        Ok(Box::new(Cursor::new(bytes)))
    }

    fn contains(&self, hash: ContentHash) -> Result<bool, StoreError> {
        if self.frames.contains_key(&hash) {
            return Ok(true);
        }
        self.store.contains(hash)
    }
}

/// `picture` as a PNG.
pub(crate) fn png(picture: Picture) -> Option<Vec<u8>> {
    let (w, h) = (picture.width, picture.height);
    let straight = gafira_raster::straight_srgb8(&buffer(picture)?)?;
    let image = image::RgbaImage::from_raw(w, h, straight)?;
    let mut out = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
        .ok()?;
    Some(out)
}

/// A file that moves, looked into and ready to be placed.
#[derive(Clone, Debug)]
pub(crate) struct Arrival {
    pub(crate) name: String,
    pub(crate) bytes: Arc<[u8]>,
    /// Its picture at rest, a PNG, and how large the element is.
    pub(crate) poster: Vec<u8>,
    pub(crate) natural: (u32, u32),
    pub(crate) facts: Facts,
}

impl Arrival {
    /// Looks into `bytes`, the file `name`, up to its first picture.
    pub(crate) fn of(name: String, bytes: Arc<[u8]>) -> Result<Self, MotionError> {
        let mut player = Player::open(&bytes, None)?;
        let facts = Facts::of(&player);
        let poster = resting(&mut player, 0)?;
        Ok(Self {
            name,
            bytes,
            poster,
            natural: facts.info.size,
            facts,
        })
    }

    /// The motion of an element that plays it, its file kept as `source`.
    pub(crate) fn motion(&self, source: AssetRef) -> Motion {
        let info = &self.facts.info;
        let mut motion = Motion::new(source, info.cycle_us, info.plays);
        if info.animations.len() > 1 {
            motion.animation.clone_from(&info.animation);
        }
        motion
    }
}

/// The still picture of the instant `at`, a PNG: an image at its own size,
/// a drawing at [`REST_SIDE`].
fn resting(player: &mut Player, at: u64) -> Result<Vec<u8>, MotionError> {
    let side = player.info().scalable.then_some(REST_SIDE);
    let picture = player.draw(at, side)?;
    png(picture).ok_or_else(|| MotionError::Corrupt("its first picture".to_owned()))
}

/// `image` playing `motion`, with its new picture at rest kept in `store`;
/// `None` when the file cannot be read. The picture is only drawn when the
/// instant it rests at, or the animation, is another one.
pub(crate) fn changed(
    store: &dyn ContentStore,
    image: &ImageNode,
    mut motion: Motion,
) -> Option<ImageNode> {
    let old = image.motion.as_deref()?;
    if old.animation == motion.animation && old.resting() == motion.resting() {
        return Some(image.moving(image.asset, Some(motion)));
    }
    let bytes = read(store, motion.source)?;
    let mut player = Player::open(&bytes, motion.animation.as_deref()).ok()?;
    if old.animation != motion.animation {
        // Another animation has its own length.
        motion.cycle_us = player.info().cycle_us;
        motion.trim = None;
        motion.still = None;
    }
    let poster = resting(&mut player, motion.resting()).ok()?;
    let asset = store.put(&mut Cursor::new(poster)).ok()?;
    Some(image.moving(AssetRef::new(asset), Some(motion)))
}

/// `image` as a still one showing the instant `at`, kept in `store`.
pub(crate) fn stopped(store: &dyn ContentStore, image: &ImageNode, at: u64) -> Option<ImageNode> {
    let motion = image.motion.as_deref()?;
    if at == motion.resting() {
        return Some(image.moving(image.asset, None));
    }
    let bytes = read(store, motion.source)?;
    let mut player = Player::open(&bytes, motion.animation.as_deref()).ok()?;
    let poster = resting(&mut player, at).ok()?;
    let asset = store.put(&mut Cursor::new(poster)).ok()?;
    Some(image.moving(AssetRef::new(asset), None))
}

/// Whether `node` of `page`, or anything in it, moves.
pub(crate) fn movers_in(document: &Document, (page, node): (PageId, NodeId)) -> Vec<NodeId> {
    let Some(page) = document.page(page) else {
        return Vec::new();
    };
    let mut left = vec![node];
    let mut out = Vec::new();
    while let Some(id) = left.pop() {
        let Some(node) = page.node(id).filter(|node| node.base.visible) else {
            continue;
        };
        if moving(node).is_some_and(|(_, motion)| motion.still.is_none()) {
            out.push(id);
        }
        left.extend(&node.children);
    }
    out.sort_unstable();
    out
}

/// A file of the library that moves, as its card shows it.
struct Card {
    /// Its first picture, its size and how long it lasts; none is a still.
    first: Option<(TextureHandle, (u32, u32), Option<u64>)>,
    live: Option<(u64, TextureHandle)>,
    /// How long it has been played, from when.
    since: Option<f64>,
    busy: bool,
}

enum CardWork {
    Format(std::path::PathBuf),
    First(std::path::PathBuf),
    Frame(std::path::PathBuf, u64),
}

/// The picture of a card, its natural size and its lap.
type FirstOf = (ColorImage, (u32, u32), Option<u64>);

enum CardDone {
    Format(std::path::PathBuf, Option<Format>),
    First(std::path::PathBuf, Option<FirstOf>),
    Frame(std::path::PathBuf, Option<(u64, ColorImage)>),
}

/// The files that move of the library: their first picture, and all of them
/// under the pointer. One thread, one file open.
#[derive(Default)]
pub(crate) struct Cards {
    work: Option<(Sender<CardWork>, Receiver<CardDone>)>,
    cards: BTreeMap<std::path::PathBuf, Card>,
    /// The format of the files looked into, and when each was brought in;
    /// `None` inside until it is known.
    formats: BTreeMap<std::path::PathBuf, (i64, Option<Option<Format>>)>,
}

/// The format `file` most likely moves in, from its name alone.
fn likely(file: &std::path::Path) -> Option<Format> {
    let extension = file.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "gif" => Some(Format::Gif),
        "apng" => Some(Format::Apng),
        "json" => Some(Format::Lottie),
        "lottie" => Some(Format::DotLottie),
        _ => None,
    }
}

/// What a card shows.
pub(crate) struct CardView {
    pub(crate) texture: TextureHandle,
    pub(crate) size: (u32, u32),
    /// How long one lap lasts; none for a still image.
    pub(crate) lap: Option<u64>,
}

/// The longest side of the picture of a card.
const CARD_SIDE: u32 = 320;

impl Cards {
    /// The format `file`, brought in at `added`, moves in; `None` for one
    /// that does not. Its content is read aside: its name answers meanwhile.
    pub(crate) fn format(
        &mut self,
        ctx: &egui::Context,
        (file, added): (&std::path::Path, i64),
    ) -> Option<Format> {
        self.pump(ctx);
        if let Some((_, known)) = self.formats.get(file).filter(|(at, _)| *at == added) {
            return known.unwrap_or_else(|| likely(file));
        }
        let (work, _) = self.work.get_or_insert_with(|| cards_thread(ctx));
        let _ = work.send(CardWork::Format(file.to_path_buf()));
        self.formats.insert(file.to_path_buf(), (added, None));
        likely(file)
    }

    /// The card of `file`, playing while `on`; `None` while it is not known,
    /// or when it is not one of these files.
    pub(crate) fn show(
        &mut self,
        ctx: &egui::Context,
        file: &std::path::Path,
        on: bool,
    ) -> Option<CardView> {
        self.pump(ctx);
        let now = ctx.input(|i| i.time);
        let (work, _) = self.work.get_or_insert_with(|| cards_thread(ctx));
        let Some(card) = self.cards.get_mut(file) else {
            let card = Card {
                first: None,
                live: None,
                since: None,
                busy: work.send(CardWork::First(file.to_path_buf())).is_ok(),
            };
            self.cards.insert(file.to_path_buf(), card);
            return None;
        };
        let (first, size, lap) = card.first.clone()?;
        let mut texture = first;
        match lap.filter(|_| on) {
            Some(lap) => {
                let since = *card.since.get_or_insert(now);
                // Within a lap: the cast is exact.
                let at = ((now - since) * 1e6) as u64 % lap.max(1);
                if !card.busy {
                    card.busy = work.send(CardWork::Frame(file.to_path_buf(), at)).is_ok();
                }
                if let Some((_, live)) = &card.live {
                    texture = live.clone();
                }
                ctx.request_repaint_after(Duration::from_millis(33));
            }
            None => {
                card.since = None;
                card.live = None;
            }
        }
        Some(CardView { texture, size, lap })
    }

    fn pump(&mut self, ctx: &egui::Context) {
        let Some((_, done)) = &self.work else { return };
        for done in done.try_iter() {
            let (file, first, live) = match done {
                CardDone::Format(file, format) => {
                    if let Some((_, known)) = self.formats.get_mut(&file) {
                        *known = Some(format);
                    }
                    continue;
                }
                CardDone::First(file, first) => (file, first, None),
                CardDone::Frame(file, live) => (file, None, live),
            };
            let Some(card) = self.cards.get_mut(&file) else {
                continue;
            };
            card.busy = false;
            let name = format!("library.motion:{}", file.display());
            let load = |image| ctx.load_texture(name.clone(), image, TextureOptions::LINEAR);
            if let Some((image, size, lap)) = first {
                card.first = Some((load(image), size, lap));
            }
            if let Some((at, image)) = live.filter(|_| card.since.is_some()) {
                match &mut card.live {
                    Some((was, texture)) if *was != at => {
                        texture.set(image, TextureOptions::LINEAR);
                        *was = at;
                    }
                    Some(_) => {}
                    none => *none = Some((at, load(image))),
                }
            }
        }
    }
}

fn cards_thread(ctx: &egui::Context) -> (Sender<CardWork>, Receiver<CardDone>) {
    let (work, todo) = channel::<CardWork>();
    let (tx, done) = channel();
    let ctx = ctx.clone();
    let run = move || {
        let mut open: Option<(std::path::PathBuf, Player, Facts)> = None;
        while let Ok(work) = todo.recv() {
            let made = match work {
                CardWork::Format(file) => {
                    let bytes = file_bytes(&file).ok();
                    let format = bytes.and_then(|bytes| gafira_io_motion::format_of(&bytes));
                    CardDone::Format(file, format)
                }
                CardWork::First(file) => {
                    let first = first_of(&file);
                    CardDone::First(file, first)
                }
                CardWork::Frame(file, at) => {
                    if open.as_ref().is_none_or(|(of, ..)| *of != file) {
                        open = file_bytes(&file)
                            .ok()
                            .and_then(|bytes| Player::open(&bytes, None).ok())
                            .map(|player| {
                                let facts = Facts::of(&player);
                                (file.clone(), player, facts)
                            });
                    }
                    let frame = open.as_mut().and_then(|(_, player, facts)| {
                        let at = facts.frame(at);
                        Some((at, pixels(&player.draw(at, Some(CARD_SIDE)).ok()?)))
                    });
                    CardDone::Frame(file, frame)
                }
            };
            if tx.send(made).is_err() {
                return;
            }
            ctx.request_repaint();
        }
    };
    if let Err(error) = std::thread::Builder::new()
        .name("gafira-library-motion".to_owned())
        .spawn(run)
    {
        eprintln!("library: {error}");
    }
    (work, done)
}

fn pixels(picture: &Picture) -> ColorImage {
    let size = [picture.width as usize, picture.height as usize];
    ColorImage::from_rgba_premultiplied(size, &picture.rgba)
}

fn first_of(file: &std::path::Path) -> Option<FirstOf> {
    let bytes = file_bytes(file).ok()?;
    match Player::open(&bytes, None) {
        Ok(mut player) => {
            let image = pixels(&player.draw(0, Some(CARD_SIDE)).ok()?);
            let info = player.info();
            Some((image, info.size, Some(info.cycle_us)))
        }
        Err(_) => {
            let picture = gafira_io_motion::still_gif(&bytes).ok()?;
            Some((pixels(&picture), (picture.width, picture.height), None))
        }
    }
}

/// The bytes of `file`, unless it is larger than what is let in.
pub(crate) fn file_bytes(file: &std::path::Path) -> Result<Arc<[u8]>, MotionError> {
    let broken = |error: std::io::Error| MotionError::Corrupt(error.to_string());
    let size = std::fs::metadata(file).map_err(broken)?.len();
    if size > gafira_io_motion::MAX_FILE as u64 {
        return Err(MotionError::TooLarge);
    }
    Ok(std::fs::read(file).map_err(broken)?.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn motion(cycle_ms: u64) -> Motion {
        let source = AssetRef::new(ContentHash([1; 32]));
        Motion::new(source, cycle_ms * 1000, None)
    }

    const NODE: NodeId = NodeId::new(5);

    // CA-01: those without end go together, and stopping keeps the instant.
    #[test]
    fn s173_ca01_the_clocks_go_together() {
        let mut m = Motions::default();
        let lap = motion(2000);
        assert_eq!(m.instant(NODE, &lap, 10.0, false), 0);
        assert_eq!(m.instant(NODE, &lap, 10.5, false), 500_000);
        // Seen later, it is where the other is; after ten laps too.
        assert_eq!(m.instant(NodeId::new(6), &lap, 10.5, false), 500_000);
        assert_eq!(m.instant(NODE, &lap, 30.5, false), 500_000);
        m.play(NODE, false, 30.5);
        assert_eq!(m.instant(NODE, &lap, 99.0, false), 500_000);
        assert!(!m.is_playing(NODE, 99.0));
        m.seek(NODE, 200_000, 99.0);
        assert_eq!(m.instant(NODE, &lap, 100.0, false), 200_000);
        m.play(NODE, true, 100.0);
        assert_eq!(m.instant(NODE, &lap, 100.1, false), 300_000);
        m.restart(NODE, 101.0);
        assert_eq!(m.instant(NODE, &lap, 101.0, false), 0);
    }

    // RF-03: another speed keeps the instant shown; another part, if it can.
    #[test]
    fn s173_rf03_a_change_keeps_the_instant() {
        let mut m = Motions::default();
        let lap = motion(2000);
        m.instant(NODE, &lap, 0.0, false);
        let mut fast = lap.clone();
        fast.speed = 2000;
        assert_eq!(m.instant(NODE, &fast, 0.6, false), 600_000);
        assert_eq!(m.instant(NODE, &fast, 0.8, false), 1_000_000);
        let mut part = fast.clone();
        part.trim = Some((500_000, 1_500_000));
        assert_eq!(m.instant(NODE, &part, 0.8, false), 1_000_000);
        // CA-02: half a second a lap, from its start.
        assert_eq!(m.instant(NODE, &part, 1.05, false), 500_000);
        assert_eq!(m.instant(NODE, &part, 1.55, false), 500_000);
        assert_eq!(m.instant(NODE, &lap, 1.55, false), 500_000);
    }

    // One with an end starts when it is seen and stays at its last picture;
    // played again, it starts over.
    #[test]
    fn s173_rf03_one_with_an_end() {
        let mut m = Motions::default();
        m.instant(NodeId::new(9), &motion(700), 0.0, false);
        let mut twice = motion(1000);
        twice.file_plays = std::num::NonZeroU32::new(2);
        assert_eq!(m.instant(NODE, &twice, 5.0, false), 0);
        assert!(m.is_playing(NODE, 6.9));
        assert_eq!(m.instant(NODE, &twice, 8.0, false), 999_999);
        assert!(!m.is_playing(NODE, 8.0));
        m.play(NODE, true, 9.0);
        assert_eq!(m.instant(NODE, &twice, 9.25, false), 250_000);
    }

    // RF-05: with less motion they wait, and all stop at once.
    #[test]
    fn s173_rf05_less_motion_and_all_stopped() {
        let mut m = Motions::default();
        let lap = motion(1000);
        m.instant(NODE, &lap, 0.0, true);
        assert_eq!(m.instant(NODE, &lap, 0.7, true), 0);
        m.play(NODE, true, 1.0);
        assert_eq!(m.instant(NODE, &lap, 1.3, true), 300_000);
        m.hold(true, 1.3);
        assert_eq!(m.instant(NODE, &lap, 4.0, false), 300_000);
        assert_eq!(m.instant(NodeId::new(8), &lap, 4.0, false), 0);
        assert_eq!(m.instant(NodeId::new(8), &lap, 5.0, false), 0);
        m.hold(false, 5.0);
        assert_eq!(m.instant(NODE, &lap, 5.1, false), 400_000);
    }

    // §5: the pictures kept never pass their room.
    #[test]
    fn s173_ca05_the_pictures_kept_have_a_limit() {
        let mut kept = Kept::default();
        let image = Arc::new(ColorImage::filled([2048, 2048], egui::Color32::RED));
        for key in 0..40 {
            kept.put(key, Arc::clone(&image));
            kept.get(0);
        }
        assert!(kept.bytes <= KEPT_BYTES);
        assert_eq!(kept.pictures.len(), KEPT_BYTES / bytes_of(&image));
        assert!(kept.get(0).is_some() && kept.get(1).is_none() && kept.get(39).is_some());
    }
}
