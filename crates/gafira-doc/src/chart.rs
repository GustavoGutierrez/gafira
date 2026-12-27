//! Charts (spec 083, FD-22, D-114): their data, as words, and how they look.
//! `gafira-chart` reads the data and draws them.

use std::collections::BTreeMap;

use gafira_color::Color;
use serde::{Deserialize, Serialize};

use crate::{DataLink, Indicator, TextNode};

/// The kinds of chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChartKind {
    Columns,
    Rows,
    GroupedColumns,
    GroupedRows,
    StackedColumns,
    StackedRows,
    Line,
    Pie,
    Donut,
    StackedArea,
    Area,
    Stream,
    PercentArea,
    Scatter,
    Bubbles,
    DotColumns,
    DotRows,
    Pack,
    Treemap,
    NestedPack,
    Sunburst,
    ProgressRing,
    ProgressArc,
    ProgressBar,
    Gauge,
    Histogram,
    Funnel,
    Radar,
    /// A figure with its unit and how it changed (spec 177).
    ResultCard,
    /// Symbols filled as far as the figure goes.
    Pictogram,
    /// Two figures on the same scale and what sets them apart.
    Comparison,
    /// Colombia by departments, each in the colour of its value.
    Map,
    /// A cell for each value, in its colour.
    HeatMap,
}

impl ChartKind {
    /// Whether it draws nothing but an [`Indicator`].
    #[must_use]
    pub const fn needs_indicator(self) -> bool {
        matches!(self, Self::ResultCard | Self::Pictogram | Self::Comparison)
    }

    /// Whether it can draw an [`Indicator`].
    #[must_use]
    pub const fn takes_indicator(self) -> bool {
        self.needs_indicator()
            || matches!(
                self,
                Self::ProgressRing | Self::ProgressArc | Self::ProgressBar | Self::Gauge
            )
    }
}

/// What rows with the same label become.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChartCombine {
    #[default]
    None,
    Sum,
    Mean,
    Min,
    Max,
    Count,
}

/// The numbers written on the parts of a chart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChartLabels {
    #[default]
    None,
    /// As the data have them.
    Value,
    /// Their share of the whole.
    Percent,
}

/// How the words of a chart look.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChartText {
    pub font: String,
    /// In document px.
    pub size: f64,
    pub color: Color,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
}

/// What becomes of the names of an axis that do not fit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LabelFit {
    /// They are cut, or one in every few is written.
    #[default]
    Auto,
    /// They lean.
    Turned,
    /// A number each, and what it stands for below.
    Keyed,
}

/// What the axis of a chart says (spec 177).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChartScale {
    /// After every value.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub unit: String,
    /// The value of a line across the plot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mark: Option<f64>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mark_label: String,
    /// Whether a line goes over the points that are missing.
    pub join: bool,
    /// Whether each stack of bars is a whole, and its parts its shares.
    pub whole: bool,
    /// Whether the last value stands out and is the only one written.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub last: bool,
    pub fit: LabelFit,
}

impl ChartScale {
    /// The most bytes of the unit and of the name of the mark.
    pub const MAX_WORDS: usize = 200;

    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.unit.len() <= Self::MAX_WORDS
            && self.mark_label.len() <= Self::MAX_WORDS
            && self
                .mark
                .is_none_or(|v| v.is_finite() && v.abs() <= Indicator::MAX_VALUE)
    }
}

/// How the values of a map and of a heat map become colours (spec 177); the
/// highest has the first colour of the chart.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Shades {
    /// The map its regions are of; the one of Colombia without it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub map: String,
    /// The language the regions are named in, as `es`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub lang: String,
    /// About how many ranges there are when no limits are written.
    pub steps: u8,
    /// Where a range ends and the next begins, as the data write them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub limits: Vec<f64>,
    /// The colour of the lowest; a light one of the highest without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low: Option<Color>,
    /// The colour of what has no value, and what the legend calls it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub none: Option<Color>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub none_words: String,
    /// Where the data come from, written at the bottom.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub source: String,
    /// The code of the region that each of these names stands for.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub same: BTreeMap<String, String>,
    /// How far the name of a region is from its place, by its code, in
    /// shares of the width and of the height.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub moved: BTreeMap<String, [f64; 2]>,
}

