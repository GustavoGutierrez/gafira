//! What the spell checker shows (spec 167): the menu of a marked word and
//! «Idioma de revisión», the dialog that chooses the language of a text or
//! of the document and downloads the ones missing.

use std::ops::Range;

use egui::{Align, Key, Layout, Modifiers, Rect, RichText, Sense, Stroke, Vec2};
use gafira_doc::msg::{Message, MessageKey};
use gafira_doc::{NO_LANGUAGE, NodeId, PageId};
use gafira_ports::i18n::Locale;
use gafira_ports::update::UpdateError;
use gafira_spell::catalog::{self, Entry};
use gafira_spell::rules;

use crate::icons::{self, Icon, Weight};
use crate::shortcuts::{self, Held, Hold};
use crate::spell::{self, Mark, Problem, Spelling};
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

fn t(texts: &Texts, key: &'static str) -> String {
    texts.t(&Message {
        key: MessageKey(key),
        args: Vec::new(),
    })
}

/// The menu of a text being written: of the word marked there, or without
/// one the usual actions alone.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Menu {
    pub(crate) mark: Option<Mark>,
    /// How its fix reads, when it says nothing alone.
    pub(crate) shown: Option<String>,
    pub(crate) spellings: Vec<String>,
    /// The language there, for the title.
    pub(crate) language: String,
    /// The row the keys are on.
    pub(crate) at: Option<usize>,
    /// Where it opened, when no word holds it.
    pub(crate) place: Option<egui::Pos2>,
}

/// What a row of the menu does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Use(String),
    Once,
    All,
    Add,
    Language,
    Cut,
    Copy,
    Paste,
}

struct Row {
    text: String,
    act: Act,
    keys: Option<egui::KeyboardShortcut>,
    first: bool,
    enabled: bool,
    /// A line over it.
    apart: bool,
}

/// Why a piece of text is marked, when its word is right by itself.
pub(crate) fn reason(kind: rules::Kind) -> &'static str {
    match kind {
        rules::Kind::Spaces => "spelling.rule_spaces",
        rules::Kind::Mark => "spelling.rule_mark",
        rules::Kind::Opening => "spelling.rule_opening",
        rules::Kind::Repeated => "spelling.rule_repeated",
        rules::Kind::Mistake => "spelling.rule_mistake",
    }
}

impl Menu {
    fn rows(&self, texts: &Texts, chosen: bool) -> Vec<Row> {
        let row = |text: String, act: Act| Row {
            text,
            act,
            keys: None,
            first: false,
            enabled: true,
            apart: false,
        };
        let mut rows = Vec::new();
        if let Some(mark) = &self.mark {
            for (at, spelling) in self.spellings.iter().enumerate() {
                let mut one = row(
                    self.shown.clone().unwrap_or_else(|| spelling.clone()),
                    Act::Use(spelling.clone()),
                );
                one.first = at == 0;
                rows.push(one);
            }
            let mut once = row(t(texts, "spelling.once"), Act::Once);
            once.apart = true;
            rows.push(once);
            rows.push(row(t(texts, "spelling.all"), Act::All));
            if mark.problem == Problem::Unknown {
                rows.push(row(t(texts, "spelling.add"), Act::Add));
            }
        }
        let mut language = row(t(texts, "spelling.language_more"), Act::Language);
        language.apart = !rows.is_empty();
        rows.push(language);
        let usual = [
            ("editor.cut", Act::Cut, shortcuts::CUT, chosen),
            ("editor.copy", Act::Copy, shortcuts::COPY, chosen),
            ("editor.paste", Act::Paste, shortcuts::PASTE, true),
        ];
        for (at, (key, act, keys, enabled)) in usual.into_iter().enumerate() {
            rows.push(Row {
                keys: Some(keys),
                enabled,
                apart: at == 0,
                ..row(t(texts, key), act)
            });
        }
        rows
    }

