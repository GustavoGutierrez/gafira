//! The card «Guías» (spec 156): every guide of the page in a list, a new one
//! at a typed position, and one guide moved, repeated, locked or deleted,
//! with the pointer or from the keyboard alone. A click on a guide of the
//! canvas opens it on that guide.
//!
//! The arithmetic is in pure functions, tested without a window; the editor
//! turns each [`Ask`] into one undo step on every page (D-99).

use egui::{Align2, Key, Modifiers, RichText};
use gafira_doc::{Document, Guide, GuideAxis, GuideSet};
use gafira_edit::{Command, Property, SetProperty, Transaction};
use gafira_engine::Gafira;
use gafira_geom::{Length, Unit};

use crate::charts::plain;
use crate::icons::Icon;
use crate::magnet;
use crate::ruler;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets::{self, IconButton};

/// Two guides nearer than this, in px of page, are at the same place.
const SAME: f64 = 1e-3;

/// The most copies made at once.
const MOST: u32 = 100;

/// How long after the last arrow a move becomes one undo step, in seconds.
const SETTLE: f64 = 0.5;

/// The page whose guides are shown.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sheet<'a> {
    pub(crate) guides: &'a GuideSet,
    /// Its size in px.
    pub(crate) size: (f64, f64),
    pub(crate) dpi: f64,
    /// The unit its size is written in, the one positions are shown in.
    pub(crate) unit: Unit,
}

impl<'a> Sheet<'a> {
    pub(crate) fn of(document: &Document, page: &'a gafira_doc::Page) -> Option<Self> {
        let size = page.size.to_px(document.dpi()).ok()?;
        Some(Self {
            guides: &page.guides,
            size: (size.width(), size.height()),
            dpi: f64::from(document.dpi().get()),
            unit: page.size.width.unit(),
        })
    }

    /// The side a guide of `axis` moves along.
    fn len(&self, axis: GuideAxis) -> f64 {
        match axis {
            GuideAxis::Vertical => self.size.0,
            GuideAxis::Horizontal => self.size.1,
        }
    }

    /// The guides of `axis` in px, but the one at `but`.
    fn on(&self, axis: GuideAxis, but: Option<usize>) -> Vec<f64> {
        let guides = self.guides.0.iter().enumerate();
        guides
            .filter(|(at, guide)| guide.axis == axis && Some(*at) != but)
            .filter_map(|(_, guide)| ruler::guide_px(guide, self.dpi))
            .collect()
    }

    /// Px in one unit of the page.
    fn per(&self) -> f64 {
        Length::new(1.0, self.unit).to_px(self.dpi).unwrap_or(1.0)
    }

    /// How many pieces the guides cut the page into.
    pub(crate) fn pieces(&self) -> usize {
        self.areas().len()
    }

    /// The pieces the guides cut the page into, in order.
    pub(crate) fn areas(&self) -> Vec<gafira_geom::Rect> {
        gafira_geom::cuts::pieces(
            self.size,
            &self.on(GuideAxis::Vertical, None),
            &self.on(GuideAxis::Horizontal, None),
        )
    }
}

/// Why guides cannot go where they were asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Problem {
    /// The field does not hold a number.
    Unreadable,
    /// Another guide is there, at this px.
    Taken(f64),
    /// On an edge of the page or out of it, at this px.
    Outside(f64),
}

/// Whether guides at `new` can join those at `taken` on a side `len` long.
pub(crate) fn check(new: &[f64], taken: &[f64], len: f64) -> Option<Problem> {
    new.iter().find_map(|at| {
        if !(at.is_finite() && *at > SAME && *at < len - SAME) {
            Some(Problem::Outside(*at))
        } else if taken.iter().any(|t| (t - at).abs() < SAME) {
            Some(Problem::Taken(*at))
        } else {
            None
        }
    })
}

/// Where `count` copies of a guide at `from` fall, `distance` apart; below
/// zero they go left or up.
pub(crate) fn copies(from: f64, distance: f64, count: u32) -> Vec<f64> {
    (1..=count.min(MOST))
        .map(|k| from + f64::from(k) * distance)
        .collect()
}

/// «Repetir hasta el final»: the distance from the guide or edge before
/// `from`, and how many copies fit before the end of a side `len` long.
pub(crate) fn to_the_end(from: f64, others: &[f64], len: f64) -> Option<(f64, u32)> {
    let before = others.iter().copied().filter(|o| *o < from - SAME);
    let distance = from - before.fold(0.0, f64::max);
    if !(distance > SAME && len.is_finite()) {
        return None;
    }
    let count = (1..=MOST)
        .take_while(|k| from + f64::from(*k) * distance < len - SAME)
        .count();
    // At most `MOST`: the cast is exact.
    (count > 0).then_some((distance, count as u32))
}

/// How to cut a page of `size` px when nobody said: the squares of 1080 px
/// of a carousel, thirds for a square, else pieces near a square.
pub(crate) fn suggested((w, h): (f64, f64)) -> (u32, u32) {
    const POST: f64 = 1080.0;
    if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
        return (2, 1);
    }
    let posts = w / POST;
    if posts >= 2.0 && (posts - posts.round()).abs() < 1e-6 && posts <= 20.0 {
        return (posts as u32, 1);
    }
    // Clamped to 2–20: the casts are exact.
    let near = |ratio: f64| ratio.round().clamp(2.0, 20.0) as u32;
    if (w / h - 1.0).abs() < 0.05 {
        (3, 3)
    } else if w > h {
        (near(w / h), 1)
    } else {
        (1, near(h / w))
    }
}

