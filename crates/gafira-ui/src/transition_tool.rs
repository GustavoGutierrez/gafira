//! «Transiciones» in the editor (spec 172): the panel that chooses how a page
//! takes the place of the one before it, its preview on the page and the strip
//! of pages under the canvas.
//!
//! A child module of the editor, so it reaches the editor's own state.

use std::sync::Arc;

use super::*;
use crate::page_match::Layers;
use crate::page_shots::Shot;
use crate::page_strip::{HEIGHT, StripAsk};
use crate::transitions::{self, Side};
use gafira_doc::{PageTransition, TransitionCorner, TransitionDirection, TransitionKind};

/// The panel, and the tiles in it, in points.
const WIDTH: f32 = 304.0;
const EDGE: f32 = 10.0;
const TILE: Vec2 = Vec2::new(89.0, 78.0);
const NAME: f32 = 26.0;
const APART: f32 = 8.5;
/// How long a preview rests on the new page before it starts again.
const HOLD: f64 = 0.7;

/// What the panel asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum TransitionAsk {
    /// How this page comes in.
    Set(PageId, Option<PageTransition>),
    /// The same for every page but the first.
    All(Option<PageTransition>),
}

/// The panel while it is open.
pub(super) struct TransitionPanel {
    pub(super) page: PageId,
    /// The one being changed with the hand still down.
    draft: Option<PageTransition>,
    /// What plays on the page and since when; once, or while it is pointed at.
    playing: Option<(PageTransition, f64)>,
    hovered: bool,
    preview: Preview,
}

/// The two pages as large as they are on the canvas, for the preview only:
/// they go with the panel.
#[derive(Default)]
struct Preview {
    of: Option<(Arc<Page>, Arc<Page>)>,
    pictures: [Option<egui::TextureHandle>; 2],
    tried: [bool; 2],
    shot: Option<Shot<usize>>,
    layers: Option<Layers>,
}

impl TransitionPanel {
    pub(super) fn new(page: PageId) -> Self {
        Self {
            page,
            draft: None,
            playing: None,
            hovered: false,
            preview: Preview::default(),
        }
    }
}

/// Whether `document` is made to be presented (S172-12): its pages are as
/// large as the slides of «Crear», or there are several with the shape of a
/// screen, or one has a transition.
pub(super) fn is_presentation(document: &Document) -> bool {
    let pages = document.pages();
    if pages.iter().any(|page| page.transition.is_some()) {
        return true;
    }
    let sizes = pages.iter().map(|page| page.size.to_px(document.dpi()));
    let sizes: Vec<(f64, f64)> = sizes
        .filter_map(|size| size.ok().map(|s| (s.width(), s.height())))
        .collect();
    let slide = |(w, h): &(f64, f64)| {
        let near = |a: f64, b: f64| (a - b).abs() < 1.0;
        (near(*w, 1920.0) && near(*h, 1080.0)) || (near(*w, 1024.0) && near(*h, 768.0))
    };
    let screen = |(w, h): &(f64, f64)| {
        [16.0 / 9.0, 16.0 / 10.0, 4.0 / 3.0]
            .iter()
            .any(|shape| (w / h - shape).abs() < 0.01)
    };
    !sizes.is_empty() && (sizes.iter().all(slide) || (sizes.len() > 1 && sizes.iter().all(screen)))
}

