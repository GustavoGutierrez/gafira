//! «Secciones» of the page panel (spec 177 I4): what a tall page is made of,
//! from the top, and what can be done to each one.

use egui::{RichText, Ui};
use gafira_color::Color;
use gafira_doc::flow::{Flow, Section, clear_cuts, crossings, divided};
use gafira_doc::msg::{Message, MessageKey, MsgArg};
use gafira_doc::{Dpi, NodeId, NodeKind, Page, PageSize};
use gafira_edit::SectionEdit;

use crate::canvas;
use crate::charts::plain;
use crate::icons::Icon;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets::{self, IconButton};

/// How tall a new section is, in px.
const NEW: f64 = 400.0;

/// The name of the section at `at` that has none written.
pub(crate) fn numbered(texts: &Texts, at: usize) -> String {
    texts.t(&Message {
        key: MessageKey("sections.numbered"),
        args: vec![("number", MsgArg::Text((at + 1).to_string()))],
    })
}

pub(crate) fn name_of(texts: &Texts, flow: &Flow, at: usize) -> String {
    match flow.sections.get(at) {
        Some(section) if !section.name.trim().is_empty() => section.name.clone(),
        _ => numbered(texts, at),
    }
}

/// `flow` with `node` free of its sections, or back in them: the history
/// gives it the one where it is.
pub(crate) fn switched(flow: &Flow, node: NodeId) -> Flow {
    let mut next = flow.clone();
    if next.free.contains(&node) {
        next.free.retain(|id| *id != node);
        return next;
    }
    for section in &mut next.sections {
        section.nodes.retain(|id| *id != node);
    }
    next.free.push(node);
    next
}

/// A number in px that is one step however long it is dragged.
fn length(ui: &mut Ui, id: egui::Id, name: String, value: f64) -> Option<f64> {
    let label = ui.label(name);
    let mut now = ui.data(|d| d.get_temp::<f64>(id)).unwrap_or(value);
    let field = egui::DragValue::new(&mut now)
        .range(0.0..=PageSize::MAX_PX)
        .max_decimals(0)
        .suffix(" px")
        .update_while_editing(false);
    let response = ui.add(field).labelled_by(label.id);
    ui.end_row();
    if response.dragged() {
        ui.data_mut(|d| d.insert_temp(id, now));
        return None;
    }
    ui.data_mut(|d| d.remove::<f64>(id));
    (now != value).then_some(now)
}

/// The colour of the background of `section`, when it has one.
fn ground(page: &Page, section: &Section) -> Option<Color> {
    match &page.node(section.ground?)?.kind {
        NodeKind::Shape(shape) => shape.fill,
        _ => None,
    }
}

/// The section of the panel; what it asks for, if anything.
pub(crate) fn section(
    ui: &mut Ui,
    (theme, texts): (&Theme, &Texts),
    page: &Page,
    dpi: Dpi,
) -> Option<SectionEdit> {
    widgets::section_heading(ui, theme, plain(texts, "sections.title"));
    let small = |key| {
        RichText::new(plain(texts, key))
            .font(theme.font("body-sm"))
            .color(theme.c("text.secondary"))
    };
    let Some(flow) = &page.flow else {
        ui.add(egui::Label::new(small("sections.about")).wrap());
        ui.add_space(4.0);
        let divide = widgets::quiet(ui, theme, plain(texts, "sections.divide"));
        let names = |_: usize| String::new();
        return divide
            .clicked()
            .then(|| SectionEdit::Set(Some(divided(page, &clear_cuts(page, dpi), &names, dpi))));
    };
    let mut asked = None;
    let crossed = crossings(page);
    if !crossed.is_empty() {
        let text = texts.t(&gafira_doc::msg!(
            "sections.crossing",
            count = Count(crossed.len() as u64)
        ));
        let text = RichText::new(text).font(theme.font("body-sm"));
        widgets::note(ui, Icon::Warning, text, theme.c("text"));
        if widgets::quiet(ui, theme, plain(texts, "sections.take_in")).clicked() {
            let mut next = flow.clone();
            next.free.retain(|id| !crossed.contains(id));
            asked = Some(SectionEdit::Set(Some(next)));
        }
        ui.add_space(8.0);
    }
    let last = flow.sections.len() - 1;
    for at in 0..=last {
        let name = name_of(texts, flow, at);
        let id = ui.make_persistent_id(("sections", page.id, at));
        egui::CollapsingHeader::new(RichText::new(&name).font(theme.font("ui-label")))
            .id_salt(id)
            .show(ui, |ui| {
                if let Some(edit) = fields(ui, (theme, texts), (page, flow), at, id) {
                    asked = Some(edit);
                }
                ui.horizontal(|ui| {
                    let buttons = [
                        (Icon::BringForward, "sections.up", at > 0),
                        (Icon::SendBackward, "sections.down", at < last),
                        (Icon::CopySimple, "sections.duplicate", true),
                        (Icon::Delete, "sections.remove", last > 0),
                    ];
                    for (icon, key, can) in buttons {
                        let button = IconButton::new(icon, plain(texts, key)).small();
                        let button = ui.add_enabled_ui(can, |ui| button.show(ui, theme)).inner;
                        if button.clicked() {
                            asked = Some(match key {
                                "sections.up" => SectionEdit::Move(at, at - 1),
                                "sections.down" => SectionEdit::Move(at, at + 1),
                                "sections.duplicate" => SectionEdit::Duplicate(at),
                                _ => SectionEdit::Remove(at),
                            });
                        }
                    }
                });
                ui.add_space(6.0);
                if widgets::quiet(ui, theme, plain(texts, "sections.add_after")).clicked() {
                    let new = Section::new(String::new(), NEW);
                    asked = Some(SectionEdit::Insert(at + 1, new));
                }
                ui.add_space(8.0);
            });
    }
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if widgets::quiet(ui, theme, plain(texts, "sections.add")).clicked() {
            let new = Section::new(String::new(), NEW);
            asked = Some(SectionEdit::Insert(last + 1, new));
        }
        let stop = widgets::quiet(ui, theme, plain(texts, "sections.stop"));
        if stop
            .on_hover_text(plain(texts, "sections.stop_hint"))
            .clicked()
        {
            asked = Some(SectionEdit::Set(None));
        }
    });
    asked
}

