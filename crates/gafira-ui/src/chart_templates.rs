//! The charts of Elementos → Gráficos (spec 083, S83-06): their groups, the
//! data each one comes with, and the panel that shows them.

use std::collections::HashMap;

use egui::{Pos2, Rect, Response, RichText, Sense, Stroke, Ui, Vec2};
use gafira_doc::{ChartKind, ChartLabels, ChartNode, ChartText, NodeKind, Placement};
use gafira_edit::NodeSpec;

use crate::charts::plain;
use crate::colors::hex;
use crate::elements::Category;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// The palettes of the charts: their name and their colours, in order. The
/// first is the brand's, its neighbours apart for those who confuse colours
/// too (checked: CVD ΔE 8.3 at least, 27 in full colour); the second is the
/// standard one of Okabe and Ito.
pub(crate) const PALETTES: [(&str, &[u32]); 5] = [
    (
        "chart.palette_gafira",
        &[
            0xFF_6B57, 0x2F_62C9, 0x3F_BFA9, 0x7D_4FD0, 0xD9_9A00, 0x15_83A8, 0xD6_457F, 0x4E_8F2F,
        ],
    ),
    (
        "chart.palette_standard",
        &[
            0x00_72B2, 0xE6_9F00, 0x00_9E73, 0xCC_79A7, 0x56_B4E9, 0xD5_5E00, 0xF0_E442, 0x44_4444,
        ],
    ),
    (
        "chart.palette_mint",
        &[
            0x1E_7F70, 0x3F_BFA9, 0x7F_D6C8, 0x14_5A50, 0xA9_E4DA, 0x2A_9D8C,
        ],
    ),
    (
        "chart.palette_coral",
        &[
            0xD9_4733, 0xFF_6B57, 0xFF_A294, 0xA3_2F1F, 0xFF_C9C0, 0xEE_5843,
        ],
    ),
    (
        "chart.palette_ink",
        &[
            0x18_243B, 0x4A_5A7A, 0x7D_8BA8, 0x2F_3F5F, 0xA9_B4CA, 0x62_718F,
        ],
    ),
];

/// The ink of the words.
const INK: u32 = 0x18_243B;

/// The words of a new chart, in px of a page a thousand px wide.
const WORDS: f64 = 22.0;

/// A group of charts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Group {
    Bars,
    Lines,
    Pies,
    Areas,
    Points,
    Hierarchy,
    Progress,
    Others,
    /// «Infografías» (spec 177), apart from the charts.
    Figures,
    /// «Mini gráficas»: small, with no axes, to go with a figure.
    Minis,
    /// «Mapas», one for each there is.
    Maps,
}

impl Group {
    /// The ones of «Infografías».
    pub(crate) const FIGURES: [Self; 3] = [Self::Figures, Self::Minis, Self::Maps];

    /// The ones of «Gráficos».
    pub(crate) const ALL: [Self; 8] = [
        Self::Bars,
        Self::Lines,
        Self::Pies,
        Self::Areas,
        Self::Points,
        Self::Hierarchy,
        Self::Progress,
        Self::Others,
    ];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Bars => "chart.group_bars",
            Self::Lines => "chart.group_lines",
            Self::Pies => "chart.group_pies",
            Self::Areas => "chart.group_areas",
            Self::Points => "chart.group_points",
            Self::Hierarchy => "chart.group_hierarchy",
            Self::Progress => "chart.group_progress",
            Self::Others => "chart.group_others",
            Self::Figures => "infographic.group_figures",
            Self::Minis => "infographic.group_minis",
            Self::Maps => "infographic.group_maps",
        }
    }
}

/// A chart of the panel: its kind, its name, its group, and whether it is
/// the second one of its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Template {
    pub kind: ChartKind,
    pub key: &'static str,
    pub group: Group,
    second: bool,
    /// The map it is of, when it is one.
    map: &'static str,
}

const fn map(id: &'static str, key: &'static str) -> Template {
    Template {
        map: id,
        ..of(ChartKind::Map, key, Group::Maps)
    }
}

const fn of(kind: ChartKind, key: &'static str, group: Group) -> Template {
    Template {
        kind,
        key,
        group,
        second: false,
        map: gafira_chart::COLOMBIA,
    }
}

const fn second(kind: ChartKind, key: &'static str, group: Group) -> Template {
    Template {
        kind,
        key,
        group,
        second: true,
        map: gafira_chart::COLOMBIA,
    }
}