/// The guides that cut a page of `size` px into equal `columns` × `rows`.
pub(crate) fn even((w, h): (f64, f64), (columns, rows): (u32, u32)) -> GuideSet {
    let line = |axis, at| Guide {
        axis,
        position: Length::new(at, Unit::Px),
        locked: false,
    };
    let cut =
        |axis, n: u32, len: f64| (1..n).map(move |k| line(axis, len * f64::from(k) / f64::from(n)));
    GuideSet(
        cut(GuideAxis::Vertical, columns, w)
            .chain(cut(GuideAxis::Horizontal, rows, h))
            .collect(),
    )
}

/// Puts `guides` on every page of the document (D-99), one undo step that
/// never merges with the next one (FD-03).
pub(crate) fn set_guides(engine: &mut Gafira, guides: &GuideSet) {
    let Some(document) = engine.edit().document() else {
        return;
    };
    let gesture = engine.edit().begin_gesture().ok();
    let commands = document
        .pages()
        .iter()
        .map(|page| {
            Box::new(SetProperty::page(
                page.id,
                Property::Guides(guides.clone()),
                gesture,
            )) as Box<dyn Command>
        })
        .collect();
    let command = Transaction::new(gafira_doc::msg::MessageKey("edit.guides"), commands);
    if let Err(error) = engine.edit().execute(Box::new(command)) {
        eprintln!("guides: {error}");
    }
    if gesture.is_some()
        && let Err(error) = engine.edit().end_gesture()
    {
        eprintln!("end gesture: {error}");
    }
}

/// `guides` cut into equal `columns` × `rows` of a page of `size` px: the
/// locked ones stay, the others give way.
pub(crate) fn evenly(guides: &GuideSet, size: (f64, f64), by: (u32, u32), dpi: f64) -> GuideSet {
    let mut set = GuideSet(guides.0.iter().filter(|g| g.locked).copied().collect());
    for guide in even(size, by).0 {
        let at = |g: &Guide| ruler::guide_px(g, dpi);
        let there = set.0.iter().any(|g| {
            g.axis == guide.axis
                && at(g)
                    .zip(at(&guide))
                    .is_some_and(|(a, b)| (a - b).abs() < SAME)
        });
        if !there {
            set.0.push(guide);
        }
    }
    set
}

/// The columns and the rows of an equal cut, each with its − and +.
pub(crate) fn steppers(ui: &mut egui::Ui, theme: &Theme, texts: &Texts, by: &mut (u32, u32)) {
    ui.horizontal(|ui| {
        for (key, n) in [("guides.columns", &mut by.0), ("guides.rows", &mut by.1)] {
            let name = plain(texts, key);
            ui.label(RichText::new(&name).font(theme.font("ui-label")));
            for (icon, hint, step) in [
                (Icon::ZoomOut, "export.split_fewer", -1),
                (Icon::ZoomIn, "export.split_more", 1),
            ] {
                if step > 0 {
                    ui.add_sized(
                        [20.0, 24.0],
                        egui::Label::new(RichText::new(n.to_string()).strong()),
                    );
                }
                let next = n.saturating_add_signed(step);
                let label = format!("{}: {name}", plain(texts, hint));
                ui.add_enabled_ui((1..=20).contains(&next), |ui| {
                    if IconButton::new(icon, label)
                        .small()
                        .show(ui, theme)
                        .clicked()
                    {
                        *n = next;
                    }
                });
            }
            ui.add_space(8.0);
        }
    });
}

/// A number as the person writes it: `1080`, `1080 px`, `-3,5`.
fn read(text: &str, unit: Unit) -> Option<f64> {
    let text = text.trim().to_lowercase();
    text.strip_suffix(symbol(unit))
        .unwrap_or(&text)
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

fn symbol(unit: Unit) -> &'static str {
    match unit {
        Unit::Px => "px",
        Unit::Pt => "pt",
        Unit::Mm => "mm",
        Unit::Cm => "cm",
        Unit::In => "in",
    }
}

/// `value` with the decimals it needs, three at most.
fn number(value: f64) -> String {
    let text = format!("{value:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.to_owned()
}

/// What the card asks of the editor.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ask {
    /// The guides of the document, one undo step.
    Set(GuideSet),
    /// The menu of a guide, at a point of the screen.
    Menu(usize, egui::Pos2),
    /// The export of the page cut by its guides.
    Export,
    Close,
}

/// What the card is doing.
#[derive(Clone, Debug, PartialEq)]
enum Mode {
    List,
    New {
        axis: GuideAxis,
        position: String,
    },
    Copy {
        of: usize,
        distance: String,
        count: String,
    },
    /// «Dividir en partes iguales»: columns and rows.
    Even((u32, u32)),
}

/// The card «Guías».
#[derive(Clone, Debug)]
pub(crate) struct Panel {
    /// The guide chosen, by its place in the set.
    selected: Option<usize>,
    mode: Mode,
    /// The position field of the chosen guide: its guide and its text.
    field: Option<(usize, String)>,
    /// A guide moved with the arrows and not kept yet: where, and when.
    moving: Option<(usize, f64, f64)>,
    /// Take the keyboard on the next frame.
    focus: bool,
}

/// What a key does to the guide that has the keyboard.
enum KeyAsk {
    Move(f64),
    Copy,
    Delete,
    Menu,
}

