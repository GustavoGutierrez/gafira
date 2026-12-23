//! Elementos → Símbolos (spec 165): two lists, the emojis in colour
//! ([`crate::emoji_library`]) and the special characters. A character goes into the text
//! being written or chosen, at its caret, or in a new text of its own.
//!
//! The characters are `assets/symbols/symbols.json`, made by `tools/gen_symbols.py` with
//! the font that draws the ones a design's font lacks.

use std::sync::OnceLock;

use egui::{Align2, FontFamily, FontId, Pos2, RichText, Sense, Vec2};
use serde::Deserialize;

use crate::charts::plain;
use crate::emoji_library::{self as emojis, EmojiPanel, folded, rank};
use crate::icon_library::dynamic;
use crate::style::Theme;
use crate::text::Texts;

const DATA: &str = include_str!("../../../assets/symbols/symbols.json");
/// The characters of a category shown before «Ver todo».
const PREVIEW: usize = 21;
const COLUMNS: usize = 7;

#[derive(Deserialize)]
pub(crate) struct Category {
    key: String,
    /// The character, its Spanish and English names and more words.
    chars: Vec<(char, String, String, String)>,
}

/// The characters, read once.
pub(crate) fn library() -> &'static [Category] {
    static LIBRARY: OnceLock<Vec<Category>> = OnceLock::new();
    LIBRARY.get_or_init(|| serde_json::from_str(DATA).unwrap_or_default())
}

type Entry = (&'static str, &'static (char, String, String, String));

/// The characters that answer `query`, the best ones first, each once.
fn search(query: &str, name_of: &dyn Fn(&str) -> String) -> Vec<Entry> {
    let word = folded(query);
    let asked = query.trim();
    let mut found: Vec<(u8, usize, Entry)> = Vec::new();
    for category in library() {
        let of = folded(&name_of(&category.key));
        for entry in &category.chars {
            let (c, es, en, more) = entry;
            let place = if asked.chars().eq([*c]) {
                Some(0)
            } else if word.is_empty() {
                None
            } else {
                let names = folded(&format!("{es} {en}"));
                rank(&names, &format!("{names}{}{of}", folded(more)), &word)
            };
            if let Some(place) = place {
                found.push((place, found.len(), (category.key.as_str(), entry)));
            }
        }
    }
    found.sort_by_key(|(place, order, _)| (*place, *order));
    found.into_iter().map(|(_, _, entry)| entry).collect()
}

/// What was chosen, and where it was dropped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Picked {
    Emoji(emojis::Picked),
    Character(char, Option<Pos2>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tab {
    Emoji,
    #[default]
    Characters,
}

/// The state of the panel.
#[derive(Default)]
pub(crate) struct SymbolPanel {
    tab: Tab,
    query: String,
    open: Option<usize>,
    /// The last pass it was shown in.
    seen: u64,
}

impl SymbolPanel {
    /// Entering again starts at the characters: the emojis have their own
    /// category.
    fn enter(&mut self, pass: u64) {
        if pass > self.seen + 1 {
            self.tab = Tab::default();
        }
        self.seen = pass;
    }

    /// The panel, with the emojis of `emoji`. `into_text` says whether a character goes
    /// into a text of the page.
    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        (theme, texts): (&Theme, &Texts),
        emoji: &mut EmojiPanel,
        into_text: bool,
        can_drop: &dyn Fn(Pos2) -> bool,
    ) -> Option<Picked> {
        self.enter(ui.ctx().cumulative_pass_nr());
        ui.horizontal(|ui| {
            for (tab, key) in [
                (Tab::Emoji, "symbols.tab_emoji"),
                (Tab::Characters, "symbols.tab_characters"),
            ] {
                let on = self.tab == tab;
                let label = RichText::new(plain(texts, key))
                    .font(theme.font("ui-label"))
                    .color(theme.c(if on { "text" } else { "text.muted" }));
                let response = ui.add(egui::Button::new(label).frame(false));
                if on {
                    let r = response.rect;
                    ui.painter().line_segment(
                        [r.left_bottom(), r.right_bottom()],
                        egui::Stroke::new(2.0, theme.c("primary.bg")),
                    );
                }
                if response.clicked() {
                    self.tab = tab;
                }
                ui.add_space(8.0);
            }
        });
        ui.add_space(8.0);
        match self.tab {
            Tab::Emoji => emoji.show(ui, theme, texts, can_drop).map(Picked::Emoji),
            Tab::Characters => self
                .characters(ui, theme, texts, into_text, can_drop)
                .map(|(c, at)| Picked::Character(c, at)),
        }
    }

    fn characters(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        into_text: bool,
        can_drop: &dyn Fn(Pos2) -> bool,
    ) -> Option<(char, Option<Pos2>)> {
        ui.add(crate::widgets::field(
            &mut self.query,
            plain(texts, "symbols.search"),
        ));
        ui.add_space(6.0);
        let hint = if into_text {
            "symbols.into_text"
        } else {
            "symbols.new_text"
        };
        ui.label(
            RichText::new(plain(texts, hint))
                .font(theme.font("caption"))
                .color(theme.c("text.secondary")),
        );
        ui.add_space(8.0);
        let name = |key: &str| texts.t(&dynamic(&format!("symbols.cat_{key}")));
        let mut picked = None;
        egui::ScrollArea::vertical()
            .id_salt("symbols.library")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() - 12.0);
                let mut grid = |ui: &mut egui::Ui, items: &[Entry]| {
                    if let Some(found) = grid(ui, (theme, texts), items, &name, can_drop) {
                        picked = Some(found);
                    }
                };
                let of = |c: &'static Category| -> Vec<Entry> {
                    c.chars.iter().map(|e| (c.key.as_str(), e)).collect()
                };
                if !self.query.trim().is_empty() {
                    let found = search(&self.query, &name);
                    if found.is_empty() {
                        ui.label(
                            RichText::new(plain(texts, "symbols.none"))
                                .font(theme.font("body-sm"))
                                .color(theme.c("text.secondary")),
                        );
                    }
                    grid(ui, &found);
                    return;
                }
                if let Some(open) = self.open.and_then(|i| library().get(i)) {
                    if emojis::back(ui, theme, &name(&open.key)) {
                        self.open = None;
                    }
                    grid(ui, &of(open));
                    return;
                }
                for (i, category) in library().iter().enumerate() {
                    let all = plain(texts, "icons.see_all");
                    if emojis::section(ui, theme, &name(&category.key), &all) {
                        self.open = Some(i);
                    }
                    let items = of(category);
                    grid(ui, &items[..items.len().min(PREVIEW)]);
                    ui.add_space(10.0);
                }
            });
        picked
    }
}