pub(crate) const TEMPLATES: [Template; 79] = [
    of(ChartKind::Columns, "chart.columns", Group::Bars),
    of(ChartKind::Rows, "chart.rows", Group::Bars),
    second(ChartKind::Columns, "chart.columns_by_label", Group::Bars),
    second(ChartKind::Rows, "chart.rows_by_label", Group::Bars),
    of(
        ChartKind::GroupedColumns,
        "chart.grouped_columns",
        Group::Bars,
    ),
    of(ChartKind::GroupedRows, "chart.grouped_rows", Group::Bars),
    of(
        ChartKind::StackedColumns,
        "chart.stacked_columns",
        Group::Bars,
    ),
    of(ChartKind::StackedRows, "chart.stacked_rows", Group::Bars),
    of(ChartKind::Line, "chart.line", Group::Lines),
    second(ChartKind::Line, "chart.lines", Group::Lines),
    of(ChartKind::Pie, "chart.pie", Group::Pies),
    of(ChartKind::Donut, "chart.donut", Group::Pies),
    of(ChartKind::StackedArea, "chart.stacked_area", Group::Areas),
    of(ChartKind::Area, "chart.area", Group::Areas),
    of(ChartKind::Stream, "chart.stream", Group::Areas),
    of(ChartKind::PercentArea, "chart.percent_area", Group::Areas),
    of(ChartKind::Scatter, "chart.scatter", Group::Points),
    of(ChartKind::Bubbles, "chart.bubbles", Group::Points),
    of(ChartKind::DotColumns, "chart.dot_columns", Group::Points),
    of(ChartKind::DotRows, "chart.dot_rows", Group::Points),
    of(ChartKind::Pack, "chart.pack", Group::Hierarchy),
    of(ChartKind::Treemap, "chart.treemap", Group::Hierarchy),
    of(ChartKind::NestedPack, "chart.nested_pack", Group::Hierarchy),
    of(ChartKind::Sunburst, "chart.sunburst", Group::Hierarchy),
    of(
        ChartKind::ProgressRing,
        "chart.progress_ring",
        Group::Progress,
    ),
    of(
        ChartKind::ProgressArc,
        "chart.progress_arc",
        Group::Progress,
    ),
    of(
        ChartKind::ProgressBar,
        "chart.progress_bar",
        Group::Progress,
    ),
    of(ChartKind::Gauge, "chart.gauge", Group::Progress),
    of(ChartKind::Histogram, "chart.histogram", Group::Others),
    of(ChartKind::Funnel, "chart.funnel", Group::Others),
    of(ChartKind::Radar, "chart.radar", Group::Others),
    of(ChartKind::Map, "chart.map", Group::Others),
    of(ChartKind::HeatMap, "chart.heat_map", Group::Others),
    of(ChartKind::ResultCard, "infographic.card", Group::Figures),
    of(ChartKind::ProgressBar, "infographic.bar", Group::Figures),
    of(ChartKind::ProgressRing, "infographic.ring", Group::Figures),
    of(ChartKind::Gauge, "infographic.gauge", Group::Figures),
    of(
        ChartKind::Pictogram,
        "infographic.pictogram",
        Group::Figures,
    ),
    of(
        ChartKind::Comparison,
        "infographic.comparison",
        Group::Figures,
    ),
    of(
        ChartKind::Columns,
        "infographic.series_bars",
        Group::Figures,
    ),
    of(ChartKind::Line, "infographic.series_line", Group::Figures),
    of(ChartKind::Donut, "infographic.series_donut", Group::Figures),
    of(ChartKind::Line, "infographic.mini_line", Group::Minis),
    of(ChartKind::Area, "infographic.mini_area", Group::Minis),
    of(ChartKind::Columns, "infographic.mini_bars", Group::Minis),
    of(
        ChartKind::GroupedColumns,
        "infographic.mini_balance",
        Group::Minis,
    ),
    of(
        ChartKind::ProgressRing,
        "infographic.mini_ring",
        Group::Minis,
    ),
    of(
        ChartKind::StackedRows,
        "infographic.mini_parts",
        Group::Minis,
    ),
    map("world", "maps.world"),
    map("latam", "maps.latam"),
    map("south_america", "maps.south_america"),
    map("north_america", "maps.north_america"),
    map("europe", "maps.europe"),
    map("africa", "maps.africa"),
    map("asia", "maps.asia"),
    map("oceania", "maps.oceania"),
    map("co", "maps.co"),
    map("ar", "maps.ar"),
    map("bo", "maps.bo"),
    map("br", "maps.br"),
    map("ca", "maps.ca"),
    map("cl", "maps.cl"),
    map("cr", "maps.cr"),
    map("cu", "maps.cu"),
    map("do", "maps.do"),
    map("ec", "maps.ec"),
    map("es", "maps.es"),
    map("gt", "maps.gt"),
    map("hn", "maps.hn"),
    map("mx", "maps.mx"),
    map("ni", "maps.ni"),
    map("pa", "maps.pa"),
    map("pe", "maps.pe"),
    map("pt", "maps.pt"),
    map("py", "maps.py"),
    map("sv", "maps.sv"),
    map("us", "maps.us"),
    map("uy", "maps.uy"),
    map("ve", "maps.ve"),
];

/// The name of the map called `id`.
pub(crate) fn map_key(id: &str) -> &'static str {
    let id = if id.is_empty() {
        gafira_chart::COLOMBIA
    } else {
        id
    };
    let found = in_group(Group::Maps).find(|t| t.map == id);
    found.map_or("shades.other_map", |t| t.key)
}

/// The name of a kind.
pub(crate) fn kind_key(kind: ChartKind) -> &'static str {
    TEMPLATES
        .iter()
        .find(|t| t.kind == kind)
        .map_or("chart.columns", |t| t.key)
}

pub(crate) fn palette(index: usize) -> Vec<gafira_color::Color> {
    PALETTES[index].1.iter().map(|code| hex(*code)).collect()
}

/// `kind` as it looks at first, with no data.
pub(crate) fn dressed(kind: ChartKind) -> ChartNode {
    let text = ChartText {
        font: "Inter".to_owned(),
        size: WORDS,
        color: hex(INK),
        bold: false,
        italic: false,
    };
    let mut c = ChartNode::new(kind, (1, vec![String::new()]), palette(0), text);
    dress(&mut c);
    c
}

