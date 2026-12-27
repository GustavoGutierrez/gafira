//! The charts of one figure in the editor (spec 177): their sample data,
//! the fields of «Datos» and what they inherit from the page.

use egui::{Id, RichText, Ui};
use gafira_bulk::Decimal;
use gafira_doc::{
    ChartKind, ChartNode, ColorRole, DataLink, Indicator, IndicatorWords, LinkedMeasure, Page,
    Symbol, TextRole,
};

use crate::charts::{Asks, plain};
use crate::icons::Icon;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// The figure a new chart of `kind` comes with: a sample, said as such.
pub(crate) fn sample(kind: ChartKind, texts: &Texts) -> Indicator {
    let t = |key: &'static str| plain(texts, key);
    let mut figure = Indicator {
        value: Some(72.0),
        label: t("infographic.sample_goal"),
        comma: texts.locale.marks().1 == ',',
        words: IndicatorWords {
            no_data: t("infographic.no_data"),
            no_base: t("infographic.no_base"),
            before: t("infographic.before"),
            after: t("infographic.after"),
        },
        ..Indicator::default()
    };
    match kind {
        ChartKind::ResultCard => {
            (figure.value, figure.reference) = (Some(1250.0), Some(1000.0));
            figure.label = t("infographic.sample_sales");
        }
        ChartKind::Comparison => {
            (figure.value, figure.reference) = (Some(90.0), Some(72.0));
            figure.label = t("infographic.sample_sales");
        }
        ChartKind::Pictogram => {
            (figure.value, figure.max) = (Some(7.0), 10.0);
            figure.label = t("infographic.sample_people");
        }
        _ => figure.goal = Some(80.0),
    }
    figure
}

/// Gives a new chart the colours and the letters of the theme of `page`.
pub(crate) fn follow(c: &mut ChartNode, page: &Page) {
    let Some(theme) = &page.theme else { return };
    let accents = [ColorRole::Accent1, ColorRole::Accent2];
    for (i, role) in accents.iter().enumerate() {
        if let Some(color) = theme.colors.get(role)
            && let Some(own) = c.colors.get_mut(i)
        {
            *own = *color;
        }
    }
    if let Some(ink) = theme.colors.get(&ColorRole::TextPrimary) {
        c.text.color = *ink;
    }
    if let Some(font) = theme.fonts.get(&TextRole::Body) {
        c.text.font.clone_from(font);
    }
}

/// `c` as its kind looks at first; its data and its words stay.
pub(crate) fn reset(c: &mut ChartNode) {
    let size = c.text.size;
    let mut fresh = crate::chart_templates::dressed(c.kind);
    fresh.text.size = size;
    fresh.columns = c.columns;
    fresh.cells = std::mem::take(&mut c.cells);
    fresh.labels = c.labels;
    fresh.values = std::mem::take(&mut c.values);
    fresh.combine = c.combine;
    fresh.title = std::mem::take(&mut c.title);
    fresh.shades = c.shades.take();
    fresh.indicator = c.indicator.take();
    fresh.link = c.link.take();
    *c = fresh;
}

/// The number `words` say with the marks of `figure`; `Err` when they say
/// none.
fn read(words: &str, comma: bool) -> Result<Option<f64>, ()> {
    let words = words.trim();
    if words.is_empty() {
        return Ok(None);
    }
    let mark = if comma {
        Decimal::Comma
    } else {
        Decimal::Point
    };
    gafira_bulk::number(words, mark)
        .filter(|v| v.abs() <= Indicator::MAX_VALUE)
        .map(Some)
        .ok_or(())
}

/// `v` in full, as it is typed.
fn typed(v: Option<f64>, comma: bool) -> String {
    let words = v.map_or_else(String::new, |v| v.to_string());
    if comma {
        words.replace('.', ",")
    } else {
        words
    }
}

