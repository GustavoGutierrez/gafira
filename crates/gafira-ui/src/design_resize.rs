//! «Redimensionar» (spec 108): the panel of the top bar that changes the
//! size of the design's pages, with their content fitted, in the design
//! itself or in a copy; and the edit that does it.

use egui::{Align, Align2, Layout, RichText, Sense, Stroke, Vec2};
use gafira_doc::msg::{Message, MessageKey};
use gafira_doc::{Document, Dpi, NodeId, NodeKind, Page, PageId, PageSize, ShapeGeometry};
use gafira_geom::Unit;

use crate::create::{self, Custom};
use crate::design_fit::{self, Anchor, Fitted, Mode, Notice, NoticeKind, Request};
use crate::design_sizes::{self, Category, DesignSize};
use crate::icons::{self, Icon, Weight};
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// The sizes of «Sugerencias».
const SUGGESTED: [&str; 3] = ["size.a4_v", "size.pres_16_9", "size.ig_story"];

/// The categories of «Busca por categoría», after «Elegir el tamaño».
const CATEGORIES: [Category; 7] = [
    Category::Social,
    Category::Print,
    Category::Presentations,
    Category::Video,
    Category::Documents,
    Category::Photos,
    Category::Web,
];

/// The width of the panel, in px.
pub(crate) const WIDTH: f32 = 380.0;

/// What the panel shows under its search field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Main,
    Category(Category),
    Custom,
}

/// The size chosen: one of the catalogue or the custom one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Size(&'static str),
    Custom,
}

/// What the panel asks for: the new size, of every page or of one, in the
/// design or in a copy, and how the content follows (spec 135).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Resize {
    pub(crate) size: PageSize,
    /// Every page when `None`; else the one page.
    pub(crate) page: Option<PageId>,
    pub(crate) copy: bool,
    pub(crate) mode: Mode,
    pub(crate) anchor: Anchor,
}

impl Resize {
    fn request(&self) -> Request {
        Request {
            size: self.size,
            mode: self.mode,
            anchor: self.anchor,
        }
    }
}

/// What the panel asks for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ask {
    Resize(Resize),
    /// «Ajustar la página a la selección»: the page cut to these elements.
    FitSelection(PageId, Vec<NodeId>),
}

/// The design the panel is shown for: the page in view, how many pages
/// there are and what is selected on that page.
#[derive(Clone, Copy)]
pub(crate) struct Place<'a> {
    pub(crate) page: &'a Page,
    pub(crate) dpi: Dpi,
    pub(crate) pages: usize,
    pub(crate) selected: &'a [NodeId],
}

/// The ways to treat the content, with their names and what they do.
const MODES: [(Mode, &str, &str); 3] = [
    (Mode::Adapt, "resize.mode_adapt", "resize.mode_adapt_hint"),
    (Mode::Scale, "resize.mode_scale", "resize.mode_scale_hint"),
    (Mode::PageOnly, "resize.mode_page", "resize.mode_page_hint"),
];

/// What a preview was made for: the page as it was, and the request.
type PreviewKey = (usize, PageId, [u64; 4], Mode);

/// The state of the panel while the editor is open.
pub(crate) struct Panel {
    /// How the content follows the page; kept while the editor is open.
    mode: Mode,
    anchor: Anchor,
    /// The page in view as it would be, for the size, mode and anchor it
    /// was made for.
    preview: Option<(PreviewKey, Option<Fitted>)>,
    query: String,
    view: View,
    chosen: Option<Choice>,
    /// The platform or kind chosen in a category, `None` for «Todo».
    group: Option<&'static str>,
    custom: Custom,
    every_page: bool,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            mode: Mode::default(),
            anchor: Anchor::CENTRE,
            preview: None,
            query: String::new(),
            view: View::Main,
            chosen: None,
            group: None,
            custom: Custom {
                width: String::new(),
                height: String::new(),
                unit: Unit::Px,
                locked: None,
            },
            every_page: true,
        }
    }
}