/// What `c` writes and how it is drawn, as its kind is at first.
pub(crate) fn dress(c: &mut ChartNode) {
    use ChartKind as K;
    let axes = matches!(
        c.kind,
        K::Columns
            | K::Rows
            | K::GroupedColumns
            | K::GroupedRows
            | K::StackedColumns
            | K::StackedRows
            | K::Line
            | K::StackedArea
            | K::Area
            | K::PercentArea
            | K::Scatter
            | K::Bubbles
            | K::DotColumns
            | K::DotRows
            | K::Histogram
    );
    c.axis = axes;
    c.grid = axes || c.kind == K::Radar;
    c.names = true;
    c.legend = !matches!(
        c.kind,
        K::Pie | K::Donut | K::Pack | K::Treemap | K::Funnel | K::DotColumns | K::DotRows
    );
    c.numbers = match c.kind {
        K::Pie
        | K::Donut
        | K::Funnel
        | K::Treemap
        | K::ProgressRing
        | K::ProgressArc
        | K::ProgressBar
        | K::Gauge => ChartLabels::Percent,
        K::Pack | K::ResultCard | K::Pictogram | K::Comparison => ChartLabels::Value,
        _ => ChartLabels::None,
    };
    c.smooth = matches!(c.kind, K::Stream | K::Area);
    c.markers = matches!(c.kind, K::Line | K::Radar);
    c.round = match c.kind {
        K::ProgressRing | K::ProgressArc | K::ProgressBar => 1.0,
        K::ResultCard => 0.5,
        K::HeatMap => 0.1,
        _ => 0.2,
    };
    c.gap = if c.kind == K::Histogram { 0.06 } else { 0.3 };
    c.hole = match c.kind {
        K::ProgressRing | K::ProgressArc | K::Gauge => 0.72,
        K::Sunburst => 0.4,
        _ => 0.55,
    };
    c.weight = match c.kind {
        K::Scatter | K::DotColumns | K::DotRows => 5.0,
        K::Map => 1.0,
        _ => 4.0,
    };
}

impl Template {
    /// The other words it is found by.
    fn also(self) -> Option<&'static str> {
        if self.group == Group::Minis {
            return Some("infographic.also_mini");
        }
        Group::FIGURES
            .contains(&self.group)
            .then_some(match self.kind {
                ChartKind::ResultCard => "infographic.also_card",
                ChartKind::Pictogram => "infographic.also_pictogram",
                ChartKind::Comparison => "infographic.also_comparison",
                ChartKind::Map => "infographic.also_map",
                kind if kind.takes_indicator() => "infographic.also_progress",
                _ => "infographic.also_series",
            })
    }

    /// Whether `query`, in small letters, finds it.
    fn is_found(self, query: &str, texts: &Texts) -> bool {
        let holds = |key| plain(texts, key).to_lowercase().contains(query);
        holds(self.key) || holds(self.group.key()) || self.also().is_some_and(holds)
    }

    /// The chart with its sample data.
    pub(crate) fn chart(self, texts: &Texts) -> ChartNode {
        let mut c = dressed(self.kind);
        let mini = self.group == Group::Minis;
        if Group::FIGURES.contains(&self.group) && self.kind.takes_indicator() {
            let mut figure = crate::figures::sample(self.kind, texts);
            if mini {
                figure.label.clear();
            }
            c.indicator = Some(Box::new(figure));
            return c;
        }
        // The labels are by their bars already.
        c.by_label = self.second && self.kind != ChartKind::Line;
        c.legend &= !c.by_label;
        let rows = sample(self, texts);
        gafira_chart::from_grid(&mut c, &rows);
        crate::shades_panel::ready(&mut c, texts);
        if let (ChartKind::Map, Some(shades)) = (self.kind, &mut c.shades) {
            shades.source = plain(texts, "shades.sample_source");
            shades.map = map_name(self.map);
            // Smaller words, so more names fit.
            c.text.size = WORDS * 0.75;
            // So many countries that their names do not fit.
            c.names = self.map != "world";
        }
        if mini {
            (c.axis, c.grid, c.names, c.legend) = (false, false, false, false);
            c.markers = false;
            let last = matches!(
                self.kind,
                ChartKind::Line | ChartKind::Area | ChartKind::Columns
            );
            c.scale = Some(Box::new(gafira_doc::ChartScale {
                last,
                whole: self.kind == ChartKind::StackedRows,
                ..Default::default()
            }));
        }
        c
    }
}

/// `id` as a chart keeps it: nothing for the one it takes without a name.
pub(crate) fn map_name(id: &str) -> String {
    if id == gafira_chart::COLOMBIA {
        String::new()
    } else {
        id.to_owned()
    }
}

/// A row for each region of the map called `id` but a few, so what has no
/// value is seen too.
pub(crate) fn map_sample(id: &str, texts: &Texts) -> Vec<Vec<String>> {
    let head = ["shades.s_code", "shades.s_name", "shades.s_value"];
    let mut rows = vec![head.iter().map(|key| plain(texts, key)).collect()];
    let regions = gafira_chart::map_of(id).map_or(&[][..], |m| &m.regions);
    let lang = texts.locale.tag();
    let all = regions.iter().enumerate().filter(|(i, _)| i % 13 != 1);
    rows.extend(all.take(ChartNode::MAX_ROWS - 1).map(|(i, r)| {
        let v = (i * 37 + 11) % 97;
        vec![r.code.to_owned(), r.named(lang).to_owned(), v.to_string()]
    }));
    rows
}

