//! Elementos → Diagramas (spec 153): ready-made diagrams of shapes and
//! connectors, their groups, and the panel that shows them.

mod boards;
mod dials;
mod fields;
mod flows;
mod gauges;
mod links;
mod sheet;
mod steps;

use std::collections::HashMap;
use std::sync::Arc;

use egui::{Pos2, Rect, Response, RichText, Sense, Stroke, Ui, Vec2};
use gafira_doc::contract::{CancelToken, NoProgress};
use gafira_doc::visit::{PageView, WalkOrder};
use gafira_doc::{ElementBase, Node, NodeId, Page, PageId, PageSize};
use gafira_geom::{Length, Unit};
use gafira_ports::i18n::Locale;
use gafira_ports::render::{RenderOp, RenderQuality};
use gafira_render::{GraphParams, InlinePool, RenderGraphBuilder};

pub(crate) use self::dials::{dials, show};
pub(crate) use self::fields::{Act, act_command, group_fields, step_fields};
pub(crate) use self::links::{below, follow, follows, is_diagram, link};
pub(crate) use self::sheet::{Sheet, between};
pub(crate) use self::steps::{Step, can, command};
use crate::canvas;
use crate::charts::plain;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// The groups of the panel, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Group {
    Process,
    Lanes,
    Hierarchy,
    Ideas,
    Analysis,
    Comparison,
    Stages,
    Education,
    Gauges,
}

impl Group {
    pub(crate) const ALL: [Self; 9] = [
        Self::Process,
        Self::Lanes,
        Self::Hierarchy,
        Self::Ideas,
        Self::Analysis,
        Self::Comparison,
        Self::Stages,
        Self::Education,
        Self::Gauges,
    ];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Process => "diagram.g_process",
            Self::Lanes => "diagram.g_lanes",
            Self::Hierarchy => "diagram.g_hierarchy",
            Self::Ideas => "diagram.g_ideas",
            Self::Analysis => "diagram.g_analysis",
            Self::Comparison => "diagram.g_comparison",
            Self::Stages => "diagram.g_stages",
            Self::Education => "diagram.g_education",
            Self::Gauges => "diagram.g_gauges",
        }
    }
}

/// A diagram of the panel: the key of its name, its group and what draws it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Template {
    pub key: &'static str,
    pub group: Group,
    draw: fn(&mut Sheet),
}

impl Template {
    const fn new(key: &'static str, group: Group, draw: fn(&mut Sheet)) -> Self {
        Self { key, group, draw }
    }

    /// The diagram with its sample words in the language of `locale`.
    pub(crate) fn sheet(&self, locale: Locale) -> Sheet {
        let mut sheet = Sheet::new(locale == Locale::Es);
        (self.draw)(&mut sheet);
        if self.group == Group::Gauges {
            // A gauge goes with other things on its page.
            sheet.share = 0.5;
        }
        sheet
    }
}

