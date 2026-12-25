//! Presentar en pantalla completa (spec 101): the pages of the design one at a time on the
//! whole screen, as large as they fit on a dark ground. The arrow keys, Space and a click
//! at the sides move between them; the bar at the bottom, with the page number, the arrows and the way
//! out, shows while the pointer is near the bottom edge and hides when it leaves.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use egui::{Align2, Color32, Key, Pos2, Rect, Stroke, Vec2};
use gafira_doc::{PageId, PageTransition, TransitionKind};
use gafira_engine::ExportDesk;

use crate::charts::plain;
use crate::icons::{self, Icon, Weight};
use crate::motions::{Motions, Tools};
use crate::page_match::Layers;
use crate::page_shots::Shot;
use crate::present_ink;
use crate::present_motion::Stage;
use crate::style::Theme;
use crate::text::Texts;
use crate::transitions::{self, Side};

/// How near the bottom edge, in points, the pointer shows the bar.
const REVEAL: f32 = 96.0;
/// How long the bar stays when the presentation starts, in seconds.
const INTRO: f64 = 2.5;
const BAR: f32 = 56.0;
/// The slide fades in this long once the screen has its full size, in seconds.
const FADE_IN: f64 = 0.35;
/// How long the screen size must hold still before the slide shows, in seconds.
const SETTLE: f64 = 0.12;
/// The slide shows after this long even if the window never reports full screen.
const SETTLE_MOST: f64 = 1.2;

/// Exponential-feeling ease out: fast start, soft landing.
fn ease_out(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0);
    (1.0 - (1.0 - t).powi(3)) as f32
}

/// The presentation tools (S101-08): a laser pointer and drawing over the slide.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Tool {
    #[default]
    None,
    Laser,
    Pen,
    Marker,
    Highlighter,
    Eraser,
}

impl Tool {
    fn draws(self) -> bool {
        matches!(self, Self::Pen | Self::Marker | Self::Highlighter)
    }

    fn drawing(self) -> bool {
        self.draws() || self == Self::Eraser
    }

    /// Width as a share of the slide's height, and opacity.
    fn stroke(self) -> (f32, f32) {
        match self {
            Self::Marker => (0.009, 1.0),
            Self::Highlighter => (0.028, 0.42),
            _ => (0.0035, 1.0),
        }
    }
}

/// The colours of the drawing tools, as theme tokens.
const INKS: [&str; 6] = [
    "gizmo.x",
    "primary.bg",
    "present.marker",
    "gizmo.y",
    "gizmo.z",
    "topbar.bg",
];

/// A stroke drawn over a slide, in the slide's own 0–1 coordinates, so it stays on its
/// page whatever the screen. Drawings are not saved in the design.
#[derive(Clone, Debug)]
struct Mark {
    points: Vec<Pos2>,
    ink: usize,
    tool: Tool,
    /// The picture of a translucent one.
    wash: RefCell<Option<Wash>>,
}

/// The picture of a translucent stroke: for how many points and for where
/// the slide was, in pixels, it was drawn, and where it goes.
#[derive(Clone)]
struct Wash {
    of: (usize, Rect),
    texture: egui::TextureHandle,
    at: Rect,
}

impl std::fmt::Debug for Wash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Wash").field("of", &self.of).finish()
    }
}

impl Mark {
    fn new(at: Pos2, ink: usize, tool: Tool) -> Self {
        Self {
            points: vec![at],
            ink,
            tool,
            wash: RefCell::new(None),
        }
    }

    /// Paints it `width` points wide over the `slide`; drawn again only when
    /// it grows or the slide changes size.
    fn paint_wash(&self, painter: &egui::Painter, slide: Rect, width: f32, color: Color32) {
        let ppp = painter.pixels_per_point();
        let area = slide * ppp;
        let of = (self.points.len(), area);
        let mut wash = self.wash.borrow_mut();
        if wash.as_ref().is_none_or(|w| w.of != of) {
            let points: Vec<Pos2> = self
                .points
                .iter()
                .map(|p| area.min + Vec2::new(p.x * area.width(), p.y * area.height()))
                .collect();
            let line = present_ink::drawn(&points, width * ppp);
            *wash = present_ink::wash(&line, width * ppp, area).map(|(image, at)| Wash {
                of,
                texture: painter.ctx().load_texture(
                    "present.wash",
                    image,
                    egui::TextureOptions::LINEAR,
                ),
                at: at / ppp,
            });
        }
        if let Some(wash) = wash.as_ref() {
            painter.image(wash.texture.id(), wash.at, transitions::WHOLE, color);
        }
    }
}

/// How long the laser leaves a trail, in seconds.
const TRAIL: f64 = 0.35;
/// How far apart, in points, the places the laser keeps of its trail are.
const TRAIL_STEP: f32 = 3.0;
/// How far the eraser reaches, in points.
const RUBBER: f32 = 14.0;
/// The tools in hand are drawn this much larger than in the editor: they are
/// seen from afar.
const HAND: f32 = 1.6;

/// The disc under the pointer while it moves: its radius, how long it takes to
/// come and to go, and how long the pointer must rest for it to go, in seconds.
const HALO: f32 = 24.0;
const HALO_IN: f32 = 0.12;
const HALO_OUT: f32 = 0.4;
const HALO_REST: f64 = 0.12;