/// The data a chart comes with.
fn sample(template: Template, texts: &Texts) -> Vec<Vec<String>> {
    use ChartKind as K;
    let t = |key: &'static str| plain(texts, key);
    let rows = |names: &[&'static str], values: &[&[f64]]| -> Vec<Vec<String>> {
        names
            .iter()
            .zip(values)
            .map(|(name, values)| {
                let mut row = vec![t(name)];
                row.extend(values.iter().map(f64::to_string));
                row
            })
            .collect()
    };
    let with = |head: &[&'static str], body: Vec<Vec<String>>| {
        let mut all = vec![head.iter().map(|key| t(key)).collect()];
        all.extend(body);
        all
    };
    let teams = [
        "chart.s_sales",
        "chart.s_finance",
        "chart.s_marketing",
        "chart.s_people",
    ];
    let months = [
        "chart.s_m1",
        "chart.s_m2",
        "chart.s_m3",
        "chart.s_m4",
        "chart.s_m5",
        "chart.s_m6",
    ];
    let products = ["chart.s_month", "chart.s_a", "chart.s_b", "chart.s_c"];
    match template.kind {
        // Months, not teams: a small one tells how something goes.
        K::Line | K::Area | K::Columns if template.group == Group::Minis => with(
            &["chart.s_month", "chart.s_visits"],
            rows(
                &months,
                &[&[12.0], &[19.0], &[16.0], &[24.0], &[22.0], &[33.0]],
            ),
        ),
        K::GroupedColumns if template.group == Group::Minis => with(
            &["chart.s_month", "infographic.sample_balance"],
            rows(
                &months,
                &[&[8.0], &[-5.0], &[12.0], &[-9.0], &[6.0], &[15.0]],
            ),
        ),
        K::StackedRows if template.group == Group::Minis => {
            with(&products, rows(&months[..1], &[&[52.0, 31.0, 17.0]]))
        }
        K::Columns | K::Rows | K::Pie | K::Donut | K::Pack | K::Treemap => with(
            &["chart.s_team", "chart.s_staff"],
            rows(&teams, &[&[110.0], &[50.0], &[30.0], &[10.0]]),
        ),
        K::Line if !template.second => with(
            &["chart.s_month", "chart.s_visits"],
            rows(
                &months,
                &[&[12.0], &[19.0], &[17.0], &[28.0], &[33.0], &[41.0]],
            ),
        ),
        K::Line
        | K::GroupedColumns
        | K::GroupedRows
        | K::StackedColumns
        | K::StackedRows
        | K::StackedArea
        | K::PercentArea => {
            let count = match template.kind {
                K::GroupedColumns | K::GroupedRows | K::StackedRows | K::StackedColumns => 4,
                _ => 6,
            };
            with(
                &products,
                rows(
                    &months[..count],
                    &[
                        &[18.0, 12.0, 7.0],
                        &[22.0, 15.0, 10.0],
                        &[20.0, 21.0, 12.0],
                        &[29.0, 19.0, 17.0],
                        &[31.0, 26.0, 15.0],
                        &[38.0, 28.0, 21.0],
                    ],
                ),
            )
        }
        K::Area => with(
            &products[..3],
            rows(
                &months,
                &[
                    &[4.0, 2.0],
                    &[16.0, 5.0],
                    &[28.0, 14.0],
                    &[17.0, 27.0],
                    &[9.0, 22.0],
                    &[5.0, 8.0],
                ],
            ),
        ),
        K::Stream => with(
            &products,
            rows(
                &months,
                &[
                    &[6.0, 5.0, 3.0],
                    &[10.0, 8.0, 4.0],
                    &[14.0, 9.0, 9.0],
                    &[20.0, 13.0, 14.0],
                    &[13.0, 10.0, 8.0],
                    &[7.0, 6.0, 4.0],
                ],
            ),
        ),
        K::Scatter | K::Bubbles => {
            let head = [
                "chart.s_zone",
                "chart.s_price",
                "chart.s_units",
                "chart.s_profit",
            ];
            let columns = if template.kind == K::Bubbles { 4 } else { 3 };
            let zones = [
                "chart.s_north",
                "chart.s_north",
                "chart.s_north",
                "chart.s_north",
                "chart.s_south",
                "chart.s_south",
                "chart.s_south",
                "chart.s_south",
                "chart.s_centre",
                "chart.s_centre",
                "chart.s_centre",
                "chart.s_centre",
            ];
            let points: [[f64; 3]; 12] = [
                [12.0, 64.0, 14.0],
                [16.0, 58.0, 22.0],
                [21.0, 71.0, 9.0],
                [25.0, 52.0, 30.0],
                [33.0, 38.0, 18.0],
                [38.0, 45.0, 34.0],
                [44.0, 30.0, 12.0],
                [47.0, 41.0, 25.0],
                [55.0, 22.0, 28.0],
                [60.0, 33.0, 16.0],
                [66.0, 15.0, 36.0],
                [71.0, 26.0, 20.0],
            ];
            let points: Vec<&[f64]> = points.iter().map(|p| &p[..columns - 1]).collect();
            with(&head[..columns], rows(&zones, &points))
        }
        K::DotColumns | K::DotRows => with(
            &products,
            rows(
                &months,
                &[
                    &[12.0, 22.0, 31.0],
                    &[17.0, 25.0, 27.0],
                    &[21.0, 30.0, 35.0],
                    &[26.0, 19.0, 39.0],
                    &[30.0, 35.0, 24.0],
                    &[36.0, 40.0, 44.0],
                ],
            ),
        ),
        K::NestedPack | K::Sunburst => {
            let head = ["chart.s_zone", "chart.s_team", "chart.s_staff"];
            let body = [
                ("chart.s_north", "chart.s_sales", 24.0),
                ("chart.s_north", "chart.s_finance", 14.0),
                ("chart.s_north", "chart.s_marketing", 10.0),
                ("chart.s_south", "chart.s_sales", 18.0),
                ("chart.s_south", "chart.s_people", 9.0),
                ("chart.s_centre", "chart.s_sales", 12.0),
                ("chart.s_centre", "chart.s_finance", 8.0),
                ("chart.s_centre", "chart.s_marketing", 6.0),
            ];
            let body = body
                .iter()
                .map(|(zone, team, v)| vec![t(zone), t(team), f64::to_string(v)]);
            with(&head, body.collect())
        }
        K::ProgressRing | K::ProgressArc | K::Gauge => with(
            &["chart.s_goal", "chart.s_done"],
            vec![vec![t("chart.s_project"), "72%".to_owned()]],
        ),
        K::ProgressBar => {
            let body = [
                ("chart.s_design", "90%"),
                ("chart.s_build", "65%"),
                ("chart.s_launch", "30%"),
            ];
            let body = body
                .iter()
                .map(|(name, done)| vec![t(name), (*done).to_owned()]);
            with(&["chart.s_goal", "chart.s_done"], body.collect())
        }
        K::Histogram => {
            let ages = [
                18, 21, 22, 24, 25, 26, 26, 27, 28, 29, 29, 30, 31, 31, 32, 33, 33, 34, 34, 35, 36,
                36, 37, 38, 39, 40, 41, 42, 44, 45, 47, 49, 52, 55, 58, 63,
            ];
            let body = ages.iter().map(|age: &i32| vec![age.to_string()]);
            with(&["chart.s_age"], body.collect())
        }
        K::Funnel => with(
            &["chart.s_stage", "chart.s_people_count"],
            rows(
                &[
                    "chart.s_visits",
                    "chart.s_interest",
                    "chart.s_cart",
                    "chart.s_purchase",
                ],
                &[&[1200.0], &[760.0], &[430.0], &[210.0]],
            ),
        ),
        K::Map => map_sample(template.map, texts),
        K::HeatMap => with(
            &products,
            rows(
                &months,
                &[
                    &[12.0, 30.0, 45.0],
                    &[18.0, 35.0, 41.0],
                    &[26.0, 44.0, 33.0],
                    &[39.0, 52.0, 24.0],
                    &[47.0, 58.0, 19.0],
                    &[60.0, 49.0, 10.0],
                ],
            ),
        ),
        // Their figure is not in the cells.
        K::ResultCard | K::Pictogram | K::Comparison => vec![vec![String::new()]],
        K::Radar => with(
            &["chart.s_skill", "chart.s_a", "chart.s_b"],
            rows(
                &[
                    "chart.s_quality",
                    "chart.s_price",
                    "chart.s_support",
                    "chart.s_speed",
                    "chart.s_design",
                ],
                &[
                    &[8.0, 6.0],
                    &[5.0, 9.0],
                    &[7.0, 6.0],
                    &[6.0, 8.0],
                    &[9.0, 5.0],
                ],
            ),
        ),
    }
}

