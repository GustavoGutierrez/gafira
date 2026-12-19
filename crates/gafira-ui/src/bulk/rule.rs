//! «Mostrar cuando…» (spec 144): the rule of the selected element written
//! as sentences, «Mostrar cuando [columna] [es igual a] [valor]», for a
//! person who never wrote a formula.

use egui::{RichText, Ui};
use gafira_doc::{Compare, Condition, DataSet, Document, NodeId, PageId, ShowWhen};

use super::{Asks, card, hint, plain, small};
use crate::style::Theme;
use crate::text::Texts;

/// The words of each comparison, in the order of [`Compare::ALL`].
pub(crate) fn compare_key(compare: Compare) -> &'static str {
    match compare {
        Compare::Equals => "bulk.rule_equals",
        Compare::NotEquals => "bulk.rule_not_equals",
        Compare::Contains => "bulk.rule_contains",
        Compare::NotContains => "bulk.rule_not_contains",
        Compare::StartsWith => "bulk.rule_starts_with",
        Compare::EndsWith => "bulk.rule_ends_with",
        Compare::Empty => "bulk.rule_empty",
        Compare::NotEmpty => "bulk.rule_not_empty",
        Compare::Greater => "bulk.rule_greater",
        Compare::GreaterOrEqual => "bulk.rule_greater_or_equal",
        Compare::Less => "bulk.rule_less",
        Compare::LessOrEqual => "bulk.rule_less_or_equal",
        Compare::Between => "bulk.rule_between",
    }
}

/// The rule being written: the one of the element, copied while a value
/// is being typed so a word is one change, not one per letter.
#[derive(Default)]
pub(crate) struct Draft {
    of: Option<(PageId, NodeId)>,
    rule: Option<ShowWhen>,
    typing: bool,
}

/// A new condition on the first column.
fn first_condition(set: &DataSet) -> Condition {
    Condition {
        column: set
            .columns
            .first()
            .map(|c| c.key.clone())
            .unwrap_or_default(),
        compare: Compare::Equals,
        value: String::new(),
        upto: String::new(),
    }
}

