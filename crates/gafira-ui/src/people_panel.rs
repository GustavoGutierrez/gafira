//! «Contorno de personas» (spec 125), a page of «Editar imagen»: find the
//! people of a photo, choose who is outlined, apart or together, and the
//! style of the strokes. The page says what is being done at each moment
//! (downloading the model, finding the people, drawing the outline), the
//! people found are shown over the photo while the page is open, and a
//! click on one of them takes it in or out.

use std::f32::consts::TAU;

use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use gafira_doc::{
    AssetRef, OutlineKind, PeopleOutline, PeopleStroke, PeopleStyle, StrokeLook, StrokeMaterial,
};
use gafira_ports::store::ContentStore;

use crate::charts::plain;
use crate::slider::Slider;
use crate::style::Theme;
use crate::text::Texts;
use crate::vision::{self, Ask, Stage, Studio, Target};

/// The colours of the people over the photo, by their number.
const MARKS: [Color32; 8] = [
    Color32::from_rgb(255, 111, 97),
    Color32::from_rgb(86, 180, 233),
    Color32::from_rgb(240, 200, 70),
    Color32::from_rgb(120, 200, 120),
    Color32::from_rgb(200, 130, 230),
    Color32::from_rgb(90, 220, 200),
    Color32::from_rgb(255, 160, 60),
    Color32::from_rgb(160, 160, 255),
];

/// The colour of person `n` (from 1).
pub(crate) fn mark(n: u8) -> Color32 {
    MARKS[usize::from(n.saturating_sub(1)) % MARKS.len()]
}

/// The mask of the people found, as it is shown over the photo.
struct Shown {
    mask: AssetRef,
    chosen: Vec<u8>,
    size: (u32, u32),
    labels: Vec<u8>,
    texture: egui::TextureHandle,
}

/// What the page keeps while it is open; it is not of the document.
#[derive(Default)]
pub(crate) struct PeopleUi {
    /// «Descargar» waits for the person to agree.
    pub confirm: bool,
    /// The stroke whose settings are shown.
    pub stroke: usize,
    /// A person clicked on the photo, to take in or out.
    pub toggle: Option<u8>,
    /// The style chosen before the model was downloaded, for after it.
    pub style: Option<PeopleStyle>,
    shown: Option<Shown>,
}

/// `people` with person `n` taken in or out.
#[must_use]
pub(crate) fn toggled(people: &PeopleOutline, n: u8) -> PeopleOutline {
    let mut next = people.clone();
    if let Some(at) = next.chosen.iter().position(|c| *c == n) {
        next.chosen.remove(at);
    } else if n >= 1 && u32::from(n) <= next.found {
        next.chosen.push(n);
        next.chosen.sort_unstable();
    }
    next
}

/// `people` with all of them chosen, or none.
#[must_use]
pub(crate) fn with_all(people: &PeopleOutline, all: bool) -> PeopleOutline {
    let mut next = people.clone();
    next.chosen = if all {
        // At most 255: the cast is exact.
        (1..=people.found.min(255)).map(|n| n as u8).collect()
    } else {
        Vec::new()
    };
    next
}

/// `people` in `style`: its strokes, the people and the mode kept.
#[must_use]
pub(crate) fn with_style(people: &PeopleOutline, style: PeopleStyle) -> PeopleOutline {
    let mut next = people.clone();
    next.strokes = style.strokes();
    next
}

/// A second stroke outside the first, thin and white, or the second taken
/// away.
#[must_use]
pub(crate) fn with_second(people: &PeopleOutline, on: bool) -> PeopleOutline {
    let mut next = people.clone();
    if on && next.strokes.len() == 1 {
        let first = &next.strokes[0].line;
        let mut second = PeopleStyle::Double.strokes()[1].clone();
        second.line.distance = (first.distance + first.width + 10.0).min(200.0);
        next.strokes.push(second);
    } else if !on {
        next.strokes.truncate(1);
    }
    next
}