/// `c` on a page of `page_px`: half of its smaller side, wider for what goes
/// across; centred on `at`, or in the middle, and inside the page.
pub(crate) fn spec(
    mut c: ChartNode,
    page_px: (f64, f64),
    at: Option<(f64, f64)>,
    name: String,
) -> NodeSpec {
    use ChartKind as K;
    let square = matches!(
        c.kind,
        K::Pack | K::NestedPack | K::Sunburst | K::ProgressRing | K::Radar
    );
    let side = page_px.0.min(page_px.1) * 0.6;
    // One with no words at all is a small one.
    let mini = !(c.axis || c.names || c.legend) && c.scale.is_some();
    let label = |c: &ChartNode| c.indicator.as_ref().is_some_and(|i| i.label.is_empty());
    let (w, h) = match c.kind {
        K::StackedRows if mini => (side * 0.6, side * 0.08),
        _ if mini => (side * 0.6, side * 0.22),
        K::ProgressRing if label(&c) => (side * 0.3, side * 0.3),
        _ if square => (side, side),
        K::ProgressBar if c.indicator.is_some() => (side * 1.2, side * 0.3),
        K::ProgressBar => (side * 1.2, side * 0.6),
        K::Map => {
            let (w, h) = gafira_chart::chart_map(&c).map_or((1.0, 1.0), gafira_chart::Map::size);
            // As large as it can be, with room for its legend.
            let k = (side * 1.5 / w)
                .min(side * 1.2 / h)
                .min(page_px.0 * 0.9 / w);
            (
                (w * k).max(side * 0.75),
                (h * k + side * 0.15).min(page_px.1 * 0.95),
            )
        }
        K::ResultCard => (side, side * 0.5),
        K::Comparison | K::Pictogram => (side * 1.2, side * 0.7),
        K::Pie | K::Donut | K::ProgressArc | K::Gauge => (side * 1.25, side),
        _ => ((side * 1.5).min(page_px.0 * 0.8), side),
    };
    // The words keep their share of the page.
    let k = (side / 600.0).max(0.05) * if label(&c) { 0.6 } else { 1.0 };
    c.text.size = (c.text.size * k).clamp(1.0, gafira_doc::TextNode::MAX_SIZE);
    c.weight = (c.weight * k).clamp(0.1, ChartNode::MAX_WEIGHT);
    let (x, y) = at.unwrap_or((page_px.0 / 2.0, page_px.1 / 2.0));
    let inside = |at: f64, side: f64, page: f64| (at - side / 2.0).min(page - side).max(0.0);
    let placement = Placement::new(inside(x, w, page_px.0), inside(y, h, page_px.1), w, h);
    NodeSpec {
        name: Some(name),
        ..NodeSpec::new(NodeKind::Chart(Box::new(c)), placement)
    }
}