    /// Takes the keys of the menu before the text reads them: ↑ and ↓ go
    /// over its rows, Enter does the one they are on.
    pub(crate) fn keys(&mut self, ui: &egui::Ui, texts: &Texts, chosen: bool) -> Option<Act> {
        let rows = self.rows(texts, chosen);
        let enabled: Vec<usize> = (0..rows.len()).filter(|i| rows[*i].enabled).collect();
        let step = |at: Option<usize>, forward: bool| {
            let place = at.and_then(|at| enabled.iter().position(|i| *i == at));
            let count = enabled.len();
            let next = match (place, forward) {
                (None, true) => 0,
                (None, false) => count.saturating_sub(1),
                (Some(p), true) => (p + 1) % count.max(1),
                (Some(p), false) => (p + count - 1) % count.max(1),
            };
            enabled.get(next).copied()
        };
        ui.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                self.at = step(self.at, true);
            }
            if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                self.at = step(self.at, false);
            }
            self.at
                .filter(|_| i.consume_key(Modifiers::NONE, Key::Enter))
                .and_then(|at| rows.get(at))
                .map(|row| row.act.clone())
        })
    }

    /// Draws it beside `anchor`, on the side with room and leaving the word
    /// in sight. What was clicked, and where the menu is.
    pub(crate) fn show(
        &self,
        ctx: &egui::Context,
        (theme, texts): (&Theme, &Texts),
        anchor: Rect,
        chosen: bool,
    ) -> (Option<Act>, Option<Rect>) {
        let rows = self.rows(texts, chosen);
        let screen = ctx.content_rect();
        let font = |first: bool| {
            if first {
                theme.bold_font("body-sm")
            } else {
                theme.font("body-sm")
            }
        };
        let title = match &self.mark {
            Some(Mark {
                problem: Problem::Rule(kind, _),
                ..
            }) => t(texts, reason(*kind)),
            Some(_) => format!(
                "{} · {}",
                t(texts, "spelling.title"),
                spell::name(&self.language, texts.locale)
            ),
            None => spell::name(&self.language, texts.locale),
        };
        // The width of every row whole, measured in its own font before the
        // first frame, so none is broken into lines (§3.2).
        let wide = |text: &str, font: egui::FontId| {
            ctx.fonts_mut(|f| {
                f.layout_no_wrap(text.to_owned(), font, theme.c("text"))
                    .size()
            })
        };
        let mut width = wide(&title, theme.font("caption")).x;
        let mut tall: f32 = 32.0;
        for row in &rows {
            let size = wide(&row.text, font(row.first));
            let keys = row.keys.as_ref().map_or(0.0, |keys| {
                wide(&shortcuts::text(ctx, *keys), theme.font("body-sm")).x + 32.0
            });
            width = width.max(size.x + keys);
            tall = tall.max(size.y + 10.0);
        }
        let width = (width + 2.0 * SIDE).clamp(220.0, (screen.width() - 32.0).max(220.0));
        let mut picked = None;
        let popup = egui::Popup::new(
            egui::Id::new("spelling.menu"),
            ctx.clone(),
            anchor,
            egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("spelling.menu.layer"),
            ),
        )
        .kind(egui::PopupKind::Menu)
        .align(egui::RectAlign::BOTTOM_START)
        .align_alternatives(&[
            egui::RectAlign::TOP_START,
            egui::RectAlign::BOTTOM_END,
            egui::RectAlign::TOP_END,
            egui::RectAlign::RIGHT_START,
            egui::RectAlign::LEFT_START,
        ])
        .gap(6.0)
        .width(width)
        .close_behavior(egui::PopupCloseBehavior::IgnoreClicks)
        .show(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
            egui::ScrollArea::vertical()
                .max_height((screen.height() - 48.0).max(120.0))
                .show(ui, |ui| {
                    ui.set_width(width);
                    let (head, _) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::hover());
                    ui.painter().text(
                        head.left_center() + Vec2::new(SIDE, 0.0),
                        egui::Align2::LEFT_CENTER,
                        title,
                        theme.font("caption"),
                        theme.c("text.secondary"),
                    );
                    if self.mark.is_some() && self.spellings.is_empty() {
                        let size = Vec2::new(width, tall);
                        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                        ui.painter().text(
                            rect.left_center() + Vec2::new(SIDE, 0.0),
                            egui::Align2::LEFT_CENTER,
                            t(texts, "spelling.none"),
                            theme.font("body-sm"),
                            theme.c("text.muted"),
                        );
                    }
                    for (at, row) in rows.iter().enumerate() {
                        if row.apart {
                            let size = Vec2::new(width, 9.0);
                            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                            ui.painter().hline(
                                rect.x_range(),
                                rect.center().y,
                                Stroke::new(1.0, theme.c("border")),
                            );
                        }
                        if row_of(
                            ui,
                            theme,
                            row,
                            (at, self.at),
                            (width, tall),
                            font(row.first),
                        ) {
                            picked = Some(row.act.clone());
                        }
                    }
                });
        });
        (picked, popup.map(|shown| shown.response.rect))
    }
}