/// Four shades of the main colour of `page`: the bands of «Revelar (colores)»
/// until others are chosen.
pub(super) fn bands_of(page: &Page) -> [gafira_color::Color; 4] {
    let ground = match &page.background {
        Some(gafira_doc::PageBackground::Solid(color)) => Some(*color),
        _ => None,
    };
    let vivid = |color: &gafira_color::Color| {
        let [r, g, b, _] = canvas::picker_rgba(Some(*color));
        r.max(g).max(b) - r.min(g).min(b)
    };
    let color = ground
        .into_iter()
        .chain(design_colors(page).solid)
        .max_by_key(vivid)
        .filter(|color| vivid(color) > 24)
        .unwrap_or_else(|| crate::colors::hex(0x0018_243B));
    let [r, g, b, _] = canvas::picker_rgba(Some(color));
    // Towards black, then as it is, then towards white.
    [-0.18_f32, 0.0, 0.2, 0.4].map(|by| {
        let shade = |v: u8| {
            let v = f32::from(v) / 255.0;
            if by < 0.0 {
                v * (1.0 + by)
            } else {
                v + (1.0 - v) * by
            }
        };
        gafira_color::Color::Srgb(gafira_color::Rgba::new(shade(r), shade(g), shade(b), 1.0))
    })
}

/// The colours of the bands on the screen.
pub(super) fn bands_on_screen(change: &PageTransition, page: &Page) -> [Color32; 4] {
    if change.kind != TransitionKind::Colors {
        return [Color32::TRANSPARENT; 4];
    }
    change
        .colors
        .unwrap_or_else(|| bands_of(page))
        .map(canvas::screen_color)
}

impl Editor {
    /// The page before `page`, from which its transition starts.
    fn page_before(document: &Document, page: PageId) -> Option<&Arc<Page>> {
        let at = document.pages().iter().position(|p| p.id == page)?;
        document.pages().get(at.checked_sub(1)?)
    }

    /// The strip of pages, while it is shown.
    pub(super) fn page_strip(
        &mut self,
        ctx: &egui::Context,
        engine: &Gafira,
        (theme, texts): (&Theme, &Texts),
        document: Option<&Document>,
        asked: &mut Asked,
    ) {
        self.strip_on = document.is_some_and(|document| {
            self.strip_choice
                .unwrap_or_else(|| self.shown.pages || is_presentation(document))
        });
        let Some(document) = document.filter(|_| self.strip_on) else {
            self.transition_panel = None;
            return;
        };
        let active = self.current_page(document).map(|p| p.id);
        let desk = || engine.export().desk().ok().map(Arc::new);
        self.strip.follow(ctx, document, active, desk);
        let pages = grid_pages(document);
        let choosing = self.transition_panel.as_ref().map(|panel| panel.page);
        egui::TopBottomPanel::bottom("editor.page_strip")
            .exact_height(HEIGHT)
            .frame(
                egui::Frame::NONE
                    .fill(theme.c("workspace"))
                    .stroke(Stroke::new(1.0, theme.c("border"))),
            )
            .show(ctx, |ui| {
                asked.strip =
                    self.strip
                        .show(ui, (theme, texts), (document, &pages), (active, choosing));
            });
    }