/// The keys of a guide row: its arrows, `+`, Supr and Mayús+F10.
fn guide_keys(ui: &egui::Ui, axis: GuideAxis) -> Option<KeyAsk> {
    ui.input_mut(|i| {
        for key in [
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::ArrowUp,
            Key::ArrowDown,
        ] {
            let shift = i.modifiers.shift;
            let Some((dx, dy)) = magnet::nudge(key, shift) else {
                continue;
            };
            let by = match axis {
                GuideAxis::Vertical => dx,
                GuideAxis::Horizontal => dy,
            };
            let with = if shift {
                Modifiers::SHIFT
            } else {
                Modifiers::NONE
            };
            // A held key repeats: every press of the frame counts.
            let times = if by == 0.0 {
                0
            } else {
                i.count_and_consume_key(with, key)
            };
            if times > 0 {
                return Some(KeyAsk::Move(by * times as f64));
            }
        }
        if i.consume_key(Modifiers::SHIFT, Key::F10) {
            return Some(KeyAsk::Menu);
        }
        if i.consume_key(Modifiers::NONE, Key::Delete) {
            return Some(KeyAsk::Delete);
        }
        // By its character: `+` is another key on each layout.
        let plus = |event: &egui::Event| matches!(event, egui::Event::Text(t) if t == "+");
        (!i.modifiers.command && i.events.iter().any(plus)).then_some(KeyAsk::Copy)
    })
}

impl Panel {
    /// The card on its list.
    pub(crate) fn list() -> Self {
        Self {
            selected: None,
            mode: Mode::List,
            field: None,
            moving: None,
            focus: true,
        }
    }

    /// The card on guide `index`.
    pub(crate) fn of(index: usize) -> Self {
        Self {
            selected: Some(index),
            ..Self::list()
        }
    }

    /// «Nueva vertical» or «Nueva horizontal»: at the centre of the page.
    pub(crate) fn new_guide(axis: GuideAxis, sheet: &Sheet<'_>) -> Self {
        Self {
            mode: Mode::New {
                axis,
                position: number(sheet.len(axis) / 2.0 / sheet.per()),
            },
            ..Self::list()
        }
    }

    /// «Duplicar» on guide `index`: its copy starts over it.
    pub(crate) fn copy_of(index: usize) -> Self {
        Self {
            mode: Mode::Copy {
                of: index,
                distance: "0".to_owned(),
                count: "1".to_owned(),
            },
            ..Self::of(index)
        }
    }

    /// Whether the card only lists: a click elsewhere closes it.
    pub(crate) fn is_list(&self) -> bool {
        self.mode == Mode::List
    }

    /// The guide chosen.
    pub(crate) fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The guide the arrows are moving, hidden where it was.
    pub(crate) fn moving(&self) -> Option<usize> {
        self.moving.map(|(index, ..)| index)
    }

    /// Forget a move with the arrows that is not kept yet; whether there
    /// was one. It is what «Deshacer» undoes first.
    pub(crate) fn take_back(&mut self) -> bool {
        self.field = None;
        self.moving.take().is_some()
    }

    /// The guides the card is about to make, for the canvas: `(axis, px)`.
    pub(crate) fn preview(&self, sheet: &Sheet<'_>) -> Vec<(GuideAxis, f64)> {
        if let Some((index, px, _)) = self.moving
            && let Some(guide) = sheet.guides.0.get(index)
        {
            return vec![(guide.axis, px)];
        }
        if let Mode::Even(by) = self.mode {
            let guides = even(sheet.size, by).0.into_iter();
            return guides.map(|g| (g.axis, g.position.value())).collect();
        }
        self.planned(sheet)
            .map(|(axis, at, _)| at.into_iter().map(|px| (axis, px)).collect())
            .unwrap_or_default()
    }

    /// The guides of «Nueva» or «Duplicar» and what is wrong with them;
    /// `None` on the list.
    fn planned(&self, sheet: &Sheet<'_>) -> Option<(GuideAxis, Vec<f64>, Option<Problem>)> {
        let per = sheet.per();
        let (axis, at) = match &self.mode {
            Mode::List | Mode::Even(_) => return None,
            Mode::New { axis, position } => {
                (*axis, read(position, sheet.unit).map(|v| vec![v * per]))
            }
            Mode::Copy {
                of,
                distance,
                count,
            } => {
                let guide = sheet.guides.0.get(*of)?;
                let from = ruler::guide_px(guide, sheet.dpi)?;
                let count = count.trim().parse::<u32>().ok();
                let count = count.filter(|n| (1..=MOST).contains(n));
                let distance = read(distance, sheet.unit);
                let at = distance
                    .zip(count)
                    .map(|(d, count)| copies(from, d * per, count));
                (guide.axis, at)
            }
        };
        let Some(at) = at else {
            return Some((axis, Vec::new(), Some(Problem::Unreadable)));
        };
        let problem = check(&at, &sheet.on(axis, None), sheet.len(axis));
        Some((axis, at, problem))
    }

    /// `px` as the person reads it: «1080 px».
    fn shown(sheet: &Sheet<'_>, px: f64) -> String {
        format!("{} {}", number(px / sheet.per()), symbol(sheet.unit))
    }

    /// A guide at `px`, written in the unit of the page.
    fn guide(sheet: &Sheet<'_>, axis: GuideAxis, px: f64) -> Guide {
        Guide {
            axis,
            position: Length::new(px / sheet.per(), sheet.unit),
            locked: false,
        }
    }

    /// `sheet`'s guides with guide `index` at `px`.
    fn moved(sheet: &Sheet<'_>, index: usize, px: f64) -> GuideSet {
        let mut set = sheet.guides.clone();
        if let Some(guide) = set.0.get_mut(index) {
            guide.position = Self::guide(sheet, guide.axis, px).position;
        }
        set
    }