/// The card «Mostrar cuando…» for the only selected element.
#[allow(clippy::too_many_lines)]
pub(crate) fn rule_card(
    draft: &mut Draft,
    ui: &mut Ui,
    (theme, texts): (&Theme, &Texts),
    (doc, set): (&Document, &DataSet),
    (page, node): (PageId, NodeId),
    row: usize,
    asks: &mut Asks,
) {
    let Some(element) = doc.page(page).and_then(|p| p.node(node)) else {
        return;
    };
    if draft.of != Some((page, node)) || !draft.typing {
        draft.of = Some((page, node));
        draft.rule.clone_from(&element.base.show_when);
    }
    let before = draft.rule.clone();
    let mut commit = false;
    let mut typing = false;
    card(ui, theme, |ui| {
        ui.label(RichText::new(plain(texts, "bulk.rule_title")).font(theme.font("ui-label")));
        hint(ui, theme, &plain(texts, "bulk.rule_hint"));
        ui.add_space(6.0);
        let Some(rule) = draft.rule.as_mut() else {
            if ui
                .add(small(theme, plain(texts, "bulk.rule_add")))
                .clicked()
            {
                draft.rule = Some(ShowWhen {
                    all: true,
                    conditions: vec![first_condition(set)],
                    otherwise: None,
                });
                commit = true;
            }
            return;
        };
        let width = ui.available_width();
        if rule.conditions.len() > 1 {
            ui.horizontal(|ui| {
                ui.label(RichText::new(plain(texts, "bulk.rule_join")).font(theme.font("body-sm")));
                let join = if rule.all {
                    "bulk.rule_all"
                } else {
                    "bulk.rule_any"
                };
                egui::ComboBox::from_id_salt(("bulk.rule.join", node))
                    .selected_text(plain(texts, join))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut rule.all, true, plain(texts, "bulk.rule_all"));
                        ui.selectable_value(&mut rule.all, false, plain(texts, "bulk.rule_any"));
                    });
            });
        }
        let mut remove = None;
        for (i, condition) in rule.conditions.iter_mut().enumerate() {
            egui::Frame::NONE
                .fill(theme.c("surface"))
                .corner_radius(theme.radius_md())
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.set_width(width - 12.0);
                    ui.horizontal(|ui| {
                        let name = set
                            .column_by_key(&condition.column)
                            .map_or_else(|| condition.column.clone(), |c| c.name.clone());
                        egui::ComboBox::from_id_salt(("bulk.rule.column", node, i))
                            .width((width - 60.0) * 0.45)
                            .selected_text(name)
                            .show_ui(ui, |ui| {
                                for column in &set.columns {
                                    ui.selectable_value(
                                        &mut condition.column,
                                        column.key.clone(),
                                        &column.name,
                                    );
                                }
                            });
                        egui::ComboBox::from_id_salt(("bulk.rule.compare", node, i))
                            .width((width - 60.0) * 0.55)
                            .selected_text(plain(texts, compare_key(condition.compare)))
                            .show_ui(ui, |ui| {
                                for compare in Compare::ALL {
                                    ui.selectable_value(
                                        &mut condition.compare,
                                        compare,
                                        plain(texts, compare_key(compare)),
                                    );
                                }
                            });
                        if ui
                            .small_button("✕")
                            .on_hover_text(plain(texts, "bulk.rule_remove_condition"))
                            .clicked()
                        {
                            remove = Some(i);
                        }
                    });
                    let values = condition.compare.values();
                    if values > 0 {
                        ui.horizontal(|ui| {
                            let each = if values == 2 {
                                (width - 30.0) / 2.0
                            } else {
                                width - 24.0
                            };
                            let hint_key = if values == 2 {
                                "bulk.rule_from"
                            } else {
                                "bulk.rule_value"
                            };
                            let field = ui.add(
                                egui::TextEdit::singleline(&mut condition.value)
                                    .hint_text(plain(texts, hint_key))
                                    .char_limit(ShowWhen::MAX_VALUE)
                                    .desired_width(each),
                            );
                            typing |= field.has_focus();
                            commit |= field.lost_focus();
                            if values == 2 {
                                let field = ui.add(
                                    egui::TextEdit::singleline(&mut condition.upto)
                                        .hint_text(plain(texts, "bulk.rule_upto"))
                                        .char_limit(ShowWhen::MAX_VALUE)
                                        .desired_width(each),
                                );
                                typing |= field.has_focus();
                                commit |= field.lost_focus();
                            }
                        });
                    }
                });
            ui.add_space(4.0);
        }
        if let Some(i) = remove {
            rule.conditions.remove(i);
        }
        let room = rule.conditions.len() < ShowWhen::MAX_CONDITIONS;
        if ui
            .add_enabled(room, small(theme, plain(texts, "bulk.rule_add_condition")))
            .clicked()
        {
            rule.conditions.push(first_condition(set));
        }
        // «Si no se cumple»: hide it, or show another element of the page.
        ui.add_space(6.0);
        ui.label(RichText::new(plain(texts, "bulk.rule_otherwise")).font(theme.font("body-sm")));
        let others: Vec<(NodeId, String)> = doc
            .page(page)
            .map(|p| {
                p.nodes
                    .iter()
                    .filter(|(id, _)| **id != node)
                    .map(|(id, n)| (*id, crate::bulk_run::element_name(n)))
                    .collect()
            })
            .unwrap_or_default();
        let label_of = |other: Option<NodeId>| match other
            .and_then(|o| others.iter().find(|(id, _)| *id == o))
        {
            Some((_, name)) => texts.t(&gafira_doc::msg!(
                "bulk.rule_show_other",
                element = Text(name.clone())
            )),
            None => plain(texts, "bulk.rule_hide"),
        };
        egui::ComboBox::from_id_salt(("bulk.rule.otherwise", node))
            .width(width - 12.0)
            .selected_text(label_of(rule.otherwise))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut rule.otherwise, None, plain(texts, "bulk.rule_hide"));
                for (id, _) in &others {
                    ui.selectable_value(&mut rule.otherwise, Some(*id), label_of(Some(*id)));
                }
            });
        // What it gives for the row in view and for the whole table.
        ui.add_space(6.0);
        let mark = gafira_bulk::decimal_mark(set);
        let shown = gafira_bulk::shows(rule, set, row, mark);
        let key = if shown.holds {
            "bulk.rule_row_shown"
        } else {
            "bulk.rule_row_hidden"
        };
        ui.label(
            RichText::new(texts.t(&gafira_doc::msg!(
                "bulk.rule_row",
                row = Count(row as u64 + 1)
            )))
            .font(theme.font("caption"))
            .color(theme.c("text.secondary")),
        );
        ui.label(
            RichText::new(plain(texts, key))
                .font(theme.font("body-sm"))
                .color(theme.c(if shown.holds {
                    "success.fg"
                } else {
                    "text.secondary"
                })),
        );
        let total = set.rows.len();
        let count = (0..total)
            .filter(|r| gafira_bulk::shows(rule, set, *r, mark).holds)
            .count();
        ui.label(
            RichText::new(texts.t(&gafira_doc::msg!(
                "bulk.rule_counts",
                total = Count(total as u64),
                shown = Count(count as u64)
            )))
            .font(theme.font("caption"))
            .color(theme.c("text.secondary")),
        );
        ui.add_space(4.0);
        if ui
            .add(small(theme, plain(texts, "bulk.rule_remove")))
            .clicked()
        {
            draft.rule = None;
            commit = true;
        }
    });
    draft.typing = typing;
    // A pick in a list, a new or removed condition: one change at once; a
    // value: when its field is left.
    let picked = !typing && draft.rule != before;
    if (commit || picked) && draft.rule != element.base.show_when {
        asks.show_when = Some((page, node, draft.rule.clone()));
    }
}
