//! What a map and a heat map have of their own (S177-16): the ranges and
//! their colours, the source, the names that match no department and where
//! the names of the departments go.

use std::collections::BTreeMap;

use egui::{RichText, Ui};
use gafira_chart::{Map, chart_map, joined, likely, shaded};
use gafira_color::Color;
use gafira_doc::msg::{Message, MessageKey, MsgArg};
use gafira_doc::{ChartKind, ChartNode, Shades};

use crate::canvas;
use crate::chart_templates;
use crate::charts::{Asks, plain};
use crate::figures;
use crate::icons::Icon;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// The colours of `c` when it has none yet, with the words of its legend.
pub(crate) fn ready(c: &mut ChartNode, texts: &Texts) {
    if shaded(c.kind) && c.shades.is_none() {
        c.shades = Some(Box::new(Shades {
            none_words: plain(texts, "shades.none_words"),
            lang: texts.locale.tag().to_owned(),
            ..Shades::default()
        }));
    }
}

fn set(c: &mut ChartNode, change: impl FnOnce(&mut Shades)) {
    change(c.shades.get_or_insert_with(Box::default));
}

/// The names of `c` that match no department, and the ones written twice,
/// said in words: nothing is left out in silence.
pub(crate) fn unmatched(ui: &mut Ui, theme: &Theme, texts: &Texts, c: &ChartNode) {
    if c.kind != ChartKind::Map {
        return;
    }
    let Some(map) = chart_map(c) else {
        return;
    };
    let found = joined(c);
    let name = |code: &&str| title((map, lang(c)), code);
    let twice: Vec<String> = found.twice.iter().map(name).collect();
    for (key, names) in [("shades.unknown", &found.unknown), ("shades.twice", &twice)] {
        if names.is_empty() {
            continue;
        }
        let mut shown: Vec<&str> = names.iter().take(6).map(String::as_str).collect();
        if names.len() > 6 {
            shown.push("…");
        }
        let text = texts.t(&Message {
            key: MessageKey(key),
            args: vec![
                ("count", MsgArg::Text(names.len().to_string())),
                ("names", MsgArg::Text(shown.join(", "))),
            ],
        });
        let text = RichText::new(text).font(theme.font("body-sm"));
        widgets::note(ui, Icon::Warning, text, theme.c("text"));
        ui.add_space(6.0);
    }
}

/// The language the regions of `c` are named in.
fn lang(c: &ChartNode) -> &str {
    c.shades.as_ref().map_or("", |s| &s.lang)
}

/// «05 Antioquia».
fn title((map, lang): (&Map, &str), code: &str) -> String {
    let found = map.regions.iter().find(|r| r.code == code);
    found.map_or_else(
        || code.to_owned(),
        |r| format!("{} {}", r.code, r.named(lang)),
    )
}

/// Puts the map called `id` on `c`. The sample data go with the map; the ones
/// of a person stay, and what is not on it is told.
fn change_map(c: &mut ChartNode, id: &str, texts: &Texts) {
    let was = chart_map(c).map_or("", |m| m.id);
    let mut before = c.clone();
    let filled = gafira_chart::from_grid(&mut before, &chart_templates::map_sample(was, texts));
    let is_sample = filled && before.cells == c.cells && c.link.is_none();
    set(c, |s| {
        s.map = chart_templates::map_name(id);
        texts.locale.tag().clone_into(&mut s.lang);
        s.same.clear();
        s.moved.clear();
    });
    if is_sample {
        gafira_chart::from_grid(c, &chart_templates::map_sample(id, texts));
    }
}

/// «Mapa»: which one it is.
pub(crate) fn which(ui: &mut Ui, theme: &Theme, texts: &Texts, c: &ChartNode, asks: &mut Asks) {
    if c.kind != ChartKind::Map {
        return;
    }
    let now = c.shades.as_ref().map_or("", |s| &s.map);
    let now = if now.is_empty() {
        gafira_chart::COLOMBIA
    } else {
        now
    };
    let name = RichText::new(plain(texts, "shades.map")).font(theme.font("body-sm"));
    let label = ui.label(name);
    egui::ComboBox::from_id_salt("shades.map")
        .selected_text(plain(texts, chart_templates::map_key(now)))
        .width(ui.available_width())
        .height(420.0)
        .show_ui(ui, |ui| {
            for id in gafira_chart::MAPS {
                let name = plain(texts, chart_templates::map_key(id));
                if ui.selectable_label(*id == now, name).clicked() && *id != now {
                    asks.edit(c, |c| change_map(c, id, texts));
                }
            }
        })
        .response
        .labelled_by(label.id);
    ui.add_space(4.0);
    chart_templates::borders(ui, theme, texts);
    ui.add_space(8.0);
}