/// The text of `key`.
fn t(texts: &Texts, key: &'static str) -> String {
    texts.t(&Message {
        key: MessageKey(key),
        args: Vec::new(),
    })
}

impl Panel {
    /// The size chosen, when it is one Gafira can make.
    fn target(&self) -> Option<PageSize> {
        match self.chosen? {
            Choice::Size(key) => design_sizes::by_key(key).map(DesignSize::page_size),
            Choice::Custom => self.custom.page().map(|page| page.size),
        }
    }

    /// Chooses `choice`, or drops it when it was the one chosen.
    fn toggle(&mut self, choice: Choice) {
        self.chosen = if self.chosen == Some(choice) {
            None
        } else {
            Some(choice)
        };
    }

    /// The custom fields with `size`, in its own unit, when they are empty.
    fn fill_custom(&mut self, size: PageSize, texts: &Texts) {
        if !self.custom.width.trim().is_empty() || !self.custom.height.trim().is_empty() {
            return;
        }
        let unit = size.width.unit();
        let height = size
            .height
            .convert(unit, f64::from(gafira_doc::Dpi::DEFAULT.get()));
        let Ok(height) = height else {
            return;
        };
        self.custom.unit = if create::UNITS.contains(&unit) {
            unit
        } else {
            Unit::Px
        };
        self.custom.width = create::written(size.width.value(), texts);
        self.custom.height = create::written(height.value(), texts);
    }