fn fields(
    ui: &mut Ui,
    (theme, texts): (&Theme, &Texts),
    (page, flow): (&Page, &Flow),
    at: usize,
    id: egui::Id,
) -> Option<SectionEdit> {
    let section = &flow.sections[at];
    let mut asked = None;
    let set = |change: &dyn Fn(&mut Section)| {
        let mut next = flow.clone();
        change(&mut next.sections[at]);
        Some(SectionEdit::Set(Some(next)))
    };
    egui::Grid::new(id.with("fields"))
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            let label = ui.label(plain(texts, "sections.name"));
            let key = id.with("name");
            let mut name = ui
                .data(|d| d.get_temp::<String>(key))
                .unwrap_or_else(|| section.name.clone());
            let hint = numbered(texts, at);
            let field = widgets::field(&mut name, hint)
                .char_limit(Flow::MAX_NAME / 4)
                .desired_width(130.0);
            let response = ui.add(field).labelled_by(label.id);
            if response.has_focus() {
                ui.data_mut(|d| d.insert_temp(key, name));
            } else {
                ui.data_mut(|d| d.remove::<String>(key));
                if name != section.name {
                    asked = set(&|s| s.name.clone_from(&name));
                }
            }
            ui.end_row();
            let text = |key| plain(texts, key);
            let least = section.min_height;
            if let Some(v) = length(ui, id.with("min"), text("sections.min_height"), least) {
                asked = set(&|s| s.min_height = v.max(Flow::LEAST));
            }
            if let Some(v) = length(
                ui,
                id.with("margin"),
                text("sections.margin"),
                section.margin,
            ) {
                asked = set(&|s| s.margin = v);
            }
            if let Some(v) = length(ui, id.with("gap"), text("sections.gap"), section.gap) {
                asked = set(&|s| s.gap = v);
            }
            ui.label(plain(texts, "sections.ground"));
            ui.horizontal(|ui| {
                let color = ground(page, section);
                if color.is_none() {
                    if widgets::quiet(ui, theme, plain(texts, "sections.ground_add")).clicked() {
                        let light = gafira_color::Rgba::new(0.95, 0.96, 0.98, 1.0);
                        asked = Some(SectionEdit::Ground(at, Some(Color::Srgb(light))));
                    }
                    return;
                }
                let key = id.with("ground");
                let held = ui.data(|d| d.get_temp::<[u8; 4]>(key));
                let mut rgba = held.unwrap_or_else(|| canvas::picker_rgba(color));
                // The whole visit to the picker is one step.
                if crate::eyedropper::color_edit(ui, &mut rgba).changed() {
                    ui.data_mut(|d| d.insert_temp(key, rgba));
                } else if held.is_some() && !ui.input(|i| i.pointer.any_down()) {
                    ui.data_mut(|d| d.remove::<[u8; 4]>(key));
                    let picked = canvas::picked_color(color, rgba);
                    asked = Some(SectionEdit::Ground(at, Some(picked)));
                }
                let clear = IconButton::new(Icon::Close, plain(texts, "sections.ground_remove"));
                if clear.small().show(ui, theme).clicked() {
                    asked = Some(SectionEdit::Ground(at, None));
                }
            });
            ui.end_row();
        });
    asked
}