/// The disc after `dt` seconds, from 0, gone, to 1, whole.
fn halo_after(halo: f32, moving: bool, dt: f32) -> f32 {
    let change = if moving { dt / HALO_IN } else { -dt / HALO_OUT };
    (halo + change).clamp(0.0, 1.0)
}

/// Which way a click at `x` turns the page: back in the left quarter of the
/// screen, on in the right one, when there is a page there.
fn way_at(x: f32, screen: Rect, index: usize, pages: usize) -> Option<isize> {
    let along = (x - screen.left()) / screen.width();
    if along < 0.25 && index > 0 {
        Some(-1)
    } else if along > 0.75 && index + 1 < pages {
        Some(1)
    } else {
        None
    }
}

/// The arrow that takes the place of the cursor at the sides: dark with a
/// light edge, so that it is seen on any page. Drawn once in the pixels of
/// the screen, each part whole, so its edges are clean.
struct WayMark {
    way: isize,
    ppp: f32,
    /// The light edge and the arrow, and where each goes from the pointer, in
    /// pixels.
    parts: Vec<(egui::TextureHandle, Rect)>,
}

impl WayMark {
    fn new(ctx: &egui::Context, way: isize) -> Self {
        let ppp = ctx.pixels_per_point();
        let point = |x: f32, y: f32| Pos2::new(x * way as f32, y) * ppp;
        let tip = point(11.0, 0.0);
        // In one go: along the shaft and over both sides of the head.
        let arrow = [
            point(-11.0, 0.0),
            tip,
            point(2.5, -8.5),
            tip,
            point(2.5, 8.5),
        ];
        let area = Rect::from_center_size(Pos2::ZERO, Vec2::splat(64.0 * ppp));
        let parts = [7.0, 3.0]
            .into_iter()
            .filter_map(|width| present_ink::wash(&arrow, width * ppp, area))
            .map(|(image, at)| {
                let options = egui::TextureOptions::LINEAR;
                (ctx.load_texture("present.way", image, options), at)
            })
            .collect();
        Self { way, ppp, parts }
    }

    fn paint(&self, painter: &egui::Painter, theme: &Theme, at: Pos2) {
        // On whole pixels, or it would be blurred.
        let at = (at.to_vec2() * self.ppp).round();
        for ((texture, part), color) in self
            .parts
            .iter()
            .zip([Color32::WHITE, theme.c("topbar.bg")])
        {
            let place = part.translate(at) / self.ppp;
            painter.image(texture.id(), place, transitions::WHOLE, color);
        }
    }
}

/// Where the pointer passed in this frame, in order: a fast hand moves
/// several times between two frames.
fn passed(ctx: &egui::Context) -> Vec<Pos2> {
    ctx.input(|i| {
        let moved = i.events.iter().filter_map(|e| match e {
            egui::Event::PointerMoved(p) => Some(*p),
            _ => None,
        });
        let mut all: Vec<Pos2> = moved.collect();
        if all.is_empty() {
            all.extend(i.pointer.hover_pos());
        }
        all
    })
}

/// The change with which each page comes in, and the colours of its bands.
pub(crate) type Change = Option<(PageTransition, [Color32; 4])>;

/// A change of page under way.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Turning {
    /// The pages before and after in the design: going back plays it the
    /// other way round.
    pair: (usize, usize),
    back: bool,
    since: f64,
    change: PageTransition,
    bands: [Color32; 4],
}

impl Turning {
    /// How far the change is at `now`, from the page before, 0, to the one
    /// after, 1.
    fn at(&self, now: f64) -> f32 {
        let t = ((now - self.since) / self.change.seconds).clamp(0.0, 1.0) as f32;
        if self.back { 1.0 - t } else { t }
    }

    fn over(&self, now: f64) -> bool {
        now - self.since >= self.change.seconds
    }
}

/// What the presentation asks of the editor.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Asks {
    /// Leave the presentation.
    pub(crate) exit: bool,
}

/// An open presentation: the pages in order, the one shown, and their pictures by size.
pub(crate) struct Presenting {
    pub(crate) pages: Vec<PageId>,
    pub(crate) index: usize,
    started: Option<f64>,
    /// The pages are drawn on threads of their own, one at a time, and only
    /// the ones beside the page shown are kept.
    desk: Option<Arc<ExportDesk>>,
    changes: Vec<Change>,
    pictures: BTreeMap<(PageId, u32, u32), egui::TextureHandle>,
    failed: BTreeSet<PageId>,
    shot: Option<Shot<(PageId, u32, u32)>>,
    /// What moves in «Animar grupo», by the pages it is between.
    layers: BTreeMap<(usize, usize), Layers>,
    /// What draws the images that move, and the page shown taken apart for
    /// them (spec 173).
    tools: Option<Tools>,
    motions: Motions,
    stage: Option<Stage>,
    /// The window was not full screen before: put it back on leaving.
    pub(crate) was_windowed: bool,
    /// The window was already asked to go full screen.
    pub(crate) opened: bool,
    /// When the presentation opened, and the last screen size and since when it holds.
    opened_at: Option<f64>,
    settling: Option<(Vec2, f64)>,
    /// When the screen reached its full size: the slide fades in from then.
    ready_at: Option<f64>,
    /// The page on the screen, and the change under way.
    shown: usize,
    turning: Option<Turning>,
    /// The tool in hand, the ink, the drawings of each page, the stroke under way and the
    /// laser's recent positions.
    pub(crate) tool: Tool,
    ink: usize,
    marks: BTreeMap<usize, Vec<Mark>>,
    stroke: Option<Mark>,
    trail: Vec<(Pos2, f64)>,
    /// Where the pointer was last and since when, and how much of the disc
    /// under it is seen.
    rested: Option<(Pos2, f64)>,
    halo: f32,
    /// The arrow of the side the pointer is in.
    way_mark: Option<WayMark>,
}