/// The room at the sides of a row.
const SIDE: f32 = 12.0;

/// A row of the menu, all of it to be clicked. Whether it was.
fn row_of(
    ui: &mut egui::Ui,
    theme: &Theme,
    row: &Row,
    (at, on): (usize, Option<usize>),
    (width, tall): (f32, f32),
    font: egui::FontId,
) -> bool {
    let sense = if row.enabled {
        Sense::CLICK
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, tall), sense);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, row.enabled, &row.text)
    });
    let lit = on == Some(at) || (row.enabled && response.hovered());
    if lit {
        ui.painter()
            .rect_filled(rect, theme.radius_md(), theme.c("secondary.bg"));
    }
    if on == Some(at) {
        response.scroll_to_me(None);
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            theme.radius_md(),
            Stroke::new(1.5, theme.c("focus.ring")),
            egui::StrokeKind::Inside,
        );
    }
    let ink = theme.c(if row.enabled { "text" } else { "text.disabled" });
    let keys = row.keys.as_ref().map(|keys| {
        let text = shortcuts::text(ui.ctx(), *keys);
        ui.painter()
            .layout_no_wrap(text, theme.font("body-sm"), theme.c("text.muted"))
    });
    let taken = keys.as_ref().map_or(0.0, |keys| keys.size().x + 24.0);
    let mut job = egui::text::LayoutJob::single_section(
        row.text.clone(),
        egui::TextFormat::simple(font, ink),
    );
    // One line always; only a word wider than the window ends in «…», and
    // it reads whole under the pointer.
    job.wrap = egui::text::TextWrapping::truncate_at_width(width - 2.0 * SIDE - taken + 1.0);
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let cut = galley.elided;
    ui.painter().galley(
        egui::pos2(rect.min.x + SIDE, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    if let Some(keys) = keys {
        ui.painter().galley(
            egui::pos2(
                rect.max.x - SIDE - keys.size().x,
                rect.center().y - keys.size().y / 2.0,
            ),
            keys,
            ink,
        );
    }
    let clicked = response.clicked();
    if cut {
        response.on_hover_text(&row.text);
    }
    clicked
}

/// What a language is chosen for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// The letters chosen in a text.
    Letters(PageId, NodeId, Range<usize>),
    /// What is written next where the caret is.
    Next(PageId, NodeId, usize),
    /// Every word of these elements.
    Elements(PageId, Vec<NodeId>),
    Document,
}

/// What «Idioma de revisión» answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    pub(crate) target: Target,
    /// The tag; `None` takes the one of the document, or of Gafira.
    pub(crate) language: Option<String>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Answer {
    Open,
    Cancel,
    Apply(Choice),
}

/// «Idioma de revisión», open.
pub(crate) struct LanguageDialog {
    pub(crate) target: Target,
    /// The languages there now.
    now: Vec<String>,
    /// The one the document gives, and the one Gafira gives it.
    document: String,
    app: String,
    /// «Todo el documento» is chosen instead of `target`.
    whole: bool,
    /// What the list has chosen: nothing yet, the one inherited, or a tag.
    pub(crate) picked: Option<Option<String>>,
    unchecked: bool,
    detect: bool,
    search: String,
    focused: bool,
}

const WIDTH: f32 = 480.0;