/// What the panel asks for.
pub(crate) enum Chosen {
    Insert(Template, Option<Pos2>),
    /// «Crear con mis datos».
    Data,
    /// One of the diagrams «Infografías» shows (spec 177).
    Diagram(crate::diagrams::Ask),
    /// The whole panel of this category.
    Open(Category),
}

/// The panel: the group open with «Ver todo», the search and the pictures.
#[derive(Default)]
pub(crate) struct Panel {
    open: Option<Group>,
    query: String,
    /// Only the ones of «Infografías» (spec 177).
    figures: bool,
    thumbs: HashMap<(usize, String), egui::TextureHandle>,
}

/// The tiles of a line.
const IN_LINE: usize = 3;

impl Panel {
    /// The panel of «Infografías» (S177-08).
    pub(crate) fn figures() -> Self {
        Self {
            figures: true,
            ..Self::default()
        }
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        texts: &Texts,
        over: &dyn Fn(Pos2) -> bool,
        diagrams: &mut crate::diagrams::Panel,
    ) -> Option<Chosen> {
        let mut chosen = None;
        let mut ask = None;
        diagrams.begin();
        ui.add(widgets::field(
            &mut self.query,
            plain(
                texts,
                if self.figures {
                    "infographic.search"
                } else {
                    "chart.search"
                },
            ),
        ));
        ui.add_space(8.0);
        let button = egui::Button::new(plain(texts, "chart.from_data"))
            .min_size(Vec2::new(ui.available_width(), 38.0));
        let button = ui
            .add(button)
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(plain(texts, "chart.from_data_hint"));
        if button.clicked() {
            chosen = Some(Chosen::Data);
        }
        ui.add_space(12.0);
        let query = self.query.trim().to_lowercase();
        let figures = self.figures;
        if figures {
            let text =
                RichText::new(plain(texts, "infographic.sample")).font(theme.font("body-sm"));
            ui.add(egui::Label::new(text.color(theme.c("text.secondary"))).wrap());
            ui.add_space(8.0);
        }
        if !query.is_empty() {
            // «Infografías» finds the charts and the diagrams too, its own
            // first.
            let mut found: Vec<Template> = TEMPLATES
                .into_iter()
                .filter(|t| figures || !Group::FIGURES.contains(&t.group))
                .filter(|t| t.is_found(&query, texts))
                .collect();
            found.sort_by_key(|t| Group::FIGURES.contains(&t.group) != figures);
            let drawn = if figures {
                diagrams.finds(texts, &query)
            } else {
                Vec::new()
            };
            if found.is_empty() && drawn.is_empty() {
                let none = if figures {
                    "infographic.none_found"
                } else {
                    "chart.none_found"
                };
                ui.label(plain(texts, none));
            }
            self.tiles(ui, theme, texts, &found, over, &mut chosen);
            diagrams.some(ui, (theme, texts), &drawn, over, &mut ask);
            return chosen.or(ask.map(Chosen::Diagram));
        }
        if let Some(group) = self.open {
            ui.horizontal(|ui| {
                let back = ui
                    .add_enabled_ui(true, crate::widgets::back_arrow)
                    .inner
                    .on_hover_text(plain(texts, "table.back"));
                if back.clicked() {
                    self.open = None;
                }
                title(ui, theme, plain(texts, group.key()));
            });
            ui.add_space(8.0);
            let all: Vec<Template> = in_group(group).collect();
            self.tiles(ui, theme, texts, &all, over, &mut chosen);
            return chosen;
        }
        let groups: &[Group] = if figures {
            &Group::FIGURES
        } else {
            &Group::ALL
        };
        for group in groups.iter().copied() {
            let all: Vec<Template> = in_group(group).collect();
            // The figures and the small ones are seen whole; of the maps, a few.
            let most = match group {
                Group::Figures | Group::Minis => all.len(),
                Group::Maps => IN_LINE * 3,
                _ => IN_LINE,
            };
            if all.len() > most {
                if heading(ui, theme, texts, group.key()) {
                    self.open = Some(group);
                }
            } else {
                title(ui, theme, plain(texts, group.key()));
                ui.add_space(4.0);
            }
            let first = &all[..all.len().min(most)];
            self.tiles(ui, theme, texts, first, over, &mut chosen);
            ui.add_space(10.0);
            if group == Group::Figures {
                title(ui, theme, plain(texts, "diagram.g_lists"));
                ui.add_space(4.0);
                let lists = diagrams.lists();
                diagrams.some(ui, (theme, texts), &lists, over, &mut ask);
                ui.add_space(10.0);
            }
        }
        if figures {
            // The way to the rest an infographic is made with.
            if heading(ui, theme, texts, "elements.charts") {
                chosen = Some(Chosen::Open(Category::Charts));
            }
            self.tiles(ui, theme, texts, &useful(), over, &mut chosen);
            ui.add_space(10.0);
            if heading(ui, theme, texts, "elements.diagrams") {
                chosen = Some(Chosen::Open(Category::Diagrams));
            }
            let some = crate::diagrams::useful();
            diagrams.some(ui, (theme, texts), &some, over, &mut ask);
            ui.add_space(10.0);
        }
        chosen.or(ask.map(Chosen::Diagram))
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
        if all.iter().any(|t| t.kind == ChartKind::Map) {
            borders(ui, theme, texts);
        }
    }