/// The person at `share` of the sides of the whole image, 0 for none.
fn person_at(labels: &[u8], (w, h): (u32, u32), share: [f32; 2]) -> u8 {
    if !share.iter().all(|v| (0.0..1.0).contains(v)) {
        return 0;
    }
    // Inside the mask: the casts are exact.
    let x = ((share[0] * w as f32) as u32).min(w - 1);
    let y = ((share[1] * h as f32) as u32).min(h - 1);
    labels[(y * w + x) as usize]
}

impl PeopleUi {
    /// The mask of `people` as a picture of colours, read from `store` once
    /// for each mask and choice.
    fn shown(
        &mut self,
        ctx: &egui::Context,
        store: &dyn ContentStore,
        people: &PeopleOutline,
    ) -> Option<&Shown> {
        let stale = self
            .shown
            .as_ref()
            .is_none_or(|s| s.mask != people.mask || s.chosen != people.chosen);
        if stale {
            let (size, labels) = match self.shown.take() {
                Some(s) if s.mask == people.mask => (s.size, s.labels),
                _ => read_mask(store, people.mask)?,
            };
            let pixels: Vec<Color32> = labels
                .iter()
                .map(|&l| match l {
                    0 => Color32::TRANSPARENT,
                    // Light: the outline shows through.
                    l if people.chosen.contains(&l) => mark(l).gamma_multiply(0.28),
                    _ => Color32::from_gray(40).gamma_multiply(0.35),
                })
                .collect();
            let image = egui::ColorImage {
                size: [size.0 as usize, size.1 as usize],
                pixels,
                source_size: Vec2::new(size.0 as f32, size.1 as f32),
            };
            let texture = ctx.load_texture("people.mask", image, egui::TextureOptions::LINEAR);
            self.shown = Some(Shown {
                mask: people.mask,
                chosen: people.chosen.clone(),
                size,
                labels,
                texture,
            });
        }
        self.shown.as_ref()
    }

    /// Forgets the picture of the mask: the page is closed.
    pub fn close(&mut self) {
        self.shown = None;
        self.confirm = false;
        self.toggle = None;
        self.style = None;
    }

    /// The people over the photo, and a click on one: `share` gives where a
    /// point of the screen is on the whole image.
    pub fn overlay(
        &mut self,
        (ui, painter, response): (&Ui, &egui::Painter, &egui::Response),
        (store, people): (&dyn ContentStore, &PeopleOutline),
        mesh: impl Fn(egui::TextureId) -> egui::Mesh,
        share: impl Fn(Pos2) -> Option<[f32; 2]>,
    ) {
        let Some(shown) = self.shown(ui.ctx(), store, people) else {
            return;
        };
        painter.add(mesh(shown.texture.id()));
        let under = |at: Pos2| share(at).map_or(0, |s| person_at(&shown.labels, shown.size, s));
        if let Some(at) = response.hover_pos()
            && under(at) != 0
        {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if response.clicked()
            && let Some(at) = response.interact_pointer_pos()
        {
            let n = under(at);
            if n != 0 {
                self.toggle = Some(n);
            }
        }
    }
}

/// The size and the people of the mask `asset`.
fn read_mask(store: &dyn ContentStore, asset: AssetRef) -> Option<((u32, u32), Vec<u8>)> {
    let mut bytes = Vec::new();
    let mut source = store.open(asset.as_hash()).ok()?;
    std::io::Read::read_to_end(&mut source, &mut bytes).ok()?;
    let grey = image::load_from_memory(&bytes).ok()?.into_luma8();
    Some((grey.dimensions(), grey.into_raw()))
}

/// What the page asks for.
#[derive(Default)]
pub(crate) struct Asked {
    pub vision: Option<Ask>,
    /// The outline now; `Some(None)` takes it away.
    pub people: Option<Option<PeopleOutline>>,
}

/// What the page is drawn with.
pub(crate) struct Page<'a> {
    pub theme: &'a Theme,
    pub texts: &'a Texts,
    pub studio: &'a Studio,
    pub target: Target,
    pub people: Option<&'a PeopleOutline>,
    /// The canvas is still drawing the outline.
    pub drawing: bool,
}

impl Page<'_> {
    fn t(&self, key: &'static str) -> String {
        plain(self.texts, key)
    }

    fn muted(&self, ui: &mut Ui, text: String) {
        ui.label(
            RichText::new(text)
                .font(self.theme.font("body-sm"))
                .color(self.theme.c("text.muted")),
        );
    }
}