    /// Shows the card over the top right of the canvas.
    pub(crate) fn show(
        &mut self,
        ctx: &egui::Context,
        (theme, texts): (&Theme, &Texts),
        sheet: &Sheet<'_>,
    ) -> Option<Ask> {
        // A guide may be gone since: an undo, another page.
        let there = |index: &usize| *index < sheet.guides.0.len();
        self.selected = self.selected.filter(there);
        self.moving = self.moving.filter(|(index, ..)| there(index));
        if matches!(&self.mode, Mode::Copy { of, .. } if !there(of)) {
            self.mode = Mode::List;
        }
        let mut ask = None;
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            // From the list it closes; else it goes back to it.
            if self.is_list() {
                return Some(Ask::Close);
            }
            self.mode = Mode::List;
            self.focus = true;
        }
        egui::Area::new(egui::Id::new("guides.panel"))
            .anchor(Align2::RIGHT_TOP, egui::vec2(-24.0, 96.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .inner_margin(16.0)
                    .show(ui, |ui| {
                        ui.set_width(300.0);
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                        ask = if self.is_list() {
                            self.list_view(ui, theme, texts, sheet)
                        } else {
                            self.plan_view(ui, theme, texts, sheet)
                        };
                        self.pieces_line(ui, theme, texts, sheet, &mut ask);
                    });
            });
        // The arrows stopped: the move is kept, one undo step.
        if ask.is_none()
            && let Some((index, px, since)) = self.moving
        {
            let left = since + SETTLE - ctx.input(|i| i.time);
            if left <= 0.0 {
                self.moving = None;
                self.field = None;
                ask = Some(Ask::Set(Self::moved(sheet, index, px)));
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        }
        ask
    }

    /// The buttons that make guides, the guides, and the chosen one's
    /// position and actions under it.
    fn list_view(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        sheet: &Sheet<'_>,
    ) -> Option<Ask> {
        let mut ask = None;
        let before = self.selected;
        ui.horizontal(|ui| {
            widgets::section_heading_top(ui, theme, plain(texts, "guides.panel"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let close = IconButton::new(Icon::Close, plain(texts, "guides.close")).small();
                if close.show(ui, theme).clicked() {
                    ask = Some(Ask::Close);
                }
            });
        });
        ui.horizontal(|ui| {
            for (axis, key) in [
                (GuideAxis::Vertical, "guides.new_vertical"),
                (GuideAxis::Horizontal, "guides.new_horizontal"),
            ] {
                if widgets::quiet(ui, theme, plain(texts, key)).clicked() {
                    *self = Self::new_guide(axis, sheet);
                }
            }
        });
        if widgets::quiet(ui, theme, plain(texts, "guides.even")).clicked() {
            self.mode = Mode::Even(suggested(sheet.size));
        }
        // By orientation, then by position.
        let mut rows: Vec<(usize, GuideAxis, f64, bool)> = sheet
            .guides
            .0
            .iter()
            .enumerate()
            .filter_map(|(index, guide)| {
                let px = match self.moving {
                    Some((moving, px, _)) if moving == index => px,
                    _ => ruler::guide_px(guide, sheet.dpi)?,
                };
                Some((index, guide.axis, px, guide.locked))
            })
            .collect();
        rows.sort_by(|a, b| {
            let side = |axis| usize::from(axis == GuideAxis::Horizontal);
            (side(a.1), a.2)
                .partial_cmp(&(side(b.1), b.2))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        if rows.is_empty() {
            ui.label(RichText::new(plain(texts, "guides.none")).color(theme.c("text.secondary")));
        }
        egui::ScrollArea::vertical()
            .id_salt("guides.rows")
            .max_height(280.0)
            .show(ui, |ui| {
                for row in rows {
                    let next = self.row(ui, theme, texts, sheet, row);
                    ask = ask.take().or(next);
                }
            });
        // «Nueva» and «Duplicar» take the keyboard on the next frame.
        if self.is_list() && self.selected == before {
            self.focus = false;
        }
        ask
    }

    /// One guide of the list.
    fn row(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        sheet: &Sheet<'_>,
        (index, axis, px, locked): (usize, GuideAxis, f64, bool),
    ) -> Option<Ask> {
        let mut ask = None;
        let on = self.selected == Some(index);
        let value = Self::shown(sheet, px);
        let name = texts.t(&match axis {
            GuideAxis::Vertical => {
                gafira_doc::msg!("guides.vertical_at", at = Text(value.clone()))
            }
            GuideAxis::Horizontal => {
                gafira_doc::msg!("guides.horizontal_at", at = Text(value.clone()))
            }
        });
        let button = if locked {
            let image = crate::icons::image(
                ui.ctx(),
                Icon::Locked,
                crate::icons::Weight::Regular,
                16.0,
                theme.c("text"),
            );
            egui::Button::image_and_text(image, name)
        } else {
            egui::Button::new(name)
        };
        let button = button
            .selected(on)
            .frame_when_inactive(false)
            .min_size(egui::vec2(ui.available_width(), 28.0));
        let row = ui.add(button);
        let spoken = texts.t(&match axis {
            GuideAxis::Vertical => gafira_doc::msg!("guides.vertical_spoken", at = Text(value)),
            GuideAxis::Horizontal => gafira_doc::msg!("guides.horizontal_spoken", at = Text(value)),
        });
        let spoken = if locked {
            format!("{spoken}, {}", plain(texts, "guides.locked"))
        } else {
            spoken
        };
        row.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, &spoken));
        if on && self.focus {
            row.request_focus();
            row.scroll_to_me(None);
        }
        if row.clicked() {
            self.selected = Some(index);
            row.request_focus();
        }
        if row.secondary_clicked()
            && let Some(at) = row.interact_pointer_pos()
        {
            self.selected = Some(index);
            ask = Some(Ask::Menu(index, at));
        }
        if row.has_focus() {
            self.selected = Some(index);
            keep_arrows(ui, row.id, axis);
            match guide_keys(ui, axis) {
                Some(KeyAsk::Move(by)) if !locked => {
                    self.moving = Some((index, px + by, ui.input(|i| i.time)));
                    self.field = None;
                }
                Some(KeyAsk::Copy) => *self = Self::copy_of(index),
                Some(KeyAsk::Delete) if !locked => {
                    ask = Some(Ask::Set(ruler::removed(sheet.guides, index)));
                    self.selected = None;
                }
                Some(KeyAsk::Menu) => ask = Some(Ask::Menu(index, row.rect.left_bottom())),
                _ => {}
            }
        }
        if on && self.is_list() {
            ask = self
                .chosen(ui, theme, texts, sheet, (index, axis, px, locked))
                .or(ask);
        }
        ask
    }