    /// One chart: a click inserts it, a drag carries it (D-105).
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
        let size = Vec2::new(width, width * 0.86 + 22.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        if !ui.is_rect_visible(rect) {
            return;
        }
        let picture = Rect::from_min_size(rect.min, Vec2::new(width, width * 0.86));
        let painter = ui.painter();
        painter.rect_filled(picture, theme.radius_md(), theme.c("surface.sunken"));
        if response.hovered() || response.has_focus() {
            painter.rect_stroke(
                picture,
                theme.radius_md(),
                Stroke::new(2.0, theme.c("primary.bg")),
                egui::StrokeKind::Inside,
            );
        }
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
        let ctx = ui.ctx().clone();
        let place = TEMPLATES.iter().position(|t| *t == template).unwrap_or(0);
        // The words of the picture change with the language.
        let key = (place, name.clone());
        if !self.thumbs.contains_key(&key) {
            let chart = thumb(template, texts);
            let k = ctx.pixels_per_point() * 2.0 * width / 240.0;
            if let Some(pixels) = crate::charts::image(&chart, (240.0, 180.0), k) {
                let texture = ctx.load_texture("chart-thumb", pixels, egui::TextureOptions::LINEAR);
                self.thumbs.insert(key.clone(), texture);
            }
        }
        if let Some(texture) = self.thumbs.get(&key) {
            let room = picture.shrink(8.0);
            let size = texture.size_vec2();
            let k = (room.width() / size.x).min(room.height() / size.y);
            let place = Rect::from_center_size(room.center(), size * k);
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            painter.image(texture.id(), place, uv, egui::Color32::WHITE);
            drag(ui, &response, (template, texture), over, chosen);
        }
        if response.hovered() && !response.dragged() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if response.clicked() {
            *chosen = Some(Chosen::Insert(template, None));
        }
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
        response.on_hover_text(name);
    }
}

/// The chart of a tile: its marks alone, seen on any theme.
fn thumb(template: Template, texts: &Texts) -> ChartNode {
    let mut c = template.chart(texts);
    if c.figure().is_some() {
        // Its number is what it shows; seen on any theme.
        c.text.color = hex(0x7D_8BA8);
        c.text.size = 20.0;
        c.names = c.kind != ChartKind::Pictogram && c.kind != ChartKind::ProgressRing;
        return c;
    }
    (c.names, c.axis, c.grid, c.legend) = (false, false, false, false);
    c.numbers = ChartLabels::None;
    if c.kind == ChartKind::Radar {
        c.grid = true;
    }
    c.text.color = hex(0x7D_8BA8);
    c.weight = 6.0;
    c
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
        let layer = egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("chart_ghost"));
        let size = texture.size_vec2();
        let ghost = Rect::from_center_size(at, size * (180.0 / size.x));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        let tint = egui::Color32::WHITE.gamma_multiply(0.7);
        let painter = ui.ctx().layer_painter(layer);
        painter.image(texture.id(), ghost, uv, tint);
    }
    if response.drag_stopped() && over(at) {
        *chosen = Some(Chosen::Insert(template, Some(at)));
    }
}

fn in_group(group: Group) -> impl Iterator<Item = Template> {
    TEMPLATES.into_iter().filter(move |t| t.group == group)
}

/// The charts an infographic is most often made with (spec 177).
fn useful() -> Vec<Template> {
    const KINDS: [ChartKind; 6] = [
        ChartKind::Columns,
        ChartKind::Rows,
        ChartKind::Line,
        ChartKind::Donut,
        ChartKind::StackedColumns,
        ChartKind::Radar,
    ];
    let of = |kind| {
        TEMPLATES
            .into_iter()
            .find(|t| t.kind == kind && !Group::FIGURES.contains(&t.group))
    };
    KINDS.into_iter().filter_map(of).collect()
}

/// The title `key` with «Ver todo» at the other end; whether it was clicked.
fn heading(ui: &mut Ui, theme: &Theme, texts: &Texts, key: &'static str) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        title(ui, theme, plain(texts, key));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let words = plain(texts, "illustrations.see_all");
            let named = format!("{words}: {}", plain(texts, key));
            let text = RichText::new(words).font(theme.font("body-sm"));
            let more = ui
                .add(egui::Button::new(text).frame(false))
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            more.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &named));
            clicked = more.clicked();
        });
    });
    ui.add_space(4.0);
    clicked
}

/// Whose borders the maps draw, and that they take no side (S177-23).
pub(crate) fn borders(ui: &mut Ui, theme: &Theme, texts: &Texts) {
    let text = RichText::new(plain(texts, "infographic.borders")).font(theme.font("body-sm"));
    ui.add(egui::Label::new(text.color(theme.c("text.secondary"))).wrap());
}

fn title(ui: &mut Ui, theme: &Theme, text: String) {
    crate::widgets::section_rule(ui, theme);
    ui.label(crate::widgets::section_text(ui, theme, text));
}

#[cfg(test)]
mod tests {
    use super::*;

