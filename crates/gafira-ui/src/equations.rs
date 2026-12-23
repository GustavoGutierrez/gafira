//! Elementos → Ecuaciones (spec 166): formulas of mathematics and science by
//! subject, with a search, and the editor that changes them part by part. An
//! equation is one shape: its colour, effects and exports are those of any other.
//!
//! The formulas are `assets/equations/equations.json`.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::OnceLock;

use egui::emath::GuiRounding as _;
use egui::{Align, Color32, FontFamily, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use gafira_doc::{Formula, FormulaStyle, NodeId, PageId, Placement};
use gafira_io_vector::{FormulaError, FormulaPreview, Part, formula_preview, latex, parts};
use serde::Deserialize;

use crate::charts::plain;
use crate::emoji_library::{back, folded, rank, section};
use crate::icon_library::dynamic;
use crate::shortcuts::{self, Held, Hold};
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

const DATA: &str = include_str!("../../../assets/equations/equations.json");
const PREVIEW: usize = 4;
/// New pictures made in one frame, so scrolling stays smooth.
const PER_FRAME: usize = 8;
/// What stands for a part still to be written.
const EMPTY: &str = "\\square";
const WHOLE: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

#[derive(Deserialize)]
pub(crate) struct Subject {
    key: String,
    /// Spanish and English name, source, the English one when its words
    /// change, and more words to find it.
    equations: Vec<(String, String, String, String, String)>,
}

type Entry = &'static (String, String, String, String, String);

/// The formulas, read once.
pub(crate) fn library() -> &'static [Subject] {
    static LIBRARY: OnceLock<Vec<Subject>> = OnceLock::new();
    LIBRARY.get_or_init(|| serde_json::from_str(DATA).unwrap_or_default())
}

fn spanish(texts: &Texts) -> bool {
    texts.locale == gafira_ports::i18n::Locale::Es
}

/// The name and the source of a formula in the language of the interface.
fn told(entry: Entry, spanish: bool) -> (&'static str, &'static str) {
    if spanish {
        (&entry.0, &entry.2)
    } else if entry.3.is_empty() {
        (&entry.1, &entry.2)
    } else {
        (&entry.1, &entry.3)
    }
}

/// The formulas that answer `query`, the best ones first.
fn search(query: &str, name_of: &dyn Fn(&str) -> String) -> Vec<Entry> {
    let query = folded(query);
    let mut found: Vec<(u8, usize, Entry)> = Vec::new();
    for subject in library() {
        let of = folded(&name_of(&subject.key));
        for entry in &subject.equations {
            let names = folded(&format!("{} {}", entry.0, entry.1));
            if let Some(place) = rank(&names, &format!("{names}{}{of}", folded(&entry.4)), &query) {
                found.push((place, found.len(), entry));
            }
        }
    }
    found.sort_by_key(|(place, order, _)| (*place, *order));
    found.into_iter().map(|(_, _, entry)| entry).collect()
}

/// What the panel asks for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ask {
    /// This formula, with its name, where it was dropped or in the middle.
    Insert(Formula, String, Option<Pos2>),
    /// The editor with nothing written.
    New,
}

/// The state of the panel.
#[derive(Default)]
pub(crate) struct EquationPanel {
    query: String,
    open: Option<usize>,
    pictures: BTreeMap<&'static str, Option<(egui::TextureHandle, Vec2)>>,
    drawn: usize,
}