    /// Draws the panel for a design of `pages` pages whose page in view is
    /// `page` of `current` size; what it asks, when a button is pressed.
    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        place: Place<'_>,
    ) -> Option<Ask> {
        ui.set_width(WIDTH);
        ui.spacing_mut().item_spacing.y = 6.0;
        let search = ui.add(
            widgets::field(&mut self.query, t(texts, "resize.search")).desired_width(f32::INFINITY),
        );
        if search.changed() && !self.query.trim().is_empty() {
            self.view = View::Main;
        }
        ui.add_space(6.0);
        let mut fit_selection = false;
        egui::ScrollArea::vertical()
            .id_salt("resize.body")
            .max_height(300.0)
            .min_scrolled_height(220.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if !self.query.trim().is_empty() {
                    self.results(ui, theme, texts);
                    return;
                }
                match self.view {
                    View::Main => fit_selection = self.main(ui, theme, texts, place),
                    View::Category(category) => self.category(ui, theme, texts, category),
                    View::Custom => self.custom_size(ui, theme, texts),
                }
            });
        ui.separator();
        let asked = self.footer(ui, theme, texts, place);
        if fit_selection {
            return Some(Ask::FitSelection(place.page.id, place.selected.to_vec()));
        }
        asked.map(Ask::Resize)
    }

    /// The sizes found for the search.
    fn results(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        let found = design_sizes::search(&self.query, |s| t(texts, s.key));
        if found.is_empty() {
            ui.label(
                RichText::new(t(texts, "resize.nothing_found"))
                    .font(theme.font("body-sm"))
                    .color(theme.c("text.muted")),
            );
        }
        self.grid(ui, theme, texts, &found);
    }

    /// «Sugerencias» and «Busca por categoría»; whether «Ajustar la página
    /// a la selección» was clicked.
    fn main(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts, place: Place<'_>) -> bool {
        let current = place.page.size;
        title(ui, theme, &t(texts, "resize.suggestions"));
        let gap = 8.0;
        let side = ((ui.available_width() - 2.0 * gap) / 3.0).max(60.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for key in SUGGESTED {
                let Some(size) = design_sizes::by_key(key) else {
                    continue;
                };
                self.suggestion(ui, theme, texts, size, side);
            }
        });
        ui.add_space(8.0);
        title(ui, theme, &t(texts, "resize.by_category"));
        if row(
            ui,
            theme,
            RowIcon::Icon(Icon::Expand),
            &t(texts, "resize.custom"),
            true,
        )
        .clicked()
        {
            self.fill_custom(current, texts);
            self.view = View::Custom;
        }
        for category in CATEGORIES {
            let colour = crate::colors::hex(category.colour());
            let colour = crate::canvas::screen_color(colour);
            if row(
                ui,
                theme,
                RowIcon::Dot(colour),
                &t(texts, category.key()),
                true,
            )
            .clicked()
            {
                self.view = View::Category(category);
                self.group = None;
            }
        }
        // «Ajustar la página a la selección» (spec 135): the page cut to
        // what is selected.
        let some = !place.selected.is_empty();
        ui.add_enabled_ui(some, |ui| {
            row(
                ui,
                theme,
                RowIcon::Icon(Icon::Crop),
                &t(texts, "resize.fit_selection"),
                false,
            )
            .on_hover_text(t(texts, "resize.fit_selection_hint"))
            .on_disabled_hover_text(t(texts, "resize.fit_selection_none"))
            .clicked()
        })
        .inner
    }

    /// A card of «Sugerencias»: the picture of the size, its name and size.
    fn suggestion(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        size: &'static DesignSize,
        side: f32,
    ) {
        let chosen = self.chosen == Some(Choice::Size(size.key));
        if size_card(ui, theme, texts, size, side, chosen) {
            self.toggle(Choice::Size(size.key));
        }
    }

    /// `sizes` as cards, three to a row; a click chooses one.
    fn grid(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        sizes: &[&'static DesignSize],
    ) {
        let gap = 8.0;
        let width = ((ui.available_width() - 2.0 * gap) / 3.0).max(60.0);
        for chunk in sizes.chunks(3) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for size in chunk {
                    self.suggestion(ui, theme, texts, size, width);
                }
            });
            ui.add_space(6.0);
        }
    }

    /// The sizes of `category`: «Todo» and its platforms or kinds as chips
    /// in a row that scrolls sideways, then its sizes as cards.
    fn category(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts, category: Category) {
        if back(ui, theme, &t(texts, category.key())) {
            self.view = View::Main;
        }
        let groups = design_sizes::groups(category);
        if !groups.is_empty() {
            egui::ScrollArea::horizontal()
                .id_salt("resize.groups")
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let all = t(texts, "create.all");
                        if create::pill(ui, theme, self.group.is_none(), &all).clicked() {
                            self.group = None;
                        }
                        for (group, key) in groups {
                            let on = self.group == Some(*group);
                            if create::pill(ui, theme, on, &t(texts, key)).clicked() {
                                self.group = Some(group);
                            }
                        }
                    });
                });
            ui.add_space(8.0);
        }
        let sizes = design_sizes::of(category, self.group);
        self.grid(ui, theme, texts, &sizes);
    }

    /// «Elegir el tamaño»: its check box, width, height, unit and lock.
    fn custom_size(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        if back(ui, theme, &t(texts, "resize.custom")) {
            self.view = View::Main;
        }
        let gap = 8.0;
        let check_w = 22.0;
        let lock_w = 28.0;
        let field_w = ((ui.available_width() - check_w - lock_w - 4.0 * gap) / 3.0).max(60.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.add_space(check_w);
            for key in ["create.width", "create.height", "create.units"] {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(field_w, 16.0), Sense::hover());
                ui.painter().text(
                    rect.left_center(),
                    Align2::LEFT_CENTER,
                    t(texts, key),
                    theme.font("caption"),
                    theme.c("text.secondary"),
                );
            }
        });
        let height = 32.0;
        let mut on = self.chosen == Some(Choice::Custom);
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), height),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if ui.checkbox(&mut on, "").changed() {
                    self.toggle(Choice::Custom);
                }
                let mut typed = false;
                let mut field = |ui: &mut egui::Ui, text: &mut String| {
                    let changed = ui
                        .add_sized(
                            Vec2::new(field_w, height),
                            egui::TextEdit::singleline(text).vertical_align(Align::Center),
                        )
                        .changed();
                    typed |= changed;
                    changed
                };
                let width_changed = field(ui, &mut self.custom.width);
                let height_changed = field(ui, &mut self.custom.height);
                if let Some(ratio) = self.custom.locked {
                    if width_changed && let Some(w) = create::number(&self.custom.width) {
                        self.custom.height = create::written(w / ratio, texts);
                    } else if height_changed && let Some(h) = create::number(&self.custom.height) {
                        self.custom.width = create::written(h * ratio, texts);
                    }
                }
                // A unit as a cycling button: a list would open outside the
                // panel and close it.
                let unit = self.custom.unit;
                let button = egui::Button::new(
                    RichText::new(format!("{}  ⌄", create::unit_name(unit)))
                        .font(theme.font("body")),
                )
                .min_size(Vec2::new(field_w, height));
                if ui.add(button).clicked() {
                    let at = create::UNITS.iter().position(|u| *u == unit).unwrap_or(0);
                    self.custom.unit = create::UNITS[(at + 1) % create::UNITS.len()];
                    typed = true;
                }
                let closed = self.custom.locked.is_some();
                let icon = if closed { Icon::Locked } else { Icon::Unlocked };
                let tint = if closed {
                    theme.c("text")
                } else {
                    theme.c("text.muted")
                };
                let lock =
                    egui::Button::image(icons::image(ui.ctx(), icon, Weight::Regular, 18.0, tint))
                        .frame(false)
                        .min_size(Vec2::new(lock_w, height));
                let hint = if closed {
                    "create.unlock_ratio"
                } else {
                    "create.lock_ratio"
                };
                if ui.add(lock).on_hover_text(t(texts, hint)).clicked() {
                    self.custom.locked = if closed {
                        None
                    } else {
                        create::number(&self.custom.width)
                            .zip(create::number(&self.custom.height))
                            .map(|(w, h)| w / h)
                    };
                }
                // Typing a size chooses it.
                if typed {
                    self.chosen = Some(Choice::Custom);
                }
            },
        );
        if self.chosen == Some(Choice::Custom) && self.custom.page().is_none() {
            ui.label(
                RichText::new(t(texts, "create.out_of_range"))
                    .font(theme.font("caption"))
                    .color(theme.c("error.fg")),
            );
        }
    }

    /// How the content follows, the page as it would be, which pages, and
    /// the two buttons.
    fn footer(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        place: Place<'_>,
    ) -> Option<Resize> {
        let target = self.target();
        title(ui, theme, &t(texts, "resize.content"));
        ui.horizontal(|ui| {
            for (mode, key, hint) in MODES {
                ui.selectable_value(
                    &mut self.mode,
                    mode,
                    RichText::new(t(texts, key)).font(theme.font("ui-label")),
                )
                .on_hover_text(t(texts, hint));
            }
        });
        if self.mode != Mode::Adapt {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(t(texts, "resize.anchor"))
                        .font(theme.font("body-sm"))
                        .color(theme.c("text.secondary")),
                );
                anchor_grid(ui, theme, texts, &mut self.anchor);
            });
        }
        if let Some(size) = target {
            self.preview(ui, theme, texts, place, size);
        }
        ui.add_space(2.0);
        let all = texts.t(&gafira_doc::msg!(
            "resize.all_pages",
            count = Count(place.pages as u64)
        ));
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.every_page,
                true,
                RichText::new(all).font(theme.font("ui-label")),
            );
            ui.selectable_value(
                &mut self.every_page,
                false,
                RichText::new(t(texts, "resize.this_page")).font(theme.font("ui-label")),
            );
        });
        ui.add_space(4.0);
        let mut asked = None;
        let full = Vec2::new(ui.available_width(), 36.0);
        ui.add_enabled_ui(target.is_some(), |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            let copy = ui.add_sized(
                full,
                egui::Button::new(
                    RichText::new(t(texts, "resize.copy")).font(theme.font("ui-label")),
                )
                .fill(theme.c("secondary.bg")),
            );
            let resize = ui.add_sized(
                full,
                egui::Button::new(
                    RichText::new(t(texts, "resize.apply"))
                        .font(theme.font("ui-label"))
                        .color(theme.c("primary.fg")),
                )
                .fill(theme.c("primary.bg")),
            );
            if let Some(size) = target {
                let page = (!self.every_page).then_some(place.page.id);
                if copy.clicked() || resize.clicked() {
                    asked = Some(Resize {
                        size,
                        page,
                        copy: copy.clicked(),
                        mode: self.mode,
                        anchor: self.anchor,
                    });
                }
            }
        });
        asked
    }

    /// The page in view as it is and as it would be at `size`, side by
    /// side, and what to look at in the result (spec 135, RF-05). Nothing
    /// of the design changes: the plan is made on a copy and kept while
    /// the page and the request stay the same.
    fn preview(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        place: Place<'_>,
        size: PageSize,
    ) {
        let request = Request {
            size,
            mode: self.mode,
            anchor: self.anchor,
        };
        let key: PreviewKey = (
            std::ptr::from_ref(place.page) as usize,
            place.page.id,
            [
                size.width.value().to_bits(),
                size.height.value().to_bits(),
                self.anchor.x.to_bits() ^ (size.width.unit() as u64),
                self.anchor.y.to_bits() ^ (size.height.unit() as u64),
            ],
            self.mode,
        );
        if self.preview.as_ref().is_none_or(|(k, _)| *k != key) {
            let fitted = design_fit::fit_page(place.page, place.dpi, &request);
            self.preview = Some((key, fitted));
        }
        let Some((_, Some(fitted))) = &self.preview else {
            return;
        };
        let gap = 28.0;
        let side = ((ui.available_width() - gap) / 2.0).max(60.0);
        let slot = Vec2::new(side, 104.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (at, page) in [place.page, &fitted.page].into_iter().enumerate() {
                if at == 1 {
                    let (arrow, _) = ui.allocate_exact_size(Vec2::new(gap, slot.y), Sense::hover());
                    ui.painter().text(
                        arrow.center(),
                        Align2::CENTER_CENTER,
                        "→",
                        theme.font("body"),
                        theme.c("text.secondary"),
                    );
                }
                let (rect, _) = ui.allocate_exact_size(slot, Sense::hover());
                let caption = 16.0;
                let art = egui::Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.right(), rect.bottom() - caption),
                );
                sketch(ui, theme, page, place.dpi, art);
                ui.painter().text(
                    egui::pos2(rect.center().x, rect.bottom()),
                    Align2::CENTER_BOTTOM,
                    size_text(page.size, place.dpi),
                    theme.font("caption"),
                    theme.c("text.muted"),
                );
            }
        });
        let note = |ui: &mut egui::Ui, text: String| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let tint = theme.c("text.secondary");
                ui.add(icons::image(
                    ui.ctx(),
                    Icon::Warning,
                    Weight::Regular,
                    14.0,
                    tint,
                ));
                ui.add(
                    egui::Label::new(RichText::new(text).font(theme.font("caption")).color(tint))
                        .wrap(),
                );
            });
        };
        if fitted.page == *place.page {
            ui.label(
                RichText::new(t(texts, "resize.same_size"))
                    .font(theme.font("caption"))
                    .color(theme.c("text.muted")),
            );
            return;
        }
        let count =
            |kind: NoticeKind| fitted.notices.iter().filter(|n| n.kind == kind).count() as u64;
        if count(NoticeKind::Uniform) > 0 {
            note(ui, t(texts, "resize.notice_uniform"));
        }
        let outside = count(NoticeKind::Outside);
        if outside > 0 {
            note(
                ui,
                texts.t(&gafira_doc::msg!(
                    "resize.notice_outside",
                    count = Count(outside)
                )),
            );
        }
        let small = count(NoticeKind::SmallText);
        if small > 0 {
            note(
                ui,
                texts.t(&gafira_doc::msg!(
                    "resize.notice_small_text",
                    count = Count(small)
                )),
            );
        }
    }
}