impl Default for Shades {
    fn default() -> Self {
        Self {
            map: String::new(),
            lang: String::new(),
            steps: Self::STEPS,
            limits: Vec::new(),
            low: None,
            none: None,
            none_words: String::new(),
            source: String::new(),
            same: BTreeMap::new(),
            moved: BTreeMap::new(),
        }
    }
}

impl Shades {
    pub const STEPS: u8 = 5;
    pub const MAX_STEPS: u8 = 9;
    pub const MAX_LIMITS: usize = 8;
    /// The most bytes of the name of a map and of a language.
    pub const MAX_ID: usize = 32;
    /// The most names matched by hand, and moved.
    pub const MAX_NAMES: usize = 200;

    #[must_use]
    pub fn is_valid(&self) -> bool {
        let color = |c: &Color| c.is_finite() && (0.0..=1.0).contains(&c.alpha());
        let words = |text: &String| text.len() <= ChartNode::MAX_WORDS;
        (2..=Self::MAX_STEPS).contains(&self.steps)
            && self.limits.len() <= Self::MAX_LIMITS
            && self
                .limits
                .iter()
                .all(|v| v.is_finite() && v.abs() <= Indicator::MAX_VALUE)
            && self.limits.windows(2).all(|pair| pair[0] < pair[1])
            && self.low.iter().chain(&self.none).all(color)
            && self.map.len() <= Self::MAX_ID
            && self.lang.len() <= Self::MAX_ID
            && words(&self.none_words)
            && words(&self.source)
            && self.same.len() <= Self::MAX_NAMES
            && self
                .same
                .iter()
                .all(|(name, code)| words(name) && words(code))
            && self.moved.len() <= Self::MAX_NAMES
            && self
                .moved
                .iter()
                .all(|(code, by)| words(code) && by.iter().all(|v| (-1.0..=1.0).contains(v)))
    }
}

/// The most colours of a chart.
pub const MAX_CHART_COLORS: usize = 24;

/// A chart (spec 083).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartNode {
    pub kind: ChartKind,
    /// How many columns the data have.
    pub columns: usize,
    /// The data row by row, left to right; the first row names the columns.
    pub cells: Vec<String>,
    /// The column of the labels; `None` finds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<usize>,
    /// The columns of the values; empty finds them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<usize>,
    #[serde(default)]
    pub combine: ChartCombine,
    /// In the order of the series or of the labels, over and over.
    pub colors: Vec<Color>,
    /// Whether each label of a single series has a colour of its own.
    #[serde(default)]
    pub by_label: bool,
    pub text: ChartText,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default)]
    pub legend: bool,
    /// Whether the labels of the data are written.
    #[serde(default)]
    pub names: bool,
    #[serde(default)]
    pub numbers: ChartLabels,
    /// Whether the axis of the values is written.
    #[serde(default)]
    pub axis: bool,
    #[serde(default)]
    pub grid: bool,
    #[serde(default)]
    pub smooth: bool,
    #[serde(default)]
    pub markers: bool,
    /// How round the ends of the bars are, 0 to 1.
    #[serde(default)]
    pub round: f64,
    /// The share of the room of a bar left between it and the next, 0 to
    /// [`Self::MAX_GAP`].
    #[serde(default)]
    pub gap: f64,
    /// The share of a ring that is its hole, 0 to [`Self::MAX_HOLE`].
    #[serde(default)]
    pub hole: f64,
    /// The width of the lines, in document px.
    pub weight: f64,
    /// What its axis says; written only when it says something.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<Box<ChartScale>>,
    /// The colours of its values, of a map and of a heat map. Written only
    /// when it has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shades: Option<Box<Shades>>,
    /// The figure it shows in place of the data (spec 177). Written only
    /// when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indicator: Option<Box<Indicator>>,
    /// What it takes from a table of the project (spec 177); what it shows
    /// stays here too. Written only when it is linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<Box<DataLink>>,
}

impl ChartNode {
    /// The most rows, with the one of the names, and columns.
    pub const MAX_ROWS: usize = 201;
    pub const MAX_COLUMNS: usize = 20;
    /// The most bytes of a cell and of the title.
    pub const MAX_WORDS: usize = 1024;
    pub const MAX_GAP: f64 = 0.9;
    pub const MAX_HOLE: f64 = 0.95;
    pub const MAX_WEIGHT: f64 = 200.0;