/// The font that draws every character of the list.
fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(gafira_theme::SYMBOLS.family.into()))
}

fn grid(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    items: &[Entry],
    name_of: &dyn Fn(&str) -> String,
    can_drop: &dyn Fn(Pos2) -> bool,
) -> Option<(char, Option<Pos2>)> {
    let mut picked = None;
    let gap = 4.0;
    let side = ((ui.available_width() - gap * (COLUMNS as f32 - 1.0)) / COLUMNS as f32).floor();
    for row in items.chunks(COLUMNS) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(gap);
            for (category, (c, es, en, _)) in row {
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::splat(side), Sense::click_and_drag());
                if !ui.is_rect_visible(rect) {
                    continue;
                }
                let hot = response.hovered() || response.dragged() || response.has_focus();
                ui.painter().rect_filled(
                    rect,
                    6.0,
                    theme.c(if hot { "secondary.bg.hover" } else { "surface" }),
                );
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    c,
                    font(side * 0.55),
                    theme.c("text"),
                );
                if hot {
                    ui.ctx().set_cursor_icon(if response.dragged() {
                        egui::CursorIcon::Grabbing
                    } else {
                        egui::CursorIcon::PointingHand
                    });
                }
                let said = if texts.locale == gafira_ports::i18n::Locale::Es {
                    es
                } else {
                    en
                };
                let said = if said.is_empty() {
                    name_of(category)
                } else {
                    said.clone()
                };
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &said)
                });
                let response = response.on_hover_text(said);
                let pointer = ui.input(|i| i.pointer.latest_pos());
                if let Some(p) = pointer
                    && response.dragged()
                {
                    ui.ctx()
                        .layer_painter(egui::LayerId::new(
                            egui::Order::Tooltip,
                            egui::Id::new("symbols.ghost"),
                        ))
                        .text(p, Align2::CENTER_CENTER, c, font(48.0), theme.c("text"));
                }
                if response.clicked() {
                    picked = Some((*c, None));
                }
                if let Some(p) = pointer
                    && response.drag_stopped()
                    && can_drop(p)
                {
                    picked = Some((*c, Some(p)));
                }
            }
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
    picked
}

/// `words` with `c` in place of the characters of `range` (character indices, cut to the
/// text), and where the caret goes.
pub(crate) fn put(words: &str, range: &std::ops::Range<usize>, c: char) -> (String, usize) {
    let count = words.chars().count();
    let (from, to) = (range.start.min(count), range.end.min(count));
    let out = words
        .chars()
        .take(from)
        .chain([c])
        .chain(words.chars().skip(to.max(from)))
        .collect();
    (out, from + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    // S165-06: the search takes both languages, the category and the character itself.
    #[test]
    fn s165_06_the_search_finds_characters() {
        let found = |q: &str| -> String {
            search(q, &|key| {
                if key == "greek" { "Griego" } else { "" }.to_owned()
            })
            .iter()
            .map(|e| e.1.0)
            .collect()
        };
        assert!(found("raiz cuadrada").starts_with('\u{221a}'));
        assert!(found("pi").contains('\u{3c0}'));
        assert!(found("infinity").contains('\u{221e}'));
        assert!(found("griego").contains('\u{3a9}'));
        assert!(found("\u{2264}").contains('\u{2264}'));
        assert!(found("un medio").starts_with('½'));
        assert!(found("zzzz").is_empty());
    }

    // S165-05: coming back opens the characters, not the emojis left open.
    #[test]
    fn s165_05_the_panel_opens_at_the_characters() {
        let mut panel = SymbolPanel::default();
        panel.enter(10);
        assert_eq!(panel.tab, Tab::Characters);
        panel.tab = Tab::Emoji;
        panel.enter(11);
        assert_eq!(panel.tab, Tab::Emoji, "it stays while it is open");
        panel.enter(20);
        assert_eq!(panel.tab, Tab::Characters);
    }

    // S165-07: a character goes where the caret is, over the letters chosen.
    #[test]
    fn s165_07_a_character_goes_at_the_caret() {
        assert_eq!(put("año", &(1..1), '\u{3c0}'), ("a\u{3c0}ño".into(), 2));
        assert_eq!(put("año", &(1..3), '\u{3c0}'), ("a\u{3c0}".into(), 2));
        assert_eq!(put("año", &(9..9), '\u{3c0}'), ("año\u{3c0}".into(), 4));
        assert_eq!(put("", &(0..0), '\u{3c0}'), ("\u{3c0}".into(), 1));
    }
}