    /// The position and the actions of the chosen guide.
    fn chosen(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        sheet: &Sheet<'_>,
        (index, axis, px, locked): (usize, GuideAxis, f64, bool),
    ) -> Option<Ask> {
        let mut ask = None;
        let mut problem = None;
        // As tall as its field, so the name beside it is centred.
        let row = egui::Vec2::new(ui.available_width(), 33.0);
        let centred = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(row, centred, |ui| {
            ui.add_space(8.0);
            let mut text = match &self.field {
                Some((of, text)) if *of == index => text.clone(),
                _ => Self::shown(sheet, px),
            };
            let label = ui.label(plain(texts, axis_key(axis)));
            let field = ui
                .add_enabled(
                    !locked,
                    widgets::field(&mut text, String::new()).desired_width(92.0),
                )
                .labelled_by(label.id);
            let wanted = read(&text, sheet.unit).map(|v| v * sheet.per());
            problem = match wanted {
                None => Some(Problem::Unreadable),
                Some(at) => check(&[at], &sheet.on(axis, Some(index)), sheet.len(axis)),
            };
            if field.has_focus() || field.changed() {
                self.field = Some((index, text));
            }
            if field.lost_focus() {
                self.field = None;
                if let Some(at) = wanted.filter(|at| problem.is_none() && (at - px).abs() > SAME) {
                    self.moving = None;
                    ask = Some(Ask::Set(Self::moved(sheet, index, at)));
                }
                problem = None;
            }
            if self.field.is_none() {
                problem = None;
            }
            let copy = IconButton::new(Icon::CopySimple, plain(texts, "guides.copy"))
                .tooltip(format!("{} · +", plain(texts, "guides.copy")));
            if copy.show(ui, theme).clicked() {
                *self = Self::copy_of(index);
            }
            let (icon, key) = lock_item(locked);
            if IconButton::new(icon, plain(texts, key))
                .show(ui, theme)
                .clicked()
            {
                ask = Some(Ask::Set(locked_as(sheet.guides, index, !locked)));
            }
            ui.add_enabled_ui(!locked, |ui| {
                let delete = IconButton::new(Icon::Delete, plain(texts, "guides.delete"));
                if delete.show(ui, theme).clicked() {
                    ask = Some(Ask::Set(ruler::removed(sheet.guides, index)));
                    self.selected = None;
                }
            });
        });
        if let Some(problem) = problem {
            problem_line(ui, theme, texts, sheet, problem);
        }
        ask
    }

