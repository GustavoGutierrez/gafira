//! The «Elementos» tab (spec 064, D-102): a grid of categories, each one a
//! stack of light cards with a stroke icon (03 §13, P1), and the view of the
//! category it opens. Also the state of the rail: which tab is active,
//! whether the side panel shows, and which category of Elementos is open.

use egui::emath::Rot2;
use egui::epaint::tessellator::path::rounded_rectangle;
use egui::{Align2, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, WidgetType};

use gafira_doc::{Light, ShapeEffect};

use crate::icons::{self, Icon, Weight};
use crate::style::Theme;
use crate::text::Texts;

/// The gap between the columns and rows of the grid, in logical px.
const GAP: f32 = 8.0;
/// The largest side of a card, in logical px.
const CARD_MAX: f32 = 64.0;
/// The height of the name under a card.
const LABEL: f32 = 18.0;

/// The categories of Elementos, in the order of 03 §2.3 (D-102, D-106).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Category {
    Shapes,
    /// «Foto collage» (D-106): photos placed in a collage layout.
    Collage,
    Frames,
    /// Product photos that take a design (spec 151).
    Mockups,
    QrCodes,
    Tables,
    Charts,
    /// Figures and series ready for a sheet (spec 177).
    Infographics,
    /// Ready-made diagrams (spec 153).
    Diagrams,
    Illustrations,
    /// «Luces y efectos» (spec 065, D-103).
    Lights,
    /// «Fotos» from remote catalogues (spec 071, D-111).
    Photos,
    /// The icons of the installed packages (spec 097).
    Icons,
    /// Every emoji, in colour (spec 165).
    Emojis,
    /// Emojis and special characters (spec 165).
    Symbols,
    /// Formulas of mathematics and science (spec 166).
    Equations,
}

impl Category {
    /// The categories in the order of the grid: those that work first,
    /// those still to come last (owner request).
    pub(crate) const ALL: [Self; 16] = [
        Self::Shapes,
        Self::Collage,
        Self::Frames,
        Self::Mockups,
        Self::Illustrations,
        Self::Icons,
        Self::Emojis,
        Self::Symbols,
        Self::Equations,
        Self::Photos,
        Self::Lights,
        Self::QrCodes,
        Self::Tables,
        Self::Charts,
        Self::Infographics,
        Self::Diagrams,
    ];

    /// The catalogue key of its name.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Shapes => "elements.shapes",
            Self::Collage => "elements.collage",
            Self::Frames => "elements.frames",
            Self::Mockups => "elements.mockups",
            Self::QrCodes => "elements.qr_codes",
            Self::Tables => "elements.tables",
            Self::Charts => "elements.charts",
            Self::Infographics => "elements.infographics",
            Self::Diagrams => "elements.diagrams",
            Self::Illustrations => "elements.illustrations",
            Self::Lights => "elements.lights",
            Self::Photos => "elements.photos",
            Self::Icons => "elements.icons",
            Self::Emojis => "elements.emojis",
            Self::Symbols => "elements.symbols",
            Self::Equations => "elements.equations",
        }
    }

    pub(crate) fn icon(self) -> Icon {
        match self {
            Self::Shapes => Icon::CategoryShapes,
            Self::Collage => Icon::CategoryCollage,
            Self::Frames => Icon::CategoryFrames,
            Self::Mockups => Icon::CategoryPhotos,
            Self::QrCodes => Icon::CategoryQrCodes,
            Self::Tables => Icon::CategoryTables,
            Self::Charts => Icon::CategoryCharts,
            Self::Infographics => Icon::CategoryInfographics,
            Self::Diagrams => Icon::CategoryDiagrams,
            Self::Illustrations => Icon::CategoryIllustrations,
            Self::Lights => Icon::CategoryLights,
            Self::Photos => Icon::CategoryPhotos,
            Self::Icons => Icon::Pages,
            Self::Emojis => Icon::CategoryEmojis,
            Self::Symbols => Icon::CategorySymbols,
            Self::Equations => Icon::CategoryEquations,
        }
    }
}