pub(crate) const TEMPLATES: [Template; 46] = [
    Template::new("diagram.request", Group::Process, flows::request),
    Template::new("diagram.decision", Group::Process, flows::decision),
    Template::new("diagram.algorithm", Group::Process, flows::algorithm),
    Template::new("diagram.order", Group::Process, flows::order),
    Template::new("diagram.ticket", Group::Process, flows::ticket),
    Template::new("diagram.sipoc", Group::Process, flows::sipoc),
    Template::new("diagram.purchase", Group::Lanes, flows::purchase),
    Template::new("diagram.release", Group::Lanes, flows::release),
    Template::new("diagram.service", Group::Lanes, flows::service),
    Template::new("diagram.org_chart", Group::Hierarchy, flows::org_chart),
    Template::new("diagram.team", Group::Hierarchy, flows::team),
    Template::new("diagram.breakdown", Group::Hierarchy, flows::breakdown),
    Template::new("diagram.site_map", Group::Hierarchy, flows::site_map),
    Template::new("diagram.mind_map", Group::Ideas, flows::mind_map),
    Template::new("diagram.concept_map", Group::Ideas, flows::concept_map),
    Template::new("diagram.brainstorm", Group::Ideas, flows::brainstorm),
    Template::new("diagram.idea_tree", Group::Ideas, flows::idea_tree),
    Template::new("diagram.swot", Group::Analysis, boards::swot),
    Template::new("diagram.eisenhower", Group::Analysis, boards::eisenhower),
    Template::new("diagram.fishbone", Group::Analysis, boards::fishbone),
    Template::new("diagram.forces", Group::Analysis, boards::forces),
    Template::new("diagram.impact", Group::Analysis, boards::impact),
    Template::new("diagram.business", Group::Analysis, boards::business),
    Template::new("diagram.whys", Group::Analysis, boards::whys),
    Template::new("diagram.venn_two", Group::Comparison, boards::venn_two),
    Template::new("diagram.venn_three", Group::Comparison, boards::venn_three),
    Template::new("diagram.t_chart", Group::Comparison, boards::t_chart),
    Template::new("diagram.pros_cons", Group::Comparison, boards::pros_cons),
    Template::new(
        "diagram.before_after",
        Group::Comparison,
        boards::before_after,
    ),
    Template::new("diagram.funnel", Group::Stages, boards::funnel),
    Template::new("diagram.pyramid", Group::Stages, boards::pyramid),
    Template::new("diagram.cycle", Group::Stages, boards::cycle),
    Template::new("diagram.timeline", Group::Stages, boards::timeline),
    Template::new("diagram.chevrons", Group::Stages, boards::chevrons),
    Template::new("diagram.stairs", Group::Stages, boards::stairs),
    Template::new(
        "diagram.double_diamond",
        Group::Stages,
        boards::double_diamond,
    ),
    Template::new(
        "diagram.know_want_learn",
        Group::Education,
        boards::know_want_learn,
    ),
    Template::new("diagram.water_cycle", Group::Education, boards::water_cycle),
    Template::new("diagram.scientific", Group::Education, boards::scientific),
    Template::new(
        "diagram.cause_effect",
        Group::Education,
        boards::cause_effect,
    ),
    Template::new("diagram.three", Group::Gauges, gauges::three),
    Template::new("diagram.five", Group::Gauges, gauges::five),
    Template::new("diagram.speed", Group::Gauges, gauges::speed),
    Template::new("diagram.ring", Group::Gauges, gauges::ring),
    Template::new("diagram.risk", Group::Gauges, gauges::risk),
    Template::new("diagram.trio", Group::Gauges, gauges::trio),
];

/// The diagram to insert, and where it was let go of when it was dragged.
pub(crate) type Chosen = (Template, Option<Pos2>);

/// The sides of the picture of a tile, in px of its texture.
const THUMB: (f64, f64) = (320.0, 240.0);
/// The tiles of a line.
const IN_LINE: usize = 2;
/// How many tiles a group shows before «Ver todo».
const SHOWN: usize = 4;