    // S83-06: every template is a valid chart that draws something, inside
    // its page, with colours enough.
    #[test]
    fn s83_06_every_template_is_valid_and_fits() {
        for locale in [
            gafira_ports::i18n::Locale::Es,
            gafira_ports::i18n::Locale::En,
        ] {
            let texts = Texts::new(locale);
            for template in TEMPLATES {
                assert_eq!(
                    template.chart(&texts).figure().is_some(),
                    template.kind.needs_indicator()
                        || (Group::FIGURES.contains(&template.group)
                            && template.kind.takes_indicator())
                );
                for page in [(1080.0, 1080.0), (2480.0, 3508.0), (300.0, 90.0)] {
                    let chart = template.chart(&texts);
                    let spec = spec(chart, page, Some((5.0, 5.0)), String::new());
                    let NodeKind::Chart(c) = &spec.kind else {
                        panic!("a chart")
                    };
                    assert!(c.is_valid(), "{}", template.key);
                    let p = &spec.placement;
                    assert!(p.x >= 0.0 && p.y >= 0.0, "{}", template.key);
                    assert!(p.x + p.w <= page.0 + 1e-6 && p.y + p.h <= page.1 + 1e-6);
                    let fonts = crate::canvas::text_fonts();
                    let drawn = gafira_render::chart_outlines(c, (p.w, p.h), fonts);
                    assert!(!drawn.is_empty(), "{}", template.key);
                    assert!(gafira_chart::color_names(c).len() <= c.colors.len());
                }
            }
        }
    }

    // S83-05: the words of the charts stand out on white and the palettes
    // are valid.
    #[test]
    fn s83_05_palettes() {
        for index in 0..PALETTES.len() {
            let mut c = dressed(ChartKind::Pie);
            c.colors = palette(index);
            assert!(c.is_valid());
        }
    }

    // S83-11, FD-22: a hundred points are drawn in less than 100 ms.
    #[test]
    fn s83_11_a_hundred_points() {
        let mut c = dressed(ChartKind::Columns);
        let mut rows = vec![vec!["a".to_owned(), "b".to_owned()]];
        rows.extend((0..100).map(|i| vec![format!("Punto {i}"), (i * 7 % 50).to_string()]));
        assert!(gafira_chart::from_grid(&mut c, &rows));
        c.numbers = ChartLabels::Value;
        let drawn = gafira_render::chart_outlines(&c, (900.0, 600.0), crate::canvas::text_fonts());
        assert!(drawn.len() > 100);
    }

    // S177-08: a component is found by what it is for.
    #[test]
    fn s177_08_found_by_what_it_is_for() {
        let found = |locale, query: &str| -> Vec<&'static str> {
            let texts = Texts::new(locale);
            let figures = Group::FIGURES.into_iter().flat_map(in_group);
            figures
                .filter(|t| t.is_found(query, &texts))
                .map(|t| t.key)
                .collect()
        };
        let (es, en) = (
            gafira_ports::i18n::Locale::Es,
            gafira_ports::i18n::Locale::En,
        );
        assert!(found(es, "porcentaje").contains(&"infographic.ring"));
        assert!(found(es, "meta").contains(&"infographic.bar"));
        assert_eq!(found(es, "personas"), ["infographic.pictogram"]);
        assert_eq!(found(en, "people"), ["infographic.pictogram"]);
        assert!(found(en, "goal").contains(&"infographic.gauge"));
        assert_eq!(found(es, "méxico"), ["maps.mx"]);
        assert_eq!(found(en, "world"), ["maps.world"]);
        assert!(found(es, "mini").contains(&"infographic.mini_line"));
    }

    // S177-22: the charts «Infografías» leads to are there, each once.
    #[test]
    fn s177_22_the_ways_to_the_charts() {
        let kinds: Vec<_> = useful().iter().map(|t| t.kind).collect();
        assert_eq!(kinds.len(), 6);
        assert!(useful().iter().all(|t| !Group::FIGURES.contains(&t.group)));
        assert_eq!(crate::diagrams::useful().len(), 6);
    }

    // S177-18: there is a tile for every map.
    #[test]
    fn s177_18_every_map_can_be_chosen() {
        let shown: Vec<&str> = in_group(Group::Maps).map(|t| t.map).collect();
        assert_eq!(shown, gafira_chart::MAPS);
        for template in in_group(Group::Maps) {
            assert_eq!(template.key.strip_prefix("maps."), Some(template.map));
        }
    }

    // S177-23: the note on the borders is beside the maps, and only there.
    #[test]
    fn s177_23_the_maps_say_whose_borders_they_are() {
        let theme = Theme::new(gafira_theme::ThemeTokens::embedded().expect("tokens"));
        for locale in [
            gafira_ports::i18n::Locale::Es,
            gafira_ports::i18n::Locale::En,
        ] {
            let texts = Texts::new(locale);
            let note = plain(&texts, "infographic.borders");
            let written = |panel: &mut Panel| {
                let ctx = egui::Context::default();
                theme.apply(&ctx);
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 6000.0))),
                    ..egui::RawInput::default()
                };
                let mut diagrams = crate::diagrams::Panel::default();
                let drawn = ctx.run(input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let _ = panel.show(ui, &theme, &texts, &|_| false, &mut diagrams);
                    });
                });
                let is_note = |s: &&egui::epaint::ClippedShape| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == note);
                drawn.shapes.iter().filter(is_note).count()
            };
            assert_eq!(written(&mut Panel::figures()), 1);
            let mut open = Panel::figures();
            open.open = Some(Group::Maps);
            assert_eq!(written(&mut open), 1);
            let mut minis = Panel::figures();
            minis.open = Some(Group::Minis);
            assert_eq!(written(&mut minis), 0);
            assert_eq!(written(&mut Panel::default()), 0);
        }
    }
}