/// The page of «Contorno de personas».
pub(crate) fn page(ui: &mut Ui, page: &Page<'_>, state: &mut PeopleUi) -> Asked {
    let mut asked = Asked::default();
    if let (Some(n), Some(people)) = (state.toggle.take(), page.people) {
        asked.people = Some(Some(toggled(people, n)));
    }
    status(ui, page, state, &mut asked);
    let Some(people) = page.people else {
        return asked;
    };
    let people = asked
        .people
        .clone()
        .flatten()
        .unwrap_or_else(|| people.clone());
    let mut next = people.clone();
    chosen(ui, page, &mut next);
    mode(ui, page, &mut next);
    crate::image_panel::heading(ui, page.theme, page.t("people.style"));
    if let Some(style) = styles(ui, page, &next) {
        next = with_style(&next, style);
        state.stroke = 0;
    }
    crate::image_panel::heading(ui, page.theme, page.t("people.settings"));
    strokes(ui, page, state, &mut next);
    if next != people {
        asked.people = Some(Some(next));
    }
    asked
}

/// What is going on: the model to download, the work and its stage, the
/// outline being drawn, nobody found or an error; and «Detectar personas».
fn status(ui: &mut Ui, page: &Page<'_>, state: &mut PeopleUi, asked: &mut Asked) {
    let theme = page.theme;
    let node = page.target.node;
    if page.people.is_none() {
        page.muted(ui, page.t("people.intro"));
        ui.add_space(8.0);
    }
    if let Some((share, stage)) = page.studio.working_on(node) {
        state.confirm = false;
        vision::bar(ui, theme, share);
        ui.horizontal(|ui| {
            let percent = (share * 100.0).round();
            let text = format!("{} {percent:.0} %", page.t(stage.key()));
            ui.label(RichText::new(text).font(theme.font("body-sm")));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(page.t("vision.cancel")).clicked() {
                    asked.vision = Some(Ask::Cancel);
                }
            });
        });
        if stage == Stage::Downloading {
            page.muted(ui, page.t("people.download_once"));
        }
        return;
    }
    if page.drawing && page.people.is_some() {
        drawing_badge(ui, page);
    }
    let model = page.studio.people_model();
    let missing = model.as_ref().filter(|m| !m.installed);
    let busy = page.studio.busy();
    if state.confirm
        && let Some(model) = missing
    {
        let card = egui::Frame::NONE
            .fill(theme.c("surface.sunken"))
            .corner_radius(theme.radius_md())
            .inner_margin(egui::Margin::same(10));
        card.show(ui, |ui| {
            let size = vision::size(model.download_bytes);
            let text = page.texts.t(&gafira_doc::msg::Message {
                key: gafira_doc::msg::MessageKey("people.download_ask"),
                args: vec![("size", gafira_doc::msg::MsgArg::Text(size.clone()))],
            });
            ui.label(RichText::new(text).font(theme.font("body-sm")));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let download = format!("{} ({size})", page.t("vision.download"));
                if crate::widgets::primary(ui, theme, download).clicked() {
                    state.confirm = false;
                    let style = state.style.take();
                    asked.vision = Some(Ask::Detect(page.target.clone(), style));
                }
                if crate::widgets::secondary(ui, theme, page.t("vision.cancel")).clicked() {
                    state.confirm = false;
                    state.style = None;
                }
            });
        });
    } else {
        let key = match (page.people.is_some(), page.studio.found_nobody(node)) {
            (_, true) => "people.retry",
            (true, false) => "people.detect_again",
            (false, false) => "people.detect",
        };
        let pressed = ui
            .add_enabled_ui(!busy, |ui| {
                if page.people.is_some() {
                    crate::widgets::secondary(ui, theme, page.t(key)).clicked()
                } else {
                    crate::widgets::primary(ui, theme, page.t(key)).clicked()
                }
            })
            .inner;
        if pressed {
            if missing.is_some() {
                state.confirm = true;
            } else {
                asked.vision = Some(Ask::Detect(page.target.clone(), None));
            }
        }
    }
    if page.studio.found_nobody(node) {
        ui.add_space(4.0);
        let text = RichText::new(page.t("people.nobody")).font(theme.font("body-sm"));
        crate::widgets::note(ui, crate::icons::Icon::Warning, text, theme.c("text.muted"));
    }
    if let Some(key) = page.studio.error_key() {
        ui.add_space(4.0);
        let text = RichText::new(page.t(key)).font(theme.font("body-sm"));
        crate::widgets::note(ui, crate::icons::Icon::Warning, text, theme.c("error.fg"));
    }
}