    /// «Nueva guía» or «Duplicar guía»: its fields, what is wrong, and the
    /// buttons.
    fn plan_view(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        sheet: &Sheet<'_>,
    ) -> Option<Ask> {
        let fresh = std::mem::take(&mut self.focus);
        let mut typed = false;
        match &mut self.mode {
            Mode::List => {}
            Mode::Even(by) => {
                widgets::section_heading_top(ui, theme, plain(texts, "guides.even_title"));
                steppers(ui, theme, texts, by);
                if sheet.guides.0.iter().any(|g| !g.locked) {
                    ui.label(
                        RichText::new(plain(texts, "guides.even_replaces"))
                            .color(theme.c("text.secondary")),
                    );
                }
                let set = evenly(sheet.guides, sheet.size, *by, sheet.dpi);
                let ready = *by != (1, 1);
                let mut ask = None;
                ui.horizontal(|ui| {
                    let split = ui.add_enabled_ui(ready, |ui| {
                        widgets::primary(ui, theme, plain(texts, "export.split_make"))
                    });
                    if split.inner.clicked() {
                        *self = Self::list();
                        ask = Some(Ask::Set(set));
                    } else if widgets::secondary(ui, theme, plain(texts, "guides.cancel")).clicked()
                    {
                        *self = Self::list();
                    }
                });
                return ask;
            }
            Mode::New { axis, position } => {
                let key = match axis {
                    GuideAxis::Vertical => "guides.new_vertical_title",
                    GuideAxis::Horizontal => "guides.new_horizontal_title",
                };
                widgets::section_heading_top(ui, theme, plain(texts, key));
                ui.horizontal(|ui| {
                    let label = ui.label(plain(texts, axis_key(*axis)));
                    let field = ui
                        .add(widgets::field(position, String::new()).desired_width(110.0))
                        .labelled_by(label.id);
                    ui.label(symbol(sheet.unit));
                    if fresh {
                        field.request_focus();
                    }
                    typed = field.lost_focus();
                });
            }
            Mode::Copy {
                of,
                distance,
                count,
            } => {
                widgets::section_heading_top(ui, theme, plain(texts, "guides.copy_title"));
                let guide = sheet.guides.0.get(*of)?;
                let (axis, from) = (guide.axis, ruler::guide_px(guide, sheet.dpi)?);
                let per = sheet.per();
                // The copy itself takes the arrows.
                let now = from + read(distance, sheet.unit).unwrap_or(0.0) * per;
                let name = texts.t(&gafira_doc::msg!(
                    "guides.copy_at",
                    at = Text(Self::shown(sheet, now))
                ));
                let copy = ui.add(
                    egui::Button::new(name)
                        .selected(true)
                        .min_size(egui::vec2(ui.available_width(), 28.0)),
                );
                if fresh {
                    copy.request_focus();
                }
                if copy.has_focus() {
                    keep_arrows(ui, copy.id, axis);
                    if let Some(KeyAsk::Move(by)) = guide_keys(ui, axis) {
                        *distance = number((now + by - from) / per);
                    }
                    typed |= ui.input(|i| i.key_pressed(Key::Enter));
                }
                ui.horizontal(|ui| {
                    let label = ui.label(plain(texts, "guides.distance"));
                    let field = ui
                        .add(widgets::field(distance, String::new()).desired_width(74.0))
                        .labelled_by(label.id);
                    typed |= field.lost_focus();
                    let label = ui.label(plain(texts, "guides.count"));
                    let field = ui
                        .add(widgets::field(count, String::new()).desired_width(40.0))
                        .labelled_by(label.id);
                    typed |= field.lost_focus();
                });
                if let Some((d, n)) = to_the_end(from, &sheet.on(axis, Some(*of)), sheet.len(axis))
                {
                    let text = texts.t(&gafira_doc::msg!(
                        "guides.to_the_end",
                        distance = Text(Self::shown(sheet, d))
                    ));
                    if widgets::quiet(ui, theme, text).clicked() {
                        *distance = number(d / per);
                        *count = n.to_string();
                    }
                }
            }
        }
        let (axis, at, problem) = self.planned(sheet)?;
        if let Some(problem) = problem {
            // A copy still over its guide is not a mistake yet.
            let over = matches!(&self.mode, Mode::Copy { distance, .. }
                if read(distance, sheet.unit) == Some(0.0));
            if over {
                ui.label(
                    RichText::new(plain(texts, "guides.copy_hint"))
                        .color(theme.c("text.secondary")),
                );
            } else {
                problem_line(ui, theme, texts, sheet, problem);
            }
        }
        let mut ask = None;
        ui.horizontal(|ui| {
            let ready = problem.is_none();
            let text = texts.t(&gafira_doc::msg!(
                "guides.add_count",
                count = Count(at.len() as u64)
            ));
            let add = ui
                .add_enabled_ui(ready, |ui| widgets::primary(ui, theme, text))
                .inner;
            let entered = typed && ui.input(|i| i.key_pressed(Key::Enter));
            if ready && (add.clicked() || entered) {
                let mut set = sheet.guides.clone();
                set.0
                    .extend(at.iter().map(|px| Self::guide(sheet, axis, *px)));
                // The first of the new ones stays chosen.
                *self = Self::of(sheet.guides.0.len());
                ask = Some(Ask::Set(set));
            } else if widgets::secondary(ui, theme, plain(texts, "guides.cancel")).clicked() {
                self.mode = Mode::List;
                self.focus = true;
            }
        });
        ask
    }

    /// How many pieces the page is cut into, said aloud when it changes, and
    /// the way to export them.
    fn pieces_line(
        &self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        sheet: &Sheet<'_>,
        ask: &mut Option<Ask>,
    ) {
        let count = sheet.pieces();
        if count < 2 {
            return;
        }
        ui.separator();
        let text = texts.t(&gafira_doc::msg!(
            "guides.pieces",
            count = Count(count as u64)
        ));
        let label = ui.label(RichText::new(text).color(theme.c("text.secondary")));
        live(ui, label.id);
        if self.is_list() && widgets::secondary(ui, theme, plain(texts, "guides.export")).clicked()
        {
            *ask = Some(Ask::Export);
        }
    }
}

/// What the menu of a guide asks for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum MenuAsk {
    Properties,
    Copy,
    /// The guide locked, unlocked or gone.
    Set(GuideSet),
}

/// The menu of guide `index` at `at` of the screen; whether it stays open,
/// and what was chosen. When it is `fresh` it takes the keyboard.
pub(crate) fn menu(
    ctx: &egui::Context,
    (theme, texts): (&Theme, &Texts),
    sheet: &Sheet<'_>,
    (index, at): (usize, egui::Pos2),
    fresh: bool,
) -> (bool, Option<MenuAsk>) {
    let Some(guide) = sheet.guides.0.get(index) else {
        return (false, None);
    };
    let mut open = true;
    let mut ask = None;
    let id = egui::Id::new("guides.menu");
    egui::Popup::new(
        id,
        ctx.clone(),
        egui::PopupAnchor::Position(at),
        egui::LayerId::new(egui::Order::Foreground, id),
    )
    .kind(egui::PopupKind::Menu)
    .style(egui::containers::menu::menu_style)
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
    .open_bool(&mut open)
    .show(|ui| {
        widgets::menu_style(ui, theme);
        ui.set_width(220.0);
        let supr = ui
            .ctx()
            .format_shortcut(&egui::KeyboardShortcut::new(Modifiers::NONE, Key::Delete));
        let (lock_icon, lock) = lock_item(guide.locked);
        let set = |guides| Some(MenuAsk::Set(guides));
        for (icon, key, keys, enabled, does) in [
            (
                Icon::Settings,
                "guides.properties",
                None,
                true,
                Some(MenuAsk::Properties),
            ),
            (
                Icon::CopySimple,
                "guides.copy",
                Some("+".to_owned()),
                true,
                Some(MenuAsk::Copy),
            ),
            (
                lock_icon,
                lock,
                None,
                true,
                set(locked_as(sheet.guides, index, !guide.locked)),
            ),
            (
                Icon::Delete,
                "guides.delete",
                Some(supr),
                !guide.locked,
                set(ruler::removed(sheet.guides, index)),
            ),
        ] {
            let what = (icon, plain(texts, key));
            let item = crate::editor::menu_response(ui, theme, what, keys, enabled);
            if fresh && key == "guides.properties" {
                item.request_focus();
            }
            if item.clicked() {
                ask = does;
            }
        }
    });
    let escaped = ctx.input(|i| i.key_pressed(Key::Escape));
    // The click that opened it is not one outside of it.
    let stays = (open || fresh) && !escaped && ask.is_none();
    (stays, ask)
}