/// The size of a page as «1080 × 1920 px».
fn size_text(size: PageSize, dpi: Dpi) -> String {
    size.to_px(dpi).map_or_else(
        |_| String::new(),
        |px| format!("{:.0} × {:.0} px", px.width(), px.height()),
    )
}

/// The nine anchors as a grid of dots; a click chooses one.
fn anchor_grid(ui: &mut egui::Ui, theme: &Theme, texts: &Texts, anchor: &mut Anchor) {
    let cell = 16.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(cell * 3.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 4.0, theme.c("surface.sunken"));
    const NAMES: [[&str; 3]; 3] = [
        ["resize.anchor_tl", "resize.anchor_t", "resize.anchor_tr"],
        ["resize.anchor_l", "resize.anchor_c", "resize.anchor_r"],
        ["resize.anchor_bl", "resize.anchor_b", "resize.anchor_br"],
    ];
    for (row, names) in NAMES.iter().enumerate() {
        for (column, name) in names.iter().enumerate() {
            let at = Anchor {
                x: column as f64 / 2.0,
                y: row as f64 / 2.0,
            };
            let spot = egui::Rect::from_min_size(
                rect.min + Vec2::new(column as f32 * cell, row as f32 * cell),
                Vec2::splat(cell),
            );
            let id = ui.id().with(("resize.anchor", row, column));
            let response = ui
                .interact(spot, id, Sense::click())
                .on_hover_text(t(texts, name));
            let on = *anchor == at;
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, t(texts, name))
            });
            let (radius, tint) = if on {
                (4.5, theme.c("primary.bg"))
            } else if response.hovered() {
                (3.5, theme.c("text"))
            } else {
                (2.5, theme.c("text.muted"))
            };
            ui.painter().circle_filled(spot.center(), radius, tint);
            if response.clicked() {
                *anchor = at;
            }
        }
    }
}