    /// A chart of `kind` with its data, its colours and its words, and
    /// nothing else written.
    #[must_use]
    pub fn new(
        kind: ChartKind,
        (columns, cells): (usize, Vec<String>),
        colors: Vec<Color>,
        text: ChartText,
    ) -> Self {
        Self {
            kind,
            columns,
            cells,
            labels: None,
            values: Vec::new(),
            combine: ChartCombine::None,
            colors,
            by_label: false,
            text,
            title: String::new(),
            legend: false,
            names: false,
            numbers: ChartLabels::None,
            axis: false,
            grid: false,
            smooth: false,
            markers: false,
            round: 0.0,
            gap: 0.3,
            hole: 0.6,
            weight: 3.0,
            scale: None,
            shades: None,
            indicator: None,
            link: None,
        }
    }

    /// The figure it draws, if its kind draws one.
    #[must_use]
    pub fn figure(&self) -> Option<&Indicator> {
        self.indicator
            .as_deref()
            .filter(|_| self.kind.takes_indicator())
    }

    /// The rows, with the one of the names.
    #[must_use]
    pub fn rows(&self) -> usize {
        self.cells.len().checked_div(self.columns).unwrap_or(0)
    }

    /// The words at `row`, `col`; none outside the data.
    #[must_use]
    pub fn cell(&self, row: usize, col: usize) -> &str {
        if col >= self.columns {
            return "";
        }
        self.cells
            .get(row * self.columns + col)
            .map_or("", String::as_str)
    }

    /// Whether a document holds it.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let color = |c: Color| c.is_finite() && (0.0..=1.0).contains(&c.alpha());
        let words = |text: &String| text.len() <= Self::MAX_WORDS;
        let data = (1..=Self::MAX_COLUMNS).contains(&self.columns)
            && self.cells.len().is_multiple_of(self.columns)
            && (1..=Self::MAX_ROWS).contains(&self.rows())
            && self.cells.iter().all(words);
        let once = |at: usize| !self.values[..at].contains(&self.values[at]);
        let chosen = self.labels.is_none_or(|c| c < self.columns)
            && self.values.iter().all(|c| *c < self.columns)
            && (0..self.values.len()).all(once);
        let text = color(self.text.color)
            && self.text.size > 0.0
            && self.text.size <= TextNode::MAX_SIZE
            && words(&self.title);
        data && chosen
            && text
            && self.scale.as_ref().is_none_or(|s| s.is_valid())
            && self.shades.as_ref().is_none_or(|s| s.is_valid())
            && self.indicator.as_ref().is_none_or(|i| i.is_valid())
            && self.link.as_ref().is_none_or(|l| l.is_valid())
            && (1..=MAX_CHART_COLORS).contains(&self.colors.len())
            && self.colors.iter().all(|c| color(*c))
            && (0.0..=1.0).contains(&self.round)
            && (0.0..=Self::MAX_GAP).contains(&self.gap)
            && (0.0..=Self::MAX_HOLE).contains(&self.hole)
            && self.weight > 0.0
            && self.weight <= Self::MAX_WEIGHT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s177_07_a_chart_without_a_figure_keeps_its_bytes() {
        let text = ChartText {
            font: "Inter".to_owned(),
            size: 12.0,
            color: Color::Srgb(gafira_color::Rgba::new(0.0, 0.0, 0.0, 1.0)),
            bold: false,
            italic: false,
        };
        let data = (1, vec!["72%".to_owned()]);
        let mut chart = ChartNode::new(ChartKind::ProgressRing, data, vec![text.color], text);
        let before = serde_json::to_string(&chart).expect("json");
        assert!(!before.contains("indicator") && !before.contains("scale"));
        assert_eq!(
            serde_json::from_str::<ChartNode>(&before).expect("read"),
            chart
        );
        chart.indicator = Some(Box::new(Indicator {
            value: Some(7.5),
            ..Indicator::default()
        }));
        let with = serde_json::to_string(&chart).expect("json");
        assert_eq!(
            serde_json::from_str::<ChartNode>(&with).expect("read"),
            chart
        );
        assert!(chart.is_valid());
    }
}