/// The panel: the group open with «Ver todo», the search and the pictures.
#[derive(Default)]
pub(crate) struct Panel {
    open: Option<Group>,
    query: String,
    thumbs: HashMap<(&'static str, bool), egui::TextureHandle>,
    /// Whether a picture was drawn on this frame: one each, so opening the
    /// panel does not stop the app.
    drew: bool,
}

impl Panel {
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        texts: &Texts,
        over: &dyn Fn(Pos2) -> bool,
    ) -> Option<Chosen> {
        self.drew = false;
        let mut chosen = None;
        ui.add(widgets::field(
            &mut self.query,
            plain(texts, "diagram.search"),
        ));
        ui.add_space(12.0);
        let query = self.query.trim().to_lowercase();
        if !query.is_empty() {
            let found = found(texts, &query);
            if found.is_empty() {
                ui.label(plain(texts, "diagram.none_found"));
            }
            self.tiles(ui, theme, texts, &found, over, &mut chosen);
            return chosen;
        }
        if let Some(group) = self.open {
            ui.horizontal(|ui| {
                let back = ui
                    .add_enabled_ui(true, widgets::back_arrow)
                    .inner
                    .on_hover_text(plain(texts, "table.back"));
                if back.clicked() {
                    self.open = None;
                }
                title(ui, theme, plain(texts, group.key()));
            });
            ui.add_space(8.0);
            self.tiles(ui, theme, texts, &in_group(group), over, &mut chosen);
            return chosen;
        }
        for group in Group::ALL {
            let all = in_group(group);
            ui.horizontal(|ui| {
                title(ui, theme, plain(texts, group.key()));
                if all.len() > SHOWN {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let text = RichText::new(plain(texts, "illustrations.see_all"))
                            .font(theme.font("body-sm"));
                        let more = ui
                            .add(egui::Button::new(text).frame(false))
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if more.clicked() {
                            self.open = Some(group);
                        }
                    });
                }
            });
            ui.add_space(4.0);
            let first = &all[..all.len().min(SHOWN)];
            self.tiles(ui, theme, texts, first, over, &mut chosen);
            ui.add_space(10.0);
        }
        chosen
    }

    fn tiles(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        texts: &Texts,
        all: &[Template],
        over: &dyn Fn(Pos2) -> bool,
        chosen: &mut Option<Chosen>,
    ) {
        let gap = 8.0;
        let width = (ui.available_width() - gap * (IN_LINE as f32 - 1.0)) / IN_LINE as f32;
        for line in all.chunks(IN_LINE) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for template in line {
                    self.tile(ui, theme, texts, (*template, width), over, chosen);
                }
            });
            ui.add_space(6.0);
        }
    }

    /// One diagram: a click inserts it, a drag carries it (D-105).
    fn tile(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        texts: &Texts,
        (template, width): (Template, f32),
        over: &dyn Fn(Pos2) -> bool,
        chosen: &mut Option<Chosen>,
    ) {
        let name = plain(texts, template.key);
        let high = width * (THUMB.1 / THUMB.0) as f32;
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(width, high + 22.0), Sense::click_and_drag());
        if !ui.is_rect_visible(rect) {
            return;
        }
        let picture = Rect::from_min_size(rect.min, Vec2::new(width, high));
        let painter = ui.painter();
        // The paper is white in both themes, as a page is: the loose words
        // of a diagram are dark.
        painter.rect_filled(picture, theme.radius_md(), egui::Color32::WHITE);
        let key = (template.key, texts.locale == Locale::Es);
        if !self.thumbs.contains_key(&key) {
            if self.drew {
                ui.ctx().request_repaint();
            } else if let Some(pixels) = thumb(template, texts.locale) {
                self.drew = true;
                let options = egui::TextureOptions::LINEAR;
                let texture = ui.ctx().load_texture(template.key, pixels, options);
                self.thumbs.insert(key, texture);
            }
        }
        if let Some(texture) = self.thumbs.get(&key) {
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            painter.image(texture.id(), picture.shrink(6.0), uv, egui::Color32::WHITE);
            drag(ui, &response, (template, texture), over, chosen);
        }
        let hot = response.hovered() || response.has_focus();
        let (line, color) = if hot {
            (2.0, theme.c("primary.bg"))
        } else {
            (1.0, theme.c("border"))
        };
        painter.rect_stroke(
            picture,
            theme.radius_md(),
            Stroke::new(line, color),
            egui::StrokeKind::Inside,
        );
        let color = theme.c("text");
        let mut job =
            egui::text::LayoutJob::simple_singleline(name.clone(), theme.font("caption"), color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(width);
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let at = Pos2::new(
            rect.center().x - galley.size().x / 2.0,
            picture.bottom() + 4.0,
        );
        painter.galley(at, galley, color);
        if response.hovered() && !response.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if response.clicked() {
            *chosen = Some((template, None));
        }
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
        response.on_hover_text(name);
    }
}

fn drag(
    ui: &Ui,
    response: &Response,
    (template, texture): (Template, &egui::TextureHandle),
    over: &dyn Fn(Pos2) -> bool,
    chosen: &mut Option<Chosen>,
) {
    let Some(at) = ui.input(|i| i.pointer.latest_pos()) else {
        return;
    };
    if response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let layer = egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("diagram_ghost"));
        let size = texture.size_vec2();
        let ghost = Rect::from_center_size(at, size * (200.0 / size.x));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        let tint = egui::Color32::WHITE.gamma_multiply(0.7);
        let painter = ui.ctx().layer_painter(layer);
        painter.image(texture.id(), ghost, uv, tint);
    }
    if response.drag_stopped() && over(at) {
        *chosen = Some((template, Some(at)));
    }
}