/// A small drawing of `page` inside `slot`: its paper, and every element
/// as a patch of its colour where it sits. Enough to see where things go;
/// not a rendering.
fn sketch(ui: &egui::Ui, theme: &Theme, page: &Page, dpi: Dpi, slot: egui::Rect) {
    let Ok(px) = page.size.to_px(dpi) else {
        return;
    };
    let (w, h) = (px.width() as f32, px.height() as f32);
    if !(w > 0.0 && h > 0.0) {
        return;
    }
    let k = (slot.width() / w).min(slot.height() / h);
    let paper = egui::Rect::from_center_size(slot.center(), Vec2::new(w * k, h * k));
    let back = match &page.background {
        Some(gafira_doc::PageBackground::Solid(color)) => crate::canvas::screen_color(*color),
        _ => egui::Color32::WHITE,
    };
    ui.painter().rect_filled(paper, 0.0, back);
    let painter = ui.painter().with_clip_rect(paper);
    let photo = egui::Color32::from_gray(176);
    for root in &page.roots {
        for id in design_fit::members(page, *root) {
            let Some(node) = page.node(id) else {
                continue;
            };
            if !node.base.visible {
                continue;
            }
            let p = &node.base.placement;
            let transform = p.to_transform();
            let on_screen = |x: f64, y: f64| {
                let at = transform * gafira_geom::Point::new(x, y);
                paper.min + Vec2::new(at.x as f32 * k, at.y as f32 * k)
            };
            let quad = vec![
                on_screen(0.0, 0.0),
                on_screen(p.w, 0.0),
                on_screen(p.w, p.h),
                on_screen(0.0, p.h),
            ];
            let patch =
                |fill: egui::Color32| egui::Shape::convex_polygon(quad.clone(), fill, Stroke::NONE);
            let round = |fill: egui::Color32| {
                let centre = on_screen(p.w / 2.0, p.h / 2.0);
                let radius = Vec2::new(p.w as f32 * k / 2.0, p.h as f32 * k / 2.0);
                egui::Shape::ellipse_filled(centre, radius, fill)
            };
            match &node.kind {
                NodeKind::Group(_) => {}
                NodeKind::Shape(shape) => {
                    let fill = shape
                        .gradient
                        .as_ref()
                        .and_then(|g| g.stops.first().map(|stop| stop.color))
                        .or(shape.fill)
                        .or(shape.stroke.map(|stroke| stroke.color))
                        .map_or(egui::Color32::TRANSPARENT, crate::canvas::screen_color);
                    if shape.geometry == ShapeGeometry::Ellipse {
                        painter.add(round(fill));
                    } else {
                        painter.add(patch(fill));
                    }
                }
                NodeKind::Frame(frame) if frame.clip_shape == ShapeGeometry::Ellipse => {
                    painter.add(round(photo));
                }
                NodeKind::Text(text) => {
                    let ink = text
                        .content
                        .first_style()
                        .map_or(egui::Color32::GRAY, |style| {
                            crate::canvas::screen_color(style.color)
                        });
                    painter.add(patch(ink.gamma_multiply(0.55)));
                }
                NodeKind::Line(line) => {
                    let [a, b] = line.ends(page, p);
                    let to = |at: gafira_geom::Point| {
                        paper.min + Vec2::new(at.x as f32 * k, at.y as f32 * k)
                    };
                    painter.line_segment(
                        [to(a), to(b)],
                        Stroke::new(1.0, crate::canvas::screen_color(line.color)),
                    );
                }
                _ => {
                    painter.add(patch(photo));
                }
            }
        }
    }
    ui.painter().rect_stroke(
        paper,
        0.0,
        Stroke::new(1.0, theme.c("border")),
        egui::StrokeKind::Outside,
    );
}