impl EquationPanel {
    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        can_drop: &dyn Fn(Pos2) -> bool,
    ) -> Option<Ask> {
        self.drawn = 0;
        let mut ask = None;
        ui.add(widgets::field(
            &mut self.query,
            plain(texts, "equations.search"),
        ));
        ui.add_space(8.0);
        if widgets::secondary(ui, theme, plain(texts, "equations.new")).clicked() {
            ask = Some(Ask::New);
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(plain(texts, "equations.hint"))
                .font(theme.font("caption"))
                .color(theme.c("text.secondary")),
        );
        ui.add_space(8.0);
        let name = |key: &str| texts.t(&dynamic(&format!("equations.cat_{key}")));
        egui::ScrollArea::vertical()
            .id_salt("equations.library")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() - 12.0);
                let mut grid = |me: &mut Self, ui: &mut egui::Ui, items: &[Entry]| {
                    if let Some(found) = me.grid(ui, (theme, texts), items, can_drop) {
                        ask = Some(found);
                    }
                };
                if !self.query.trim().is_empty() {
                    let found = search(&self.query, &name);
                    if found.is_empty() {
                        ui.label(
                            RichText::new(plain(texts, "equations.none"))
                                .font(theme.font("body-sm"))
                                .color(theme.c("text.secondary")),
                        );
                    }
                    grid(self, ui, &found);
                    return;
                }
                if let Some(open) = self.open.and_then(|i| library().get(i)) {
                    if back(ui, theme, &name(&open.key)) {
                        self.open = None;
                    }
                    let all: Vec<Entry> = open.equations.iter().collect();
                    grid(self, ui, &all);
                    return;
                }
                for (i, subject) in library().iter().enumerate() {
                    if section(
                        ui,
                        theme,
                        &name(&subject.key),
                        &plain(texts, "icons.see_all"),
                    ) {
                        self.open = Some(i);
                    }
                    let some: Vec<Entry> = subject.equations.iter().take(PREVIEW).collect();
                    grid(self, ui, &some);
                    ui.add_space(10.0);
                }
            });
        if self.drawn >= PER_FRAME {
            ui.ctx().request_repaint();
        }
        ask
    }

    fn grid(
        &mut self,
        ui: &mut egui::Ui,
        (theme, texts): (&Theme, &Texts),
        items: &[Entry],
        can_drop: &dyn Fn(Pos2) -> bool,
    ) -> Option<Ask> {
        const GAP: f32 = 8.0;
        let mut ask = None;
        let size = Vec2::new(((ui.available_width() - GAP) / 2.0).floor(), 84.0);
        for row in items.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(GAP);
                for entry in row {
                    let (name, source) = told(entry, spanish(texts));
                    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
                    if !ui.is_rect_visible(rect) {
                        continue;
                    }
                    let hot = response.hovered() || response.dragged() || response.has_focus();
                    ui.painter().rect_filled(
                        rect,
                        theme.radius_md(),
                        theme.c(if hot { "secondary.bg.hover" } else { "surface" }),
                    );
                    ui.painter().rect_stroke(
                        rect,
                        theme.radius_md(),
                        Stroke::new(1.0, theme.c("border")),
                        egui::StrokeKind::Inside,
                    );
                    let place = Rect::from_min_max(
                        rect.min + Vec2::splat(8.0),
                        rect.max - Vec2::new(8.0, 26.0),
                    );
                    let picture = self.picture(ui.ctx(), source, place.size());
                    if let Some((texture, natural)) = picture {
                        let size = natural * tile_scale(natural, place.size());
                        let at = Rect::from_center_size(place.center(), size);
                        // On whole pixels, or the thin strokes fade.
                        let at = at.round_to_pixels(ui.pixels_per_point());
                        ui.painter().image(texture, at, WHOLE, theme.c("text"));
                    }
                    let galley = egui::WidgetText::from(
                        RichText::new(name)
                            .font(theme.font("caption"))
                            .color(theme.c("text.secondary")),
                    )
                    .into_galley(
                        ui,
                        Some(egui::TextWrapMode::Truncate),
                        rect.width() - 12.0,
                        egui::TextStyle::Small,
                    );
                    let at = Pos2::new(
                        rect.center().x - galley.size().x / 2.0,
                        rect.max.y - 6.0 - galley.size().y,
                    );
                    ui.painter().galley(at, galley, theme.c("text.secondary"));
                    if hot {
                        ui.ctx().set_cursor_icon(if response.dragged() {
                            egui::CursorIcon::Grabbing
                        } else {
                            egui::CursorIcon::PointingHand
                        });
                    }
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name)
                    });
                    let response = response.on_hover_text(name);
                    let pointer = ui.input(|i| i.pointer.latest_pos());
                    if let Some(p) = pointer
                        && let Some((texture, natural)) = picture
                        && response.dragged()
                    {
                        let k = (160.0 / natural.x).min(28.0);
                        let ghost = ui.ctx().layer_painter(egui::LayerId::new(
                            egui::Order::Tooltip,
                            egui::Id::new("equations.ghost"),
                        ));
                        let at = Rect::from_center_size(p, natural * k);
                        ghost.image(texture, at, WHOLE, theme.c("text").gamma_multiply(0.8));
                    }
                    let insert = |at| {
                        let formula = Formula {
                            source: source.to_owned(),
                            ..Formula::default()
                        };
                        Some(Ask::Insert(formula, name.to_owned(), at))
                    };
                    if response.clicked() {
                        ask = insert(None);
                    }
                    if let Some(p) = pointer
                        && response.drag_stopped()
                        && can_drop(p)
                    {
                        ask = insert(Some(p));
                    }
                }
            });
            ui.add_space(GAP - ui.spacing().item_spacing.y);
        }
        ask
    }

    /// The picture of a formula and its size in ems.
    fn picture(
        &mut self,
        ctx: &egui::Context,
        source: &'static str,
        place: Vec2,
    ) -> Option<(egui::TextureId, Vec2)> {
        if let Some(found) = self.pictures.get(source) {
            return found.as_ref().map(|(t, size)| (t.id(), *size));
        }
        if self.drawn >= PER_FRAME {
            return None;
        }
        self.drawn += 1;
        let formula = Formula {
            source: source.to_owned(),
            ..Formula::default()
        };
        let made = formula_preview(&formula).ok().and_then(|p| {
            // At the size it is seen: made smaller, thin strokes are lost.
            let natural = Vec2::new(p.size.0 as f32, p.size.1 as f32);
            let side = natural.max_elem() * tile_scale(natural, place);
            texture(ctx, &p, (side * ctx.pixels_per_point()).round())
        });
        let out = made.as_ref().map(|(t, size)| (t.id(), *size));
        self.pictures.insert(source, made);
        out
    }
}