/// The elements of «Luces y efectos» (spec 065, D-103, D-104).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LightItem {
    Sparkle,
    LensFlare,
    Streak,
    SunRays,
    Bokeh,
    Moon,
    Spotlight,
    Glow,
    Stars,
    Stardust,
    Comet,
    Aurora,
    LightLeak,
    Ring,
}

impl LightItem {
    pub(crate) const ALL: [Self; 14] = [
        Self::Sparkle,
        Self::LensFlare,
        Self::Streak,
        Self::SunRays,
        Self::Bokeh,
        Self::Moon,
        Self::Spotlight,
        Self::Glow,
        Self::Stars,
        Self::Stardust,
        Self::Comet,
        Self::Aurora,
        Self::LightLeak,
        Self::Ring,
    ];

    /// The kind of `effect`.
    pub(crate) fn of(effect: &ShapeEffect) -> Self {
        match effect {
            ShapeEffect::Sparkle(_) => Self::Sparkle,
            ShapeEffect::LensFlare(_) => Self::LensFlare,
            ShapeEffect::Streak(_) => Self::Streak,
            ShapeEffect::SunRays(_) => Self::SunRays,
            ShapeEffect::Bokeh(_) => Self::Bokeh,
            ShapeEffect::Moon(_) => Self::Moon,
            ShapeEffect::Spotlight(_) => Self::Spotlight,
            ShapeEffect::Glow(_) => Self::Glow,
            ShapeEffect::Stars(_) => Self::Stars,
            ShapeEffect::Stardust(_) => Self::Stardust,
            ShapeEffect::Comet(_) => Self::Comet,
            ShapeEffect::Aurora(_) => Self::Aurora,
            ShapeEffect::LightLeak(_) => Self::LightLeak,
            ShapeEffect::Ring(_) => Self::Ring,
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Sparkle => "elements.sparkle",
            Self::LensFlare => "elements.lens_flare",
            Self::Streak => "elements.streak",
            Self::SunRays => "elements.sun_rays",
            Self::Bokeh => "elements.bokeh",
            Self::Moon => "elements.moon",
            Self::Spotlight => "elements.spotlight",
            Self::Glow => "elements.glow",
            Self::Stars => "elements.stars",
            Self::Stardust => "elements.stardust",
            Self::Comet => "elements.comet",
            Self::Aurora => "elements.aurora",
            Self::LightLeak => "elements.light_leak",
            Self::Ring => "elements.ring",
        }
    }

    pub(crate) fn icon(self) -> Icon {
        match self {
            Self::Sparkle => Icon::CategoryLights,
            Self::LensFlare => Icon::LensFlare,
            Self::Streak => Icon::Streak,
            Self::SunRays => Icon::SunRays,
            Self::Bokeh => Icon::Bokeh,
            Self::Moon => Icon::MoonLight,
            Self::Spotlight => Icon::Spotlight,
            Self::Glow => Icon::GlowLight,
            Self::Stars => Icon::Stars,
            Self::Stardust => Icon::Stardust,
            Self::Comet => Icon::Comet,
            Self::Aurora => Icon::Aurora,
            Self::LightLeak => Icon::LightLeak,
            Self::Ring => Icon::LightRing,
        }
    }

    /// The effect of this kind with `light`.
    pub(crate) fn with(self, light: Light) -> ShapeEffect {
        match self {
            Self::Sparkle => ShapeEffect::Sparkle(light),
            Self::LensFlare => ShapeEffect::LensFlare(light),
            Self::Streak => ShapeEffect::Streak(light),
            Self::SunRays => ShapeEffect::SunRays(light),
            Self::Bokeh => ShapeEffect::Bokeh(light),
            Self::Moon => ShapeEffect::Moon(light),
            Self::Spotlight => ShapeEffect::Spotlight(light),
            Self::Glow => ShapeEffect::Glow(light),
            Self::Stars => ShapeEffect::Stars(light),
            Self::Stardust => ShapeEffect::Stardust(light),
            Self::Comet => ShapeEffect::Comet(light),
            Self::Aurora => ShapeEffect::Aurora(light),
            Self::LightLeak => ShapeEffect::LightLeak(light),
            Self::Ring => ShapeEffect::Ring(light),
        }
    }