/// A section title of the panel.
fn title(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme.font("ui-label"))
            .color(theme.c("text.secondary")),
    );
}

/// What a row of «Busca por categoría» shows before its name.
enum RowIcon {
    Icon(Icon),
    Dot(egui::Color32),
}

/// A row of «Busca por categoría»: its icon, its name and, when it opens
/// a list, an arrow.
fn row(ui: &mut egui::Ui, theme: &Theme, icon: RowIcon, text: &str, opens: bool) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, theme.radius_md(), theme.c("surface.sunken"));
    }
    let left = egui::Pos2::new(rect.left() + 18.0, rect.center().y);
    match icon {
        RowIcon::Icon(icon) => {
            let image = icons::image(ui.ctx(), icon, Weight::Regular, 18.0, theme.c("text"));
            image.paint_at(ui, egui::Rect::from_center_size(left, Vec2::splat(18.0)));
        }
        RowIcon::Dot(colour) => {
            ui.painter().rect_filled(
                egui::Rect::from_center_size(left, Vec2::splat(16.0)),
                4.0,
                colour,
            );
        }
    }
    ui.painter().text(
        egui::Pos2::new(rect.left() + 40.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        theme.font("body"),
        theme.c("text"),
    );
    if opens {
        ui.painter().text(
            egui::Pos2::new(rect.right() - 12.0, rect.center().y),
            Align2::RIGHT_CENTER,
            "›",
            theme.font("body"),
            theme.c("text.secondary"),
        );
    }
    response
}