impl LanguageDialog {
    /// Over `target`, whose languages are `now` and `set` the one its words
    /// have of their own, if it is one for all; `document` is the one of the
    /// document (its own or what it takes) and `own` whether it is its own.
    pub(crate) fn new(
        target: Target,
        now: Vec<String>,
        set: Option<Option<String>>,
        (document, app): (String, String),
        detect: bool,
    ) -> Self {
        let unchecked = now == [NO_LANGUAGE];
        Self {
            whole: target == Target::Document,
            target,
            now,
            document,
            app,
            picked: set.filter(|_| !unchecked),
            unchecked,
            detect,
            search: String::new(),
            focused: false,
        }
    }

    fn choice(&self) -> Option<Choice> {
        let language = if self.unchecked {
            Some(NO_LANGUAGE.to_owned())
        } else {
            self.picked.clone()?
        };
        Some(Choice {
            target: if self.whole {
                Target::Document
            } else {
                self.target.clone()
            },
            language,
        })
    }

    /// Whether `entry` is what was searched: its name in any language of the
    /// interface, without accents, or its tag.
    fn finds(&self, entry: &Entry) -> bool {
        let wanted = crate::colors::plain(self.search.trim());
        [entry.es, entry.en, entry.tag]
            .iter()
            .any(|name| crate::colors::plain(name).contains(&wanted))
    }