    /// The effect a new element of this kind carries.
    pub(crate) fn effect(self) -> ShapeEffect {
        self.with(match self {
            Self::Sparkle => Light::SPARKLE,
            Self::LensFlare => Light::LENS_FLARE,
            Self::Streak => Light::STREAK,
            Self::SunRays => Light::SUN_RAYS,
            Self::Bokeh => Light::BOKEH,
            Self::Moon => Light::MOON,
            Self::Spotlight => Light::SPOTLIGHT,
            Self::Glow => Light::GLOW,
            Self::Stars => Light::STARS,
            Self::Stardust => Light::STARDUST,
            Self::Comet => Light::COMET,
            Self::Aurora => Light::AURORA,
            Self::LightLeak => Light::LIGHT_LEAK,
            Self::Ring => Light::RING,
        })
    }

    /// The side of the new element as a share of the shorter side of the
    /// page: the light of the page-wide ones is small, bokeh needs room.
    pub(crate) fn share(self) -> f64 {
        match self {
            Self::LensFlare
            | Self::Streak
            | Self::SunRays
            | Self::Spotlight
            | Self::Aurora
            | Self::LightLeak => 1.0 / 8.0,
            Self::Sparkle | Self::Moon => 1.0 / 4.0,
            Self::Glow | Self::Ring => 1.0 / 3.0,
            Self::Bokeh | Self::Stars | Self::Stardust | Self::Comet => 1.0 / 2.0,
        }
    }
}

/// A move inside Elementos, asked by the side panel (S64-04, S64-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Move {
    Enter(Category),
    Back,
}

/// The rail and the side panel (S64-04..S64-06).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rail {
    /// The index of the active tab.
    pub(crate) tab: usize,
    /// Whether the side panel shows.
    pub(crate) open: bool,
    /// The category of Elementos on display; `None` is the grid.
    pub(crate) category: Option<Category>,
}

impl Default for Rail {
    fn default() -> Self {
        Self {
            tab: 0,
            open: true,
            category: None,
        }
    }
}

impl Rail {
    /// A click on the tab at `index`: the active one hides or shows the
    /// panel in the same view; another one shows the panel on it.
    pub(crate) fn click_tab(&mut self, index: usize) {
        if index == self.tab {
            self.open = !self.open;
        } else {
            self.tab = index;
            self.open = true;
        }
    }

    /// A click on a card of the grid.
    pub(crate) fn enter(&mut self, category: Category) {
        self.category = Some(category);
    }

    pub(crate) fn apply(&mut self, step: Move) {
        match step {
            Move::Enter(category) => self.enter(category),
            Move::Back => self.back(),
        }
    }

    /// The arrow «Volver a Elementos».
    pub(crate) fn back(&mut self) {
        self.category = None;
    }
}

/// Where the three cards of a stack sit when `t` (0 at rest, 1 under the
/// pointer) of the way open (S64-03): offset from the stack centre as a
/// share of the card side, and turn in degrees, back card first. The back
/// cards fan out to the right; the front one lifts and tilts left.
pub(crate) fn fan(t: f32) -> [(Vec2, f32); 3] {
    let t = t.clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * t;
    [
        (
            Vec2::new(mix(0.10, 0.22), mix(-0.07, -0.12)),
            mix(8.0, 18.0),
        ),
        (
            Vec2::new(mix(0.05, 0.11), mix(-0.035, -0.08)),
            mix(4.0, 9.0),
        ),
        (Vec2::new(mix(0.0, -0.06), mix(0.0, -0.08)), mix(0.0, -8.0)),
    ]
}

/// The grid of categories (S64-02, S64-03); the one clicked, if any.
pub(crate) fn grid(ui: &mut Ui, theme: &Theme, texts: &Texts) -> Option<Category> {
    let items = Category::ALL.map(|c| (c, c.icon(), plain(texts, c.key())));
    cards(ui, theme, &items, Sense::click(), Look::Stack)
        .filter(|(_, response)| response.clicked())
        .map(|(category, _)| category)
}