    /// What the strip and the panel ask, each one undo step.
    pub(super) fn strip_asks(&mut self, engine: &mut Gafira, asked: &Asked) {
        if asked.strip_toggle
            && let Some(document) = engine.edit().document()
        {
            let on = !self.strip_on;
            self.strip_choice = Some(on);
            // Hiding it in a presentation says nothing of the other designs.
            if !is_presentation(&document) {
                self.shown = self.shown.with_pages(on);
                let settings = engine.settings().get().with_view(self.shown);
                if let Err(error) = engine.settings().set(settings) {
                    eprintln!("settings: {error}");
                }
            }
        }
        for ask in &asked.strip {
            match ask {
                StripAsk::Go(page) => self.go_to_page(*page),
                StripAsk::Transition(page) => {
                    let Some(document) = engine.edit().document() else {
                        return;
                    };
                    if self
                        .transition_panel
                        .take()
                        .is_some_and(|p| p.page == *page)
                    {
                        continue;
                    }
                    self.editing = None;
                    self.selected = Selection::default();
                    // The preview plays where one leaves from.
                    if let Some(before) = Self::page_before(&document, *page) {
                        self.go_to_page(before.id);
                    }
                    self.transition_panel = Some(TransitionPanel::new(*page));
                }
                StripAsk::Page(ask) => {
                    let new = engine
                        .edit()
                        .document()
                        .map(|d| PageId::new(d.next_id()))
                        .filter(|_| matches!(ask, crate::page_grid::GridAsk::AddAt(_)));
                    self.editing = None;
                    self.grid_asks(engine, std::slice::from_ref(ask));
                    let there = |id: &PageId| {
                        engine
                            .edit()
                            .document()
                            .is_some_and(|d| d.page(*id).is_some())
                    };
                    if let Some(page) = new.filter(there) {
                        self.go_to_page(page);
                    }
                }
            }
        }
        let Some(ask) = asked.transition else { return };
        let set = |page, change| {
            Box::new(SetProperty::page(
                page,
                Property::PageTransition(change),
                None,
            )) as Box<dyn Command>
        };
        let command = match ask {
            TransitionAsk::Set(page, change) => set(page, change),
            TransitionAsk::All(change) => {
                let Some(document) = engine.edit().document() else {
                    return;
                };
                let pages = document.pages().iter().skip(1);
                Box::new(Transaction::new(
                    MessageKey("transition.apply_all"),
                    pages.map(|p| set(p.id, change)).collect(),
                ))
            }
        };
        if let Err(error) = engine.edit().execute(command) {
            eprintln!("transition: {error}");
        }
    }