/// A field of a number that may be empty; the number when it changed. What
/// is being written stays as it is until the field is left.
pub(crate) fn number(
    ui: &mut Ui,
    (theme, texts): (&Theme, &Texts),
    (key, needed, locked): (&'static str, bool, bool),
    value: Option<f64>,
    comma: bool,
) -> Option<Option<f64>> {
    let id = ui.id().with(("figure", key));
    let name = plain(texts, key);
    let label = ui.label(RichText::new(&name).font(theme.font("body-sm")));
    let mut words = ui
        .data(|d| d.get_temp::<String>(id))
        .unwrap_or_else(|| typed(value, comma));
    let hint = plain(texts, "infographic.empty_hint");
    let field = widgets::field(&mut words, if needed { String::new() } else { hint }).id(id);
    let response = ui.add_enabled(!locked, field).labelled_by(label.id);
    let found = read(&words, comma);
    let wrong = found.is_err() || (needed && found == Ok(None));
    if response.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, words));
    } else {
        ui.data_mut(|d| d.remove_temp::<String>(id));
    }
    if wrong && response.has_focus() {
        widgets::note(
            ui,
            Icon::Warning,
            RichText::new(plain(texts, "infographic.not_number")).font(theme.font("body-sm")),
            theme.c("text"),
        );
    }
    ui.add_space(6.0);
    match found {
        Ok(next) if response.changed() && !wrong && next != value => Some(next),
        _ => None,
    }
}

pub(crate) fn words(ui: &mut Ui, theme: &Theme, name: String, value: &str) -> Option<String> {
    let label = ui.label(RichText::new(name).font(theme.font("body-sm")));
    let mut next = value.to_owned();
    // Four bytes a letter at most.
    let field = widgets::field(&mut next, String::new()).char_limit(Indicator::MAX_WORDS / 4);
    let changed = ui.add(field).labelled_by(label.id).changed();
    ui.add_space(6.0);
    changed.then_some(next)
}

fn symbol_key(symbol: Symbol) -> &'static str {
    match symbol {
        Symbol::Person => "infographic.symbol_person",
        Symbol::Circle => "infographic.symbol_circle",
        Symbol::Square => "infographic.symbol_square",
        Symbol::Star => "infographic.symbol_star",
        Symbol::Heart => "infographic.symbol_heart",
        Symbol::Drop => "infographic.symbol_drop",
        Symbol::House => "infographic.symbol_house",
    }
}