/// «‹ name», the way back to the main view; whether it was clicked.
fn back(ui: &mut egui::Ui, theme: &Theme, text: &str) -> bool {
    let clicked = ui
        .horizontal(|ui| {
            let arrow = widgets::back_arrow(ui);
            let label = ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .font(theme.font("ui-label"))
                        .color(theme.c("text")),
                )
                .sense(Sense::click()),
            );
            arrow.clicked() || label.clicked()
        })
        .inner;
    ui.add_space(4.0);
    clicked
}

/// One size as a card: its picture on a soft tile, its name and size
/// under it, a check mark when `chosen`; `true` when clicked.
fn size_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    size: &'static DesignSize,
    width: f32,
    chosen: bool,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, width + 40.0), Sense::click());
    let tile = egui::Rect::from_min_size(rect.min, Vec2::splat(width));
    let fill = if response.hovered() {
        theme.c("secondary.bg.hover")
    } else {
        theme.c("surface.sunken")
    };
    ui.painter().rect_filled(tile, 10.0, fill);
    if chosen || response.hovered() {
        let rim = if chosen {
            Stroke::new(2.0, theme.c("primary.bg"))
        } else {
            Stroke::new(1.5, theme.c("accent"))
        };
        ui.painter()
            .rect_stroke(tile, 10.0, rim, egui::StrokeKind::Inside);
    }
    // The picture of the size, 240 × 170 in its own units.
    let art_w = tile.width() - 12.0;
    let art = egui::Rect::from_center_size(tile.center(), Vec2::new(art_w, art_w * 170.0 / 240.0));
    let side = (art_w * ui.ctx().pixels_per_point()).round() as u32;
    let key = format!("card/{}", size.key);
    if let Some(texture) = crate::design_art::texture(ui.ctx(), &key, side, || {
        crate::design_art::card_svg(size.look, size.aspect(), size.key)
    }) {
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        ui.painter()
            .image(texture.id(), art, uv, egui::Color32::WHITE);
    }
    if chosen {
        check_mark(ui, theme, tile);
    }
    let name = t(texts, size.key);
    let painter = ui.painter().with_clip_rect(rect);
    let fits = |text: &str| {
        painter
            .layout_no_wrap(text.to_owned(), theme.font("body-sm"), theme.c("text"))
            .size()
            .x
            <= width
    };
    let shown = if fits(&name) {
        name.clone()
    } else {
        let mut cut = name.clone();
        while !cut.is_empty() && !fits(&format!("{cut}…")) {
            cut.pop();
        }
        format!("{cut}…")
    };
    painter.text(
        egui::pos2(tile.left(), tile.bottom() + 6.0),
        Align2::LEFT_TOP,
        shown,
        theme.font("body-sm"),
        theme.c("text"),
    );
    painter.text(
        egui::pos2(tile.left(), tile.bottom() + 24.0),
        Align2::LEFT_TOP,
        size.label(texts.locale),
        theme.font("caption"),
        theme.c("text.muted"),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.on_hover_text(name).clicked()
}