    /// The panel «Transiciones», at the left of the canvas `room`: over the
    /// panel beside it, so the page and its preview stay in sight.
    pub(super) fn transition_view(
        &mut self,
        ctx: &egui::Context,
        (theme, texts): (&Theme, &Texts),
        document: Option<&Document>,
        room: Rect,
        asked: &mut Asked,
    ) {
        let Some(mut panel) = self.transition_panel.take() else {
            return;
        };
        let Some(page) = document
            .filter(|d| Self::page_before(d, panel.page).is_some())
            .and_then(|d| d.page(panel.page))
        else {
            return;
        };
        // Clear of the ruler and of the handle that folds the panel.
        let ruler = if self.shown.rulers { ruler::RULER } else { 0.0 };
        let left = (room.left() - ruler - 13.0 - WIDTH).max(px(theme.tokens.size.rail) + 4.0);
        let at = Pos2::new(left, room.top() + 4.0);
        let bottom = room.bottom() + HEIGHT - 8.0;
        let now = ctx.input(|i| i.time);
        let current = panel.draft.or(page.transition);
        let mut next = current;
        let mut close = false;
        panel.hovered = false;
        let area = egui::Area::new(egui::Id::new("editor.transitions"))
            .order(egui::Order::Middle)
            .fixed_pos(at)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(theme.c("surface"))
                    .corner_radius(theme.radius_md())
                    .inner_margin(egui::Margin::ZERO)
                    .show(ui, |ui| {
                        ui.set_width(WIDTH);
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        close = header(ui, theme, texts);
                        let most = (bottom - at.y - 48.0 - 66.0).max(160.0);
                        egui::ScrollArea::vertical()
                            .id_salt("transitions")
                            .max_height(most)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                let pointed = tiles(ui, (theme, texts), page, &mut next);
                                if let Some(kind) = pointed {
                                    panel.hovered = true;
                                    let change = current.map_or_else(
                                        || PageTransition::new(kind),
                                        |c| c.turned_into(kind),
                                    );
                                    if panel.playing.is_none_or(|(c, _)| c != change) {
                                        panel.playing = Some((change, now));
                                    }
                                }
                            });
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.add_space(EDGE);
                            ui.scope(|ui| {
                                ui.set_width(WIDTH - 2.0 * EDGE);
                                ui.vertical_centered_justified(|ui| {
                                    let all = plain(texts, "transition.apply_all");
                                    if widgets::secondary(ui, theme, all).clicked() {
                                        asked.transition = Some(TransitionAsk::All(current));
                                    }
                                });
                            });
                        });
                        ui.add_space(12.0);
                    });
            });
        // A change with the hand down is one step once it is let go.
        if next != current {
            panel.draft = next;
            panel.playing = next.map(|change| (change, now));
            if next.is_none() {
                asked.transition = Some(TransitionAsk::Set(panel.page, None));
            }
        }
        if let Some(draft) = panel.draft
            && !ctx.input(|i| i.pointer.any_down())
        {
            panel.draft = None;
            if page.transition != Some(draft) {
                asked.transition = Some(TransitionAsk::Set(panel.page, Some(draft)));
            }
        }
        // The cross, Esc or a click outside; not one on the colours it opened.
        let popup = egui::Popup::is_any_open(ctx);
        let outside = ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !area.response.rect.contains(p))
        });
        close |= !popup && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        close |= !popup && outside && !self.strip.over_change;
        if close && let Some(draft) = panel.draft.filter(|d| page.transition != Some(*d)) {
            asked.transition = Some(TransitionAsk::Set(panel.page, Some(draft)));
        }
        if !close {
            self.transition_panel = Some(panel);
        }
    }

    /// The transition on the page it leaves from, as it would be seen.
    pub(super) fn paint_transition(
        &mut self,
        (painter, theme): (&egui::Painter, &Theme),
        engine: &Gafira,
        document: &Document,
        page_rects: &[(PageId, Rect)],
    ) {
        let Some(panel) = self.transition_panel.as_mut() else {
            return;
        };
        let (Some(from), Some(to)) = (
            Self::page_before(document, panel.page),
            document.pages().iter().find(|p| p.id == panel.page),
        ) else {
            return;
        };
        let Some((_, rect)) = page_rects.iter().find(|(id, _)| *id == from.id) else {
            return;
        };
        let ctx = painter.ctx().clone();
        let dpi = document.dpi();
        let (Ok(a), Ok(b)) = (from.size.to_px(dpi), to.size.to_px(dpi)) else {
            return;
        };
        let zoom = rect.width() / a.width() as f32;
        let size = Vec2::new(b.width() as f32, b.height() as f32) * zoom;
        let rects = (*rect, Rect::from_center_size(rect.center(), size));
        // No larger than what is seen of it.
        let ppp = ctx.pixels_per_point();
        let seen = rect.size().min(ctx.content_rect().size()) * ppp;
        let fit = (seen.x.max(1.0) as u32, seen.y.max(1.0) as u32);
        let wants_layers = panel
            .playing
            .is_some_and(|(change, _)| change.kind == TransitionKind::Match);
        let desk = || engine.export().desk().ok().map(Arc::new);
        panel
            .preview
            .follow(&ctx, (from, to), (fit, wants_layers), desk);
        let Some((change, since)) = panel.playing else {
            return;
        };
        let [Some(old), Some(new)] = &panel.preview.pictures else {
            // It starts once there is something to show.
            panel.playing = Some((change, ctx.input(|i| i.time)));
            return;
        };
        let layers = panel
            .preview
            .layers
            .as_ref()
            .filter(|_| change.kind == TransitionKind::Match);
        if layers.is_some_and(Layers::drawing) {
            panel.playing = Some((change, ctx.input(|i| i.time)));
            return;
        }
        let gone = ctx.input(|i| i.time) - since;
        if gone > change.seconds + HOLD {
            panel.playing = panel.hovered.then(|| (change, ctx.input(|i| i.time)));
        }
        let t = (gone / change.seconds).clamp(0.0, 1.0) as f32;
        if t < 1.0 {
            ctx.request_repaint();
        } else {
            let left = (change.seconds + HOLD - gone).max(0.0);
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left + 0.01));
        }
        // As on the whole screen, not over the page being edited.
        painter.rect_filled(rects.0.union(rects.1), 0.0, theme.c("present.bg"));
        let shown = layers.is_some_and(|layers| layers.paint(painter, t, rects));
        if !shown {
            let sides = (Side::new(old.id(), rects.0), Side::new(new.id(), rects.1));
            transitions::paint(painter, &change, t, sides, bands_on_screen(&change, to));
        }
    }
}