/// Points per em of a formula in a tile; short ones are not blown up to fill it.
fn tile_scale(natural: Vec2, place: Vec2) -> f32 {
    (place.x / natural.x).min(place.y / natural.y).min(22.0)
}

/// `preview` as a white picture to tint, at most `side` px long.
fn texture(
    ctx: &egui::Context,
    preview: &FormulaPreview,
    side: f32,
) -> Option<(egui::TextureHandle, Vec2)> {
    let svg = preview.svg.replacen("<path ", "<path fill=\"#fff\" ", 1);
    let (rgba, w, h) = gafira_io_vector::svg_thumbnail(svg.as_bytes(), side).ok()?;
    let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    let texture = ctx.load_texture("equation", image, egui::TextureOptions::LINEAR);
    Some((
        texture,
        Vec2::new(preview.size.0 as f32, preview.size.1 as f32),
    ))
}

/// The box a new equation takes on a page of `page` px: letters of a
/// twentieth of its shorter side, or less so it fits.
pub(crate) fn first_box(size: (f64, f64), page: (f64, f64), at: Option<(f64, f64)>) -> Placement {
    let em = (page.0.min(page.1) * 0.05)
        .min(page.0 * 0.8 / size.0)
        .min(page.1 * 0.8 / size.1);
    let (w, h) = (size.0 * em, size.1 * em);
    let (x, y) = at.unwrap_or((page.0 / 2.0, page.1 / 2.0));
    Placement::new(x - w / 2.0, y - h / 2.0, w, h)
}

/// The box of an equation written again: its letters keep their size and the
/// middle of the shape its place, turned or not. `old` and `new` are the
/// sizes in ems.
pub(crate) fn next_box(now: &Placement, old: (f64, f64), new: (f64, f64)) -> Placement {
    let mut next = *now;
    next.w = now.w * new.0 / old.0;
    next.h = now.h * new.1 / old.1;
    next.x = now.x + (now.w - next.w) / 2.0;
    next.y = now.y + (now.h - next.h) / 2.0;
    next
}

/// Structures the editor puts around, or in place of, the part chosen, which
/// is `@`.
const STRUCTURES: [(&str, &str); 9] = [
    ("equations.fraction", "\\frac{@}{\\square}"),
    ("equations.power", "{@}^{\\square}"),
    ("equations.index", "{@}_{\\square}"),
    ("equations.root", "\\sqrt{@}"),
    ("equations.brackets", "\\left(@\\right)"),
    ("equations.sum", "\\sum_{\\square}^{\\square}@"),
    ("equations.integral", "\\int_{\\square}^{\\square}@"),
    ("equations.before", "\\square @"),
    ("equations.after", "@\\square"),
];

/// Signs a keyboard lacks: plus-minus, times, division, dot, comparisons,
/// infinity, arrow, belongs, partial, nabla, degree and Greek letters.
const SIGNS: [char; 28] = [
    '\u{b1}', '\u{d7}', '\u{f7}', '\u{b7}', '\u{2264}', '\u{2265}', '\u{2260}', '\u{2248}',
    '\u{221e}', '\u{2192}', '\u{2208}', '\u{2202}', '\u{2207}', '\u{b0}', '\u{3b1}', '\u{3b2}',
    '\u{3b3}', '\u{3b4}', '\u{3b8}', '\u{3bb}', '\u{3bc}', '\u{3c0}', '\u{3c3}', '\u{3c6}',
    '\u{3c9}', '\u{394}', '\u{3a3}', '\u{3a9}',
];

