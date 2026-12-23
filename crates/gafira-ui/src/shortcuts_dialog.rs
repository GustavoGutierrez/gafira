//! «Atajos de teclado» of «Ayuda» (spec 163): every shortcut by group, with
//! a search, and «Personalizar» to change them. A new combination is
//! pressed, not chosen from lists; one in use says whose it is before it
//! moves.

use egui::{Align, Key, Layout, Rect, RichText, Sense, Stroke, StrokeKind, Vec2, vec2};
use gafira_doc::msg::{Message, MessageKey};

use crate::icons::{self, Icon, Weight};
use crate::shortcuts::{self, Action, Held, Hold, Keymap, Owner};
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// The room of the dialog's content and around it.
const WIDTH: f32 = 680.0;
const PAD: i8 = 28;
/// The height of a row, and the side of the room of each of its icons.
const ROW: f32 = 46.0;
const SLOT: f32 = 32.0;

/// Why the keys just pressed were not taken at once.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Trouble {
    Reserved(egui::KeyboardShortcut),
    Taken(egui::KeyboardShortcut, Owner),
}

/// The action whose new keys are awaited.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Recording {
    action: &'static Action,
    trouble: Option<Trouble>,
}

/// The state of the open dialog.
#[derive(Debug, Default)]
pub(crate) struct View {
    search: String,
    editing: bool,
    recording: Option<Recording>,
    /// «Restablecer todo» was pressed once and waits for the confirmation.
    confirm: bool,
    /// Frames drawn since it opened: the list starts from the top.
    frames: u8,
}

/// What a frame of the dialog leaves.
#[derive(Debug, Default)]
pub(crate) struct Outcome {
    pub(crate) close: bool,
    /// The shortcuts changed: to be kept and put in force.
    pub(crate) map: Option<Keymap>,
}

fn t(texts: &Texts, key: &'static str) -> String {
    texts.t(&Message {
        key: MessageKey(key),
        args: Vec::new(),
    })
}

impl View {
    /// The keys pressed for the action being recorded: kept at once when
    /// free, or told why not.
    fn press(&mut self, map: &Keymap, keys: egui::KeyboardShortcut) -> Option<Keymap> {
        let recording = self.recording.as_mut()?;
        let action = recording.action;
        // Enter answers «Usar aquí».
        if let Some(Trouble::Taken(wanted, _)) = recording.trouble
            && keys == egui::KeyboardShortcut::new(egui::Modifiers::NONE, Key::Enter)
        {
            return Some(self.take(map, wanted));
        }
        // Its own default is always allowed back.
        if shortcuts::reserved(keys) && keys != action.keys {
            recording.trouble = Some(Trouble::Reserved(keys));
            return None;
        }
        if let Some(owner) = map.clash(action, keys) {
            recording.trouble = Some(Trouble::Taken(keys, owner));
            return None;
        }
        Some(self.take(map, keys))
    }

    /// Gives `keys` to the action being recorded, whoever had them.
    fn take(&mut self, map: &Keymap, keys: egui::KeyboardShortcut) -> Keymap {
        let mut map = map.clone();
        if let Some(recording) = self.recording.take() {
            map.assign(recording.action, keys);
        }
        map
    }

    /// «Restaurar» of a row: at once, or asking when the default keys are of
    /// another action now.
    fn restore(&mut self, map: &Keymap, action: &'static Action) -> Option<Keymap> {
        self.recording = Some(Recording {
            action,
            trouble: None,
        });
        self.press(map, action.keys)
    }

    /// Esc leaves the recording, or else the dialog.
    fn escape(&mut self) -> bool {
        self.recording.take().is_none()
    }

    fn shows(&self, ctx: &egui::Context, texts: &Texts, map: &Keymap, action: &Action) -> bool {
        let wanted = crate::colors::plain(&self.search);
        if wanted.is_empty() || self.recording.is_some_and(|r| r.action == action) {
            return true;
        }
        let keys = map
            .keys(action)
            .map(|keys| shortcuts::text(ctx, keys).to_lowercase())
            .unwrap_or_default();
        crate::colors::plain(&t(texts, action.label)).contains(&wanted)
            || keys.contains(&wanted.replace(' ', ""))
    }
}