/// The text of `id` is read aloud by a screen reader when it changes.
pub(crate) fn live(ui: &egui::Ui, id: egui::Id) {
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_live(egui::accesskit::Live::Polite);
    });
}

/// The arrows along `axis` stay on the widget `id`; the others go on to the
/// next control.
fn keep_arrows(ui: &egui::Ui, id: egui::Id, axis: GuideAxis) {
    let filter = egui::EventFilter {
        horizontal_arrows: axis == GuideAxis::Vertical,
        vertical_arrows: axis == GuideAxis::Horizontal,
        ..egui::EventFilter::default()
    };
    ui.memory_mut(|m| m.set_focus_lock_filter(id, filter));
}

fn axis_key(axis: GuideAxis) -> &'static str {
    match axis {
        GuideAxis::Vertical => "guides.position_x",
        GuideAxis::Horizontal => "guides.position_y",
    }
}

/// The icon and the text of what locks or unlocks a guide.
pub(crate) fn lock_item(locked: bool) -> (Icon, &'static str) {
    if locked {
        (Icon::Unlocked, "guides.unlock")
    } else {
        (Icon::Locked, "guides.lock")
    }
}

/// `guides` with guide `index` locked or not.
pub(crate) fn locked_as(guides: &GuideSet, index: usize, locked: bool) -> GuideSet {
    let mut set = guides.clone();
    if let Some(guide) = set.0.get_mut(index) {
        guide.locked = locked;
    }
    set
}