impl Presenting {
    /// A presentation of `pages` from `start` (the current page when it is among them).
    pub(crate) fn new(pages: Vec<PageId>, start: Option<PageId>, was_windowed: bool) -> Self {
        let index = start
            .and_then(|s| pages.iter().position(|p| *p == s))
            .unwrap_or(0);
        Self {
            pages,
            index,
            started: None,
            desk: None,
            changes: Vec::new(),
            pictures: BTreeMap::new(),
            failed: BTreeSet::new(),
            shot: None,
            layers: BTreeMap::new(),
            tools: None,
            motions: Motions::default(),
            stage: None,
            was_windowed,
            opened: false,
            opened_at: None,
            settling: None,
            ready_at: None,
            shown: index,
            turning: None,
            tool: Tool::None,
            ink: 0,
            marks: BTreeMap::new(),
            stroke: None,
            trail: Vec::new(),
            rested: None,
            halo: 0.0,
            way_mark: None,
        }
    }

    /// What draws the pages, and how each one comes in.
    pub(crate) fn with_changes(mut self, desk: Arc<ExportDesk>, changes: Vec<Change>) -> Self {
        self.desk = Some(desk);
        self.changes = changes;
        self
    }

    /// What draws the images that move (spec 173).
    pub(crate) fn with_motion(mut self, tools: Tools) -> Self {
        self.tools = Some(tools);
        self
    }

    /// Goes from the page shown to the current one: with the change of the
    /// page that comes in, or of the one that is left when going back
    /// (S172-08); at once without one.
    fn turn(&mut self, now: f64) {
        let (from, to) = (self.shown, self.index);
        self.shown = to;
        // Its images start again the next time it comes in.
        self.stage = None;
        self.motions.rewind();
        // The pictures of the drawings of the page that is left.
        for mark in self.marks.get(&from).into_iter().flatten() {
            mark.wash.replace(None);
        }
        let back = to < from;
        let change = self.changes.get(from.max(to)).copied().flatten();
        self.turning = change
            .filter(|_| from != to)
            .map(|(change, bands)| Turning {
                pair: (from.min(to), from.max(to)),
                back,
                since: now,
                change,
                bands,
            });
    }

    /// Draws what is missing round the current page, one thing at a time, and
    /// forgets what is far from it.
    fn follow(&mut self, ctx: &egui::Context, fit: (u32, u32)) {
        if let Some(image) = self.shot.as_ref().and_then(Shot::poll)
            && let Some(shot) = self.shot.take()
        {
            match image {
                Some(image) => {
                    let name = format!("present-{:?}", shot.of.0);
                    let texture = ctx.load_texture(name, image, egui::TextureOptions::LINEAR);
                    self.pictures.insert(shot.of, texture);
                }
                None => {
                    self.failed.insert(shot.of.0);
                }
            }
        }
        for layers in self.layers.values_mut() {
            layers.poll(ctx);
        }
        let (at, shown) = (self.index, self.shown);
        let turning = self.turning.map(|t| t.pair);
        let near = |i: usize| {
            i.abs_diff(at) <= 1 || i == shown || turning.is_some_and(|(a, b)| i == a || i == b)
        };
        let kept: BTreeSet<PageId> = (0..self.pages.len())
            .filter(|i| near(*i))
            .map(|i| self.pages[i])
            .collect();
        self.pictures
            .retain(|(id, w, h), _| (*w, *h) == fit && kept.contains(id));
        self.layers.retain(|(a, b), _| near(*a) && near(*b));
        if self.shot.is_some() || self.layers.values().any(Layers::drawing) {
            return;
        }
        let Some(desk) = self.desk.clone() else {
            return;
        };
        let wanted = [Some(at), at.checked_add(1), at.checked_sub(1)];
        for page in wanted
            .into_iter()
            .flatten()
            .filter_map(|i| self.pages.get(i))
        {
            let key = (*page, fit.0, fit.1);
            if !self.pictures.contains_key(&key) && !self.failed.contains(page) {
                self.shot = Shot::start(ctx, desk, *page, fit, key);
                if self.shot.is_none() {
                    self.failed.insert(*page);
                }
                return;
            }
        }
        for to in [at.saturating_add(1), at] {
            let moves = matches!(self.changes.get(to),
                Some(Some((change, _))) if change.kind == TransitionKind::Match);
            if !moves || to == 0 || self.layers.contains_key(&(to - 1, to)) {
                continue;
            }
            let pages = (self.pages[to - 1], self.pages[to]);
            let layers = Layers::start(ctx, &desk, pages, fit);
            self.layers.insert((to - 1, to), layers);
            return;
        }
    }