pub(crate) fn show(
    ctx: &egui::Context,
    theme: &Theme,
    texts: &Texts,
    view: &mut View,
    map: &Keymap,
) -> Outcome {
    let mut out = Outcome::default();
    match shortcuts::take_held(ctx) {
        Some(Held::Escape) => out.close = view.escape(),
        Some(Held::Keys(keys)) => out.map = view.press(map, keys),
        None => {}
    }
    let frame = egui::Frame::popup(&ctx.style())
        .inner_margin(egui::Margin::same(PAD))
        .corner_radius(16.0);
    let screen = ctx.content_rect().size();
    let modal = egui::Modal::new(egui::Id::new("help.shortcuts"))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(WIDTH.min(screen.x - 120.0));
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            header(ui, theme, texts, view, &mut out);
            ui.add_space(18.0);
            let list = (screen.y - 330.0).clamp(200.0, 640.0);
            let mut area = egui::ScrollArea::vertical()
                .id_salt("help.shortcuts.list")
                .max_height(list)
                .min_scrolled_height(list)
                .auto_shrink([false, false]);
            if view.frames < 3 {
                view.frames += 1;
                area = area.vertical_scroll_offset(0.0);
            }
            area.show(ui, |ui| {
                // Room for the scroll bar beside the cards.
                ui.set_width(ui.available_width() - 14.0);
                groups(ui, theme, texts, view, map, &mut out);
            });
            ui.add_space(20.0);
            footer(ui, theme, texts, view, map, &mut out);
        });
    // A click outside does not lose a combination half made.
    if modal.backdrop_response.clicked() && view.recording.take().is_none() {
        out.close = true;
    }
    if out.close {
        *view = View::default();
    } else {
        let hold = if view.recording.is_some() {
            Hold::Record
        } else {
            Hold::Dialog
        };
        shortcuts::hold(ctx, hold);
    }
    out
}

fn header(ui: &mut egui::Ui, theme: &Theme, texts: &Texts, view: &mut View, out: &mut Outcome) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(t(texts, "help.shortcuts"))
                .font(theme.font("h3"))
                .color(theme.c("text")),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::IconButton::new(Icon::Close, t(texts, "keys.close"))
                .show(ui, theme)
                .clicked()
            {
                out.close = true;
            }
        });
    });
    ui.add_space(4.0);
    let hint = if view.editing {
        "keys.hint_edit"
    } else {
        "keys.hint"
    };
    ui.label(
        RichText::new(t(texts, hint))
            .font(theme.font("body-sm"))
            .color(theme.c("text.secondary")),
    );
    ui.add_space(16.0);
    let search = ui.add(widgets::field(&mut view.search, t(texts, "keys.search")));
    if search.gained_focus() {
        view.recording = None;
    }
}

fn groups(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    view: &mut View,
    map: &Keymap,
    out: &mut Outcome,
) {
    let mut any = false;
    for group in &shortcuts::GROUPS {
        let rows: Vec<&'static Action> = group
            .actions
            .iter()
            .filter(|action| view.shows(ui.ctx(), texts, map, action))
            .collect();
        if rows.is_empty() {
            continue;
        }
        if any {
            ui.add_space(24.0);
        }
        any = true;
        ui.label(
            RichText::new(t(texts, group.title))
                .font(theme.font("ui-label"))
                .strong()
                .color(theme.c("text.secondary")),
        );
        ui.add_space(8.0);
        egui::Frame::NONE
            .fill(theme.c("surface.raised"))
            .stroke(Stroke::new(1.0, theme.c("border")))
            .corner_radius(12.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for (at, action) in rows.into_iter().enumerate() {
                    if at > 0 {
                        line(ui, theme);
                    }
                    row(ui, theme, texts, view, map, action, out);
                }
            });
    }
    if !any {
        ui.add_space(48.0);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(t(texts, "keys.none_found"))
                    .font(theme.font("body"))
                    .color(theme.c("text.secondary")),
            );
        });
    }
}

/// The thin line between two rows of a card.
fn line(ui: &mut egui::Ui, theme: &Theme) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range().shrink(16.0),
        rect.center().y,
        Stroke::new(1.0, theme.c("border")),
    );
}