impl Preview {
    fn follow(
        &mut self,
        ctx: &egui::Context,
        (from, to): (&Arc<Page>, &Arc<Page>),
        (fit, layers): ((u32, u32), bool),
        desk: impl Fn() -> Option<Arc<gafira_engine::ExportDesk>>,
    ) {
        // Another transition is another page, but the same picture.
        let alike = |a: &Arc<Page>, b: &Arc<Page>| {
            Arc::ptr_eq(a, b) || (a.id == b.id && a.nodes == b.nodes && a.roots == b.roots)
        };
        match &self.of {
            Some((a, b)) if Arc::ptr_eq(a, from) && Arc::ptr_eq(b, to) => {}
            Some((a, b)) if alike(a, from) && alike(b, to) => {
                self.of = Some((Arc::clone(from), Arc::clone(to)));
            }
            _ => {
                *self = Self {
                    of: Some((Arc::clone(from), Arc::clone(to))),
                    ..Self::default()
                };
            }
        }
        if let Some(image) = self.shot.as_ref().and_then(Shot::poll)
            && let Some(shot) = self.shot.take()
        {
            self.pictures[shot.of] = image.map(|image| {
                ctx.load_texture("transition-page", image, egui::TextureOptions::LINEAR)
            });
        }
        if let Some(layers) = &mut self.layers {
            layers.poll(ctx);
        }
        if self.shot.is_some() {
            return;
        }
        if let Some(k) = self.tried.iter().position(|tried| !tried) {
            self.tried[k] = true;
            let page = [from, to][k].id;
            self.shot = desk().and_then(|desk| Shot::start(ctx, desk, page, fit, k));
        } else if layers && self.layers.is_none() {
            self.layers = desk().map(|desk| Layers::start(ctx, &desk, (from.id, to.id), fit));
        }
    }
}

/// The title and the cross; whether it was clicked.
fn header(ui: &mut egui::Ui, theme: &Theme, texts: &Texts) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(WIDTH, 48.0), egui::Sense::hover());
    ui.painter().text(
        Pos2::new(rect.left() + EDGE, rect.center().y),
        Align2::LEFT_CENTER,
        plain(texts, "transition.title"),
        theme.font("body"),
        theme.c("text"),
    );
    let at = Rect::from_center_size(
        Pos2::new(rect.right() - EDGE - 12.0, rect.center().y),
        Vec2::splat(32.0),
    );
    let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(at));
    IconButton::new(Icon::Close, plain(texts, "transition.close"))
        .small()
        .show(&mut inside, theme)
        .clicked()
}