fn problem_line(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    sheet: &Sheet<'_>,
    problem: Problem,
) {
    let message = match problem {
        Problem::Unreadable => gafira_doc::msg!("guides.unreadable"),
        Problem::Taken(px) => {
            gafira_doc::msg!("guides.taken", at = Text(Panel::shown(sheet, px)))
        }
        Problem::Outside(px) => {
            gafira_doc::msg!("guides.outside", at = Text(Panel::shown(sheet, px)))
        }
    };
    let label = ui.label(RichText::new(texts.t(&message)).color(theme.c("error.fg")));
    live(ui, label.id);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(axis: GuideAxis, at: f64) -> Guide {
        Guide {
            axis,
            position: Length::new(at, Unit::Px),
            locked: false,
        }
    }

    fn sheet(guides: &GuideSet) -> Sheet<'_> {
        Sheet {
            guides,
            size: (6480.0, 1920.0),
            dpi: 96.0,
            unit: Unit::Px,
        }
    }

    // S156-06: the quick example of the spec: one guide at 1080 repeated to
    // the end gives four copies and six pieces.
    #[test]
    fn s156_06_a_guide_repeats_to_the_end() {
        assert_eq!(to_the_end(1080.0, &[], 6480.0), Some((1080.0, 4)));
        let at = copies(1080.0, 1080.0, 4);
        assert_eq!(at, [2160.0, 3240.0, 4320.0, 5400.0]);
        assert_eq!(check(&at, &[1080.0], 6480.0), None);
        // From the guide before it, and nothing past the edge.
        assert_eq!(to_the_end(300.0, &[100.0, 900.0], 1000.0), Some((200.0, 3)));
        assert_eq!(to_the_end(900.0, &[], 1000.0), None);
        assert_eq!(copies(500.0, -100.0, 2), [400.0, 300.0]);
    }

    // S156-06: a copy over another guide, on an edge or out is told.
    #[test]
    fn s156_06_a_place_that_is_taken_or_outside_is_told() {
        assert_eq!(
            check(&[50.0, 80.0], &[80.0], 100.0),
            Some(Problem::Taken(80.0))
        );
        assert_eq!(
            check(&[50.0, 100.0], &[], 100.0),
            Some(Problem::Outside(100.0))
        );
        assert_eq!(check(&[0.0], &[], 100.0), Some(Problem::Outside(0.0)));
        assert_eq!(
            check(&[f64::INFINITY], &[], 100.0),
            Some(Problem::Outside(f64::INFINITY))
        );
    }

    // S156-07: with no guides the page is cut as most people want it.
    #[test]
    fn s156_07_the_first_cut_fits_the_page() {
        assert_eq!(suggested((6480.0, 1920.0)), (6, 1));
        assert_eq!(suggested((1080.0, 1080.0)), (3, 3));
        assert_eq!(suggested((1080.0, 1920.0)), (1, 2));
        assert_eq!(suggested((3000.0, 1000.0)), (3, 1));
        assert_eq!(suggested((f64::NAN, 1.0)), (2, 1));
        let guides = even((6480.0, 1920.0), (6, 2));
        assert_eq!(sheet(&guides).pieces(), 12);
        assert_eq!(guides.0[4], line(GuideAxis::Vertical, 5400.0));
    }

    // S156-06: positions are read as people write them.
    #[test]
    fn s156_06_positions_are_read_with_their_unit() {
        assert_eq!(read(" 1080 px", Unit::Px), Some(1080.0));
        assert_eq!(read("-2,5", Unit::Cm), Some(-2.5));
        assert_eq!(read("doce", Unit::Px), None);
        assert_eq!(number(1080.0), "1080");
        assert_eq!(number(0.12349), "0.123");
    }

    /// One frame of `panel` with `events`; what it asks.
    fn frame(
        ctx: &egui::Context,
        panel: &mut Panel,
        guides: &GuideSet,
        time: f64,
        events: Vec<egui::Event>,
    ) -> Option<Ask> {
        let theme = Theme::new(gafira_theme::ThemeTokens::embedded().expect("tokens"));
        let texts = Texts::new(gafira_ports::i18n::Locale::Es);
        let modifiers = events
            .iter()
            .find_map(|e| match e {
                egui::Event::Key { modifiers, .. } => Some(*modifiers),
                _ => None,
            })
            .unwrap_or_default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            time: Some(time),
            modifiers,
            events,
            ..Default::default()
        };
        let mut ask = None;
        let _ = ctx.run(input, |ctx| {
            ask = panel.show(ctx, (&theme, &texts), &sheet(guides));
        });
        ask
    }

    fn press(key: Key, modifiers: Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    // S156-08: with the keyboard alone: arrows move the guide in one step,
    // `+` copies it, Esc leaves everything as it was, Supr deletes it, and a
    // locked one stays.
    #[test]
    fn s156_08_a_guide_from_the_keyboard() {
        let ctx = egui::Context::default();
        Theme::new(gafira_theme::ThemeTokens::embedded().expect("tokens")).apply(&ctx);
        let guides = GuideSet(vec![line(GuideAxis::Vertical, 1080.0)]);
        let mut panel = Panel::of(0);
        // An area measures itself on its first frame.
        for at in 0..3 {
            assert_eq!(
                frame(&ctx, &mut panel, &guides, f64::from(at) * 0.01, vec![]),
                None
            );
        }
        let right = press(Key::ArrowRight, Modifiers::NONE);
        let far = press(Key::ArrowRight, Modifiers::SHIFT);
        assert_eq!(frame(&ctx, &mut panel, &guides, 0.1, vec![right]), None);
        assert_eq!(frame(&ctx, &mut panel, &guides, 0.2, vec![far]), None);
        assert_eq!(
            panel.preview(&sheet(&guides)),
            [(GuideAxis::Vertical, 1091.0)]
        );
        let kept = frame(&ctx, &mut panel, &guides, 1.0, vec![]);
        let moved = GuideSet(vec![line(GuideAxis::Vertical, 1091.0)]);
        assert_eq!(kept, Some(Ask::Set(moved)));

        let plus = egui::Event::Text("+".to_owned());
        frame(&ctx, &mut panel, &guides, 1.1, vec![plus]);
        assert!(!panel.is_list(), "duplicating");
        assert_eq!(
            panel.preview(&sheet(&guides)),
            [(GuideAxis::Vertical, 1080.0)]
        );
        frame(&ctx, &mut panel, &guides, 1.2, vec![]);
        let far = press(Key::ArrowRight, Modifiers::SHIFT);
        frame(&ctx, &mut panel, &guides, 1.3, vec![far]);
        assert_eq!(
            panel.preview(&sheet(&guides)),
            [(GuideAxis::Vertical, 1090.0)]
        );
        let esc = press(Key::Escape, Modifiers::NONE);
        assert_eq!(frame(&ctx, &mut panel, &guides, 1.4, vec![esc]), None);
        assert!(panel.is_list());
        assert!(panel.preview(&sheet(&guides)).is_empty());

        // Again, and Enter keeps the copy.
        let plus = egui::Event::Text("+".to_owned());
        frame(&ctx, &mut panel, &guides, 1.5, vec![]);
        frame(&ctx, &mut panel, &guides, 1.6, vec![plus]);
        frame(&ctx, &mut panel, &guides, 1.7, vec![]);
        frame(
            &ctx,
            &mut panel,
            &guides,
            1.8,
            vec![press(Key::ArrowRight, Modifiers::SHIFT)],
        );
        let enter = press(Key::Enter, Modifiers::NONE);
        let made = frame(&ctx, &mut panel, &guides, 1.9, vec![enter]);
        let both = GuideSet(vec![
            line(GuideAxis::Vertical, 1080.0),
            line(GuideAxis::Vertical, 1090.0),
        ]);
        assert_eq!(made, Some(Ask::Set(both.clone())));

        let delete = || press(Key::Delete, Modifiers::NONE);
        let locked = locked_as(&both, 1, true);
        frame(&ctx, &mut panel, &locked, 2.0, vec![]);
        assert_eq!(frame(&ctx, &mut panel, &locked, 2.1, vec![delete()]), None);
        let gone = frame(&ctx, &mut panel, &both, 2.2, vec![delete()]);
        assert_eq!(gone, Some(Ask::Set(guides.clone())));
    }

    // S156-08: a new guide starts at the centre and Enter makes it.
    #[test]
    fn s156_08_a_new_guide_starts_at_the_centre() {
        let ctx = egui::Context::default();
        Theme::new(gafira_theme::ThemeTokens::embedded().expect("tokens")).apply(&ctx);
        let none = GuideSet::default();
        let mut panel = Panel::new_guide(GuideAxis::Horizontal, &sheet(&none));
        for at in 0..3 {
            frame(&ctx, &mut panel, &none, f64::from(at) * 0.01, vec![]);
        }
        assert_eq!(
            panel.preview(&sheet(&none)),
            [(GuideAxis::Horizontal, 960.0)]
        );
        let enter = press(Key::Enter, Modifiers::NONE);
        let made = frame(&ctx, &mut panel, &none, 0.1, vec![enter]);
        let want = GuideSet(vec![line(GuideAxis::Horizontal, 960.0)]);
        assert_eq!(made, Some(Ask::Set(want)));
    }
}