fn row(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    view: &mut View,
    map: &Keymap,
    action: &'static Action,
    out: &mut Outcome,
) {
    let name = t(texts, action.label).replace('…', "");
    let recording = view.recording.filter(|r| r.action == action);
    let keys = map.keys(action);
    let size = vec2(ui.available_width(), ROW);
    // While editing the whole row asks for the new keys, not only its box.
    let sense = if view.editing && !action.fixed {
        Sense::CLICK
    } else {
        Sense::hover()
    };
    let (rect, whole) = ui.allocate_exact_size(size, sense);
    if recording.is_none() && view.editing && !action.fixed && ui.rect_contains_pointer(rect) {
        ui.painter()
            .rect_filled(rect.shrink(1.0), 11.0, theme.c("surface.sunken"));
    }
    ui.scope_builder(
        egui::UiBuilder::new()
            .id_salt(action.id)
            .max_rect(rect.shrink2(vec2(16.0, 0.0)))
            .layout(Layout::right_to_left(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if view.editing {
                buttons(ui, theme, texts, (view, map, action), keys, out);
                ui.add_space(6.0);
            }
            let look = match (recording, view.editing && !action.fixed) {
                (Some(_), _) => Look::Recording,
                (None, true) => Look::Editable,
                (None, false) => Look::Plain,
            };
            if key_box(ui, theme, texts, &name, keys, look).clicked() || whole.clicked() {
                view.confirm = false;
                view.recording = match recording {
                    Some(_) => None,
                    None => Some(Recording {
                        action,
                        trouble: None,
                    }),
                };
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.add(
                    egui::Label::new(
                        RichText::new(&name)
                            .font(theme.font("body"))
                            .color(theme.c("text")),
                    )
                    .truncate(),
                );
                if view.editing && map.is_changed(action) {
                    ui.label(
                        RichText::new(t(texts, "keys.changed"))
                            .font(theme.font("caption"))
                            .color(theme.c("text.secondary")),
                    );
                }
            });
        },
    );
    if let Some(recording) = recording {
        notice(ui, theme, texts, (view, map), recording, out);
    }
}

/// The icons at the end of a row while editing; each keeps its room, so the
/// combinations stay in line.
fn buttons(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    (view, map, action): (&mut View, &Keymap, &'static Action),
    keys: Option<egui::KeyboardShortcut>,
    out: &mut Outcome,
) {
    let slot = |ui: &mut egui::Ui, shown: bool, icon: Icon, tip: String| {
        ui.allocate_ui_with_layout(
            Vec2::splat(SLOT),
            Layout::centered_and_justified(egui::Direction::LeftToRight),
            |ui| {
                ui.set_min_size(Vec2::splat(SLOT));
                shown
                    && widgets::IconButton::new(icon, tip)
                        .small()
                        .show(ui, theme)
                        .clicked()
            },
        )
        .inner
    };
    if action.fixed {
        ui.allocate_space(vec2(SLOT, SLOT));
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(SLOT), Sense::hover());
        let at = Rect::from_center_size(rect.center(), Vec2::splat(16.0));
        let color = theme.c("text.muted");
        icons::paint(ui.painter(), at, Icon::Locked, Weight::Regular, color);
        response.on_hover_text(t(texts, "keys.fixed"));
        return;
    }
    if slot(ui, keys.is_some(), Icon::Close, t(texts, "keys.remove")) {
        let mut next = map.clone();
        next.clear(action);
        view.recording = None;
        out.map = Some(next);
    }
    let was = shortcuts::text(ui.ctx(), action.keys);
    let tip = texts.t(&gafira_doc::msg!("keys.restore", keys = Text(was)));
    if slot(ui, map.is_changed(action), Icon::RotateLeft, tip)
        && let Some(next) = view.restore(map, action)
    {
        out.map = Some(next);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Plain,
    Editable,
    Recording,
}

/// The keys of an action, each on its cap; a button while editing.
fn key_box(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    name: &str,
    keys: Option<egui::KeyboardShortcut>,
    look: Look,
) -> egui::Response {
    const CAP: f32 = 26.0;
    const GAP: f32 = 4.0;
    let caps = match look {
        Look::Recording => shortcuts::held_caps(ui.ctx(), ui.input(|i| i.modifiers)),
        _ => keys.map_or_else(Vec::new, |keys| shortcuts::caps(ui.ctx(), keys)),
    };
    let words = match (look, caps.is_empty()) {
        (Look::Recording, true) => Some(t(texts, "keys.press")),
        (Look::Recording, false) => Some("…".to_owned()),
        (_, true) => Some(t(texts, "keys.none")),
        _ => None,
    };
    let words_color = if look == Look::Recording {
        theme.c("text")
    } else {
        theme.c("text.secondary")
    };
    let words = words.map(|words| {
        ui.painter()
            .layout_no_wrap(words, theme.font("ui-label"), words_color)
    });
    let caps: Vec<_> = caps
        .into_iter()
        .map(|cap| {
            ui.painter()
                .layout_no_wrap(cap, theme.font("ui-label"), theme.c("text"))
        })
        .collect();
    let cap_width = |galley: &egui::Galley| (galley.size().x + 14.0).max(CAP);
    let mut widths: Vec<f32> = caps.iter().map(|galley| cap_width(galley)).collect();
    widths.extend(words.iter().map(|galley| galley.size().x));
    let gaps = GAP * (widths.len().max(1) - 1) as f32;
    let content = widths.iter().sum::<f32>() + gaps;
    let (size, sense) = if look == Look::Plain {
        (vec2(content, CAP), Sense::hover())
    } else {
        (vec2((content + 16.0).max(168.0), 36.0), Sense::click())
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let painter = ui.painter();
    if look != Look::Plain {
        let fill = if response.hovered() && look == Look::Editable {
            theme.c("secondary.bg")
        } else {
            theme.c("surface")
        };
        let stroke = if look == Look::Recording || response.has_focus() {
            Stroke::new(2.0, theme.c("focus.ring"))
        } else {
            Stroke::new(1.0, theme.c("border"))
        };
        painter.rect(rect, 8.0, fill, stroke, StrokeKind::Inside);
    }
    let mut x = if look == Look::Plain {
        rect.right() - content
    } else {
        rect.center().x - content / 2.0
    };
    for galley in caps {
        let width = cap_width(&galley);
        let cap = Rect::from_min_size(egui::pos2(x, rect.center().y - CAP / 2.0), vec2(width, CAP));
        let edge = Stroke::new(1.0, theme.c("border"));
        painter.rect(cap, 6.0, theme.c("secondary.bg"), edge, StrokeKind::Inside);
        let at = cap.center() - galley.size() / 2.0;
        painter.galley(at, galley, theme.c("text"));
        x += width + GAP;
    }
    if let Some(galley) = words {
        let at = egui::pos2(x, rect.center().y - galley.size().y / 2.0);
        painter.galley(at, galley, words_color);
    }
    if look != Look::Plain {
        let said = match keys {
            Some(keys) => format!("{name}: {}", shortcuts::text(ui.ctx(), keys)),
            None => format!("{name}: {}", t(texts, "keys.none")),
        };
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, said.clone())
        });
    }
    response
}