/// A region to choose, or none.
fn pick(
    ui: &mut Ui,
    salt: impl std::hash::Hash,
    of: (&Map, &str),
    now: &str,
    none: &str,
) -> Option<String> {
    let mut picked = None;
    let shown = if now.is_empty() {
        none.to_owned()
    } else {
        title(of, now)
    };
    egui::ComboBox::from_id_salt(salt)
        .selected_text(shown)
        .width(150.0)
        .show_ui(ui, |ui| {
            if ui.selectable_label(now.is_empty(), none).clicked() {
                picked = Some(String::new());
            }
            for region in &of.0.regions {
                let on = region.code == now;
                if ui.selectable_label(on, title(of, region.code)).clicked() {
                    picked = Some(region.code.to_owned());
                }
            }
        });
    picked
}

/// The names without a department, each with one to choose.
pub(crate) fn matches(ui: &mut Ui, theme: &Theme, texts: &Texts, c: &ChartNode, asks: &mut Asks) {
    if c.kind != ChartKind::Map {
        return;
    }
    let Some(map) = chart_map(c) else {
        return;
    };
    let of = (map, lang(c));
    unmatched(ui, theme, texts, c);
    let same = c.shades.as_ref().map(|s| s.same.clone());
    let same: BTreeMap<String, String> = same.unwrap_or_default();
    let unknown = joined(c).unknown;
    if unknown.is_empty() && same.is_empty() {
        return;
    }
    let none = plain(texts, "shades.no_region");
    egui::Grid::new("shades.same")
        .num_columns(2)
        .show(ui, |ui| {
            let new = unknown.iter().map(|name| (name, ""));
            let all = same.iter().map(|(name, code)| (name, code.as_str()));
            for (name, code) in new.chain(all).take(Shades::MAX_NAMES / 4) {
                let shown = if name.is_empty() { "—" } else { name };
                ui.add_sized([80.0, 24.0], egui::Label::new(shown).truncate());
                ui.vertical(|ui| {
                    let mut picked = pick(ui, ("shades.same", name), of, code, &none);
                    if code.is_empty()
                        && let Some(region) = likely(map, name)
                    {
                        let text = texts.t(&Message {
                            key: MessageKey("shades.is_it"),
                            args: vec![("name", MsgArg::Text(title(of, region.code)))],
                        });
                        if widgets::quiet(ui, theme, text).clicked() {
                            picked = Some(region.code.to_owned());
                        }
                    }
                    if let Some(picked) = picked {
                        asks.edit(c, |c| {
                            set(c, |s| {
                                if picked.is_empty() {
                                    s.same.remove(name);
                                } else {
                                    s.same.insert(name.clone(), picked);
                                }
                            });
                        });
                    }
                });
                ui.end_row();
            }
        });
    ui.add_space(8.0);
}

/// The limits `words` write, parted by semicolons or spaces, from the lowest.
fn read_limits(words: &str) -> Option<Vec<f64>> {
    let parts = words.split([';', ' ']).filter(|p| !p.is_empty());
    let limits: Option<Vec<f64>> = parts
        .map(|p| p.trim_end_matches('%').replace(',', ".").parse().ok())
        .collect();
    let shades = Shades {
        limits: limits?,
        ..Shades::default()
    };
    shades.is_valid().then_some(shades.limits)
}

/// «Colores del mapa»: ranges, colours, legend and source.
pub(crate) fn controls(ui: &mut Ui, theme: &Theme, texts: &Texts, c: &ChartNode, asks: &mut Asks) {
    if !shaded(c.kind) {
        return;
    }
    let shades = c.shades.as_deref().cloned().unwrap_or_default();
    let t = |key| plain(texts, key);
    widgets::section_heading(ui, theme, t("shades.title"));
    if shades.limits.is_empty() {
        ui.horizontal(|ui| {
            let label = ui.label(t("shades.steps"));
            let mut steps = shades.steps;
            let field = egui::DragValue::new(&mut steps).range(2..=Shades::MAX_STEPS);
            if ui.add(field).labelled_by(label.id).changed() {
                asks.edit(c, |c| set(c, |s| s.steps = steps));
            }
        });
    }
    limits(ui, theme, texts, (c, &shades), asks);
    let mut color = |ui: &mut Ui, key, now: Option<Color>, put: fn(&mut Shades, Option<Color>)| {
        ui.horizontal(|ui| {
            let mut rgba = canvas::picker_rgba(now);
            if crate::eyedropper::color_edit(ui, &mut rgba).changed() {
                let picked = canvas::picked_color(now, rgba);
                asks.edit(c, |c| set(c, |s| put(s, Some(picked))));
            }
            ui.label(t(key));
            if now.is_some() && widgets::quiet(ui, theme, t("shades.automatic")).clicked() {
                asks.edit(c, |c| set(c, |s| put(s, None)));
            }
        });
    };
    color(ui, "shades.low", shades.low, |s, v| s.low = v);
    color(ui, "shades.none", shades.none, |s, v| s.none = v);
    ui.add_space(6.0);
    if let Some(words) = figures::words(ui, theme, t("shades.none_name"), &shades.none_words) {
        asks.edit(c, |c| set(c, |s| s.none_words = words));
    }
    if let Some(words) = figures::words(ui, theme, t("shades.source"), &shades.source) {
        asks.edit(c, |c| set(c, |s| s.source = words));
    }
    if c.kind == ChartKind::Map {
        places(ui, theme, texts, (c, &shades), asks);
    }
}