    pub(crate) fn show(
        &mut self,
        ctx: &egui::Context,
        (theme, texts): (&Theme, &Texts),
        spelling: &mut Spelling,
        arrived: Option<&str>,
    ) -> Answer {
        // A language that has just come is the one chosen.
        if let Some(tag) = arrived {
            self.picked = Some(Some(tag.to_owned()));
        }
        let mut answer = if matches!(shortcuts::take_held(ctx), Some(Held::Escape)) {
            Answer::Cancel
        } else {
            Answer::Open
        };
        let screen = ctx.content_rect().size();
        let frame = egui::Frame::popup(&ctx.style())
            .inner_margin(egui::Margin::same(24))
            .corner_radius(16.0);
        let modal = egui::Modal::new(egui::Id::new("spelling.language"))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(WIDTH.min(screen.x - 80.0));
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                if self.header(ui, theme, texts) {
                    answer = Answer::Cancel;
                }
                self.scope(ui, theme, texts);
                ui.add_space(12.0);
                let field = ui.add_enabled(
                    !self.unchecked,
                    widgets::field(&mut self.search, t(texts, "spelling.search")),
                );
                if !std::mem::replace(&mut self.focused, true) {
                    field.request_focus();
                }
                ui.add_space(8.0);
                let tall = (screen.y - 470.0).clamp(140.0, 320.0);
                if self.list(ui, (theme, texts), spelling, tall)
                    && let Some(choice) = self.choice()
                {
                    answer = Answer::Apply(choice);
                }
                self.notice(ui, (theme, texts), spelling);
                ui.add_space(14.0);
                self.switches(ui, theme, texts);
                ui.add_space(20.0);
                let row = Vec2::new(ui.available_width(), 40.0);
                ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center), |ui| {
                    let ready = self.choice().is_some() || self.detect != spelling.detects();
                    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    let apply = ui
                        .add_enabled_ui(ready, |ui| {
                            widgets::primary(ui, theme, t(texts, "spelling.apply")).clicked()
                        })
                        .inner;
                    if ready && (apply || enter) {
                        spelling.set_detect(self.detect);
                        answer = self.choice().map_or(Answer::Cancel, Answer::Apply);
                    }
                    if widgets::secondary(ui, theme, t(texts, "spelling.cancel")).clicked() {
                        answer = Answer::Cancel;
                    }
                });
            });
        if modal.backdrop_response.clicked() {
            answer = Answer::Cancel;
        }
        if answer == Answer::Open {
            shortcuts::hold(ctx, Hold::Dialog);
        } else {
            if matches!(answer, Answer::Apply(_)) {
                spelling.set_detect(self.detect);
            }
            spelling.cancel();
        }
        answer
    }

    fn header(&self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) -> bool {
        let mut close = false;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(t(texts, "spelling.language"))
                    .font(theme.font("h3"))
                    .color(theme.c("text")),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                close = widgets::IconButton::new(Icon::Close, t(texts, "spelling.cancel"))
                    .show(ui, theme)
                    .clicked();
            });
        });
        ui.add_space(14.0);
        close
    }

    /// What the language is for: the text chosen or the whole document.
    fn scope(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        ui.label(
            RichText::new(t(texts, "spelling.for"))
                .font(theme.font("ui-label"))
                .color(theme.c("text")),
        );
        ui.add_space(8.0);
        let chosen = match &self.target {
            Target::Letters(..) => Some(t(texts, "spelling.scope_letters")),
            Target::Next(..) => Some(t(texts, "spelling.scope_next")),
            Target::Elements(_, nodes) if nodes.len() == 1 => {
                Some(t(texts, "spelling.scope_element"))
            }
            Target::Elements(_, nodes) => Some(texts.t(&gafira_doc::msg!(
                "spelling.scope_elements",
                count = Count(nodes.len() as u64)
            ))),
            Target::Document => None,
        };
        let before = self.whole;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            let text = |text: String| RichText::new(text).font(theme.font("body-sm"));
            if let Some(chosen) = chosen {
                ui.radio_value(&mut self.whole, false, text(chosen));
                ui.radio_value(
                    &mut self.whole,
                    true,
                    text(t(texts, "spelling.scope_document")),
                );
            } else {
                ui.label(
                    text(t(texts, "spelling.scope_document_hint")).color(theme.c("text.secondary")),
                );
            }
        });
        if before != self.whole {
            // Another place, another language there: nothing chosen yet.
            self.picked = None;
        }
    }

    /// The languages: the one inherited, the ones here and the ones to
    /// download. Whether a double click applied one.
    fn list(
        &mut self,
        ui: &mut egui::Ui,
        (theme, texts): (&Theme, &Texts),
        spelling: &mut Spelling,
        tall: f32,
    ) -> bool {
        let mut apply = false;
        let locale = texts.locale;
        let (here, mut away): (Vec<&'static Entry>, Vec<&'static Entry>) = catalog::LANGUAGES
            .iter()
            .filter(|entry| self.finds(entry))
            .partition(|entry| spelling.has(entry.tag));
        away.sort_by_key(|entry| crate::colors::plain(spell::name_of(entry, locale)));
        egui::Frame::NONE
            .fill(theme.c("surface.raised"))
            .stroke(Stroke::new(1.0, theme.c("border")))
            .corner_radius(12.0)
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if self.unchecked {
                    ui.disable();
                }
                egui::ScrollArea::vertical()
                    .id_salt("spelling.languages")
                    .max_height(tall)
                    .min_scrolled_height(tall)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width() - 12.0);
                        if self.search.trim().is_empty() {
                            let (key, tag) = if self.whole {
                                ("spelling.like_app", &self.app)
                            } else {
                                ("spelling.like_document", &self.document)
                            };
                            let name = format!("{} · {}", t(texts, key), spell::name(tag, locale));
                            let on = self.picked == Some(None);
                            let row = language_row(ui, theme, &name, on);
                            if row.clicked() {
                                self.picked = Some(None);
                            }
                            apply |= row.double_clicked();
                        }
                        for entry in &here {
                            let on = self.is_picked(entry.tag);
                            let row = language_row(ui, theme, spell::name_of(entry, locale), on);
                            if row.clicked() {
                                self.picked = Some(Some(entry.tag.to_owned()));
                            }
                            apply |= row.double_clicked();
                        }
                        if !away.is_empty() && spelling.can_download() {
                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(t(texts, "spelling.to_download"))
                                    .font(theme.font("caption"))
                                    .color(theme.c("text.secondary")),
                            );
                            ui.add_space(4.0);
                            for entry in &away {
                                download_row(ui, (theme, texts), entry, spelling);
                            }
                        }
                        if here.is_empty() && (away.is_empty() || !spelling.can_download()) {
                            ui.add_space(24.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(t(texts, "spelling.none_found"))
                                        .font(theme.font("body-sm"))
                                        .color(theme.c("text.secondary")),
                                );
                            });
                        }
                    });
            });
        apply
    }

    fn is_picked(&self, tag: &str) -> bool {
        let of = |t: &str| catalog::find(t).map(|entry| entry.tag);
        matches!(&self.picked, Some(Some(picked)) if of(picked) == Some(tag))
    }

    /// What there is now when it is more than one, or why a download failed.
    fn notice(&self, ui: &mut egui::Ui, (theme, texts): (&Theme, &Texts), spelling: &Spelling) {
        if let Some((tag, error)) = &spelling.failed {
            ui.add_space(10.0);
            let why = match error {
                UpdateError::Offline => "spelling.offline",
                UpdateError::Write(_) => "spelling.not_written",
                _ => "spelling.failed",
            };
            let text = format!("{}: {}", spell::name(tag, texts.locale), t(texts, why));
            let text = RichText::new(text).font(theme.font("body-sm"));
            widgets::note(ui, Icon::Warning, text, theme.c("error.fg"));
        } else if self.now.len() > 1 && !self.whole && self.picked.is_none() {
            ui.add_space(10.0);
            let names: Vec<String> = self
                .now
                .iter()
                .map(|tag| language_name(tag, texts))
                .collect();
            let text = format!("{}: {}", t(texts, "spelling.several"), names.join(", "));
            ui.label(
                RichText::new(text)
                    .font(theme.font("body-sm"))
                    .color(theme.c("text.secondary")),
            );
        }
    }

    fn switches(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        let text = |key| {
            RichText::new(t(texts, key))
                .font(theme.font("body-sm"))
                .color(theme.c("text"))
        };
        ui.checkbox(&mut self.detect, text("spelling.detect"))
            .on_hover_text(t(texts, "spelling.detect_hint"));
        ui.add_space(8.0);
        ui.checkbox(&mut self.unchecked, text("spelling.unchecked"));
    }
}