/// «Generando el contorno…» floating at the top right of what is seen of
/// the page, above it: it takes no room, so the page does not jump while
/// the canvas draws, and it shows however far the page is scrolled.
fn drawing_badge(ui: &Ui, page: &Page<'_>) {
    let theme = page.theme;
    let painter = ui.ctx().layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("people.drawing"),
    ));
    let text = page.t("people.stage_draw");
    let galley = painter.layout_no_wrap(text, theme.font("body-sm"), theme.c("text"));
    let size = Vec2::new(galley.size().x + 40.0, 28.0);
    let seen = ui.clip_rect();
    let rect = Rect::from_min_size(
        Pos2::new(seen.right() - size.x - 4.0, seen.top() + 6.0),
        size,
    );
    painter.rect(
        rect,
        14.0,
        theme.c("surface"),
        Stroke::new(1.0, theme.c("border")),
        StrokeKind::Inside,
    );
    // A turning arc, like a spinner.
    let centre = Pos2::new(rect.left() + 16.0, rect.center().y);
    let turn = ui.input(|i| i.time) as f32 * 5.0;
    let arc: Vec<Pos2> = (0..=16)
        .map(|k| {
            let a = turn + k as f32 / 16.0 * TAU * 0.75;
            centre + Vec2::new(a.cos(), a.sin()) * 6.0
        })
        .collect();
    painter.add(egui::Shape::line(arc, Stroke::new(2.0, theme.c("accent"))));
    let at = Pos2::new(rect.left() + 30.0, rect.center().y - galley.size().y / 2.0);
    painter.galley(at, galley, theme.c("text"));
    ui.ctx().request_repaint();
}

/// The people found: «Todas», «Ninguna» and one chip each, in its colour.
fn chosen(ui: &mut Ui, page: &Page<'_>, next: &mut PeopleOutline) {
    let theme = page.theme;
    crate::image_panel::heading(ui, theme, page.t("people.people"));
    page.muted(ui, page.t("people.pick_hint"));
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0);
        let all = next.chosen.len() as u32 == next.found;
        if ui.selectable_label(all, page.t("people.all")).clicked() {
            *next = with_all(next, true);
        }
        if ui
            .selectable_label(next.chosen.is_empty(), page.t("people.none"))
            .clicked()
        {
            *next = with_all(next, false);
        }
        for n in 1..=next.found.min(255) {
            // At most 255: the cast is exact.
            let n = n as u8;
            let on = next.chosen.contains(&n);
            let (rect, response) = ui.allocate_exact_size(Vec2::new(34.0, 26.0), Sense::click());
            let fill = if on {
                mark(n)
            } else {
                theme.c("surface.sunken")
            };
            let edge = Stroke::new(1.5, mark(n));
            ui.painter()
                .rect(rect, 13.0, fill, edge, StrokeKind::Inside);
            let ink = if on { Color32::BLACK } else { theme.c("text") };
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                n.to_string(),
                theme.font("ui-label"),
                ink,
            );
            let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, n.to_string())
            });
            if response.clicked() {
                *next = toggled(next, n);
            }
        }
    });
}

/// «Individual» or «Grupo».
fn mode(ui: &mut Ui, page: &Page<'_>, next: &mut PeopleOutline) {
    crate::image_panel::heading(ui, page.theme, page.t("people.mode"));
    ui.horizontal(|ui| {
        for (key, together) in [("people.apart", false), ("people.together", true)] {
            if ui
                .selectable_label(next.together == together, page.t(key))
                .clicked()
            {
                next.together = together;
            }
        }
    });
    let hint = if next.together {
        "people.together_hint"
    } else {
        "people.apart_hint"
    };
    page.muted(ui, page.t(hint));
}