/// The part being written: what the equation was, the part of it, and what
/// takes its place.
#[derive(Clone, Debug)]
struct Pick {
    base: String,
    part: Part,
    typed: String,
    /// Whether something was written since it was chosen.
    touched: bool,
}

/// What a dialog answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Open,
    Cancel,
    Done,
}

/// The editor of an equation.
pub(crate) struct EquationEditor {
    /// The shape it changes; `None` for a new one.
    pub(crate) target: Option<(PageId, NodeId)>,
    pub(crate) formula: Formula,
    pick: Option<Pick>,
    /// The bytes of the source that are the part chosen.
    chosen: Option<Range<usize>>,
    code: String,
    error: Option<FormulaError>,
    undo: Vec<Formula>,
    shown: Option<(Formula, FormulaPreview, Option<egui::TextureHandle>)>,
    focus: bool,
}

impl EquationEditor {
    pub(crate) fn new(target: Option<(PageId, NodeId)>, formula: Formula) -> Self {
        let mut editor = Self {
            target,
            code: formula.source.clone(),
            formula,
            pick: None,
            chosen: None,
            error: None,
            undo: Vec::new(),
            shown: None,
            focus: true,
        };
        editor.choose_empty(0..usize::MAX);
        editor
    }

    /// An editor with nothing written yet.
    pub(crate) fn blank() -> Self {
        Self::new(
            None,
            Formula {
                source: EMPTY.to_owned(),
                ..Formula::default()
            },
        )
    }