/// «Datos» of a chart of one figure.
pub(crate) fn fields(ui: &mut Ui, theme: &Theme, texts: &Texts, c: &ChartNode, asks: &mut Asks) {
    let Some(figure) = c.figure() else { return };
    let kind = c.kind;
    let with = (theme, texts);
    let comma = figure.comma;
    let mut set = |change: &dyn Fn(&mut Indicator)| {
        asks.edit(c, |c| {
            if let Some(figure) = &mut c.indicator {
                change(figure);
            }
        });
    };
    // What comes from a table is changed in the table (spec 177 I2).
    let link = match c.link.as_deref() {
        Some(DataLink::Figure(link)) => Some(link),
        _ => None,
    };
    let scale = link.is_some_and(|l| l.measure != LinkedMeasure::Total(None));
    let goal = link.is_some_and(|l| l.goal.is_some());
    let reference = link.is_some_and(|l| l.reference.is_some());
    let compared = matches!(kind, ChartKind::ResultCard | ChartKind::Comparison);
    let value_key = if kind == ChartKind::Comparison {
        "infographic.after"
    } else {
        "infographic.value"
    };
    if compared && kind == ChartKind::Comparison {
        let key = ("infographic.before", false, reference);
        if let Some(v) = number(ui, with, key, figure.reference, comma) {
            set(&|i| i.reference = v);
        }
    }
    if let Some(v) = number(
        ui,
        with,
        (value_key, false, link.is_some()),
        figure.value,
        comma,
    ) {
        set(&|i| i.value = v);
    }
    if kind == ChartKind::ResultCard {
        let key = ("infographic.reference", false, reference);
        if let Some(v) = number(ui, with, key, figure.reference, comma) {
            set(&|i| i.reference = v);
        }
    }
    if !compared {
        if kind != ChartKind::Pictogram
            && let Some(Some(v)) = number(
                ui,
                with,
                ("infographic.min", true, scale),
                Some(figure.min),
                comma,
            )
        {
            set(&|i| i.min = v);
        }
        let key = if kind == ChartKind::Pictogram {
            "infographic.total"
        } else {
            "infographic.max"
        };
        if let Some(Some(v)) = number(ui, with, (key, true, scale), Some(figure.max), comma) {
            set(&|i| i.max = v);
        }
        if kind != ChartKind::Pictogram
            && let Some(v) = number(
                ui,
                with,
                ("infographic.goal", false, goal),
                figure.goal,
                comma,
            )
        {
            set(&|i| i.goal = v);
        }
        if figure.max <= figure.min {
            warn(ui, with, "infographic.bad_scale");
        } else if figure.is_past() {
            warn(ui, with, "infographic.past");
        }
    }
    if let Some(text) = words(ui, theme, plain(texts, "infographic.label"), &figure.label) {
        set(&|i| i.label.clone_from(&text));
    }
    if kind == ChartKind::Pictogram {
        ui.label(RichText::new(plain(texts, "infographic.symbol")).font(theme.font("body-sm")));
        egui::ComboBox::from_id_salt("figure.symbol")
            .selected_text(plain(texts, symbol_key(figure.symbol)))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for symbol in Symbol::ALL {
                    let on = symbol == figure.symbol;
                    if ui
                        .selectable_label(on, plain(texts, symbol_key(symbol)))
                        .clicked()
                    {
                        set(&|i| i.symbol = symbol);
                    }
                }
            });
        ui.add_space(6.0);
        let mut count = f64::from(figure.symbols);
        let range = (1.0, f64::from(Indicator::MAX_SYMBOLS));
        if crate::slider::Slider::new(plain(texts, "infographic.symbols"), &mut count, range)
            .step(1.0, 0)
            .show(ui, theme)
        {
            // Within 1..=100: the cast is exact.
            let count = count.round().clamp(range.0, range.1) as u8;
            set(&|i| i.symbols = count);
        }
        ui.add_space(6.0);
    }
    widgets::section_heading(ui, theme, plain(texts, "infographic.format"));
    ui.columns(2, |sides| {
        if let Some(text) = words(
            &mut sides[0],
            theme,
            plain(texts, "infographic.prefix"),
            &figure.prefix,
        ) {
            set(&|i| i.prefix.clone_from(&text));
        }
        if let Some(text) = words(
            &mut sides[1],
            theme,
            plain(texts, "infographic.suffix"),
            &figure.suffix,
        ) {
            set(&|i| i.suffix.clone_from(&text));
        }
    });
    let places = |n: Option<u8>| {
        n.map_or_else(
            || plain(texts, "infographic.decimals_auto"),
            |n| n.to_string(),
        )
    };
    ui.label(RichText::new(plain(texts, "infographic.decimals")).font(theme.font("body-sm")));
    egui::ComboBox::from_id_salt("figure.decimals")
        .selected_text(places(figure.decimals))
        .show_ui(ui, |ui| {
            for n in std::iter::once(None).chain((0..=Indicator::MAX_DECIMALS).map(Some)) {
                let on = figure.decimals == n;
                if ui.selectable_label(on, places(n)).clicked() {
                    set(&|i| i.decimals = n);
                }
            }
        });
    ui.add_space(10.0);
    // The same in words: what who does not see the drawing gets.
    if let Some(spoken) = gafira_chart::spoken(c) {
        let id = Id::new("figure.spoken");
        ui.push_id(id, |ui| {
            let text = RichText::new(spoken)
                .font(theme.font("body-sm"))
                .color(theme.c("text.secondary"));
            ui.add(egui::Label::new(text).wrap());
        });
    }
}

fn warn(ui: &mut Ui, (theme, texts): (&Theme, &Texts), key: &'static str) {
    let text = RichText::new(plain(texts, key)).font(theme.font("body-sm"));
    widgets::note(ui, Icon::Warning, text, theme.c("text"));
    ui.add_space(6.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart_templates::{Group, TEMPLATES};
    use gafira_ports::i18n::Locale;

    // S177-08: restoring the looks keeps what the chart says.
    #[test]
    fn s177_08_the_looks_go_and_the_data_stay() {
        let texts = Texts::new(Locale::Es);
        for template in TEMPLATES.iter().filter(|t| t.group == Group::Figures) {
            let mut c = template.chart(&texts);
            let before = c.clone();
            c.colors = vec![crate::colors::hex(0)];
            (c.names, c.round, c.gap) = (false, 0.9, 0.8);
            reset(&mut c);
            assert!(c.is_valid());
            assert_eq!((&c.indicator, &c.cells), (&before.indicator, &before.cells));
            assert_eq!(c.colors, before.colors);
            assert!(c.names);
        }
    }

    // S177-08: what a person writes in a field.
    #[test]
    fn s177_08_a_number_or_nothing() {
        assert_eq!(read("", true), Ok(None));
        assert_eq!(read(" 7,5 ", true), Ok(Some(7.5)));
        assert_eq!(read("1.234", true), Ok(Some(1234.0)));
        assert_eq!(read("1.234", false), Ok(Some(1.234)));
        assert!(read("siete", true).is_err());
        assert_eq!(typed(Some(7.5), true), "7,5");
        assert_eq!(read(&typed(Some(-0.125), true), true), Ok(Some(-0.125)));
    }
}