/// Under the row being recorded: what to do, or why the keys pressed were
/// not taken.
fn notice(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    (view, map): (&mut View, &Keymap),
    recording: Recording,
    out: &mut Outcome,
) {
    let text = |keys| shortcuts::text(ui.ctx(), keys);
    let name = |action: &Action| t(texts, action.label).replace('…', "");
    let (said, effect) = match recording.trouble {
        None => (t(texts, "keys.press_hint"), None),
        Some(Trouble::Reserved(keys)) => (
            texts.t(&gafira_doc::msg!("keys.reserved", keys = Text(text(keys)))),
            None,
        ),
        Some(Trouble::Taken(keys, owner)) => {
            let other = name(owner.action);
            let effect = match map.keys(owner.action).filter(|_| !owner.main) {
                Some(rest) => texts.t(&gafira_doc::msg!(
                    "keys.taken_also",
                    action = Text(other.clone()),
                    keys = Text(text(rest))
                )),
                None => texts.t(&gafira_doc::msg!(
                    "keys.taken_main",
                    action = Text(other.clone())
                )),
            };
            let said = texts.t(&gafira_doc::msg!(
                "keys.taken",
                keys = Text(text(keys)),
                action = Text(other)
            ));
            (said, Some((keys, effect)))
        }
    };
    let shown = egui::Frame::NONE
        .outer_margin(egui::Margin {
            left: 16,
            right: 16,
            top: 0,
            bottom: 14,
        })
        .inner_margin(egui::Margin::symmetric(14, 12))
        .fill(theme.c("selection.bg"))
        .corner_radius(10.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                if recording.trouble.is_some() {
                    let color = theme.c("text");
                    ui.add(icons::image(
                        ui.ctx(),
                        Icon::Warning,
                        Weight::Regular,
                        18.0,
                        color,
                    ));
                }
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(said)
                            .font(theme.font("body-sm"))
                            .color(theme.c("text")),
                    );
                    let Some((keys, effect)) = effect else {
                        return;
                    };
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(effect)
                            .font(theme.font("body-sm"))
                            .color(theme.c("text.secondary")),
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if widgets::primary(ui, theme, t(texts, "keys.use_here")).clicked() {
                            out.map = Some(view.take(map, keys));
                        }
                        if widgets::quiet(ui, theme, t(texts, "keys.another")).clicked() {
                            view.recording = Some(Recording {
                                trouble: None,
                                ..recording
                            });
                        }
                    });
                });
            });
        })
        .response;
    // The last row of the list grows below the edge: bring it into view.
    if !ui.clip_rect().contains_rect(shown.rect) {
        shown.scroll_to_me(None);
    }
}