    /// Moves `by` pages, staying within the first and the last.
    pub(crate) fn go(&mut self, by: isize) {
        let last = self.pages.len().saturating_sub(1) as isize;
        self.index = (self.index as isize + by).clamp(0, last) as usize;
    }

    pub(crate) fn current(&self) -> Option<PageId> {
        self.pages.get(self.index).copied()
    }

    /// The keys of the presentation (S101-04): next with Right, Down, Space, Page Down and
    /// Enter; back with Left, Up, Page Up and Backspace; Home and End; Esc leaves.
    pub(crate) fn keys(&mut self, ctx: &egui::Context) -> Asks {
        let mut asks = Asks::default();
        ctx.input(|i| {
            for key in [
                Key::ArrowRight,
                Key::ArrowDown,
                Key::Space,
                Key::PageDown,
                Key::Enter,
            ] {
                if i.key_pressed(key) {
                    self.go(1);
                }
            }
            for key in [Key::ArrowLeft, Key::ArrowUp, Key::PageUp, Key::Backspace] {
                if i.key_pressed(key) {
                    self.go(-1);
                }
            }
            if i.key_pressed(Key::Home) {
                self.index = 0;
            }
            if i.key_pressed(Key::End) {
                self.index = self.pages.len().saturating_sub(1);
            }
            // Tools: L laser, D draw, E eraser, C clears the page's drawings.
            let toggle = |now: Tool, to: Tool| if now == to { Tool::None } else { to };
            if i.key_pressed(Key::L) {
                self.tool = toggle(self.tool, Tool::Laser);
            }
            if i.key_pressed(Key::D) {
                self.tool = if self.tool.draws() {
                    Tool::None
                } else {
                    Tool::Pen
                };
            }
            if i.key_pressed(Key::E) {
                self.tool = toggle(self.tool, Tool::Eraser);
            }
            if i.key_pressed(Key::C) {
                self.marks.remove(&self.index);
            }
            // Esc puts the tool down first, then leaves.
            if i.key_pressed(Key::Escape) {
                if self.tool == Tool::None {
                    asks.exit = true;
                } else {
                    self.tool = Tool::None;
                }
            }
        });
        asks
    }

    /// Removes the drawings of the current page that pass within `reach` of `at`
    /// (slide coordinates).
    fn erase(&mut self, at: Pos2, reach: Vec2) {
        if let Some(marks) = self.marks.get_mut(&self.index) {
            marks.retain(|m| {
                !m.points
                    .iter()
                    .any(|p| ((p.x - at.x) / reach.x).hypot((p.y - at.y) / reach.y) < 1.0)
            });
        }
    }

    /// Draws the presentation over the whole window.
    pub(crate) fn show(&mut self, ctx: &egui::Context, theme: &Theme, texts: &Texts) -> Asks {
        let mut asks = self.keys(ctx);
        let now = ctx.input(|i| i.time);
        let screen = ctx.content_rect();
        let ppp = ctx.pixels_per_point();

        // While the window grows to the whole screen only the dark ground shows, so the
        // slide never jumps from the window's size to the screen's (S101-06).
        let opened_at = *self.opened_at.get_or_insert(now);
        if self.ready_at.is_none() {
            let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
            let held = match self.settling {
                Some((size, since)) if size == screen.size() => now - since,
                _ => {
                    self.settling = Some((screen.size(), now));
                    0.0
                }
            };
            if (full && held >= SETTLE) || now - opened_at >= SETTLE_MOST {
                self.ready_at = Some(now);
                self.started = Some(now);
            }
        }
        let Some(ready_at) = self.ready_at else {
            egui::Area::new(egui::Id::new("present.stage"))
                .order(egui::Order::Foreground)
                .fixed_pos(screen.min)
                .show(ctx, |ui| {
                    let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 0.0, theme.c("present.bg"));
                });
            ctx.request_repaint();
            return asks;
        };
        let started = self.started.unwrap_or(ready_at);
        let fit = (
            (screen.width() * ppp) as u32,
            (screen.height() * ppp) as u32,
        );