/// The tiles of the styles; the one clicked.
fn styles(ui: &mut Ui, page: &Page<'_>, now: &PeopleOutline) -> Option<PeopleStyle> {
    let current = PeopleStyle::of(&now.strokes);
    let side = ((ui.available_width() - 2.0 * crate::image_panel::GAP) / 3.0).floor();
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(crate::image_panel::GAP);
        for style in PeopleStyle::ALL {
            let name = page.t(style.key());
            if style_tile(
                ui,
                page.theme,
                (style, name),
                (side, current == Some(style)),
            )
            .clicked()
            {
                picked = Some(style);
            }
        }
    });
    picked
}

/// The home of «Editar imagen»: a row of the first styles; the one clicked.
pub(crate) fn home_tiles(
    ui: &mut Ui,
    (theme, texts): (&Theme, &Texts),
    now: Option<&PeopleOutline>,
) -> Option<PeopleStyle> {
    let current = now.and_then(|p| PeopleStyle::of(&p.strokes));
    let side = ((ui.available_width() - 2.0 * crate::image_panel::GAP) / 3.0).floor();
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(crate::image_panel::GAP);
        for style in [PeopleStyle::Chalk, PeopleStyle::Double, PeopleStyle::Dotted] {
            let name = plain(texts, style.key());
            if style_tile(ui, theme, (style, name), (side, current == Some(style))).clicked() {
                picked = Some(style);
            }
        }
    });
    picked
}

/// A tile with a figure outlined in `style`, and its name under it.
fn style_tile(
    ui: &mut Ui,
    theme: &Theme,
    (style, name): (PeopleStyle, String),
    (side, on): (f32, bool),
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(side, side + 22.0), Sense::click());
    let square = Rect::from_min_size(rect.min, Vec2::splat(side));
    let painter = ui.painter_at(rect);
    // A photo: a green ground and a person.
    // The photo stays in its square: its name is below it.
    let photo = painter.with_clip_rect(square);
    photo.rect_filled(square, theme.radius_md(), Color32::from_rgb(58, 84, 66));
    figure(&photo, square);
    for stroke in style.strokes() {
        stroke_preview(&photo, square, &stroke);
    }
    let edge = if on {
        Stroke::new(2.0, theme.c("accent"))
    } else if response.hovered() {
        Stroke::new(1.0, theme.c("border.strong"))
    } else {
        Stroke::new(1.0, theme.c("border"))
    };
    painter.rect_stroke(square, theme.radius_md(), edge, StrokeKind::Inside);
    let galley = painter.layout(name.clone(), theme.font("caption"), theme.c("text"), side);
    let x = square.center().x - galley.size().x / 2.0;
    painter.galley(Pos2::new(x, square.bottom() + 4.0), galley, theme.c("text"));
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, name.clone())
    });
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The signed distance to the figure of a tile, in shares of its side
/// (negative inside): a head and shoulders.
fn figure_distance(p: Vec2) -> f32 {
    let head = (p - Vec2::new(0.5, 0.38)).length() - 0.13;
    // The shoulders: a rounded box from the neck down past the bottom.
    let q = (p - Vec2::new(0.5, 0.86)).abs() - Vec2::new(0.22, 0.26);
    let body = q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - 0.08;
    head.min(body)
}

fn figure(painter: &egui::Painter, square: Rect) {
    let skin = Color32::from_rgb(214, 196, 178);
    let at = |x: f32, y: f32| square.min + Vec2::new(x, y) * square.width();
    painter.circle_filled(at(0.5, 0.38), 0.13 * square.width(), skin);
    let body = Rect::from_min_max(at(0.2, 0.52), at(0.8, 1.2));
    painter.rect_filled(body, 0.08 * square.width(), skin);
}

/// The points around the figure at `offset` (shares of the side) from it,
/// along rays from its middle.
fn level(square: Rect, offset: f32) -> Vec<Pos2> {
    let centre = Vec2::new(0.5, 0.62);
    (0..96)
        .map(|i| {
            let a = i as f32 / 96.0 * TAU;
            let dir = Vec2::new(a.cos(), a.sin());
            // March out until the distance is the offset.
            let mut r = 0.0_f32;
            while r < 1.0 && figure_distance(centre + dir * r) < offset {
                r += 0.004;
            }
            let p = centre + dir * r;
            square.min + p * square.width()
        })
        .collect()
}