/// The elements of «Luces y efectos» (spec 065) and the response of the
/// one clicked, dragged or dropped, if any: like every element of the
/// panel, a click adds it and a drag carries it to the canvas (D-105).
pub(crate) fn lights(ui: &mut Ui, theme: &Theme, texts: &Texts) -> Option<(LightItem, Response)> {
    let items = LightItem::ALL.map(|i| (i, i.icon(), plain(texts, i.key())));
    cards(ui, theme, &items, Sense::click_and_drag(), Look::Flat)
}

/// How a card of the panel is drawn: a fanning stack for the categories of
/// the grid, one plain card for the elements of a category (owner request).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Stack,
    Flat,
}

/// Cards in rows of three, each sensing `sense`; the item and response of
/// the one clicked, dragged or let go of, if any.
fn cards<T: Copy>(
    ui: &mut Ui,
    theme: &Theme,
    items: &[(T, Icon, String)],
    sense: Sense,
    look: Look,
) -> Option<(T, Response)> {
    let column = (ui.available_width() - 2.0 * GAP) / 3.0;
    let mut hit = None;
    for row in items.chunks(3) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(GAP);
            for (item, icon, name) in row {
                let response = card(ui, theme, column, (*icon, name), sense, look);
                if response.clicked() || response.dragged() || response.drag_stopped() {
                    hit = Some((*item, response));
                }
            }
        });
        ui.add_space(GAP);
    }
    hit
}

/// The title of a category with the arrow «Volver a Elementos» on its left
/// (S64-04); whether the arrow was clicked.
pub(crate) fn header(ui: &mut Ui, theme: &Theme, texts: &Texts, category: Category) -> bool {
    header_with_tool(ui, theme, texts, category, None).0
}

/// The title of a category with a tool button on its right, outside the
/// scrolled list (spec 128: «Pluma» on «Formas»): `(icon, tooltip,
/// active)`. Returns whether back and the tool were clicked.
pub(crate) fn header_with_tool(
    ui: &mut Ui,
    theme: &Theme,
    texts: &Texts,
    category: Category,
    tool: Option<(Icon, String, bool)>,
) -> (bool, bool) {
    let clicks = ui
        .horizontal(|ui| {
            let back = crate::widgets::IconButton::new(Icon::Back, plain(texts, "elements.back"))
                .small()
                .show(ui, theme);
            ui.label(crate::widgets::section_text(
                ui,
                theme,
                plain(texts, category.key()),
            ));
            let tool = tool.is_some_and(|(icon, tip, active)| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    crate::widgets::IconButton::new(icon, tip)
                        .small()
                        .active(active)
                        .show(ui, theme)
                        .clicked()
                })
                .inner
            });
            (back.clicked(), tool)
        })
        .inner;
    ui.add_space(12.0);
    clicks
}

/// The view of a category that has no library yet (S64-04).
pub(crate) fn soon(ui: &mut Ui, theme: &Theme, texts: &Texts) {
    ui.label(
        egui::RichText::new(plain(texts, "elements.soon"))
            .font(theme.font("body"))
            .color(theme.c("text.secondary")),
    );
}

