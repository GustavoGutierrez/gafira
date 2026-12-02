//! «Temas» (spec 136): the panel of the rail that lists the palettes and
//! font sets of the catalogue and gives one to the page or the design.

use egui::{Align2, RichText, Sense, Stroke, Vec2};
use gafira_doc::msg::{Message, MessageKey};
use gafira_doc::{Dpi, Page};

use crate::design_themes::{self, Mode, PRESETS, PROFILES, Preset, Variant};
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;
use gafira_ports::i18n::Locale;

/// Which cards are listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tone {
    #[default]
    All,
    Light,
    Dark,
}

/// What the panel asks for.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Ask {
    /// «Asignar roles sugeridos»: on every page, or on the one in view.
    AssignRoles { every: bool },
    /// A card was clicked.
    Apply {
        preset: &'static Preset,
        variant: Option<&'static Variant>,
        mode: Mode,
        every: bool,
    },
    /// «Quitar tema».
    Clear { every: bool },
}

/// The design the panel is shown for: the page in view as its theme
/// shows it, how many pages there are, and how many of its elements
/// would take a role.
#[derive(Clone, Copy)]
pub(crate) struct Place<'a> {
    pub(crate) page: &'a Page,
    pub(crate) dpi: Dpi,
    pub(crate) pages: usize,
}

/// The state of the panel while the editor is open.
#[derive(Default)]
pub(crate) struct Panel {
    query: String,
    tone: Tone,
    mode: Mode,
    every_page: bool,
    /// The variant chosen on each card that has any, by the id of the
    /// card: the index of the variant, counted from 1; 0 is the base.
    chosen: std::collections::BTreeMap<&'static str, usize>,
}

/// The face of a theme in `strip`: the ground with the surface on it,
/// the text as a word and the two accents as dots, so that it reads as
/// the theme does.
pub(crate) fn face(painter: &egui::Painter, theme: &Theme, strip: egui::Rect, colors: &[u32; 5]) {
    let screen = |code: u32| crate::canvas::screen_color(crate::colors::hex(code));
    painter.rect_filled(strip, 8.0, screen(colors[0]));
    let plate = egui::Rect::from_min_max(
        strip.left_top() + Vec2::new(strip.width() * 0.46, 8.0),
        strip.right_bottom() - Vec2::new(8.0, 8.0),
    );
    painter.rect_filled(plate, 5.0, screen(colors[1]));
    painter.text(
        strip.left_center() + Vec2::new(12.0, 0.0),
        Align2::LEFT_CENTER,
        "Aa",
        theme.font("h3"),
        screen(colors[2]),
    );
    let dot = 7.0;
    painter.circle_filled(
        plate.center() - Vec2::new(dot + 2.0, 0.0),
        dot,
        screen(colors[3]),
    );
    painter.circle_filled(
        plate.center() + Vec2::new(dot + 2.0, 0.0),
        dot,
        screen(colors[4]),
    );
}

/// The text of `key`.
fn t(texts: &Texts, key: &'static str) -> String {
    texts.t(&Message {
        key: MessageKey(key),
        args: Vec::new(),
    })
}

/// The name of a pair in the language of the interface.
fn named(texts: &Texts, name: (&'static str, &'static str)) -> &'static str {
    if texts.locale == Locale::Es {
        name.0
    } else {
        name.1
    }
}

