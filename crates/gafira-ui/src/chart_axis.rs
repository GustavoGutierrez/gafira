//! What someone should know of the data of a chart, with a way out, and what
//! its axis says (S177-13).

use egui::{RichText, Ui};
use gafira_chart::Notice;
use gafira_doc::msg::{Message, MessageKey, MsgArg};
use gafira_doc::{ChartKind as K, ChartNode, ChartScale, LabelFit};

use crate::charts::{Asks, plain};
use crate::figures;
use crate::icons::Icon;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// Whether a kind has names along a side, that may not fit.
fn has_names(kind: K) -> bool {
    matches!(
        kind,
        K::Columns
            | K::GroupedColumns
            | K::StackedColumns
            | K::Rows
            | K::GroupedRows
            | K::StackedRows
            | K::Line
            | K::Area
            | K::StackedArea
            | K::PercentArea
    )
}

/// Whether its values are on an axis a mark can cross.
fn takes_mark(kind: K) -> bool {
    has_names(kind) && !matches!(kind, K::StackedArea | K::PercentArea)
}

/// Whether its names lie under the plot, where they can lean.
fn leans(kind: K) -> bool {
    has_names(kind) && !matches!(kind, K::Rows | K::GroupedRows | K::StackedRows)
}

fn stacks(kind: K) -> bool {
    matches!(kind, K::StackedColumns | K::StackedRows)
}

/// `c` with its scale changed; one that says nothing is not kept.
pub(crate) fn set_scale(c: &mut ChartNode, change: impl FnOnce(&mut ChartScale)) {
    let mut scale = c.scale.take().map_or_else(ChartScale::default, |s| *s);
    change(&mut scale);
    c.scale = (scale != ChartScale::default()).then(|| Box::new(scale));
}

fn counted(texts: &Texts, key: &'static str, count: usize) -> String {
    texts.t(&Message {
        key: MessageKey(key),
        args: vec![("count", MsgArg::Text(count.to_string()))],
    })
}

/// What is wrong and what can be done; `hidden` names do not fit.
pub(crate) fn notes(
    ui: &mut Ui,
    (theme, texts): (&Theme, &Texts),
    (c, hidden): (&ChartNode, usize),
    asks: &mut Asks,
) {
    let note = |ui: &mut Ui, text: String| {
        let text = RichText::new(text).font(theme.font("body-sm"));
        widgets::note(ui, Icon::Warning, text, theme.c("text"));
    };
    let button = |ui: &mut Ui, key| widgets::quiet(ui, theme, plain(texts, key)).clicked();
    for notice in gafira_chart::notices(c) {
        match notice {
            Notice::NotShares => {
                note(ui, plain(texts, "chart_axis.not_shares"));
                if button(ui, "chart_axis.to_bars") {
                    asks.edit(c, |c| {
                        c.kind = K::Columns;
                        (c.axis, c.names, c.by_label) = (true, true, true);
                    });
                }
            }
            Notice::Gaps(count) => {
                note(ui, counted(texts, "chart_axis.gaps", count));
                if button(ui, "chart_axis.join") {
                    asks.edit(c, |c| set_scale(c, |s| s.join = true));
                }
            }
        }
        ui.add_space(8.0);
    }
    if hidden > 0 {
        note(ui, counted(texts, "chart_axis.hidden", hidden));
        let now = c.scale.as_ref().map_or(LabelFit::Auto, |s| s.fit);
        ui.horizontal_wrapped(|ui| {
            if leans(c.kind) && now != LabelFit::Turned && button(ui, "chart_axis.turn") {
                asks.edit(c, |c| set_scale(c, |s| s.fit = LabelFit::Turned));
            }
            if has_names(c.kind) && now != LabelFit::Keyed && button(ui, "chart_axis.key") {
                asks.edit(c, |c| set_scale(c, |s| s.fit = LabelFit::Keyed));
            }
        });
        ui.add_space(8.0);
    }
}

/// The name of an option, its switch and what it sets.
type Switch = (&'static str, bool, fn(&mut ChartScale, bool));

/// «Eje»: its unit, the line of a reference and how its names fit.
pub(crate) fn controls(
    ui: &mut Ui,
    (theme, texts): (&Theme, &Texts),
    c: &ChartNode,
    asks: &mut Asks,
) {
    if !takes_mark(c.kind) && !has_names(c.kind) {
        return;
    }
    let scale = c.scale.as_deref().cloned().unwrap_or_default();
    widgets::section_heading(ui, theme, plain(texts, "chart_axis.title"));
    let t = |key| plain(texts, key);
    if let Some(unit) = figures::words(ui, theme, t("chart_axis.unit"), &scale.unit) {
        asks.edit(c, |c| set_scale(c, |s| s.unit = unit));
    }
    if takes_mark(c.kind) && !(stacks(c.kind) && scale.whole) {
        let comma = texts.locale.marks().1 == ',';
        let key = ("chart_axis.mark", false, false);
        if let Some(mark) = figures::number(ui, (theme, texts), key, scale.mark, comma) {
            asks.edit(c, |c| set_scale(c, |s| s.mark = mark));
        }
        if scale.mark.is_some()
            && let Some(name) =
                figures::words(ui, theme, t("chart_axis.mark_label"), &scale.mark_label)
        {
            asks.edit(c, |c| set_scale(c, |s| s.mark_label = name));
        }
    }
    let mut switches: Vec<Switch> = Vec::new();
    if matches!(c.kind, K::Line | K::Area) {
        switches.push(("chart_axis.join", scale.join, |s, on| s.join = on));
    }
    if matches!(
        c.kind,
        K::Line | K::Area | K::Columns | K::Rows | K::GroupedColumns | K::GroupedRows
    ) {
        switches.push(("chart_axis.last", scale.last, |s, on| s.last = on));
    }
    if stacks(c.kind) {
        switches.push(("chart_axis.whole", scale.whole, |s, on| s.whole = on));
    }
    for (key, was, set) in switches {
        let mut on = was;
        if crate::charts::switch(ui, theme, t(key), &mut on) {
            asks.edit(c, |c| set_scale(c, |s| set(s, on)));
        }
    }
    if has_names(c.kind) {
        let name = |fit: LabelFit| match fit {
            LabelFit::Auto => t("chart_axis.fit_auto"),
            LabelFit::Turned => t("chart_axis.fit_turned"),
            LabelFit::Keyed => t("chart_axis.fit_keyed"),
        };
        let label = ui.label(RichText::new(t("chart_axis.fit")).font(theme.font("body-sm")));
        egui::ComboBox::from_id_salt("chart_axis.fit")
            .selected_text(name(scale.fit))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for fit in [LabelFit::Auto, LabelFit::Turned, LabelFit::Keyed] {
                    let fits = fit != LabelFit::Turned || leans(c.kind);
                    if fits && ui.selectable_label(fit == scale.fit, name(fit)).clicked() {
                        asks.edit(c, |c| set_scale(c, |s| s.fit = fit));
                    }
                }
            })
            .response
            .labelled_by(label.id);
    }
    ui.add_space(6.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_ports::i18n::Locale;

    // S177-13: a scale that says nothing leaves the chart as it was.
    #[test]
    fn s177_13_an_empty_scale_is_not_kept() {
        let texts = Texts::new(Locale::Es);
        let template = crate::chart_templates::TEMPLATES
            .iter()
            .find(|t| t.kind == K::Line)
            .expect("a line");
        let was = template.chart(&texts);
        let mut next = was.clone();
        set_scale(&mut next, |s| s.join = true);
        assert!(next.scale.is_some());
        set_scale(&mut next, |s| s.join = false);
        assert_eq!(next, was);
    }
}