    /// Takes `next` if it can be drawn, or says why not and keeps what was.
    fn commit(&mut self, next: Formula, keep: bool) -> bool {
        if next == self.formula {
            self.error = None;
            return true;
        }
        match formula_preview(&next).and_then(|p| gafira_io_vector::formula(&next).map(|_| p)) {
            Ok(preview) => {
                let before = std::mem::replace(&mut self.formula, next);
                if keep {
                    self.undo.push(before);
                }
                self.shown = Some((self.formula.clone(), preview, None));
                self.code.clone_from(&self.formula.source);
                self.error = None;
                true
            }
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }

    fn with_source(&self, source: String) -> Formula {
        Formula {
            source,
            ..self.formula.clone()
        }
    }

    /// Chooses a part of the equation as it is now.
    fn choose(&mut self, part: Part) {
        let source = &self.formula.source;
        let words = &source[part.range.clone()];
        let typed = if part.leaf && words != EMPTY {
            gafira_io_vector::plain(words)
        } else {
            String::new()
        };
        self.chosen = Some(part.range.clone());
        self.pick = Some(Pick {
            base: source.clone(),
            part,
            typed,
            touched: false,
        });
        self.error = None;
        self.focus = true;
    }

    /// Chooses the first part still empty inside `range`; whether there is.
    fn choose_empty(&mut self, range: Range<usize>) -> bool {
        let source = &self.formula.source;
        let found = parts(source).and_then(|all| {
            all.into_iter().find(|p| {
                p.leaf
                    && range.start <= p.range.start
                    && p.range.end <= range.end
                    && &source[p.range.clone()] == EMPTY
            })
        });
        let any = found.is_some();
        if let Some(part) = found {
            self.choose(part);
        }
        any
    }

    /// Puts `text` in place of the part picked, in the equation as it was
    /// when it was picked; the part chosen is then what was put.
    fn put(&mut self, text: &str, keep: bool) -> bool {
        let Some(pick) = self.pick.clone() else {
            return false;
        };
        let source = gafira_io_vector::replaced(&pick.base, &pick.part, text);
        // What was put ends where the rest, untouched, begins.
        let after = pick.base.len() - pick.part.range.end;
        let body = source.len() - after;
        let Some(from) = source[..body].rfind(text) else {
            return false;
        };
        if !self.commit(self.with_source(source), keep) {
            return false;
        }
        self.chosen = Some(from..from + text.len());
        true
    }

    /// What was written in the field goes in the equation.
    pub(crate) fn typed(&mut self, typed: String) {
        let Some(pick) = self.pick.as_mut() else {
            return;
        };
        let keep = !pick.touched;
        pick.typed.clone_from(&typed);
        let old = &pick.base[pick.part.range.clone()];
        let text = if typed.trim().is_empty() {
            EMPTY.to_owned()
        } else {
            latex(&typed, old)
        };
        if self.put(&text, keep)
            && let Some(pick) = self.pick.as_mut()
        {
            pick.touched = true;
        }
    }

    /// The part chosen as one of the equation as it is now.
    fn settle(&mut self) {
        let Some(range) = self.chosen.clone() else {
            return;
        };
        let Some(pick) = self.pick.as_mut() else {
            return;
        };
        if pick.base != self.formula.source {
            pick.base.clone_from(&self.formula.source);
            pick.part = parts(&self.formula.source)
                .and_then(|all| all.into_iter().find(|p| p.range == range))
                .unwrap_or_else(|| Part::over(range));
            pick.touched = false;
        }
    }

    /// Puts a structure around the part chosen, or the whole when none is,
    /// and goes to its first empty place.
    pub(crate) fn structure(&mut self, pattern: &str) {
        self.settle();
        if self.pick.is_none() {
            self.choose(Part::over(0..self.formula.source.len()));
        }
        let Some(range) = self.chosen.clone() else {
            return;
        };
        let words = self.formula.source[range].to_owned();
        let text = pattern.replacen('@', &words, 1);
        if self.put(&text, true) {
            let range = self.chosen.clone().unwrap_or(0..usize::MAX);
            if !self.choose_empty(range.clone()) {
                self.choose(Part::over(range));
            }
        }
    }

    /// Chooses the group the part chosen is in.
    fn widen(&mut self) {
        let Some(range) = self.chosen.clone() else {
            return;
        };
        let group = parts(&self.formula.source).and_then(|all| {
            all.into_iter()
                .filter(|p| {
                    p.range != range && p.range.start <= range.start && range.end <= p.range.end
                })
                .min_by_key(|p| p.range.len())
        });
        if let Some(group) = group {
            self.choose(group);
        }
    }

    fn undone(&mut self) {
        if let Some(before) = self.undo.pop() {
            self.formula = before;
            self.code.clone_from(&self.formula.source);
            self.shown = None;
            self.pick = None;
            self.chosen = None;
            self.error = None;
        }
    }

    /// Draws the editor over whatever is open.
    pub(crate) fn show(&mut self, ctx: &egui::Context, theme: &Theme, texts: &Texts) -> Answer {
        const WIDTH: f32 = 720.0;
        let mut answer = if matches!(shortcuts::take_held(ctx), Some(Held::Escape)) {
            Answer::Cancel
        } else {
            Answer::Open
        };
        let room = ctx.content_rect().size() - Vec2::splat(80.0);
        let frame = egui::Frame::popup(&ctx.style()).inner_margin(egui::Margin::same(24));
        egui::Modal::new(egui::Id::new("equation"))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(WIDTH.min(room.x));
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(plain(texts, "equations.title"))
                            .font(theme.font("h3"))
                            .color(theme.c("text")),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let undo = egui::Button::new(plain(texts, "equations.undo"));
                        if ui.add_enabled(!self.undo.is_empty(), undo).clicked() {
                            self.undone();
                        }
                    });
                });
                egui::ScrollArea::vertical()
                    .max_height((room.y - 130.0).max(200.0))
                    .show(ui, |ui| {
                        self.drawing(ui, theme, texts);
                        self.part_row(ui, theme, texts);
                        self.tools(ui, theme, texts);
                        self.looks(ui, theme, texts);
                        self.source(ui, theme, texts);
                    });
                ui.add_space(4.0);
                let row = Vec2::new(ui.available_width(), 40.0);
                ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center), |ui| {
                    let key = if self.target.is_some() {
                        "equations.apply"
                    } else {
                        "equations.add"
                    };
                    let written = self.error.is_none() && self.formula.source.trim() != EMPTY;
                    ui.add_enabled_ui(written, |ui| {
                        if widgets::primary(ui, theme, plain(texts, key)).clicked() {
                            answer = Answer::Done;
                        }
                    });
                    if widgets::secondary(ui, theme, plain(texts, "equations.cancel")).clicked() {
                        answer = Answer::Cancel;
                    }
                });
            });
        if answer == Answer::Open {
            shortcuts::hold(ctx, Hold::Dialog);
        }
        answer
    }

    /// The equation, large, with its parts to click.
    fn drawing(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 200.0), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Image,
                true,
                plain(texts, "equations.click_part"),
            )
        });
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, theme.radius_md(), theme.c("surface.sunken"));
        if self
            .shown
            .as_ref()
            .is_none_or(|(of, ..)| *of != self.formula)
        {
            self.shown = formula_preview(&self.formula)
                .ok()
                .map(|p| (self.formula.clone(), p, None));
        }
        let Some((_, preview, picture)) = self.shown.as_mut() else {
            return;
        };
        let natural = Vec2::new(preview.size.0 as f32, preview.size.1 as f32);
        let place = rect.shrink(20.0);
        let k = (place.width() / natural.x)
            .min(place.height() / natural.y)
            .min(48.0);
        let at = Rect::from_center_size(place.center(), natural * k);
        if picture.is_none() {
            let side = at.size().max_elem() * ui.ctx().pixels_per_point();
            *picture = texture(ui.ctx(), preview, side).map(|(t, _)| t);
        }
        let on_screen = |b: &[f64; 4]| {
            Rect::from_min_max(
                at.min + Vec2::new(b[0] as f32, b[1] as f32) * k,
                at.min + Vec2::new(b[2] as f32, b[3] as f32) * k,
            )
        };
        if let Some(chosen) = &self.chosen {
            let marked = preview
                .parts
                .iter()
                .zip(&preview.boxes)
                .filter(|(p, _)| {
                    p.leaf && chosen.start <= p.range.start && p.range.end <= chosen.end
                })
                .filter_map(|(_, b)| b.as_ref().map(on_screen))
                .reduce(Rect::union);
            if let Some(marked) = marked {
                painter.rect(
                    marked.expand(4.0),
                    4.0,
                    theme.c("selection.bg").gamma_multiply(0.35),
                    Stroke::new(1.5, theme.c("focus.ring")),
                    egui::StrokeKind::Outside,
                );
            }
        }
        // The part under the pointer, or the nearest one within reach.
        let near = response.hover_pos().and_then(|p| {
            preview
                .parts
                .iter()
                .zip(&preview.boxes)
                .filter(|(part, _)| part.leaf)
                .filter_map(|(part, b)| b.as_ref().map(|b| (part, on_screen(b))))
                .map(|(part, r)| (part, r, r.distance_to_pos(p)))
                .filter(|(.., d)| *d <= 12.0)
                .min_by(|a, b| a.2.total_cmp(&b.2).then(a.1.area().total_cmp(&b.1.area())))
                .map(|(part, r, _)| (part.clone(), r))
        });
        if let Some((_, r)) = &near {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            painter.rect_stroke(
                r.expand(4.0),
                4.0,
                Stroke::new(1.0, theme.c("text.muted")),
                egui::StrokeKind::Outside,
            );
        }
        if let Some(texture) = picture {
            painter.image(texture.id(), at, WHOLE, theme.c("text"));
        }
        if response.clicked() {
            match near {
                Some((part, _)) => self.choose(part),
                None => {
                    self.pick = None;
                    self.chosen = None;
                }
            }
        }
    }

    /// The field that changes the part chosen, and the signs.
    fn part_row(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        let mut typed = self
            .pick
            .as_ref()
            .map(|p| p.typed.clone())
            .unwrap_or_default();
        let picked = self.pick.is_some();
        let hint = plain(
            texts,
            if picked {
                "equations.write"
            } else {
                "equations.click_part"
            },
        );
        let id = egui::Id::new("equation.part");
        let field = ui.add_enabled(picked, widgets::field(&mut typed, hint).id(id));
        if self.focus && picked {
            field.request_focus();
            // All of it chosen: writing takes its place.
            let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(0),
                    egui::text::CCursor::new(typed.chars().count()),
                )));
            state.store(ui.ctx(), id);
        }
        self.focus = false;
        if field.changed() {
            self.typed(typed.clone());
        }
        if let Some(error) = &self.error {
            let words = match error {
                FormulaError::Unreadable => plain(texts, "equations.error_unreadable"),
                FormulaError::TooLong => plain(texts, "equations.error_long"),
                FormulaError::Character(c) => texts.t(&gafira_doc::msg!(
                    "equations.error_character",
                    character = Text(c.to_string())
                )),
            };
            ui.label(
                RichText::new(words)
                    .font(theme.font("caption"))
                    .color(theme.c("error.fg")),
            );
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(4.0);
            for sign in SIGNS {
                let family = FontFamily::Name(gafira_theme::SYMBOLS.family.into());
                let label = RichText::new(sign).font(FontId::new(16.0, family));
                let button = egui::Button::new(label).min_size(Vec2::splat(30.0));
                let button = button.sense(Sense::click());
                ui.spacing_mut().button_padding = Vec2::splat(4.0);
                if ui.add_enabled(picked, button).clicked() {
                    typed.push(sign);
                    self.typed(typed.clone());
                    // Writing goes on after the sign.
                    field.request_focus();
                    let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
                    let end = egui::text::CCursor::new(typed.chars().count());
                    state
                        .cursor
                        .set_char_range(Some(egui::text::CCursorRange::one(end)));
                    state.store(ui.ctx(), id);
                }
            }
        });
    }

    fn tools(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(6.0);
            for (key, pattern) in STRUCTURES {
                if widgets::secondary(ui, theme, plain(texts, key)).clicked() {
                    self.structure(pattern);
                }
            }
            // Straight in the row, or it would not go to the next line when
            // there is no room.
            let words = RichText::new(plain(texts, "equations.widen")).font(theme.font("ui-label"));
            let wider = egui::Button::new(words)
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0, theme.c("border")))
                .corner_radius(theme.radius_md())
                .min_size(Vec2::new(0.0, theme.tokens.size.control.md as f32));
            if ui
                .add_enabled(self.pick.is_some(), wider)
                .on_hover_text(plain(texts, "equations.widen_hint"))
                .clicked()
            {
                self.widen();
            }
        });
    }

    /// The letters and the frame.
    fn looks(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        ui.add_space(4.0);
        ui.spacing_mut().interact_size.y = 30.0;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(plain(texts, "equations.style")).color(theme.c("text")));
            for style in FormulaStyle::ALL {
                let name = plain(texts, style_key(style));
                let on = self.formula.style == style;
                if ui.selectable_label(on, name).clicked() && !on {
                    let next = Formula {
                        style,
                        ..self.formula.clone()
                    };
                    self.commit(next, true);
                }
            }
            ui.add_space(12.0);
            let mut boxed = self.formula.boxed;
            if widgets::toggle(ui, theme, &mut boxed).clicked() {
                let next = Formula {
                    boxed,
                    ..self.formula.clone()
                };
                self.commit(next, true);
            }
            ui.label(RichText::new(plain(texts, "equations.boxed")).color(theme.c("text")));
        });
    }

    /// The source, for who knows it.
    fn source(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        egui::CollapsingHeader::new(plain(texts, "equations.code"))
            .id_salt("equation.code")
            .show(ui, |ui| {
                let field = egui::TextEdit::multiline(&mut self.code)
                    .margin(Vec2::new(10.0, 8.0))
                    .desired_rows(3)
                    .desired_width(f32::INFINITY);
                if ui.add(field).changed() {
                    self.pick = None;
                    self.chosen = None;
                    let code = self.code.clone();
                    self.commit(self.with_source(code.clone()), true);
                    // Never moved under the hand that writes it.
                    self.code = code;
                }
                ui.label(
                    RichText::new(plain(texts, "equations.code_hint"))
                        .font(theme.font("caption"))
                        .color(theme.c("text.secondary")),
                );
            });
    }
}