fn in_group(group: Group) -> Vec<Template> {
    TEMPLATES.into_iter().filter(|t| t.group == group).collect()
}

/// The diagrams whose name or group holds `query`, in small letters.
fn found(texts: &Texts, query: &str) -> Vec<Template> {
    TEMPLATES
        .into_iter()
        .filter(|t| {
            let holds = |key| plain(texts, key).to_lowercase().contains(query);
            holds(t.key) || holds(t.group.key())
        })
        .collect()
}

fn title(ui: &mut Ui, theme: &Theme, text: String) {
    widgets::section_rule(ui, theme);
    ui.label(widgets::section_text(ui, theme, text));
}

// ---- Pictures ------------------------------------------------------------

/// The diagram on a page of its own of `size` px, as it would be inserted.
fn page_of(template: Template, locale: Locale, size: (f64, f64)) -> Page {
    let px = |v| Length::new(v, Unit::Px);
    let paper = PageSize {
        width: px(size.0),
        height: px(size.1),
    };
    let mut page = Page::new(PageId::new(1), String::new(), paper);
    let mut sheet = template.sheet(locale);
    sheet.share = sheet::SHARE;
    let group = sheet.spec(size, None, 2, String::new());
    // The parts alone, by the ids the group would give them.
    for (i, part) in group.children.into_iter().enumerate() {
        let id = NodeId::new(i as u64 + 3);
        let mut base = ElementBase::new(id, part.placement);
        base.opacity = part.opacity;
        page.nodes.insert(id, Arc::new(Node::new(base, part.kind)));
        page.roots.push(id);
    }
    page
}

/// What the export draws for the diagram, `size` px large.
fn picture(template: Template, locale: Locale, size: (f64, f64)) -> Option<tiny_skia::Pixmap> {
    // Drawn as large as it is designed, then taken to `size`, so its lines
    // turn and its corners round as on a page.
    const DESIGN: f64 = 1200.0;
    let k = DESIGN / size.0;
    let page = page_of(template, locale, (size.0 * k, size.1 * k));
    let params = GraphParams {
        quality: RenderQuality::Preview,
        lod: 0,
        t: gafira_time::Flicks::from_ticks(0),
    };
    let graph = RenderGraphBuilder::new(&PageView::new(&page), params, InlinePool)
        .with_fonts(Arc::new(canvas::text_fonts().clone()))
        .scaled(1.15 / k)
        .build(WalkOrder::PreOrder, &CancelToken::new(), &NoProgress)
        .ok()?;
    // The page keeps a margin a tile does without.
    let shift = (-0.075 * size.0, -0.075 * size.1);
    let new = || tiny_skia::Pixmap::new(size.0 as u32, size.1 as u32);
    let mut layers = vec![new()?];
    for op in graph.ops() {
        match op {
            RenderOp::PushLayer => layers.push(new()?),
            RenderOp::PopLayer { opacity, .. } if layers.len() > 1 => {
                let top = layers.pop()?;
                let paint = tiny_skia::PixmapPaint {
                    opacity: *opacity,
                    ..tiny_skia::PixmapPaint::default()
                };
                let identity = tiny_skia::Transform::identity();
                layers
                    .last_mut()?
                    .draw_pixmap(0, 0, top.as_ref(), &paint, identity, None);
            }
            RenderOp::FillPath {
                path,
                color,
                transform,
            }
            | RenderOp::Text {
                path,
                color,
                transform,
                ..
            } => {
                let place = transform.then_translate(shift.into());
                if let Some(path) = canvas::skia_path(&(place * (**path).clone())) {
                    crate::tables::fill(layers.last_mut()?, &path, *color);
                }
            }
            _ => {}
        }
    }
    layers.pop()
}

fn thumb(template: Template, locale: Locale) -> Option<egui::ColorImage> {
    let made = picture(template, locale, THUMB)?;
    let size = [made.width() as usize, made.height() as usize];
    Some(egui::ColorImage::from_rgba_premultiplied(size, made.data()))
}

#[cfg(test)]
mod tests;