/// A stroke of the preview: the line of `stroke` around the figure, at a
/// tile's scale, flat, dotted, dashed or grained.
fn stroke_preview(painter: &egui::Painter, square: Rect, stroke: &PeopleStroke) {
    let k = square.width() / 160.0;
    let line = &stroke.line;
    let offset = ((line.distance + line.width / 2.0) as f32 * k * 0.6) / square.width();
    let width = (line.width as f32 * k * 0.6).clamp(1.0, 8.0);
    let [r, g, b, a] = crate::canvas::picker_rgba(Some(line.color));
    let color = Color32::from_rgba_unmultiplied(r, g, b, a).gamma_multiply(line.opacity as f32);
    let mut points = level(square, offset);
    // Not along the bottom: the person goes on past the photo.
    points.retain(|p| p.y < square.bottom() - 1.0);
    let rim = |p: &Pos2| p.y < square.bottom() - 1.0;
    let points: Vec<Pos2> = points.into_iter().filter(rim).collect();
    let seed = stroke.material.map_or(0, |m| m as u32 + 1);
    if stroke.look == StrokeLook::TornPaper {
        // Discs of changing size along the line: the strip swells, thins
        // and has bites torn out of it; a grey layer shows under it.
        let wide = width * 1.6;
        let jitter = |i: usize, s: u32| (hash(i as u32 * 31 + s) & 0xff) as f32 / 255.0 - 0.5;
        let radius = |i: usize| {
            let swell = (i as f32 * 0.13).sin() * 0.35 + (i as f32 * 0.047).cos() * 0.25;
            let bite = if hash(i as u32 / 6 + 99).is_multiple_of(5) {
                0.35
            } else {
                0.0
            };
            (wide * 0.5 * (1.0 + swell - bite) + jitter(i, 7) * wide * 0.25).max(wide * 0.15)
        };
        let n_of = |i: usize| {
            let (a, b) = (points[i], points[(i + 1).min(points.len() - 1)]);
            (b - a).normalized().rot90()
        };
        let grey = Color32::from_gray(165);
        for (i, point) in points.iter().enumerate() {
            let p = *point + n_of(i) * jitter(i, 3) * wide * 0.3;
            painter.circle_filled(p, radius(i) * 1.15, grey);
        }
        for (i, point) in points.iter().enumerate() {
            let p = *point + n_of(i) * jitter(i, 11) * wide * 0.2;
            painter.circle_filled(p, radius(i) * 0.85, color);
        }
        return;
    }
    if stroke.look == StrokeLook::Yarn {
        // A braid: a darker cord under loops leaning left and right in turn.
        let wide = width * 1.7;
        let body = color.gamma_multiply(0.75);
        painter.add(egui::Shape::line(
            points.clone(),
            Stroke::new(wide * 0.8, body),
        ));
        for (k, w) in points.windows(2).step_by(2).enumerate() {
            let t = (w[1] - w[0]).normalized();
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let n = t.rot90() * side;
            let lean = (t * 0.75 + n * 0.65).normalized() * wide * 0.28;
            let mid = w[0] + n * wide * 0.17;
            painter.line_segment([mid - lean, mid + lean], Stroke::new(wide * 0.36, color));
            let lit = Color32::from_white_alpha(60);
            painter.line_segment(
                [mid - lean * 0.5, mid + lean * 0.3],
                Stroke::new(wide * 0.1, lit),
            );
        }
        return;
    }
    match (line.kind, stroke.material) {
        (_, Some(_)) => {
            // Grain: specks along the line, the same each time.
            for (i, w) in points.windows(2).enumerate() {
                for j in 0..6 {
                    let h = hash(i as u32 * 7 + j + seed * 131);
                    let t = (h & 0xff) as f32 / 255.0;
                    let across = ((h >> 8) & 0xff) as f32 / 255.0 - 0.5;
                    let p = w[0] + (w[1] - w[0]) * t;
                    let n = (w[1] - w[0]).normalized().rot90();
                    let a = 0.45 + ((h >> 16) & 0xff) as f32 / 255.0 * 0.55;
                    painter.circle_filled(
                        p + n * across * width,
                        width * 0.32,
                        color.gamma_multiply(a),
                    );
                }
            }
        }
        (OutlineKind::Dotted, None) => {
            for p in points.iter().step_by(4) {
                painter.circle_filled(*p, width * 0.6, color);
            }
        }
        (OutlineKind::Dashed, None) => {
            for (i, w) in points.windows(2).enumerate() {
                if i % 6 < 3 {
                    painter.line_segment([w[0], w[1]], Stroke::new(width, color));
                }
            }
        }
        _ => {
            painter.add(egui::Shape::line(points, Stroke::new(width, color)));
        }
    }
}

fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

/// The name of a texture in the catalogues.
fn material_key(material: Option<StrokeMaterial>) -> &'static str {
    match material {
        None => "people.material_none",
        Some(StrokeMaterial::Chalk) => "people.style_chalk",
        Some(StrokeMaterial::Crayon) => "people.style_crayon",
        Some(StrokeMaterial::Wool) => "people.style_wool",
        Some(StrokeMaterial::Cotton) => "people.style_cotton",
        Some(StrokeMaterial::DryBrush) => "people.style_dry_brush",
        Some(StrokeMaterial::SpeckledInk) => "people.style_speckled_ink",
        Some(StrokeMaterial::FineChalk) => "people.style_fine_chalk",
        Some(StrokeMaterial::BrokenChalk) => "people.style_broken_chalk",
    }
}

/// The settings of each stroke.
fn strokes(ui: &mut Ui, page: &Page<'_>, state: &mut PeopleUi, next: &mut PeopleOutline) {
    let theme = page.theme;
    if next.strokes.len() > 1 {
        ui.horizontal(|ui| {
            for (i, key) in ["people.stroke_inner", "people.stroke_outer"]
                .into_iter()
                .enumerate()
            {
                if ui
                    .selectable_label(state.stroke == i, page.t(key))
                    .clicked()
                {
                    state.stroke = i;
                }
            }
        });
    }
    state.stroke = state.stroke.min(next.strokes.len().saturating_sub(1));
    let Some(stroke) = next.strokes.get_mut(state.stroke) else {
        return;
    };
    let percent = crate::slider::percent(page.texts);
    let slider = |ui: &mut Ui, key: &'static str, value: &mut f64, range: (f64, f64), rest: f64| {
        Slider::new(page.t(key), value, range)
            .rest(rest)
            .suffix("px")
            .soft()
            .show(ui, theme)
    };
    crate::outline_panel::color_row(ui, page.texts, "people.color", &mut stroke.line.color);
    // What the stroke is made of: ink, torn paper or yarn.
    ui.horizontal(|ui| {
        ui.label(page.t("people.look"));
        for (key, look) in [
            ("people.look_ink", StrokeLook::Flat),
            ("people.style_torn_paper", StrokeLook::TornPaper),
            ("people.style_yarn", StrokeLook::Yarn),
        ] {
            if ui
                .selectable_label(stroke.look == look, page.t(key))
                .clicked()
            {
                stroke.look = look;
            }
        }
    });
    let ink = stroke.look == StrokeLook::Flat;
    if ink {
        ui.horizontal(|ui| {
            ui.label(page.t("people.line"));
            for (key, kind) in [
                ("people.line_solid", OutlineKind::Solid),
                ("people.line_dotted", OutlineKind::Dotted),
                ("people.line_dashed", OutlineKind::Dashed),
            ] {
                if ui
                    .selectable_label(stroke.line.kind == kind, page.t(key))
                    .clicked()
                {
                    stroke.line.kind = kind;
                }
            }
        });
    }
    slider(
        ui,
        "people.width",
        &mut stroke.line.width,
        (0.5, 100.0),
        8.0,
    );
    slider(
        ui,
        "people.gap",
        &mut stroke.line.distance,
        (0.0, 200.0),
        14.0,
    );
    if ink && matches!(stroke.line.kind, OutlineKind::Dotted | OutlineKind::Dashed) {
        slider(
            ui,
            "people.spacing",
            &mut stroke.line.dash,
            (1.0, 200.0),
            14.0,
        );
    }
    if ink {
        egui::ComboBox::from_label(page.t("people.texture"))
            .selected_text(page.t(material_key(stroke.material)))
            .show_ui(ui, |ui| {
                let options = std::iter::once(None).chain(StrokeMaterial::ALL.map(Some));
                for material in options {
                    ui.selectable_value(
                        &mut stroke.material,
                        material,
                        page.t(material_key(material)),
                    );
                }
            });
    }
    if ink && stroke.material.is_some() {
        slider(ui, "people.grain", &mut stroke.grain, (8.0, 800.0), 120.0);
    }
    let mut opacity = stroke.line.opacity * 100.0;
    let moved = Slider::new(page.t("people.opacity"), &mut opacity, (0.0, 100.0))
        .rest(100.0)
        .suffix(percent)
        .show(ui, theme);
    if moved {
        stroke.line.opacity = (opacity / 100.0).clamp(0.0, 1.0);
    }
    ui.add_space(6.0);
    let (key, on) = if next.strokes.len() > 1 {
        ("people.remove_second", false)
    } else {
        ("people.add_second", true)
    };
    if ui.button(page.t(key)).clicked() {
        *next = with_second(next, on);
        state.stroke = usize::from(on);
    }
}