/// The name of a language, or «Sin revisar».
pub(crate) fn language_name(tag: &str, texts: &Texts) -> String {
    if tag == NO_LANGUAGE {
        t(texts, "spelling.not_checked")
    } else {
        spell::name(tag, texts.locale)
    }
}

/// A language that can be chosen, with a tick when it is.
fn language_row(ui: &mut egui::Ui, theme: &Theme, name: &str, on: bool) -> egui::Response {
    let size = Vec2::new(ui.available_width(), 34.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::CLICK);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, name)
    });
    let fill = if on {
        Some("selection.bg")
    } else if response.hovered() || response.has_focus() {
        Some("secondary.bg")
    } else {
        None
    };
    if let Some(fill) = fill {
        ui.painter()
            .rect_filled(rect, theme.radius_md(), theme.c(fill));
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            theme.radius_md(),
            Stroke::new(1.5, theme.c("focus.ring")),
            egui::StrokeKind::Inside,
        );
    }
    let ink = theme.c("text");
    ui.painter().text(
        rect.left_center() + Vec2::new(12.0, 0.0),
        egui::Align2::LEFT_CENTER,
        name,
        theme.font(if on { "ui-label" } else { "body-sm" }),
        ink,
    );
    if on {
        let at = egui::pos2(rect.max.x - 20.0, rect.center().y);
        icons::image(ui.ctx(), Icon::Check, Weight::Regular, 16.0, ink)
            .paint_at(ui, Rect::from_center_size(at, Vec2::splat(16.0)));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A language to download: its size, «Descargar», and how it goes.
fn download_row(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    entry: &'static Entry,
    spelling: &mut Spelling,
) {
    let size = Vec2::new(ui.available_width(), 38.0);
    let now = spelling
        .downloading()
        .map(|(tag, share)| (tag == entry.tag, share));
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.add_space(12.0);
        ui.label(
            RichText::new(spell::name_of(entry, texts.locale))
                .font(theme.font("body-sm"))
                .color(theme.c("text")),
        )
        .on_hover_text(format!(
            "{}: {}",
            t(texts, "spelling.license"),
            entry.license
        ));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some((true, share)) = now {
                if widgets::quiet(ui, theme, t(texts, "spelling.cancel")).clicked() {
                    spelling.cancel();
                }
                ui.add(
                    egui::ProgressBar::new(share)
                        .desired_width(110.0)
                        .desired_height(8.0),
                );
                return;
            }
            let name = t(texts, "spelling.download");
            let ask = ui.add_enabled_ui(now.is_none(), |ui| widgets::quiet(ui, theme, name));
            if ask.inner.clicked() {
                spelling.install(ui.ctx(), entry);
            }
            ui.label(
                RichText::new(megabytes(entry.size(), texts.locale))
                    .font(theme.font("caption"))
                    .color(theme.c("text.muted")),
            );
        });
    });
}