        self.follow(ctx, fit);
        // The page changes once its picture is there (S101-07, S172-08).
        let ready = |p: &Self| {
            p.current().is_none_or(|page| {
                p.pictures.contains_key(&(page, fit.0, fit.1)) || p.failed.contains(&page)
            })
        };
        if self.index != self.shown && ready(self) {
            self.turn(now);
        }
        if self.turning.is_some_and(|turning| turning.over(now)) {
            self.turning = None;
        }
        // The images that move, once the page is in its place (spec 173).
        if let Some(tools) = self.tools.take() {
            self.motions.ready(ctx, || tools);
        }
        self.motions.pump(ctx);
        let of = self.pages.get(self.shown).map(|page| (*page, fit.0, fit.1));
        if self.turning.is_none()
            && let (Some(of), Some(desk)) = (of, self.desk.as_ref())
            && self.pictures.contains_key(&of)
            && self.stage.as_ref().is_none_or(|stage| stage.of != of)
        {
            self.stage = Some(Stage::new(ctx, desk, of));
        }
        let fade = ease_out((now - ready_at) / FADE_IN);
        if fade < 1.0 || self.turning.is_some() {
            ctx.request_repaint();
        }

        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let near_bottom = pointer.is_some_and(|p| p.y > screen.bottom() - REVEAL);
        let bar_shown = near_bottom || now - started < INTRO;
        // Drawn again once more, to hide the bar; at rest it draws nothing.
        let left = INTRO - (now - started);
        if left > 0.0 {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left + 0.01));
        }

        egui::Area::new(egui::Id::new("present.stage"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
                let painter = ui.painter();
                painter.rect_filled(rect, 0.0, theme.c("present.bg"));
                let place = |texture: &egui::TextureHandle| {
                    let size = texture.size_vec2() / ppp;
                    let k = (rect.width() / size.x).min(rect.height() / size.y);
                    Rect::from_center_size(rect.center(), size * k)
                };
                let picture_of = |index: usize| {
                    self.pages
                        .get(index)
                        .and_then(|p| self.pictures.get(&(*p, fit.0, fit.1)))
                };
                let current = picture_of(self.shown);
                let sides = self.turning.and_then(|turning| {
                    let side = |i| picture_of(i).map(|t| Side::new(t.id(), place(t)));
                    Some((turning, side(turning.pair.0)?, side(turning.pair.1)?))
                });
                if let Some((turning, a, b)) = sides {
                    let t = turning.at(now);
                    let moved = turning.change.kind == TransitionKind::Match
                        && self
                            .layers
                            .get(&turning.pair)
                            .is_some_and(|layers| layers.paint(painter, t, (a.rect, b.rect)));
                    if !moved {
                        transitions::paint(painter, &turning.change, t, (a, b), turning.bands);
                    }
                } else if let Some(texture) = current {
                    let tint = Color32::WHITE.gamma_multiply(fade);
                    let at = place(texture);
                    let moved = match (self.stage.as_mut(), self.desk.as_ref()) {
                        (Some(stage), Some(desk)) => {
                            let with = (&mut self.motions, desk.document());
                            stage.paint(ctx, painter, with, (at, tint), now)
                        }
                        _ => false,
                    };
                    if !moved {
                        painter.image(texture.id(), at, transitions::WHOLE, tint);
                    }
                }
                // Where the slide is on the screen, for the drawings (S101-08).
                let slide = current.filter(|_| self.shown == self.index).map(place);
                let on_bar = bar_shown && pointer.is_some_and(|p| p.y > rect.bottom() - BAR - 60.0);
                if let Some(slide) = slide {
                    let to_uv = |p: Pos2| {
                        Pos2::new(
                            (p.x - slide.left()) / slide.width(),
                            (p.y - slide.top()) / slide.height(),
                        )
                    };
                    let to_screen =
                        |p: Pos2| slide.min + Vec2::new(p.x * slide.width(), p.y * slide.height());
                    let tool = self.tool;
                    if tool.draws() && !on_bar {
                        // From where it was pressed, not from where the drag was noticed.
                        if response.drag_started()
                            && let Some(p) = ctx.input(|i| i.pointer.press_origin()).or(pointer)
                        {
                            self.stroke = Some(Mark::new(to_uv(p), self.ink, tool));
                        }
                        if response.dragged()
                            && let Some(stroke) = self.stroke.as_mut()
                        {
                            for uv in passed(ctx).into_iter().map(to_uv) {
                                let last = stroke.points.last();
                                if last.is_none_or(|l| (*l - uv).length() > 0.0015) {
                                    stroke.points.push(uv);
                                }
                            }
                        }
                        if response.drag_stopped()
                            && let Some(stroke) = self.stroke.take()
                        {
                            self.marks.entry(self.index).or_default().push(stroke);
                        }
                    }
                    if tool == Tool::Eraser
                        && !on_bar
                        && (response.dragged() || response.clicked())
                        && let Some(p) = pointer
                    {
                        let reach = Vec2::new(RUBBER / slide.width(), RUBBER / slide.height());
                        self.erase(to_uv(p), reach);
                    }
                    // The drawings of this page, while no change of page is under way.
                    if self.turning.is_none() {
                        let all = self
                            .marks
                            .get(&self.index)
                            .into_iter()
                            .flatten()
                            .chain(self.stroke.as_ref());
                        for mark in all {
                            let (width, alpha) = mark.tool.stroke();
                            let color = theme
                                .c(INKS[mark.ink % INKS.len()])
                                .gamma_multiply(alpha * fade);
                            let w = (width * slide.height()).max(1.5);
                            if alpha < 1.0 {
                                mark.paint_wash(painter, slide, w, color);
                                continue;
                            }
                            let points: Vec<Pos2> =
                                mark.points.iter().map(|p| to_screen(*p)).collect();
                            let line = present_ink::drawn(&points, w);
                            painter.add(present_ink::line(&line, w, color, 1.0 / ppp));
                        }
                    }
                }
                // The laser: a bright dot with a short fading trail.
                if self.tool == Tool::Laser && !on_bar {
                    for p in passed(ctx) {
                        let last = self.trail.last();
                        if last.is_none_or(|(l, _)| (*l - p).length() >= TRAIL_STEP) {
                            self.trail.push((p, now));
                        }
                    }
                    self.trail.retain(|(_, t)| now - *t < TRAIL);
                    let red = theme.c("gizmo.x");
                    let mut path: Vec<Pos2> = self.trail.iter().map(|(p, _)| *p).collect();
                    path.extend(pointer);
                    let path = present_ink::smooth(&path);
                    painter.add(present_ink::tail(&path, 9.0, red, 1.0 / ppp));
                    if let Some(p) = pointer {
                        painter.circle_filled(p, 16.0, red.gamma_multiply(0.18));
                        painter.circle_filled(p, 10.0, red.gamma_multiply(0.35));
                        painter.circle_filled(p, 6.0, red);
                        painter.circle_filled(p, 2.5, Color32::WHITE.gamma_multiply(0.85));
                    }
                    // Still, it draws nothing more.
                    if !self.trail.is_empty() {
                        ctx.request_repaint();
                    }
                } else {
                    self.trail.clear();
                }
                // With no tool in hand a click at a side turns the page that
                // way, when there is one; the pointer says so. Anywhere else
                // it does nothing (S101-09).
                let free = pointer.filter(|_| !on_bar && self.tool == Tool::None);
                let way = free.and_then(|p| way_at(p.x, rect, self.index, self.pages.len()));
                if let Some(at) = free {
                    self.paint_halo(painter, theme, at, now);
                } else {
                    self.halo = 0.0;
                }
                if let (Some(at), Some(way)) = (free, way) {
                    let same = |m: &WayMark| m.way == way && m.ppp == ppp;
                    if !self.way_mark.as_ref().is_some_and(same) {
                        self.way_mark = Some(WayMark::new(ctx, way));
                    }
                    if let Some(mark) = &self.way_mark {
                        mark.paint(painter, theme, at);
                    }
                }
                if let Some(way) = way.filter(|_| response.clicked()) {
                    self.go(way);
                }
                let cursor = match self.tool {
                    _ if on_bar => None,
                    // The laser and the tools are drawn in place of it.
                    t if t != Tool::None => Some(egui::CursorIcon::None),
                    // The arrow of the side is.
                    _ if way.is_some() => Some(egui::CursorIcon::None),
                    _ => None,
                };
                if let Some(cursor) = cursor {
                    ctx.set_cursor_icon(cursor);
                }
                if self.tool.drawing()
                    && !on_bar
                    && let Some(at) = pointer
                {
                    let tall = slide.map_or(rect.height(), |s| s.height());
                    self.paint_hand(painter, theme, at, tall);
                }
            });

        if bar_shown {
            asks.exit |= self.bar(ctx, theme, texts, screen);
        }
        asks
    }

    /// The disc under the pointer at `at`: whole while it moves, smaller and
    /// fainter once it rests, until it is gone and nothing more is drawn.
    fn paint_halo(&mut self, painter: &egui::Painter, theme: &Theme, at: Pos2, now: f64) {
        let since = match self.rested {
            Some((last, since)) if last == at => since,
            // Where it was found is not a move.
            None => now - HALO_REST,
            Some(_) => now,
        };
        self.rested = Some((at, since));
        let moving = now - since < HALO_REST;
        // After a rest the first frame is a long one.
        let dt = painter.ctx().input(|i| i.stable_dt).min(0.05);
        self.halo = halo_after(self.halo, moving, dt);
        if self.halo > 0.0 {
            let color = theme.c("accent").gamma_multiply(self.halo);
            painter.circle_filled(at, HALO * self.halo, color);
            painter.ctx().request_repaint();
        }
    }

    /// The tool in hand with its point on `at`, over how much it draws or
    /// erases on a slide `tall` points high (S101-08).
    fn paint_hand(&self, painter: &egui::Painter, theme: &Theme, at: Pos2, tall: f32) {
        let ink = theme.c(INKS[self.ink % INKS.len()]);
        let brush = match self.tool {
            Tool::Pen => "fineliner",
            Tool::Marker => "marker",
            Tool::Highlighter => "highlighter",
            _ => {
                painter.circle(
                    at,
                    RUBBER,
                    Color32::WHITE.gamma_multiply(0.35),
                    Stroke::new(1.0, theme.c("text").gamma_multiply(0.6)),
                );
                crate::draw::eraser_cursor(painter, at, HAND);
                return;
            }
        };
        let (width, alpha) = self.tool.stroke();
        let reach = (width * tall / 2.0).max(1.0);
        painter.circle_filled(at, reach, ink.gamma_multiply(alpha));
        crate::draw::brush_cursor(painter, at, brush, ink, HAND);
    }

    /// The bar at the bottom: the progress, back, «n/N», next, and the way out.
    fn bar(&mut self, ctx: &egui::Context, theme: &Theme, texts: &Texts, screen: Rect) -> bool {
        let mut exit = false;
        let rect = Rect::from_min_max(Pos2::new(screen.left(), screen.bottom() - BAR), screen.max);
        egui::Area::new(egui::Id::new("present.bar"))
            .order(egui::Order::Tooltip)
            .fixed_pos(rect.min)
            .show(ctx, |ui| {
                ui.set_min_size(rect.size());
                let painter = ui.painter();
                painter.rect_filled(rect, 0.0, theme.c("topbar.bg").gamma_multiply(0.92));
                // How far through the design: a line along the top of the bar.
                let total = self.pages.len().max(1) as f32;
                let done = (self.index + 1) as f32 / total;
                let line = Rect::from_min_size(rect.min, Vec2::new(rect.width() * done, 3.0));
                painter.rect_filled(line, 0.0, theme.c("accent"));

                let fg = theme.c("topbar.fg");
                let button =
                    |ui: &mut egui::Ui, at: Rect, icon: Icon, name: &'static str, on: bool| {
                        let response = ui.interact(at, ui.id().with(name), egui::Sense::click());
                        let color = if on { fg } else { fg.gamma_multiply(0.35) };
                        if response.hovered() && on {
                            ui.painter().rect_filled(at, 8.0, theme.c("topbar.hover"));
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        icons::paint(
                            ui.painter(),
                            Rect::from_center_size(at.center(), Vec2::splat(22.0)),
                            icon,
                            Weight::Regular,
                            color,
                        );
                        response.on_hover_text(plain(texts, name)).clicked() && on
                    };
                let y = rect.center().y + 1.5;
                let left =
                    Rect::from_center_size(Pos2::new(rect.left() + 36.0, y), Vec2::splat(40.0));
                if button(
                    ui,
                    left,
                    Icon::CaretLeft,
                    "present.previous",
                    self.index > 0,
                ) {
                    self.go(-1);
                }
                ui.painter().text(
                    Pos2::new(rect.left() + 80.0, y),
                    Align2::CENTER_CENTER,
                    format!("{}/{}", self.index + 1, self.pages.len()),
                    theme.font("ui-label"),
                    fg,
                );
                let right =
                    Rect::from_center_size(Pos2::new(rect.left() + 124.0, y), Vec2::splat(40.0));
                if button(
                    ui,
                    right,
                    Icon::Submenu,
                    "present.next",
                    self.index + 1 < self.pages.len(),
                ) {
                    self.go(1);
                }
                let out =
                    Rect::from_center_size(Pos2::new(rect.right() - 36.0, y), Vec2::splat(40.0));
                ui.painter().line_segment(
                    [
                        Pos2::new(out.left() - 12.0, rect.top() + 10.0),
                        Pos2::new(out.left() - 12.0, rect.bottom() - 10.0),
                    ],
                    Stroke::new(1.0, fg.gamma_multiply(0.25)),
                );
                if button(ui, out, Icon::CornersIn, "present.exit", true) {
                    exit = true;
                }
                // The tools, left of the way out (S101-08).
                let toggle =
                    |ui: &mut egui::Ui, at: Rect, icon: Icon, name: &'static str, on: bool| {
                        if on {
                            ui.painter().rect_filled(at, 8.0, theme.c("primary.bg"));
                        }
                        let response = ui.interact(at, ui.id().with(name), egui::Sense::click());
                        if response.hovered() {
                            if !on {
                                ui.painter().rect_filled(at, 8.0, theme.c("topbar.hover"));
                            }
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let color = if on { theme.c("primary.fg") } else { fg };
                        icons::paint(
                            ui.painter(),
                            Rect::from_center_size(at.center(), Vec2::splat(22.0)),
                            icon,
                            Weight::Regular,
                            color,
                        );
                        response.on_hover_text(plain(texts, name)).clicked()
                    };
                let slot = |n: f32| {
                    Rect::from_center_size(
                        Pos2::new(out.left() - 36.0 - n * 46.0, y),
                        Vec2::splat(40.0),
                    )
                };
                if toggle(
                    ui,
                    slot(0.0),
                    Icon::PenTool,
                    "present.draw",
                    self.tool.drawing(),
                ) {
                    self.tool = if self.tool.drawing() {
                        Tool::None
                    } else {
                        Tool::Pen
                    };
                }
                if toggle(
                    ui,
                    slot(1.0),
                    Icon::Laser,
                    "present.laser",
                    self.tool == Tool::Laser,
                ) {
                    self.tool = if self.tool == Tool::Laser {
                        Tool::None
                    } else {
                        Tool::Laser
                    };
                }
                let has_marks = self.marks.get(&self.index).is_some_and(|m| !m.is_empty());
                if has_marks && toggle(ui, slot(2.0), Icon::ClearMarks, "present.clear", false) {
                    self.marks.remove(&self.index);
                }
                // The drawing tools and inks, over the draw button.
                if self.tool.drawing() {
                    let anchor = slot(0.0);
                    let width = 4.0 * 44.0 + 6.0 * 30.0 + 40.0;
                    let at = Pos2::new(
                        (anchor.right() - width).max(screen.left() + 8.0),
                        rect.top() - 64.0,
                    );
                    egui::Area::new(egui::Id::new("present.tools"))
                        .order(egui::Order::Tooltip)
                        .fixed_pos(at)
                        .show(ui.ctx(), |ui| {
                            egui::Frame::NONE
                                .fill(theme.c("topbar.bg"))
                                .corner_radius(12)
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        for (tool, icon, name) in [
                                            (Tool::Pen, Icon::PenTool, "present.pen"),
                                            (Tool::Marker, Icon::MarkerTool, "present.marker"),
                                            (
                                                Tool::Highlighter,
                                                Icon::Highlighter,
                                                "present.highlighter",
                                            ),
                                            (Tool::Eraser, Icon::EraserTool, "present.eraser"),
                                        ] {
                                            let (r, _) = ui.allocate_exact_size(
                                                Vec2::splat(40.0),
                                                egui::Sense::hover(),
                                            );
                                            if toggle(ui, r, icon, name, self.tool == tool) {
                                                self.tool = tool;
                                            }
                                        }
                                        ui.add_space(8.0);
                                        for (i, token) in INKS.iter().enumerate() {
                                            let (r, response) = ui.allocate_exact_size(
                                                Vec2::splat(26.0),
                                                egui::Sense::click(),
                                            );
                                            let on = self.ink == i;
                                            ui.painter().circle_filled(
                                                r.center(),
                                                if on { 11.0 } else { 9.0 },
                                                theme.c(token),
                                            );
                                            if on {
                                                ui.painter().circle_stroke(
                                                    r.center(),
                                                    13.0,
                                                    Stroke::new(2.0, fg),
                                                );
                                            } else if *token == "topbar.bg" {
                                                ui.painter().circle_stroke(
                                                    r.center(),
                                                    9.0,
                                                    Stroke::new(1.0, fg.gamma_multiply(0.5)),
                                                );
                                            }
                                            if response.hovered() {
                                                ui.ctx().set_cursor_icon(
                                                    egui::CursorIcon::PointingHand,
                                                );
                                            }
                                            if response
                                                .on_hover_text(plain(texts, "present.color"))
                                                .clicked()
                                            {
                                                self.ink = i;
                                                if self.tool == Tool::Eraser {
                                                    self.tool = Tool::Pen;
                                                }
                                            }
                                        }
                                    });
                                });
                        });
                }
            });
        exit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages(n: u64) -> Vec<PageId> {
        (1..=n).map(PageId::new).collect()
    }

    // S101-03: it starts on the current page and moves page by page within the design.
    #[test]
    fn s101_03_it_moves_within_the_pages() {
        let mut p = Presenting::new(pages(5), Some(PageId::new(3)), true);
        assert_eq!(p.index, 2);
        p.go(1);
        p.go(1);
        p.go(1);
        assert_eq!(p.index, 4, "stays on the last page");
        p.go(-10);
        assert_eq!(p.index, 0, "stays on the first page");
        let q = Presenting::new(pages(2), Some(PageId::new(9)), false);
        assert_eq!(q.index, 0, "an unknown page starts at the first");
        let mut drawn = Presenting::new(pages(2), None, false);
        drawn
            .marks
            .insert(0, vec![Mark::new(Pos2::new(0.5, 0.5), 0, Tool::Pen)]);
        drawn.erase(Pos2::new(0.9, 0.9), Vec2::splat(0.05));
        assert_eq!(
            drawn.marks[&0].len(),
            1,
            "far from the stroke nothing is erased"
        );
        drawn.erase(Pos2::new(0.51, 0.5), Vec2::splat(0.05));
        assert!(drawn.marks[&0].is_empty(), "near it the stroke goes");
        let empty = Presenting::new(Vec::new(), None, false);
        assert_eq!(empty.current(), None);
    }
    // S101-09: the sides turn the page their way, when there is one.
    #[test]
    fn s101_09_the_sides_say_which_way_a_click_goes() {
        let screen = Rect::from_min_size(Pos2::new(100.0, 0.0), Vec2::new(1000.0, 500.0));
        let way = |x, index| way_at(x, screen, index, 3);
        assert_eq!((way(120.0, 1), way(1080.0, 1)), (Some(-1), Some(1)));
        assert_eq!((way(340.0, 1), way(360.0, 1)), (Some(-1), None));
        assert_eq!((way(840.0, 1), way(860.0, 1)), (None, Some(1)));
        assert_eq!((way(120.0, 0), way(1080.0, 2)), (None, None));
    }

    // S101-09: the disc comes while the pointer moves and goes when it rests.
    #[test]
    fn s101_09_the_disc_goes_when_the_pointer_rests() {
        let whole = (0..20).fold(0.0, |h, _| halo_after(h, true, 0.016));
        assert!((whole - 1.0).abs() < 1e-6);
        let less = halo_after(whole, false, 0.1);
        assert!(less < 1.0 && less > 0.0, "little by little");
        let gone = (0..60).fold(less, |h, _| halo_after(h, false, 0.016));
        assert!(gone.abs() < 1e-6);
    }

    #[test]
    fn s172_08_a_page_comes_in_with_its_own_change_and_leaves_with_it_reversed() {
        let mut p = Presenting::new(pages(3), None, true);
        let change = |kind| Some((PageTransition::new(kind), [Color32::RED; 4]));
        p.changes = vec![
            change(TransitionKind::Swing),
            change(TransitionKind::Slide),
            None,
        ];
        p.go(1);
        p.turn(10.0);
        let turning = p.turning.expect("a change");
        assert_eq!(turning.change.kind, TransitionKind::Slide);
        assert_eq!((turning.pair, turning.back), ((0, 1), false));
        assert_eq!((turning.at(10.0), turning.at(99.0)), (0.0, 1.0));
        assert!(!turning.over(10.1) && turning.over(10.6));
        p.go(1);
        p.turn(20.0);
        assert!(p.turning.is_none(), "without one it is a cut");
        p.go(-1);
        p.turn(30.0);
        assert!(p.turning.is_none());
        // Back to the first with the change of the second, never with its own.
        p.go(-1);
        p.turn(40.0);
        let back = p.turning.expect("a change");
        assert_eq!(back.change.kind, TransitionKind::Slide);
        assert_eq!((back.at(40.0), back.at(99.0)), (1.0, 0.0));
    }
}