/// The transitions in rows of three, the options of the chosen one under its
/// row; the one under the pointer.
fn tiles(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    page: &Page,
    next: &mut Option<PageTransition>,
) -> Option<TransitionKind> {
    let kinds: Vec<Option<TransitionKind>> = std::iter::once(None)
        .chain(TransitionKind::ALL.into_iter().map(Some))
        .collect();
    let mut pointed = None;
    let chosen = next.map(|c| c.kind);
    for row in kinds.chunks(3) {
        let (room, _) =
            ui.allocate_exact_size(Vec2::new(WIDTH, TILE.y + NAME + 6.0), egui::Sense::hover());
        let mut under = None;
        let just = egui::Id::new("transition.just_chosen");
        for (k, kind) in row.iter().enumerate() {
            let x = room.left() + EDGE + k as f32 * (TILE.x + APART);
            let rect = Rect::from_min_size(Pos2::new(x, room.top() + 4.0), TILE);
            let name = plain(texts, transitions::name(*kind));
            let id = ui.id().with(("transition", *kind));
            let response = ui.interact(rect, id, egui::Sense::click());
            let on = chosen == *kind;
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, name.clone())
            });
            let ink = theme.c("accent");
            let (fill, stroke) = if on {
                (ink.gamma_multiply(0.14), Stroke::new(2.0, ink))
            } else if response.hovered() || response.has_focus() {
                (
                    theme.c("secondary.bg"),
                    Stroke::new(1.0, theme.c("border.strong")),
                )
            } else {
                (theme.c("surface"), Stroke::new(1.0, theme.c("border")))
            };
            ui.painter()
                .rect(rect, 8.0, fill, stroke, egui::StrokeKind::Inside);
            transitions::glyph(ui.painter(), rect, *kind, ink);
            // Small enough for the longest names not to touch.
            let font = egui::FontId::new(11.0, theme.font("caption").family);
            let galley = ui
                .painter()
                .layout(name, font, theme.c("text"), TILE.x + APART);
            ui.painter().galley(
                Pos2::new(rect.center().x - galley.size().x / 2.0, rect.bottom() + 5.0),
                galley,
                theme.c("text"),
            );
            if response.hovered() {
                pointed = kind.or(pointed);
            }
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                ui.data_mut(|d| d.insert_temp(just, true));
                *next = kind.map(|kind| {
                    next.map_or_else(|| PageTransition::new(kind), |c| c.turned_into(kind))
                });
            }
            if on && kind.is_some() {
                under = Some(rect.center().x);
            }
        }
        if let (Some(x), Some(change)) = (under, next.as_mut()) {
            let top = ui.cursor().top();
            options(ui, (theme, texts), page, change, x);
            // Just chosen, its options come into sight.
            if chosen == Some(change.kind) && ui.data_mut(|d| d.remove_temp::<bool>(just)).is_some()
            {
                let shown = Rect::from_min_max(
                    Pos2::new(room.left(), top),
                    Pos2::new(room.right(), ui.cursor().top()),
                );
                ui.scroll_to_rect(shown, None);
            }
        }
    }
    pointed
}