fn limits(
    ui: &mut Ui,
    theme: &Theme,
    texts: &Texts,
    (c, shades): (&ChartNode, &Shades),
    asks: &mut Asks,
) {
    let id = ui.id().with("shades.limits");
    let name = RichText::new(plain(texts, "shades.limits")).font(theme.font("body-sm"));
    let label = ui.label(name);
    let comma = texts.locale.marks().1 == ',';
    let written = || {
        let all = shades.limits.iter().map(|v| {
            let v = v.to_string();
            if comma { v.replace('.', ",") } else { v }
        });
        all.collect::<Vec<_>>().join("; ")
    };
    let held = ui.data(|d| d.get_temp::<String>(id));
    let mut words = held.unwrap_or_else(written);
    let hint = plain(texts, "shades.limits_hint");
    let response = ui.add(widgets::field(&mut words, hint).id(id));
    let response = response.labelled_by(label.id);
    let found = read_limits(&words);
    if response.has_focus() {
        if found.is_none() {
            let text = plain(texts, "shades.limits_wrong");
            let text = RichText::new(text).font(theme.font("body-sm"));
            widgets::note(ui, Icon::Warning, text, theme.c("text"));
        }
        ui.data_mut(|d| d.insert_temp(id, words));
    } else {
        ui.data_mut(|d| d.remove_temp::<String>(id));
        if let Some(found) = found.filter(|f| *f != shades.limits) {
            asks.edit(c, |c| set(c, |s| s.limits = found));
        }
    }
    ui.add_space(6.0);
}

/// Where the name of a department goes.
fn places(
    ui: &mut Ui,
    theme: &Theme,
    texts: &Texts,
    (c, shades): (&ChartNode, &Shades),
    asks: &mut Asks,
) {
    let Some(map) = chart_map(c) else {
        return;
    };
    let of = (map, lang(c));
    let id = ui.id().with("shades.moved");
    let now = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
    let name = RichText::new(plain(texts, "shades.move")).font(theme.font("body-sm"));
    ui.label(name);
    if let Some(picked) = pick(ui, "shades.moved", of, &now, &plain(texts, "shades.pick")) {
        ui.data_mut(|d| d.insert_temp(id, picked));
    }
    if now.is_empty() {
        return;
    }
    let was = shades.moved.get(&now).copied().unwrap_or_default();
    let mut by = was;
    ui.horizontal(|ui| {
        for (key, v) in ["shades.across", "shades.down"].into_iter().zip(&mut by) {
            let label = ui.label(plain(texts, key));
            let mut share = *v * 100.0;
            let field = egui::DragValue::new(&mut share)
                .range(-100.0..=100.0)
                .speed(0.2)
                .max_decimals(1)
                .suffix(" %");
            if ui.add(field).labelled_by(label.id).changed() {
                *v = share / 100.0;
            }
        }
        let back = widgets::quiet(ui, theme, plain(texts, "shades.back"));
        if shades.moved.contains_key(&now) && back.clicked() {
            by = [0.0, 0.0];
        }
    });
    if by != was {
        asks.edit(c, |c| {
            set(c, |s| {
                if by == [0.0, 0.0] {
                    s.moved.remove(&now);
                } else {
                    s.moved.insert(now, by);
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // S177-18: the sample goes with the map; what a person wrote does not.
    #[test]
    fn s177_18_another_map_keeps_what_was_written() {
        let texts = Texts::new(gafira_ports::i18n::Locale::Es);
        let template = chart_templates::TEMPLATES
            .into_iter()
            .find(|t| t.key == "maps.co")
            .expect("the map of Colombia");
        let mut c = template.chart(&texts);
        change_map(&mut c, "mx", &texts);
        assert!(c.is_valid() && joined(&c).unknown.is_empty());
        assert!(c.cells.iter().any(|w| w == "Jalisco"));
        let at = c.cells.iter().position(|w| w == "Jalisco").expect("one");
        c.cells[at + 1] = "5000".into();
        let mine = c.cells.clone();
        change_map(&mut c, "", &texts);
        assert_eq!(c.cells, mine);
        assert!(!joined(&c).unknown.is_empty());
    }

    #[test]
    fn s177_16_the_limits_are_read_as_people_write_them() {
        assert_eq!(read_limits("5; 7,5; 10 %"), None, "a lone mark");
        assert_eq!(read_limits("5; 7,5; 10%"), Some(vec![5.0, 7.5, 10.0]));
        assert_eq!(read_limits(""), Some(vec![]));
        assert_eq!(read_limits("10; 5"), None);
    }
}