fn megabytes(bytes: u64, locale: Locale) -> String {
    let text = format!("{:.1} MB", (bytes as f64 / 1_000_000.0).max(0.1));
    match locale {
        Locale::Es => text.replace('.', ","),
        Locale::En => text,
    }
}

/// What the bottom bar says of the spelling.
pub(crate) struct Status {
    /// The languages of what is chosen.
    pub(crate) languages: Vec<String>,
    /// How many pieces of text there are to look at in the document.
    pub(crate) count: usize,
    /// A language without its dictionary.
    pub(crate) missing: Option<String>,
    /// «Revisión completada», just after looking for the next one.
    pub(crate) done: bool,
    /// Why the language cannot be changed: only locked elements.
    pub(crate) locked: bool,
}

/// What was clicked in the bottom bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BarAsk {
    Language,
    Next,
}

/// The language and what there is to look at, at the left of the bottom bar.
pub(crate) fn bar(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    status: &Status,
    next_tip: String,
) -> Option<BarAsk> {
    let mut asked = None;
    let whole = match status.languages.as_slice() {
        [one] => language_name(one, texts),
        _ => t(texts, "spelling.several"),
    };
    let short = ui.ctx().content_rect().width() < 1100.0;
    let text = match status.languages.as_slice() {
        [one] if short && one != NO_LANGUAGE => one.to_uppercase(),
        _ => whole.clone(),
    };
    let tip = if status.locked {
        t(texts, "spelling.locked")
    } else {
        format!("{}: {whole}", t(texts, "spelling.language"))
    };
    let button = |ui: &mut egui::Ui, icon: Icon, text: String, ink: egui::Color32, on: bool| {
        ui.scope(|ui| {
            widgets::menu_style(ui, theme);
            ui.spacing_mut().button_padding = Vec2::new(8.0, 4.0);
            ui.spacing_mut().icon_spacing = 6.0;
            let image = icons::image(ui.ctx(), icon, Weight::Regular, 16.0, ink);
            let label = RichText::new(text).font(theme.font("ui-label")).color(ink);
            ui.add_enabled(
                on,
                egui::Button::image_and_text(image, label).corner_radius(theme.radius_md()),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
        })
        .inner
    };
    let ink = theme.c("text.secondary");
    if button(ui, Icon::Language, text, ink, !status.locked)
        .on_hover_text(&tip)
        .on_disabled_hover_text(&tip)
        .clicked()
    {
        asked = Some(BarAsk::Language);
    }
    if let Some(tag) = &status.missing {
        let text = texts.t(&gafira_doc::msg!(
            "spelling.missing",
            name = Text(spell::name(tag, texts.locale))
        ));
        if button(ui, Icon::Warning, text, theme.c("warning.fg"), true).clicked() {
            asked = Some(BarAsk::Language);
        }
    }
    if status.count > 0 {
        let text = texts.t(&gafira_doc::msg!(
            "spelling.count",
            count = Count(status.count as u64)
        ));
        if button(ui, Icon::Text, text, theme.c("error.fg"), true)
            .on_hover_text(next_tip)
            .clicked()
        {
            asked = Some(BarAsk::Next);
        }
    } else if status.done {
        button(
            ui,
            Icon::Check,
            t(texts, "spelling.done"),
            theme.c("success.fg"),
            true,
        );
    }
    asked
}