/// What can be changed of `change`, on a ground that points at `x`.
fn options(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    page: &Page,
    change: &mut PageTransition,
    x: f32,
) {
    use crate::slider::Slider;
    let ground = theme.c("surface.sunken");
    let (tip, _) = ui.allocate_exact_size(Vec2::new(WIDTH, 9.0), egui::Sense::hover());
    let points = [
        Pos2::new(x, tip.top()),
        Pos2::new(x + 9.0, tip.bottom() + 0.5),
        Pos2::new(x - 9.0, tip.bottom() + 0.5),
    ];
    ui.painter().add(egui::Shape::convex_polygon(
        points.to_vec(),
        ground,
        Stroke::NONE,
    ));
    egui::Frame::NONE
        .fill(ground)
        .inner_margin(egui::Margin::symmetric(EDGE as i8, 12))
        .show(ui, |ui| {
            let wide = WIDTH - 2.0 * EDGE;
            ui.set_width(wide);
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            let range = (PageTransition::MIN_SECONDS, PageTransition::MAX_SECONDS);
            let name = plain(texts, "transition.seconds");
            Slider::new(name, &mut change.seconds, range)
                .step(0.1, 1)
                .rest(PageTransition::DEFAULT_SECONDS)
                .show(ui, theme);
            change.seconds = change.seconds.clamp(range.0, range.1);
            let title = |ui: &mut egui::Ui, key| {
                ui.label(
                    RichText::new(plain(texts, key))
                        .font(theme.font("body-sm"))
                        .color(theme.c("text")),
                );
            };
            let ways = change.kind.directions();
            if !ways.is_empty() {
                title(ui, "transition.direction");
                let now = change.way();
                let cols = ways.len().min(4);
                for row in ways.chunks(4) {
                    ui.horizontal(|ui| {
                        for way in row {
                            let name = plain(texts, way_name(*way));
                            let rect = choice(ui, theme, (wide, cols), &name, now == *way);
                            if rect.1 {
                                change.direction = *way;
                            }
                            way_icon(ui, theme, rect.0, *way, name);
                        }
                    });
                }
            }
            if change.kind == TransitionKind::Swing {
                title(ui, "transition.origin");
                ui.horizontal(|ui| {
                    for corner in TransitionCorner::ALL {
                        let name = plain(texts, corner_name(corner));
                        let on = change.corner == corner;
                        let (rect, clicked) = choice(ui, theme, (wide, 4), &name, on);
                        if clicked {
                            change.corner = corner;
                        }
                        let ink = theme.c("text");
                        let square = Rect::from_center_size(rect.center(), Vec2::splat(16.0));
                        ui.painter().rect_stroke(
                            square,
                            2.0,
                            Stroke::new(1.5, ink),
                            egui::StrokeKind::Inside,
                        );
                        let dot = transitions::corner_of(square.shrink(4.5), corner);
                        ui.painter().circle_filled(dot, 1.6, ink);
                    }
                });
            }
            if change.kind == TransitionKind::Colors {
                let mut colors = change.colors.unwrap_or_else(|| bands_of(page));
                let mut changed = false;
                title(ui, "transition.color_list");
                let (row, _) = ui.allocate_exact_size(Vec2::new(wide, 32.0), egui::Sense::hover());
                for (k, color) in colors.iter_mut().enumerate() {
                    let cell = Rect::from_min_size(
                        row.min + Vec2::new(k as f32 * (wide + 8.0) / 4.0, 0.0),
                        Vec2::new((wide - 24.0) / 4.0, row.height()),
                    );
                    let mut inside = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt(("band", k))
                            .max_rect(cell)
                            .layout(Layout::left_to_right(Align::Center)),
                    );
                    let mut rgba = canvas::picker_rgba(Some(*color));
                    if crate::eyedropper::color_edit(&mut inside, &mut rgba).changed() {
                        *color = canvas::picked_color(Some(*color), rgba);
                        changed = true;
                    }
                }
                if changed {
                    change.colors = Some(colors);
                }
            }
            if change.kind == TransitionKind::Match {
                egui::Frame::NONE
                    .fill(theme.c("accent").gamma_multiply(0.16))
                    .corner_radius(theme.radius_md())
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.set_width(wide - 24.0);
                        ui.label(
                            RichText::new(plain(texts, "transition.match_hint"))
                                .font(theme.font("body-sm"))
                                .color(theme.c("text")),
                        );
                    });
            }
        });
    ui.add_space(8.0);
}

/// One of `cols` buttons across `wide`; where it is and whether it was clicked.
fn choice(
    ui: &mut egui::Ui,
    theme: &Theme,
    (wide, cols): (f32, usize),
    name: &str,
    on: bool,
) -> (Rect, bool) {
    let cols = cols as f32;
    let size = Vec2::new((wide - (cols - 1.0) * 8.0) / cols, 36.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, name.to_owned())
    });
    let ink = theme.c("accent");
    let (fill, stroke) = if on {
        (ink.gamma_multiply(0.18), Stroke::new(2.0, ink))
    } else if response.hovered() || response.has_focus() {
        (
            theme.c("secondary.bg.hover"),
            Stroke::new(1.0, theme.c("border.strong")),
        )
    } else {
        (
            theme.c("surface"),
            Stroke::new(1.0, theme.c("border.strong")),
        )
    };
    ui.painter()
        .rect(rect, 8.0, fill, stroke, egui::StrokeKind::Inside);
    let clicked = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(name)
        .clicked();
    (rect, clicked)
}