fn footer(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    view: &mut View,
    map: &Keymap,
    out: &mut Outcome,
) {
    ui.horizontal(|ui| {
        ui.set_min_height(40.0);
        if view.editing && view.confirm {
            ui.label(
                RichText::new(t(texts, "keys.reset_ask"))
                    .font(theme.font("body-sm"))
                    .color(theme.c("text")),
            );
            ui.add_space(4.0);
            if widgets::secondary(ui, theme, t(texts, "keys.reset_yes")).clicked() {
                out.map = Some(Keymap::default());
                view.confirm = false;
            }
            if widgets::quiet(ui, theme, t(texts, "keys.reset_no")).clicked() {
                view.confirm = false;
            }
        } else if view.editing {
            let reset = ui.add_enabled_ui(map.any_changed(), |ui| {
                widgets::quiet(ui, theme, t(texts, "keys.reset"))
            });
            if reset.inner.clicked() {
                view.recording = None;
                view.confirm = true;
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if view.editing {
                if widgets::primary(ui, theme, t(texts, "keys.done")).clicked() {
                    view.editing = false;
                    view.recording = None;
                    view.confirm = false;
                }
            } else if widgets::primary(ui, theme, t(texts, "keys.customize")).clicked() {
                view.editing = true;
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    use egui::{KeyboardShortcut, Modifiers};

    fn action(id: &str) -> &'static Action {
        shortcuts::actions()
            .find(|a| a.id == id)
            .expect("an action")
    }

    fn recording(id: &str) -> View {
        View {
            editing: true,
            recording: Some(Recording {
                action: action(id),
                trouble: None,
            }),
            ..View::default()
        }
    }

    // S163-04, S163-05: free keys are kept at once; used ones wait for an
    // answer and reserved ones are refused, changing nothing meanwhile.
    #[test]
    fn s163_04_pressing_keys_keeps_asks_or_refuses() {
        let map = Keymap::default();
        let mut view = recording("group");
        let free = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);
        let next = view.press(&map, free).expect("kept");
        assert_eq!(next.keys(action("group")), Some(free));
        assert!(view.recording.is_none());

        let mut view = recording("group");
        assert!(view.press(&map, shortcuts::COPY).is_none());
        assert!(matches!(
            view.recording.and_then(|r| r.trouble),
            Some(Trouble::Reserved(_))
        ));
        assert!(view.press(&map, shortcuts::DUPLICATE).is_none());
        assert!(matches!(
            view.recording.and_then(|r| r.trouble),
            Some(Trouble::Taken(..))
        ));
        let enter = KeyboardShortcut::new(Modifiers::NONE, Key::Enter);
        let next = view.press(&map, enter).expect("«Usar aquí»");
        assert_eq!(next.keys(action("group")), Some(shortcuts::DUPLICATE));
        assert_eq!(next.keys(action("duplicate")), None);

        // Restoring Duplicar asks too: its keys are of Agrupar now.
        assert!(view.restore(&next, action("duplicate")).is_none());
        assert!(!view.escape(), "Esc leaves the recording first");
        assert!(view.escape(), "then the dialog");
    }

    // S163-09: the search finds an action by its name, without accents, and
    // by its keys.
    #[test]
    fn s163_09_the_search_reads_names_and_keys() {
        let ctx = egui::Context::default();
        let texts = Texts::new(gafira_ports::i18n::Locale::Es);
        let map = Keymap::default();
        let found = |search: &str, id: &str| {
            let view = View {
                search: search.to_owned(),
                ..View::default()
            };
            view.shows(&ctx, &texts, &map, action(id))
        };
        assert!(found("DUPLI", "duplicate"));
        assert!(found("lapiz", "pen") || found("pluma", "pen"));
        assert!(found("ctrl + d", "duplicate"));
        assert!(!found("ctrl + d", "group"));
    }
}