/// `text` without accents and in lower case, to search by.
fn plain(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

impl Panel {
    /// The variant chosen on `preset`, if not the base table.
    fn variant_of(&self, preset: &Preset) -> Option<&'static Variant> {
        let at = self.chosen.get(preset.id).copied().unwrap_or(0);
        at.checked_sub(1)
            .and_then(|index| design_themes::variants(preset.id).nth(index))
    }

    /// The cards the search and the tone leave, in the order of the
    /// catalogue.
    fn listed(&self, texts: &Texts) -> Vec<&'static Preset> {
        let query = plain(self.query.trim());
        PRESETS
            .iter()
            .filter(|preset| match self.tone {
                Tone::All => true,
                Tone::Light => !design_themes::dark(&preset.colors),
                Tone::Dark => {
                    design_themes::dark(&preset.colors)
                        || design_themes::variants(preset.id)
                            .any(|variant| design_themes::dark(&variant.colors))
                }
            })
            .filter(|preset| {
                let profile = &PROFILES[preset.profile];
                query.is_empty()
                    || [
                        preset.name.0,
                        preset.name.1,
                        named(texts, profile.name),
                        profile.title,
                        profile.body,
                    ]
                    .iter()
                    .any(|word| plain(word).contains(&query))
            })
            .collect()
    }

    /// Draws the panel; what it asks, when something is clicked.
    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        place: Place<'_>,
    ) -> Option<Ask> {
        ui.spacing_mut().item_spacing.y = 6.0;
        let mut asked = None;
        ui.add(
            widgets::field(&mut self.query, t(texts, "themes.search")).desired_width(f32::INFINITY),
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (tone, key) in [
                (Tone::All, "themes.tone_all"),
                (Tone::Light, "themes.tone_light"),
                (Tone::Dark, "themes.tone_dark"),
            ] {
                if crate::create::pill(ui, theme, self.tone == tone, &t(texts, key)).clicked() {
                    self.tone = tone;
                }
            }
        });
        // The rows wrap: the panel is narrow, and a row wider than it
        // would push everything under it out of sight.
        ui.horizontal_wrapped(|ui| {
            for (mode, key, hint) in [
                (Mode::Full, "themes.mode_full", "themes.mode_full_hint"),
                (
                    Mode::Colors,
                    "themes.mode_colors",
                    "themes.mode_colors_hint",
                ),
                (Mode::Fonts, "themes.mode_fonts", "themes.mode_fonts_hint"),
            ] {
                ui.selectable_value(
                    &mut self.mode,
                    mode,
                    RichText::new(t(texts, key)).font(theme.font("ui-label")),
                )
                .on_hover_text(t(texts, hint));
            }
        });
        let all = texts.t(&gafira_doc::msg!(
            "themes.all_pages",
            count = Count(place.pages as u64)
        ));
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(
                &mut self.every_page,
                false,
                RichText::new(t(texts, "themes.this_page")).font(theme.font("ui-label")),
            );
            ui.selectable_value(
                &mut self.every_page,
                true,
                RichText::new(all).font(theme.font("ui-label")),
            );
        });
        ui.separator();
        if let Some(ask) = self.status(ui, theme, texts, place) {
            asked = Some(ask);
        }
        ui.separator();
        let listed = self.listed(texts);
        egui::ScrollArea::vertical()
            .id_salt("themes.cards")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if listed.is_empty() {
                    ui.label(
                        RichText::new(t(texts, "themes.nothing_found"))
                            .font(theme.font("body-sm"))
                            .color(theme.c("text.muted")),
                    );
                }
                let gap = 8.0;
                // Two cards across, whole: the scroll bar takes its own
                // room at the right. One across only in a very narrow panel.
                let room = ui.available_width() - 10.0;
                let across = if room >= 220.0 { 2 } else { 1 };
                let width = ((room - gap * (across as f32 - 1.0)) / across as f32).max(96.0);
                for pair in listed.chunks(across) {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for preset in pair {
                            if self.card(ui, theme, texts, place.page, preset, width) {
                                asked = Some(Ask::Apply {
                                    preset,
                                    variant: self.variant_of(preset),
                                    mode: self.mode,
                                    every: self.every_page,
                                });
                            }
                        }
                    });
                    ui.add_space(4.0);
                }
            });
        asked
    }

    /// The theme of the page, what follows it, and what to look at.
    fn status(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        place: Place<'_>,
    ) -> Option<Ask> {
        let mut asked = None;
        let page = place.page;
        let current = page.theme.as_ref();
        let name = current.map_or_else(
            || t(texts, "themes.none"),
            |current| match design_themes::preset(&current.id) {
                Some(preset) => {
                    let variant = current.variant.as_deref().and_then(|id| {
                        design_themes::variants(preset.id).find(|variant| variant.id == id)
                    });
                    match variant {
                        Some(variant) => format!(
                            "{} · {}",
                            named(texts, preset.name),
                            named(texts, variant.name)
                        ),
                        None => named(texts, preset.name).to_owned(),
                    }
                }
                None if current.id.starts_with(design_themes::BRAND) => t(texts, "themes.brand"),
                None => t(texts, "themes.custom"),
            },
        );
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(t(texts, "themes.current"))
                    .font(theme.font("body-sm"))
                    .color(theme.c("text.secondary")),
            );
            ui.label(
                RichText::new(name)
                    .font(theme.font("ui-label"))
                    .color(theme.c("text")),
            );
            if current.is_some()
                && ui
                    .button(RichText::new(t(texts, "themes.clear")).font(theme.font("body-sm")))
                    .clicked()
            {
                asked = Some(Ask::Clear {
                    every: self.every_page,
                });
            }
        });
        let Ok(px) = page.size.to_px(place.dpi) else {
            return asked;
        };
        let pending = design_themes::pending(page, (px.width(), px.height()));
        let pending = pending.nodes.len() + usize::from(pending.ground.is_some());
        let linked = design_themes::linked(page);
        let caption = |ui: &mut egui::Ui, text: String| {
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .font(theme.font("caption"))
                        .color(theme.c("text.secondary")),
                )
                .wrap(),
            );
        };
        if linked == 0 {
            caption(ui, t(texts, "themes.no_roles"));
        } else {
            caption(
                ui,
                texts.t(&gafira_doc::msg!(
                    "themes.linked",
                    count = Count(linked as u64)
                )),
            );
        }
        if pending > 0 {
            let label = texts.t(&gafira_doc::msg!(
                "themes.assign",
                count = Count(pending as u64)
            ));
            let button = egui::Button::new(
                RichText::new(label)
                    .font(theme.font("ui-label"))
                    .color(theme.c("primary.fg")),
            )
            .fill(theme.c("primary.bg"));
            if ui
                .add_sized(Vec2::new(ui.available_width(), 32.0), button)
                .on_hover_text(t(texts, "themes.assign_hint"))
                .clicked()
            {
                asked = Some(Ask::AssignRoles {
                    every: self.every_page,
                });
            }
        }
        let low = design_themes::low_contrast(page).len();
        if low > 0 {
            caption(
                ui,
                texts.t(&gafira_doc::msg!(
                    "themes.low_contrast",
                    count = Count(low as u64)
                )),
            );
        }
        asked
    }

    /// One card: its five colours, its name, its font set and origin, and
    /// its variants when it has any. `true` when the card is clicked.
    fn card(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        page: &Page,
        preset: &'static Preset,
        width: f32,
    ) -> bool {
        let variants: Vec<&'static Variant> = design_themes::variants(preset.id).collect();
        let variant = self.variant_of(preset);
        let colors = variant.map_or(preset.colors, |v| v.colors);
        let name = named(texts, preset.name);
        let profile = &PROFILES[preset.profile];
        let is_current = page.theme.as_ref().is_some_and(|current| {
            current.id == preset.id && current.variant.as_deref() == variant.map(|v| v.id)
        });
        let mut clicked = false;
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 2.0;
            let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 92.0), Sense::click());
            let strip = egui::Rect::from_min_size(rect.min, Vec2::new(width, 48.0));
            let painter = ui.painter().with_clip_rect(rect);
            face(&painter, theme, strip, &colors);
            let rim = if is_current {
                Stroke::new(2.0, theme.c("primary.bg"))
            } else if response.hovered() || response.has_focus() {
                Stroke::new(1.5, theme.c("accent"))
            } else {
                Stroke::new(1.0, theme.c("border"))
            };
            painter.rect_stroke(strip, 8.0, rim, egui::StrokeKind::Inside);
            let fits = |text: &str| {
                painter
                    .layout_no_wrap(text.to_owned(), theme.font("body-sm"), theme.c("text"))
                    .size()
                    .x
                    <= width
            };
            let shown = if fits(name) {
                name.to_owned()
            } else {
                let mut cut = name.to_owned();
                while !cut.is_empty() && !fits(&format!("{cut}…")) {
                    cut.pop();
                }
                format!("{cut}…")
            };
            painter.text(
                egui::pos2(rect.left(), strip.bottom() + 6.0),
                Align2::LEFT_TOP,
                shown,
                theme.font("body-sm"),
                theme.c("text"),
            );
            painter.text(
                egui::pos2(rect.left(), strip.bottom() + 24.0),
                Align2::LEFT_TOP,
                named(texts, profile.name),
                theme.font("caption"),
                theme.c("text.muted"),
            );
            if response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hexes = colors
                .iter()
                .map(|code| format!("#{code:06X}"))
                .collect::<Vec<_>>()
                .join(" · ");
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::Button,
                    true,
                    format!("{name}: {hexes}"),
                )
            });
            let mut hint = format!(
                "{name}\n{hexes}\n{} / {} / {}\n{}",
                profile.title,
                profile.subtitle,
                profile.body,
                preset.source.credit()
            );
            if !preset.steps.is_empty() {
                hint.push_str(": ");
                hint.push_str(preset.steps);
            }
            clicked = response.on_hover_text(hint).clicked();
            if !variants.is_empty() {
                // «Variaciones»: the tables of the card, in their order.
                let at = self.chosen.get(preset.id).copied().unwrap_or(0);
                let label = match variant {
                    Some(variant) => named(texts, variant.name).to_owned(),
                    None => t(texts, "themes.variant_base"),
                };
                let text = format!("{} · {label}", t(texts, "themes.variants"));
                if ui
                    .add(
                        egui::Button::new(RichText::new(text).font(theme.font("caption")))
                            .frame(false),
                    )
                    .on_hover_text(t(texts, "themes.variants_hint"))
                    .clicked()
                {
                    self.chosen
                        .insert(preset.id, (at + 1) % (variants.len() + 1));
                }
            }
        });
        clicked
    }
}