/// A direction on its button: an arrow, a turn, or its name.
fn way_icon(ui: &egui::Ui, theme: &Theme, rect: Rect, way: TransitionDirection, name: String) {
    let ink = theme.c("text");
    let stroke = Stroke::new(1.6, ink);
    let painter = ui.painter();
    match way {
        TransitionDirection::In | TransitionDirection::Out => {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                name,
                theme.font("ui-label"),
                ink,
            );
        }
        TransitionDirection::Clockwise | TransitionDirection::Counterclockwise => {
            // Most of a circle, open at the top on the side it turns to.
            let side = if way == TransitionDirection::Clockwise {
                1.0
            } else {
                -1.0
            };
            let points: Vec<Pos2> = (0..=20)
                .map(|i| {
                    let a = 0.35 + i as f32 / 20.0 * 5.0;
                    rect.center() + Vec2::new(a.cos() * side, a.sin()) * 7.0
                })
                .collect();
            let tip = points[20];
            painter.add(egui::Shape::line(points, stroke));
            for back in [Vec2::new(-5.5 * side, 0.5), Vec2::new(0.5 * side, -5.5)] {
                painter.line_segment([tip, tip + back], stroke);
            }
        }
        way => {
            let (x, y) = way.step();
            transitions::arrow(painter, rect.center(), Vec2::new(x, y), 16.0, stroke);
        }
    }
}

fn way_name(way: TransitionDirection) -> &'static str {
    match way {
        TransitionDirection::Left => "transition.left",
        TransitionDirection::Right => "transition.right",
        TransitionDirection::Up => "transition.up",
        TransitionDirection::Down => "transition.down",
        TransitionDirection::UpLeft => "transition.up_left",
        TransitionDirection::UpRight => "transition.up_right",
        TransitionDirection::DownRight => "transition.down_right",
        TransitionDirection::DownLeft => "transition.down_left",
        TransitionDirection::In => "transition.in",
        TransitionDirection::Out => "transition.out",
        TransitionDirection::Clockwise => "transition.clockwise",
        TransitionDirection::Counterclockwise => "transition.counterclockwise",
    }
}

fn corner_name(corner: TransitionCorner) -> &'static str {
    match corner {
        TransitionCorner::TopLeft => "transition.top_left",
        TransitionCorner::TopRight => "transition.top_right",
        TransitionCorner::BottomLeft => "transition.bottom_left",
        TransitionCorner::BottomRight => "transition.bottom_right",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_geom::{Length, Unit};

    fn design(pages: usize, (w, h): (f64, f64)) -> Vec<Page> {
        let size = gafira_doc::PageSize {
            width: Length::new(w, Unit::Px),
            height: Length::new(h, Unit::Px),
        };
        (1..=pages as u64)
            .map(|id| Page::new(PageId::new(id), String::new(), size))
            .collect()
    }

    fn document(pages: Vec<Page>) -> Document {
        let pages = pages.into_iter().map(Arc::new).collect();
        Document::from_parts(100, gafira_doc::Dpi::new(96), pages).expect("a document")
    }

    #[test]
    fn s172_12_a_presentation_is_told_from_the_rest() {
        let is = |pages, size| is_presentation(&document(design(pages, size)));
        assert!(is(1, (1920.0, 1080.0)) && is(1, (1024.0, 768.0)));
        assert!(is(4, (1280.0, 720.0)) && is(3, (1600.0, 1000.0)));
        // A video thumbnail, a post, a carousel, stories and a letter are not.
        assert!(!is(1, (1280.0, 720.0)) && !is(1, (1080.0, 1080.0)));
        assert!(!is(5, (1080.0, 1080.0)) && !is(5, (1080.0, 1920.0)));
        assert!(!is(2, (816.0, 1056.0)));
        let mut pages = design(2, (1080.0, 1080.0));
        pages[1].transition = Some(PageTransition::new(TransitionKind::Dissolve));
        assert!(is_presentation(&document(pages)));
    }

    #[test]
    fn s172_06_the_bands_have_four_colours_of_their_own() {
        let page = &design(1, (100.0, 100.0))[0];
        let bands = bands_of(page);
        assert!((0..4).all(|i| !bands[i + 1..].contains(&bands[i])));
    }
}