pub(crate) fn style_key(style: FormulaStyle) -> &'static str {
    match style {
        FormulaStyle::Classic => "equations.style_classic",
        FormulaStyle::Upright => "equations.style_upright",
        FormulaStyle::Sans => "equations.style_sans",
        FormulaStyle::Bold => "equations.style_bold",
        FormulaStyle::Typewriter => "equations.style_typewriter",
    }
}

/// The ink of a new equation.
pub(crate) fn ink(theme: &Theme) -> Color32 {
    crate::style::color32(theme.tokens.brand.ink)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor(source: &str) -> EquationEditor {
        let formula = Formula {
            source: source.to_owned(),
            ..Formula::default()
        };
        EquationEditor::new(None, formula)
    }

    fn leaf(editor: &mut EquationEditor, n: usize) {
        let all = parts(&editor.formula.source).expect("parts");
        let part = all.into_iter().filter(|p| p.leaf).nth(n).expect("a leaf");
        editor.choose(part);
    }

    // S166-05: every formula of the list draws in both languages, and its
    // parts can be told apart.
    #[test]
    fn s166_05_every_formula_draws() {
        let mut count = 0;
        for subject in library() {
            for entry in &subject.equations {
                for spanish in [true, false] {
                    let (name, source) = told(entry, spanish);
                    let formula = Formula {
                        source: source.to_owned(),
                        ..Formula::default()
                    };
                    let shown = formula_preview(&formula).unwrap_or_else(|e| panic!("{name}: {e}"));
                    let leaves = shown.parts.iter().zip(&shown.boxes).filter(|(p, _)| p.leaf);
                    for (part, place) in leaves {
                        assert!(place.is_some(), "{name}: {}", &source[part.range.clone()]);
                    }
                }
                count += 1;
            }
        }
        assert!(count > 110, "{count}");
    }

    // S166-05: every formula keeps to the size of a shape in every style.
    #[test]
    fn s166_05_every_style_of_a_formula_draws() {
        for (i, entry) in library().iter().flat_map(|s| &s.equations).enumerate() {
            let formula = Formula {
                source: entry.2.clone(),
                style: FormulaStyle::ALL[i % 5],
                boxed: i % 2 == 0,
            };
            gafira_io_vector::formula(&formula).unwrap_or_else(|e| panic!("{}: {e}", entry.0));
        }
    }

    // S166-06: the search finds a formula by its name, subject or use.
    #[test]
    fn s166_06_the_search_finds_formulas() {
        let first = |q: &str| search(q, &|_| String::new()).first().map(|e| e.1.as_str());
        assert_eq!(first("pitagoras"), Some("Pythagorean theorem"));
        assert_eq!(first("fuerza"), Some("Newton's second law"));
        assert_eq!(first("quadratic"), Some("Quadratic formula"));
        assert_eq!(first("zzzz"), None);
    }

    // S166-04: writing in a part changes it alone, letter by letter, and is
    // one step back.
    #[test]
    fn s166_04_a_part_is_written_over() {
        let mut e = editor("a^2+b^2=c^2");
        leaf(&mut e, 1);
        e.typed("1".to_owned());
        e.typed("10".to_owned());
        assert_eq!(e.formula.source, "a^{10}+b^2=c^2");
        assert_eq!(&e.formula.source[e.chosen.clone().expect("chosen")], "10");
        e.typed(String::new());
        assert_eq!(e.formula.source, "a^{\\square}+b^2=c^2");
        e.typed("x/2".to_owned());
        assert_eq!(e.formula.source, "a^{\\frac{x}{2}}+b^2=c^2");
        e.undone();
        assert_eq!(e.formula.source, "a^2+b^2=c^2");
    }

    // S166-04: what cannot be read is told and changes nothing.
    #[test]
    fn s166_04_a_wrong_part_changes_nothing() {
        let mut e = editor("a+b");
        leaf(&mut e, 0);
        e.typed("\\frac{".to_owned());
        assert_eq!(e.error, Some(FormulaError::Unreadable));
        assert_eq!(e.formula.source, "a+b");
        e.typed("y".to_owned());
        assert_eq!((e.error.clone(), e.formula.source.as_str()), (None, "y+b"));
    }

    // S166-07: a structure takes the part chosen and goes to its empty place.
    #[test]
    fn s166_07_a_structure_goes_around_the_part() {
        let mut e = EquationEditor::blank();
        e.typed("x".to_owned());
        e.structure(STRUCTURES[0].1);
        assert_eq!(e.formula.source, "\\frac{x}{\\square}");
        e.typed("2".to_owned());
        assert_eq!(e.formula.source, "\\frac{x}{2}");
        e.widen();
        assert_eq!(e.chosen, Some(0..e.formula.source.len()));
        e.structure(STRUCTURES[3].1);
        assert_eq!(e.formula.source, "\\sqrt{\\frac{x}{2}}");
        // Without a part, around the whole.
        let mut e = editor("ab");
        e.structure(STRUCTURES[4].1);
        assert_eq!(e.formula.source, "\\left(ab\\right)");
    }

    // S166-02: another equation keeps the size of its letters and its middle.
    #[test]
    fn s166_02_the_letters_keep_their_size() {
        let now = Placement::new(100.0, 100.0, 200.0, 50.0);
        let next = next_box(&now, (4.0, 1.0), (6.0, 2.0));
        assert_eq!((next.x, next.y, next.w, next.h), (50.0, 75.0, 300.0, 100.0));
        let first = first_box((100.0, 1.0), (1000.0, 1000.0), None);
        assert!((first.w - 800.0).abs() < 1e-9 && (first.x - 100.0).abs() < 1e-9);
    }

    // S166-07: every label of the editor is on one line in both languages.
    #[test]
    fn s166_07_the_editor_keeps_its_labels_whole() {
        fn broken(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Vec(all) => all.iter().for_each(|s| broken(s, out)),
                egui::Shape::Text(text) if text.galley.rows.len() > 1 => {
                    out.push(text.galley.text().to_owned());
                }
                _ => {}
            }
        }
        use gafira_ports::i18n::Locale;
        for locale in [Locale::Es, Locale::En] {
            let ctx = egui::Context::default();
            let theme = Theme::new(gafira_theme::ThemeTokens::embedded().expect("tokens"));
            theme.apply(&ctx);
            let texts = Texts::new(locale);
            let mut editor = editor("a^2+b^2=c^2");
            leaf(&mut editor, 0);
            let mut bad = Vec::new();
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 900.0))),
                    ..egui::RawInput::default()
                };
                let output = ctx.run(input, |ctx| {
                    editor.show(ctx, &theme, &texts);
                });
                bad.clear();
                for clipped in &output.shapes {
                    broken(&clipped.shape, &mut bad);
                }
            }
            assert!(bad.is_empty(), "{locale:?}: {bad:?}");
        }
    }
}
