//! What Propiedades has for a diagram (spec 154): the value of each dial and
//! whether it follows the theme, for its group; the steps, for a shape.

use egui::Ui;
use gafira_doc::msg::MessageKey;
use gafira_doc::{NodeId, Page};
use gafira_edit::{AssignRoles, Command, GestureId, SetProperty, Transaction};

use super::{Step, can, dials, follow, follows, is_diagram, show};
use crate::charts::plain;
use crate::slider::Slider;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// What is asked of a diagram, with the node it is asked of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Act {
    /// The dial of this number shows this.
    Value(NodeId, u8, f64),
    Follow(NodeId, bool),
    Step(NodeId, Step),
    /// One item more at the end of a list (spec 177), or the last one out.
    Item(NodeId, bool),
}

/// What the new parts of a diagram say.
pub(crate) struct Words {
    step: String,
    item: String,
    about: String,
}

impl Words {
    pub(crate) fn new(texts: &Texts) -> Self {
        Self {
            step: plain(texts, "diagram.new_step"),
            item: plain(texts, "diagram.new_item"),
            about: plain(texts, "diagram.new_item_about"),
        }
    }
}

/// The fields of the group `root`, when it is a diagram.
pub(crate) fn group_fields(
    ui: &mut Ui,
    (theme, texts): (&Theme, &Texts),
    page: &Page,
    root: NodeId,
) -> Option<Act> {
    if !is_diagram(page, root) {
        return None;
    }
    let mut act = None;
    let found = dials(page, root);
    for (n, dial) in found.iter().enumerate() {
        let mut name = plain(texts, "diagram.value");
        if found.len() > 1 {
            name = format!("{name} {}", n + 1);
        }
        let mut value = dial.shown;
        ui.push_id(("diagram.dial", dial.index), |ui| {
            let slider = Slider::new(name, &mut value, (dial.range[0], dial.range[1]));
            if slider.step(1.0, 0).show(ui, theme) {
                act = Some(Act::Value(root, dial.index, value));
            }
        });
    }
    if !found.is_empty() {
        ui.add_space(12.0);
    }
    if let Some(count) = super::count(page, root) {
        widgets::subsection_heading(ui, theme, plain(texts, "diagram.items"));
        ui.horizontal_wrapped(|ui| {
            for (more, key) in [(true, "diagram.add_item"), (false, "diagram.remove_item")] {
                let button = egui::Button::new(plain(texts, key));
                let button = ui.add_enabled(more || count > 2, button);
                let hint = if more {
                    "diagram.add_item_hint"
                } else {
                    "diagram.remove_item_hint"
                };
                if button.on_hover_text(plain(texts, hint)).clicked() {
                    act = Some(Act::Item(root, more));
                }
            }
        });
        ui.add_space(12.0);
    }
    ui.horizontal(|ui| {
        let mut on = follows(page, root);
        if widgets::toggle(ui, theme, &mut on).changed() {
            act = Some(Act::Follow(root, on));
        }
        ui.label(plain(texts, "diagram.follow"))
            .on_hover_text(plain(texts, "diagram.follow_hint"));
    });
    ui.add_space(12.0);
    act
}

/// The steps of the shape `node`, when connectors reach it.
pub(crate) fn step_fields(
    ui: &mut Ui,
    (theme, texts): (&Theme, &Texts),
    page: &Page,
    node: NodeId,
) -> Option<Act> {
    let steps = [Step::Next, Step::Branch, Step::Remove];
    let able = steps.map(|step| can(page, node, step));
    if !able.contains(&true) {
        return None;
    }
    let mut act = None;
    ui.add_space(12.0);
    widgets::subsection_heading(ui, theme, plain(texts, "diagram.steps"));
    ui.horizontal_wrapped(|ui| {
        let words = [
            ("diagram.add_step", "diagram.add_step_hint"),
            ("diagram.add_branch", "diagram.add_branch_hint"),
            ("diagram.remove_step", "diagram.remove_step_hint"),
        ];
        for ((step, on), (key, hint)) in steps.into_iter().zip(able).zip(words) {
            let button = ui.add_enabled(on, egui::Button::new(plain(texts, key)));
            if button.on_hover_text(plain(texts, hint)).clicked() {
                act = Some(Act::Step(node, step));
            }
        }
    });
    ui.add_space(8.0);
    act
}

/// The one-step command of `act` on `page`, `size` px large, and the node to
/// select after it when it is another one. `page` is as it is stored; `next`
/// is the document's next id and `words` what a new shape says.
pub(crate) fn act_command(
    page: &Page,
    act: Act,
    (size, next, words): ((f64, f64), u64, &Words),
    gesture: Option<GestureId>,
) -> Option<(Box<dyn Command>, Option<NodeId>)> {
    match act {
        Act::Value(root, dial, number) => {
            let commands: Vec<Box<dyn Command>> = show(page, root, dial, number)
                .into_iter()
                .map(|(node, value)| {
                    Box::new(SetProperty::new(page.id, vec![node], value, gesture))
                        as Box<dyn Command>
                })
                .collect();
            let label = MessageKey("edit.set_property");
            (!commands.is_empty()).then(|| {
                let command: Box<dyn Command> = Box::new(Transaction::new(label, commands));
                (command, None)
            })
        }
        Act::Follow(root, on) => {
            let links = follow(page, root, on);
            (!links.is_empty()).then(|| {
                let command: Box<dyn Command> = Box::new(AssignRoles::new(page.id, links, None));
                (command, None)
            })
        }
        Act::Step(node, step) => super::command(page, node, step, (size, next, &words.step))
            .map(|(command, select)| (command, Some(select))),
        Act::Item(root, more) => {
            let said = (&*words.item, &*words.about);
            super::items::command(page, root, more, (size, next, said)).map(|c| (c, None))
        }
    }
}