#[cfg(test)]
mod tests {
    use gafira_doc::ContentHash;

    use super::*;

    fn three() -> PeopleOutline {
        PeopleOutline::new(AssetRef::new(ContentHash([1; 32])), 3)
    }

    // S125-14: a person is taken out and back, in order; the chips «Todas»
    // and «Ninguna»; one that is not there is not taken.
    #[test]
    fn s125_14_choosing_people() {
        let p = three();
        let out = toggled(&p, 2);
        assert_eq!(out.chosen, [1, 3]);
        assert_eq!(toggled(&out, 2).chosen, [1, 2, 3]);
        assert_eq!(toggled(&p, 9).chosen, [1, 2, 3]);
        assert!(with_all(&p, false).chosen.is_empty());
        assert_eq!(with_all(&with_all(&p, false), true).chosen, [1, 2, 3]);
        assert_eq!(toggled(&with_all(&p, false), 3).problem(), None);
    }

    // S125-15: a style changes the strokes and keeps the people and the
    // mode; a second stroke goes outside the first.
    #[test]
    fn s125_15_styles_and_strokes() {
        let mut p = toggled(&three(), 1);
        p.together = true;
        let double = with_style(&p, PeopleStyle::Double);
        assert_eq!(double.strokes.len(), 2);
        assert_eq!((double.chosen.clone(), double.together), (vec![2, 3], true));
        let one = with_style(&p, PeopleStyle::Solid);
        let two = with_second(&one, true);
        assert_eq!(two.strokes.len(), 2);
        let (a, b) = (&two.strokes[0].line, &two.strokes[1].line);
        assert!(b.distance > a.distance + a.width);
        assert_eq!(with_second(&two, false).strokes, one.strokes);
        assert_eq!(two.problem(), None);
    }

    // S125-16: a click on the photo finds the person under it.
    #[test]
    fn s125_16_the_person_clicked() {
        // 4 × 2: person 1 on the left half, 2 on the bottom right.
        let labels = [1, 1, 0, 0, 1, 1, 0, 2];
        assert_eq!(person_at(&labels, (4, 2), [0.1, 0.1]), 1);
        assert_eq!(person_at(&labels, (4, 2), [0.9, 0.9]), 2);
        assert_eq!(person_at(&labels, (4, 2), [0.6, 0.2]), 0);
        assert_eq!(person_at(&labels, (4, 2), [1.2, 0.2]), 0);
    }

    // The tiles draw the figure around its middle.
    #[test]
    fn the_figure_has_its_middle_inside() {
        assert!(figure_distance(Vec2::new(0.5, 0.62)) < 0.0);
        assert!(figure_distance(Vec2::new(0.05, 0.05)) > 0.0);
    }
}