/// One card of the grid: a stack of three light cards with `icon` on the
/// front one and `name` under it, opening like a fan under the pointer.
fn card(
    ui: &mut Ui,
    theme: &Theme,
    width: f32,
    (icon, name): (Icon, &str),
    sense: Sense,
    look: Look,
) -> Response {
    let side = (width - 2.0 * GAP).min(CARD_MAX);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, side + 2.0 * GAP + LABEL), sense);
    let duration = theme.tokens.motion.base.as_secs_f32();
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id, response.hovered(), duration);
    let centre = Pos2::new(rect.center().x, rect.min.y + GAP + side / 2.0);
    let painter = ui.painter();
    let radius = theme.radius_md();
    let border = Stroke::new(1.0, theme.c("border"));
    let fills = [
        theme.c("surface.sunken"),
        theme.c("surface.sunken"),
        theme.c("surface"),
    ];
    let mut front = (centre, 0.0);
    // A plain card lies still and only darkens a little under the pointer.
    let stack = if look == Look::Flat {
        let fill = theme
            .c("surface")
            .lerp_to_gamma(theme.c("surface.sunken"), t);
        vec![(Vec2::ZERO, 0.0, fill)]
    } else {
        fan(t)
            .into_iter()
            .zip(fills)
            .map(|((offset, degrees), fill)| (offset, degrees, fill))
            .collect()
    };
    for (offset, degrees, fill) in stack {
        let at = centre + offset * side;
        let angle = degrees.to_radians();
        let mut points = Vec::new();
        rounded_rectangle(
            &mut points,
            Rect::from_center_size(at, Vec2::splat(side)),
            radius.into(),
        );
        let turn = Rot2::from_angle(angle);
        for point in &mut points {
            *point = at + turn * (*point - at);
        }
        painter.add(Shape::convex_polygon(points, fill, border));
        front = (at, angle);
    }
    let color = theme.c("text");
    let shown = elide(ui, theme, name, width);
    icons::paint_turned(
        painter,
        front.0,
        side * 0.5,
        front.1,
        icon,
        Weight::Regular,
        color,
    );
    painter.text(
        Pos2::new(rect.center().x, rect.max.y),
        Align2::CENTER_BOTTOM,
        &shown,
        theme.font("caption"),
        color,
    );
    if response.has_focus() {
        painter.rect_stroke(
            rect,
            theme.radius_sm(),
            Stroke::new(2.0, theme.c("focus.ring")),
            egui::StrokeKind::Inside,
        );
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    // The full name only when the caption had to be cut.
    if shown == name {
        response
    } else {
        response.on_hover_text(name)
    }
}

/// `text` cut with an ellipsis to fit `width` in the caption font.
fn elide(ui: &Ui, theme: &Theme, text: &str, width: f32) -> String {
    let font = theme.font("caption");
    let fits = |s: &str| {
        ui.fonts_mut(|f| f.layout_no_wrap(s.to_owned(), font.clone(), egui::Color32::WHITE))
            .size()
            .x
            <= width
    };
    if fits(text) {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    (1..chars.len())
        .rev()
        .map(|n| format!("{}…", chars[..n].iter().collect::<String>()))
        .find(|s| fits(s))
        .unwrap_or_else(|| "…".to_owned())
}

fn plain(texts: &Texts, key: &'static str) -> String {
    texts.t(&gafira_doc::msg::Message {
        key: gafira_doc::msg::MessageKey(key),
        args: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s64_03_the_stack_rests_square_and_fans_out_under_the_pointer() {
        let rest = fan(0.0);
        assert_eq!(rest[2], (Vec2::ZERO, 0.0), "the front card rests square");
        let open = fan(1.0);
        assert!(
            open[0].1 > rest[0].1 && open[1].1 > rest[1].1,
            "the back cards turn further"
        );
        assert!(
            open[2].1 < 0.0 && open[2].0.y < 0.0,
            "the front card tilts and lifts"
        );
        assert_eq!(fan(2.0), open);
    }

    #[test]
    fn s64_06_clicking_the_active_tab_hides_and_shows_the_panel() {
        let mut rail = Rail::default();
        rail.click_tab(0);
        assert_eq!((rail.tab, rail.open), (0, false));
        rail.click_tab(0);
        assert_eq!((rail.tab, rail.open), (0, true));
    }

    #[test]
    fn s64_06_clicking_another_tab_shows_the_panel_on_it() {
        let mut rail = Rail::default();
        rail.click_tab(2);
        assert_eq!((rail.tab, rail.open), (2, true));
        rail.click_tab(2);
        rail.click_tab(4);
        assert_eq!((rail.tab, rail.open), (4, true), "hidden, then another tab");
    }

    #[test]
    fn s64_04_s64_05_a_category_is_entered_and_left() {
        let mut rail = Rail::default();
        rail.enter(Category::Shapes);
        assert_eq!(rail.category, Some(Category::Shapes));
        rail.back();
        assert_eq!(rail.category, None);
    }

    #[test]
    fn s64_06_hiding_keeps_the_category_and_reopening_returns_to_it() {
        let mut rail = Rail {
            tab: 1,
            ..Rail::default()
        };
        rail.enter(Category::Shapes);
        rail.click_tab(1);
        assert!(!rail.open);
        rail.click_tab(1);
        assert!(rail.open);
        assert_eq!(rail.category, Some(Category::Shapes));
    }
}