/// A round check mark in the top-right corner of `rect`.
fn check_mark(ui: &egui::Ui, theme: &Theme, rect: egui::Rect) {
    let centre = egui::Pos2::new(rect.right() - 12.0, rect.top() + 12.0);
    ui.painter()
        .circle_filled(centre, 9.0, theme.c("primary.bg"));
    let image = icons::image(
        ui.ctx(),
        Icon::Check,
        Weight::Regular,
        12.0,
        theme.c("primary.fg"),
    );
    image.paint_at(ui, egui::Rect::from_center_size(centre, Vec2::splat(12.0)));
}

/// The pages of `document` that `resize` changes, each as it asks, with
/// what to look at in them (S108-04, S108-06, spec 135). A page that
/// would stay exactly as it is is left out, so resizing to the size a
/// design has is no edit. `None` when a page cannot be measured.
pub(crate) fn resized_pages(
    document: &Document,
    resize: &Resize,
) -> Option<(Vec<gafira_doc::Page>, Vec<Notice>)> {
    let request = resize.request();
    let mut pages = Vec::new();
    let mut notices = Vec::new();
    for page in document
        .pages()
        .iter()
        .filter(|p| resize.page.is_none_or(|id| p.id == id))
    {
        let fitted = design_fit::fit_page(page, document.dpi(), &request)?;
        if fitted.page != **page {
            pages.push(fitted.page);
            notices.extend(fitted.notices);
        }
    }
    Some((pages, notices))
}

/// The edit that resizes `document` as `resize` asks, in one undo step;
/// `None` when nothing would change or a page cannot be measured.
pub(crate) fn command(document: &Document, resize: Resize) -> Option<gafira_edit::ResizePages> {
    let (pages, _) = resized_pages(document, &resize)?;
    (!pages.is_empty()).then(|| gafira_edit::ResizePages::new(pages))
}
