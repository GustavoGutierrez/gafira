//! «Vincular datos» (spec 177 I2): a sheet as a table of the project, the
//! record and the fields a chart shows, and «Actualizar datos», that is seen
//! before it changes anything.

use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use egui::{RichText, Ui, Vec2};
use gafira_bulk::links::{self, Issue, Problem, Update};
use gafira_doc::msg::MsgArg;
use gafira_doc::{
    ChartCombine, ChartKind, ChartNode, DataLink, DataTable, Document, FieldType, FigureLink,
    LinkedMeasure, LinkedRecords, NodeId, NodeKind, PageId, SeriesLink,
};
use gafira_engine::Gafira;
use gafira_io_xlsx::ReadSheet;

use crate::bulk_run::Reading;
use crate::charts::plain;
use crate::icons::Icon;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// Where the file of each table is on this computer. It never goes into the
/// project (S177-11).
pub trait DataPlaces {
    fn place(&self, table: u64) -> Option<PathBuf>;
    fn keep(&self, table: u64, file: &Path);
}

type Target = (PageId, NodeId);

/// What the panel of a chart asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ask {
    /// «Vincular datos», or another record of the same table.
    Link,
    /// «Actualizar datos».
    Refresh,
    /// The same table from another file.
    Locate,
    Unlink,
}

/// What a file is read for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Want {
    New(Target),
    Again(u64),
}

enum Dialog {
    Sheet(Box<Sheet>),
    Connect(Box<Connect>),
    Review(Box<Review>),
    /// The file could not be read: its name, why, and the table it is of.
    Failed(String, String, Want),
    /// «Guardar copia para compartir».
    Share,
}

/// The links of an editor: the file being read and the dialog open.
#[derive(Default)]
pub(crate) struct Links {
    pub places: Option<Rc<dyn DataPlaces>>,
    reading: Option<(Reading, Want)>,
    open: Option<Dialog>,
}

/// What a dialog was answered.
enum Answer {
    Stay,
    Close,
    /// Another file for this.
    Pick(Want),
    Next(Dialog),
    Apply(Box<Applied>),
    Share,
}

/// Tables and charts to put in one step, and the file of a table.
struct Applied {
    tables: Vec<Arc<DataTable>>,
    charts: Vec<(PageId, NodeId, ChartNode)>,
    file: Option<(u64, PathBuf)>,
}

// ---- Words ---------------------------------------------------------------

fn said(texts: &Texts, key: &'static str, args: Vec<(&'static str, String)>) -> String {
    texts.t(&gafira_doc::msg::Message {
        key: gafira_doc::msg::MessageKey(key),
        args: args
            .into_iter()
            .map(|(k, v)| (k, MsgArg::Text(v)))
            .collect(),
    })
}

/// Today, `2026-12-26` (UTC).
fn today() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let seconds = now.map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    let day = crate::library::date(seconds);
    let parts: Vec<&str> = day.split('/').rev().collect();
    parts.join("-")
}

/// A day of a table as it is read here.
fn day(texts: &Texts, iso: &str) -> String {
    match texts.locale {
        gafira_ports::i18n::Locale::Es => {
            let parts: Vec<&str> = iso.split('-').rev().collect();
            parts.join("/")
        }
        gafira_ports::i18n::Locale::En => iso.to_owned(),
    }
}

/// An issue and what to do about it.
fn told(texts: &Texts, issue: &Issue) -> String {
    let key = match issue.problem {
        Problem::NoField => "data_link.no_field",
        Problem::NoTable => "data_link.no_table",
        Problem::EmptyKey => "data_link.empty_key",
        Problem::RepeatedKey => "data_link.repeated_key",
        Problem::NoRecord => "data_link.no_record",
        Problem::NotNumber => "data_link.not_number",
        Problem::NoTotal => "data_link.no_total",
        Problem::TooMany => "data_link.too_many",
        Problem::Negative => "data_link.negative",
        Problem::NoSum => "data_link.no_sum",
    };
    let args = vec![
        ("field", issue.field.clone()),
        ("value", issue.value.clone()),
        ("row", issue.row.map_or_else(String::new, |r| r.to_string())),
    ];
    said(texts, key, args)
}

fn issues(ui: &mut Ui, theme: &Theme, texts: &Texts, found: &[Issue]) {
    for issue in found.iter().take(5) {
        let text = RichText::new(told(texts, issue)).font(theme.font("body-sm"));
        widgets::note(ui, Icon::Warning, text, theme.c("text"));
    }
    if found.len() > 5 {
        let more = (found.len() - 5).to_string();
        small(
            ui,
            theme,
            said(texts, "data_link.more", vec![("count", more)]),
        );
    }
}

fn small(ui: &mut Ui, theme: &Theme, text: String) {
    let text = RichText::new(text)
        .font(theme.font("body-sm"))
        .color(theme.c("text.secondary"));
    ui.add(egui::Label::new(text).wrap());
}

fn heading(ui: &mut Ui, theme: &Theme, text: String) {
    ui.label(RichText::new(text).font(theme.font("h3")));
}

/// A list with its name over it; the place of the one picked.
fn choice(
    ui: &mut Ui,
    theme: &Theme,
    (id, name): (&'static str, String),
    now: &str,
    options: &[String],
) -> Option<usize> {
    let label = ui.label(RichText::new(name).font(theme.font("body-sm")));
    let mut picked = None;
    egui::ComboBox::from_id_salt(("data_link", id))
        .selected_text(now)
        .width(ui.available_width())
        .truncate()
        .show_ui(ui, |ui| {
            for (i, option) in options.iter().enumerate() {
                if ui.selectable_label(option == now, option).clicked() {
                    picked = Some(i);
                }
            }
        })
        .response
        .labelled_by(label.id);
    ui.add_space(8.0);
    picked
}

/// The names of the fields of `table`, with «none» first.
fn or_none(table: &DataTable, none: String) -> Vec<String> {
    let names = table.fields.iter().map(|f| f.name.clone());
    std::iter::once(none).chain(names).collect()
}

fn names(table: &DataTable) -> Vec<String> {
    table.fields.iter().map(|f| f.name.clone()).collect()
}

/// «Cancelar» and the main action, as every dialog has them.
fn buttons(
    ui: &mut Ui,
    theme: &Theme,
    texts: &Texts,
    (action, ready): (&'static str, bool),
) -> (bool, bool) {
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let done = ui
            .add_enabled_ui(ready, |ui| {
                widgets::primary(ui, theme, plain(texts, action)).clicked()
            })
            .inner;
        let cancel = widgets::secondary(ui, theme, plain(texts, "data_link.cancel")).clicked();
        (done, cancel)
    })
    .inner
}

// ---- A new table ---------------------------------------------------------

/// The rows of a sheet with the ones it left out, so the row `i` of the grid
/// is the row `i + 1` of the sheet.
fn whole(sheet: &ReadSheet) -> gafira_bulk::Grid {
    let mut grid = gafira_bulk::Grid::new();
    for (row, cells) in sheet.rows.iter().zip(&sheet.data) {
        grid.resize(row.saturating_sub(1).max(grid.len()), Vec::new());
        grid.push(cells.clone());
    }
    grid
}

/// The sheet of a new table: which, where its names are and what it keeps.
struct Sheet {
    target: Target,
    file: PathBuf,
    sheets: Vec<ReadSheet>,
    chosen: usize,
    grid: gafira_bulk::Grid,
    /// The row of the names, from 1.
    header: usize,
    table: DataTable,
    kept: Vec<bool>,
}

impl Sheet {
    fn new(target: Target, file: PathBuf, sheets: Vec<ReadSheet>, texts: &Texts) -> Self {
        let mut next = Self {
            target,
            file,
            sheets,
            chosen: 0,
            grid: Vec::new(),
            header: 1,
            table: DataTable::default(),
            kept: Vec::new(),
        };
        next.take(0, texts);
        next
    }

    /// Another sheet of the file.
    fn take(&mut self, index: usize, texts: &Texts) {
        let Some(sheet) = self.sheets.get(index) else {
            return;
        };
        self.chosen = index;
        self.grid = whole(sheet);
        let at = gafira_bulk::guess_header(&sheet.data).unwrap_or(0);
        self.header = sheet.rows.get(at).copied().unwrap_or(1);
        self.read(texts);
    }

    fn read(&mut self, texts: &Texts) {
        let comma = texts.locale.marks().1 == ',';
        self.table = links::table_of(&self.grid, self.header - 1, comma, &|c| {
            let letter = gafira_bulk::column_letter(c);
            said(texts, "bulk.unnamed", vec![("letter", letter)])
        });
        self.kept = vec![true; self.table.fields.len()];
    }

    /// The table of the project, with the columns kept.
    fn table(&self) -> DataTable {
        let name = |path: Option<&std::ffi::OsStr>| {
            path.map_or_else(String::new, |n| n.to_string_lossy().into_owned())
        };
        let kept = |field: &str| {
            self.table
                .field(field)
                .is_some_and(|c| self.kept.get(c) == Some(&true))
        };
        let csv = matches!(
            self.file.extension().and_then(|e| e.to_str()),
            Some("csv" | "tsv" | "CSV" | "TSV")
        );
        let mut hasher = std::hash::RandomState::new().build_hasher();
        hasher.write_usize(self.grid.len());
        DataTable {
            id: hasher.finish(),
            name: name(self.file.file_stem()),
            file: name(self.file.file_name()),
            sheet: self
                .sheets
                .get(self.chosen)
                .filter(|_| !csv)
                .map(|s| s.name.clone()),
            updated: today(),
            ..links::only(&self.table, &kept)
        }
    }

    fn show(&mut self, ui: &mut Ui, theme: &Theme, texts: &Texts) -> Answer {
        ui.set_width(620.0);
        heading(ui, theme, plain(texts, "data_link.sheet_title"));
        let file = self.file.file_name().unwrap_or_default().to_string_lossy();
        small(ui, theme, file.into_owned());
        ui.add_space(10.0);
        let mut taken = None;
        let mut again = false;
        let several = self.sheets.len() > 1;
        let first = usize::from(several);
        ui.columns(2 + first, |sides| {
            if several {
                let all: Vec<String> = self.sheets.iter().map(|s| s.name.clone()).collect();
                let name = plain(texts, "data_link.sheet");
                taken = choice(
                    &mut sides[0],
                    theme,
                    ("sheet", name),
                    &all[self.chosen],
                    &all,
                );
            }
            let ui = &mut sides[first];
            let label = ui
                .label(RichText::new(plain(texts, "data_link.header")).font(theme.font("body-sm")));
            let most = self.grid.len().max(1);
            again = ui
                .add(egui::DragValue::new(&mut self.header).range(1..=most))
                .labelled_by(label.id)
                .changed();
            let marks = [
                plain(texts, "data_link.comma"),
                plain(texts, "data_link.point"),
            ];
            let name = plain(texts, "data_link.decimals");
            let now = marks[usize::from(!self.table.comma)].clone();
            if let Some(i) = choice(
                &mut sides[first + 1],
                theme,
                ("decimals", name),
                &now,
                &marks,
            ) {
                self.table.comma = i == 0;
            }
        });
        if let Some(index) = taken {
            self.take(index, texts);
        } else if again {
            self.read(texts);
        }
        small(ui, theme, plain(texts, "data_link.columns"));
        self.preview(ui, theme, texts);
        ui.add_space(8.0);
        let (first, last) = (
            self.table.records.first().map_or(0, |r| r.row),
            self.table.records.last().map_or(0, |r| r.row),
        );
        let range = vec![
            ("count", self.table.records.len().to_string()),
            ("first", first.to_string()),
            ("last", last.to_string()),
        ];
        small(ui, theme, said(texts, "data_link.range", range));
        ui.add_space(8.0);
        let none = plain(texts, "data_link.no_key");
        let options = or_none(&self.table, none.clone());
        let now = self.table.key.clone().unwrap_or(none);
        let name = plain(texts, "data_link.key_column");
        if let Some(i) = choice(ui, theme, ("key", name), &now, &options) {
            self.table.key = (i > 0).then(|| options[i].clone());
            // The key goes with what it names.
            if let Some(kept) = i.checked_sub(1).and_then(|c| self.kept.get_mut(c)) {
                *kept = true;
            }
        }
        let table = self.table();
        let mut wrong = table
            .key
            .as_ref()
            .map_or_else(Vec::new, |key| links::key_issues(&table, key));
        if table.records.len() > DataTable::MAX_RECORDS {
            wrong.push(Issue {
                problem: Problem::TooMany,
                row: None,
                field: String::new(),
                value: DataTable::MAX_RECORDS.to_string(),
            });
        }
        issues(ui, theme, texts, &wrong);
        if table.records.is_empty() {
            let text = RichText::new(plain(texts, "data_link.no_records"));
            let text = text.font(theme.font("body-sm"));
            widgets::note(ui, Icon::Warning, text, theme.c("text"));
        }
        let ready = wrong.is_empty() && !table.records.is_empty() && table.is_valid();
        match buttons(ui, theme, texts, ("data_link.next", ready)) {
            (true, _) => {
                let new = Some((table, self.file.clone()));
                Answer::Next(Dialog::Connect(Box::new(Connect::new(self.target, new))))
            }
            (_, true) => Answer::Close,
            _ => Answer::Stay,
        }
    }

    /// The first records, under the name and the kind of each column.
    fn preview(&mut self, ui: &mut Ui, theme: &Theme, texts: &Texts) {
        let kinds = [FieldType::Text, FieldType::Number, FieldType::Date];
        egui::ScrollArea::horizontal()
            .id_salt("data_link.preview")
            .show(ui, |ui| {
                egui::Grid::new("data_link.grid")
                    .striped(true)
                    .spacing(Vec2::new(16.0, 6.0))
                    .show(ui, |ui| {
                        for (field, kept) in self.table.fields.iter().zip(&mut self.kept) {
                            ui.checkbox(kept, &field.name)
                                .on_hover_text(plain(texts, "data_link.keep_hint"));
                        }
                        ui.end_row();
                        for (c, field) in self.table.fields.iter_mut().enumerate() {
                            egui::ComboBox::from_id_salt(("data_link.kind", c))
                                .selected_text(plain(texts, kind_key(field.kind)))
                                .show_ui(ui, |ui| {
                                    for kind in kinds {
                                        let name = plain(texts, kind_key(kind));
                                        ui.selectable_value(&mut field.kind, kind, name);
                                    }
                                });
                        }
                        ui.end_row();
                        for record in self.table.records.iter().take(5) {
                            for cell in &record.cells {
                                let short: String = cell.chars().take(24).collect();
                                ui.label(RichText::new(short).font(theme.font("body-sm")));
                            }
                            ui.end_row();
                        }
                    });
            });
    }
}

fn kind_key(kind: FieldType) -> &'static str {
    match kind {
        FieldType::Text => "data_link.type_text",
        FieldType::Number => "data_link.type_number",
        FieldType::Date => "data_link.type_date",
    }
}

// ---- What a chart shows --------------------------------------------------

/// The table, the record and the fields of a chart.
struct Connect {
    target: Target,
    /// A table that is not in the project yet, and its file.
    new: Option<(DataTable, PathBuf)>,
    link: Option<DataLink>,
    preview: Option<(u64, egui::TextureHandle)>,
}

/// The first field of numbers that is not taken, one called like `words`
/// before any.
fn number_field(table: &DataTable, words: &[&str], taken: &[&str], any: bool) -> Option<String> {
    let free = |f: &&gafira_doc::TableField| {
        f.kind == FieldType::Number && !taken.contains(&f.name.as_str())
    };
    let numbers = || table.fields.iter().filter(free);
    let like = |f: &&gafira_doc::TableField| {
        let name = f.name.to_lowercase();
        words.iter().any(|w| name.contains(w))
    };
    let first = || any.then(|| numbers().next()).flatten();
    numbers().find(like).or_else(first).map(|f| f.name.clone())
}

/// The field that names the departments, for a map.
fn regions_field(chart: &ChartNode, table: &DataTable) -> Option<String> {
    if chart.kind != ChartKind::Map {
        return None;
    }
    let map = gafira_chart::chart_map(chart)?;
    let named = |c: usize| {
        let cells = table.records.iter().filter_map(|r| r.cells.get(c));
        cells
            .filter(|w| gafira_chart::region(map, w).is_some())
            .count()
    };
    let counts = table.fields.iter().enumerate().map(|(c, f)| (named(c), f));
    let best = counts.rev().max_by_key(|(count, _)| *count)?;
    (best.0 > 0).then(|| best.1.name.clone())
}

/// What `chart` most likely shows of `table`.
pub(crate) fn proposal(chart: &ChartNode, table: &DataTable) -> DataLink {
    const TOTALS: [&str; 6] = ["meta", "goal", "total", "objetivo", "target", "máx"];
    let key = table.key.clone();
    let key = key.unwrap_or_else(|| {
        table
            .fields
            .first()
            .map_or_else(String::new, |f| f.name.clone())
    });
    if chart.figure().is_none() {
        let key = regions_field(chart, table).unwrap_or(key);
        let numbers = table
            .fields
            .iter()
            .filter(|f| f.kind == FieldType::Number && f.name != key);
        let most = if chart.kind == ChartKind::HeatMap {
            gafira_doc::ChartNode::MAX_COLUMNS - 1
        } else {
            1
        };
        return DataLink::Series(SeriesLink {
            table: table.id,
            values: numbers.take(most).map(|f| f.name.clone()).collect(),
            labels: key,
        });
    }
    let free = table
        .fields
        .iter()
        .find(|f| {
            let name = f.name.to_lowercase();
            f.kind == FieldType::Number && !TOTALS.iter().any(|w| name.contains(w))
        })
        .map(|f| f.name.clone());
    let value = free
        .or_else(|| number_field(table, &[], &[], true))
        .unwrap_or_default();
    let compared = matches!(chart.kind, ChartKind::ResultCard | ChartKind::Comparison);
    let total = (!compared)
        .then(|| number_field(table, &TOTALS, &[&value], false))
        .flatten();
    let first = table
        .field(&key)
        .and_then(|c| table.records.first().map(|r| r.cells[c].trim().to_owned()))
        .unwrap_or_default();
    DataLink::Figure(FigureLink {
        table: table.id,
        records: LinkedRecords::One {
            field: key,
            key: first,
        },
        value,
        measure: LinkedMeasure::Total(total),
        goal: None,
        reference: None,
    })
}

/// `chart` linked, called as its record while nobody gave it a name. The
/// goal and the reference of the sample do not stay beside real data.
fn joined(
    chart: &ChartNode,
    link: &DataLink,
    table: &DataTable,
    texts: &Texts,
) -> Result<ChartNode, Vec<Issue>> {
    let mut chart = chart.clone();
    let sample = crate::figures::sample(chart.kind, texts);
    if let Some(figure) = &mut chart.indicator
        && chart.link.is_none()
        && figure.value == sample.value
        && figure.label == sample.label
    {
        figure.goal = figure.goal.filter(|v| Some(*v) != sample.goal);
        figure.reference = figure.reference.filter(|v| Some(*v) != sample.reference);
    }
    let mut next = links::linked(&chart, link, table)?;
    let was = chart.link.as_deref().and_then(record_of);
    if let (Some(key), Some(figure)) = (record_of(link), &mut next.indicator)
        && (figure.label == sample.label
            || figure.label.is_empty()
            || Some(figure.label.as_str()) == was)
    {
        key.clone_into(&mut figure.label);
    }
    Ok(next)
}

/// The key of the record a link shows.
fn record_of(link: &DataLink) -> Option<&str> {
    match link {
        DataLink::Figure(FigureLink {
            records: LinkedRecords::One { key, .. },
            ..
        }) => Some(key),
        _ => None,
    }
}

impl Connect {
    fn new(target: Target, new: Option<(DataTable, PathBuf)>) -> Self {
        Self {
            target,
            new,
            link: None,
            preview: None,
        }
    }

    fn show(&mut self, ui: &mut Ui, theme: &Theme, texts: &Texts, document: &Document) -> Answer {
        let Some(chart) = chart_at(document, self.target) else {
            return Answer::Close;
        };
        let mut tables: Vec<Arc<DataTable>> = document.tables().to_vec();
        if let Some((table, _)) = &self.new {
            tables.push(Arc::new(table.clone()));
        }
        // The new table first, then the one of the chart.
        let now = self.link.as_ref().or(chart.link.as_deref());
        let new = self.new.as_ref().filter(|_| self.link.is_none());
        let id = new
            .map(|(t, _)| t.id)
            .or_else(|| now.map(DataLink::table))
            .filter(|id| tables.iter().any(|t| t.id == *id));
        let Some(mut table) = tables
            .iter()
            .find(|t| id.is_none_or(|id| t.id == id))
            .cloned()
        else {
            return Answer::Pick(Want::New(self.target));
        };
        ui.set_width(620.0);
        heading(ui, theme, plain(texts, "data_link.connect_title"));
        ui.add_space(10.0);
        let mut answer = Answer::Stay;
        let mut link = self
            .link
            .clone()
            .or_else(|| chart.link.as_deref().cloned())
            .filter(|l| l.table() == table.id)
            .unwrap_or_else(|| proposal(&chart, &table));
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(300.0);
                let mut all: Vec<String> = tables.iter().map(|t| t.name.clone()).collect();
                all.push(plain(texts, "data_link.other_sheet"));
                let name = plain(texts, "data_link.table");
                if let Some(i) = choice(ui, theme, ("table", name), &table.name, &all) {
                    match tables.get(i) {
                        Some(picked) if picked.id != table.id => {
                            table = Arc::clone(picked);
                            link = proposal(&chart, &table);
                        }
                        Some(_) => {}
                        None => answer = Answer::Pick(Want::New(self.target)),
                    }
                }
                match &mut link {
                    DataLink::Figure(link) => figure(ui, theme, texts, (chart.kind, &table), link),
                    DataLink::Series(link) => series(ui, theme, texts, &table, link),
                }
            });
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.set_width(300.0);
                self.picture(ui, theme, texts, (&chart, &link, &table), document);
            });
        });
        let found = joined(&chart, &link, &table, texts);
        if let Err(wrong) = &found {
            issues(ui, theme, texts, wrong);
        }
        if let Ok(next) = &found {
            crate::shades_panel::unmatched(ui, theme, texts, next);
        }
        let ready = found.is_ok() && link.is_valid();
        self.link = Some(link);
        match buttons(ui, theme, texts, ("data_link.link", ready)) {
            (true, _) => {
                let Ok(next) = found else {
                    return Answer::Stay;
                };
                let file = self
                    .new
                    .as_ref()
                    .filter(|(t, _)| t.id == table.id)
                    .map(|(t, file)| (t.id, file.clone()));
                if file.is_none() {
                    tables.retain(|t| document.table(t.id).is_some());
                }
                Answer::Apply(Box::new(Applied {
                    tables,
                    charts: vec![(self.target.0, self.target.1, next)],
                    file,
                }))
            }
            (_, true) => Answer::Close,
            _ => answer,
        }
    }

    /// How the chart will look, and the same in words.
    fn picture(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        texts: &Texts,
        (chart, link, table): (&ChartNode, &DataLink, &DataTable),
        document: &Document,
    ) {
        small(ui, theme, plain(texts, "data_link.preview"));
        let (rect, _) = ui.allocate_exact_size(Vec2::new(300.0, 220.0), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, theme.radius_md(), egui::Color32::WHITE);
        let line = egui::Stroke::new(1.0, theme.c("border"));
        painter.rect_stroke(rect, theme.radius_md(), line, egui::StrokeKind::Inside);
        let Ok(next) = joined(chart, link, table, texts) else {
            return;
        };
        let size = document
            .page(self.target.0)
            .and_then(|p| p.node(self.target.1))
            .map_or((300.0, 220.0), |n| (n.base.placement.w, n.base.placement.h));
        let key = crate::charts::key(&next, (size.0.to_bits(), size.1.to_bits()));
        if self.preview.as_ref().is_none_or(|(of, _)| *of != key) {
            // Sizes of a page: the cast loses nothing seen.
            let k = (600.0 / size.0.max(size.1)) as f32;
            self.preview = crate::charts::image(&next, size, k).map(|pixels| {
                let options = egui::TextureOptions::LINEAR;
                (key, ui.ctx().load_texture("data-link", pixels, options))
            });
        }
        if let Some((_, texture)) = &self.preview {
            let (size, room) = (texture.size_vec2(), rect.shrink(8.0));
            let k = (room.width() / size.x).min(room.height() / size.y);
            let place = egui::Rect::from_center_size(rect.center(), size * k);
            let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0));
            painter.image(texture.id(), place, uv, egui::Color32::WHITE);
        }
        if let Some(spoken) = gafira_chart::spoken(&next) {
            ui.add_space(6.0);
            small(ui, theme, spoken);
        }
    }
}

/// The record, the value and what it is measured with.
fn figure(
    ui: &mut Ui,
    theme: &Theme,
    texts: &Texts,
    (kind, table): (ChartKind, &DataTable),
    link: &mut FigureLink,
) {
    let t = |key: &'static str| plain(texts, key);
    let how = |records: &LinkedRecords| match records {
        LinkedRecords::One { .. } => 0,
        LinkedRecords::All(ChartCombine::Sum) => 1,
        LinkedRecords::All(ChartCombine::Mean) => 2,
        LinkedRecords::All(_) => 3,
    };
    let ways = [
        "data_link.one",
        "data_link.sum",
        "data_link.mean",
        "data_link.count",
    ]
    .map(t);
    let now = &ways[how(&link.records)];
    if let Some(i) = choice(ui, theme, ("records", t("data_link.records")), now, &ways) {
        link.records = match i {
            0 => {
                let field = table
                    .key
                    .clone()
                    .or_else(|| names(table).into_iter().next());
                let field = field.unwrap_or_default();
                let key = keys(table, &field).into_iter().next().unwrap_or_default();
                LinkedRecords::One { field, key }
            }
            1 => LinkedRecords::All(ChartCombine::Sum),
            2 => LinkedRecords::All(ChartCombine::Mean),
            _ => LinkedRecords::All(ChartCombine::Count),
        };
    }
    if let LinkedRecords::One { field, key } = &mut link.records {
        let all = keys(table, field);
        if let Some(i) = choice(ui, theme, ("record", field.clone()), key, &all) {
            key.clone_from(&all[i]);
        }
    }
    let fields = names(table);
    if let Some(i) = choice(
        ui,
        theme,
        ("value", t("infographic.value")),
        &link.value,
        &fields,
    ) {
        link.value.clone_from(&fields[i]);
    }
    let compared = matches!(kind, ChartKind::ResultCard | ChartKind::Comparison);
    let maybe =
        |ui: &mut Ui, id, name: &'static str, none: &'static str, now: &mut Option<String>| {
            let options = or_none(table, t(none));
            let shown = now.clone().unwrap_or_else(|| t(none));
            if let Some(i) = choice(ui, theme, (id, t(name)), &shown, &options) {
                *now = (i > 0).then(|| options[i].clone());
            }
        };
    if compared {
        let none = "data_link.by_hand";
        maybe(
            ui,
            "reference",
            "infographic.reference",
            none,
            &mut link.reference,
        );
        return;
    }
    // «72 of 100» or «72 %»: one or the other.
    let measures = ["data_link.of_total", "data_link.percent", "data_link.share"].map(t);
    let now = match link.measure {
        LinkedMeasure::Total(_) => 0,
        LinkedMeasure::Percent => 1,
        LinkedMeasure::Share => 2,
    };
    let name = t("data_link.measure");
    if let Some(i) = choice(ui, theme, ("measure", name), &measures[now], &measures)
        && i != now
    {
        link.measure = [
            LinkedMeasure::Total(None),
            LinkedMeasure::Percent,
            LinkedMeasure::Share,
        ][i]
            .clone();
    }
    if let LinkedMeasure::Total(total) = &mut link.measure {
        maybe(ui, "total", "infographic.total", "data_link.by_hand", total);
    }
    if kind != ChartKind::Pictogram {
        maybe(
            ui,
            "goal",
            "infographic.goal",
            "data_link.by_hand",
            &mut link.goal,
        );
    }
}

/// The keys of the records, as many as a list shows.
fn keys(table: &DataTable, field: &str) -> Vec<String> {
    let Some(c) = table.field(field) else {
        return Vec::new();
    };
    let cells = table.records.iter().map(|r| r.cells[c].trim().to_owned());
    cells.filter(|k| !k.is_empty()).take(1000).collect()
}

/// The categories and the columns of numbers.
fn series(ui: &mut Ui, theme: &Theme, texts: &Texts, table: &DataTable, link: &mut SeriesLink) {
    let fields = names(table);
    let name = plain(texts, "data_link.categories");
    if let Some(i) = choice(ui, theme, ("labels", name), &link.labels, &fields) {
        link.labels.clone_from(&fields[i]);
        link.values.retain(|v| *v != fields[i]);
    }
    small(ui, theme, plain(texts, "data_link.values"));
    egui::ScrollArea::vertical()
        .id_salt("data_link.values")
        .max_height(200.0)
        .show(ui, |ui| {
            for name in fields.iter().filter(|name| **name != link.labels) {
                let mut on = link.values.contains(name);
                if ui.checkbox(&mut on, name).changed() {
                    link.values.retain(|v| v != name);
                    if on {
                        link.values.push(name.clone());
                    }
                }
            }
        });
}

// ---- An update -----------------------------------------------------------

/// A table read again: what changes, or why it cannot.
struct Review {
    id: u64,
    file: PathBuf,
    grid: gafira_bulk::Grid,
    /// The names the sheet has now that the table does not.
    new_names: Vec<String>,
    /// The field that is missing and what it is called now.
    renames: Vec<(String, String)>,
    missing: Vec<String>,
    found: Result<Update, Vec<Issue>>,
}

impl Review {
    fn new(document: &Document, id: u64, file: PathBuf, sheet: &ReadSheet) -> Option<Self> {
        let table = document.table(id)?;
        let grid = whole(sheet);
        let mut next = Self {
            id,
            file,
            new_names: links::new_names(table, &grid),
            grid,
            renames: Vec::new(),
            missing: Vec::new(),
            found: Err(Vec::new()),
        };
        next.work_out(document);
        if let Err(wrong) = &next.found {
            let missing = wrong.iter().filter(|i| i.problem == Problem::NoField);
            next.missing = missing.map(|i| i.field.clone()).collect();
        }
        Some(next)
    }

    fn work_out(&mut self, document: &Document) {
        let Some(table) = document.table(self.id) else {
            return;
        };
        let read = links::read_again(table, &self.grid, &self.renames, &today());
        self.found = read.and_then(|mut next| {
            let name = self.file.file_name().unwrap_or_default();
            next.file = name.to_string_lossy().into_owned();
            let mut found = links::update(document, next, &self.renames)?;
            // The colour of each name goes with it (S177-13).
            for (page, node, chart) in &mut found.charts {
                if let Some(was) = chart_at(document, (*page, *node)) {
                    gafira_chart::follow_colors(&was, chart);
                }
            }
            Ok(found)
        });
    }

    fn show(&mut self, ui: &mut Ui, theme: &Theme, texts: &Texts, document: &Document) -> Answer {
        ui.set_width(480.0);
        heading(ui, theme, plain(texts, "data_link.review_title"));
        let file = self.file.file_name().unwrap_or_default().to_string_lossy();
        small(ui, theme, file.into_owned());
        ui.add_space(10.0);
        let mut again = false;
        for field in &self.missing {
            let none = plain(texts, "data_link.pick_column");
            let mut options = vec![none.clone()];
            options.extend(self.new_names.iter().cloned());
            let now = self.renames.iter().find(|(old, _)| old == field);
            let now = now.map_or(none, |(_, new)| new.clone());
            let name = said(texts, "data_link.renamed", vec![("field", field.clone())]);
            let picked = ui.push_id(field, |ui| {
                choice(ui, theme, ("rename", name), &now, &options)
            });
            if let Some(i) = picked.inner {
                self.renames.retain(|(old, _)| old != field);
                if i > 0 {
                    self.renames.push((field.clone(), options[i].clone()));
                }
                again = true;
            }
        }
        if again {
            self.work_out(document);
        }
        match &self.found {
            Err(wrong) => {
                small(ui, theme, plain(texts, "data_link.nothing_changed"));
                issues(ui, theme, texts, wrong);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let other = plain(texts, "data_link.locate");
                    if widgets::secondary(ui, theme, other).clicked() {
                        return Answer::Pick(Want::Again(self.id));
                    }
                    let close = plain(texts, "data_link.close");
                    if widgets::secondary(ui, theme, close).clicked() {
                        return Answer::Close;
                    }
                    Answer::Stay
                })
                .inner
            }
            Ok(found) => {
                let c = &found.changes;
                let mut same = found.charts.is_empty();
                for (key, list) in [
                    ("data_link.added", &c.added),
                    ("data_link.changed", &c.changed),
                    ("data_link.removed", &c.removed),
                ] {
                    if list.is_empty() {
                        continue;
                    }
                    same = false;
                    let mut names: Vec<&str> = list.iter().take(6).map(String::as_str).collect();
                    if list.len() > 6 {
                        names.push("…");
                    }
                    let args = vec![
                        ("count", list.len().to_string()),
                        ("names", names.join(", ")),
                    ];
                    let text = RichText::new(said(texts, key, args)).font(theme.font("body"));
                    ui.add(egui::Label::new(text).wrap());
                    ui.add_space(4.0);
                }
                if same {
                    small(ui, theme, plain(texts, "data_link.same"));
                } else {
                    let count = found.charts.len().to_string();
                    let args = vec![("count", count)];
                    small(ui, theme, said(texts, "data_link.affected", args));
                    for (page, node, chart) in found.charts.iter().take(8) {
                        if let Some(was) = chart_at(document, (*page, *node)) {
                            small(ui, theme, change(&was, chart));
                            crate::shades_panel::unmatched(ui, theme, texts, chart);
                        }
                    }
                }
                match buttons(ui, theme, texts, ("data_link.apply", true)) {
                    (true, _) => Answer::Apply(Box::new(Applied {
                        tables: found.tables.clone(),
                        charts: found.charts.clone(),
                        file: Some((self.id, self.file.clone())),
                    })),
                    (_, true) => Answer::Close,
                    _ => Answer::Stay,
                }
            }
        }
    }
}

/// «Norte: 72 → 90», or the title of a chart of several.
fn change(was: &ChartNode, next: &ChartNode) -> String {
    match (was.figure(), next.figure()) {
        (Some(was), Some(next)) => {
            let said = |figure: &gafira_doc::Indicator| {
                figure.value.map_or_else(
                    || figure.words.no_data.clone(),
                    |v| gafira_chart::amount(figure, v),
                )
            };
            format!("{}: {} → {}", next.label, said(was), said(next))
        }
        _ => next.cells.first().cloned().unwrap_or_default(),
    }
}

// ---- The editor ----------------------------------------------------------

fn chart_at(document: &Document, (page, node): Target) -> Option<ChartNode> {
    match &document.page(page)?.node(node)?.kind {
        NodeKind::Chart(chart) => Some((**chart).clone()),
        _ => None,
    }
}

/// The sheet of `table` among the ones of its file.
fn sheet_of<'a>(table: &DataTable, sheets: &'a [ReadSheet]) -> Option<&'a ReadSheet> {
    let named = sheets
        .iter()
        .find(|s| Some(&s.name) == table.sheet.as_ref());
    named.or_else(|| sheets.first().filter(|_| sheets.len() == 1))
}

impl Links {
    /// What the panel of the chart at `target` asked.
    pub fn ask(
        &mut self,
        engine: &mut Gafira,
        (target, ask): (Target, Ask),
        texts: &Texts,
        pick: &dyn Fn() -> Option<PathBuf>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) {
        let Some(document) = engine.edit().document() else {
            return;
        };
        let Some(chart) = chart_at(&document, target) else {
            return;
        };
        let table = chart.link.as_deref().map(DataLink::table);
        match (ask, table) {
            (Ask::Link, _) if !document.tables().is_empty() => {
                self.open = Some(Dialog::Connect(Box::new(Connect::new(target, None))));
            }
            (Ask::Link, _) => self.pick(Want::New(target), texts, pick, wake),
            (Ask::Refresh, Some(id)) => {
                let place = self.places.as_ref().and_then(|p| p.place(id));
                match place.filter(|file| file.is_file()) {
                    Some(file) => self.read(file, Want::Again(id), texts, wake),
                    None => {
                        let found = document.table(id);
                        let file = found.map_or_else(String::new, |t| t.file.clone());
                        let args = vec![
                            ("file", file.clone()),
                            (
                                "day",
                                found.map_or_else(String::new, |t| day(texts, &t.updated)),
                            ),
                        ];
                        let why = said(texts, "data_link.no_file", args);
                        self.open = Some(Dialog::Failed(file, why, Want::Again(id)));
                    }
                }
            }
            (Ask::Locate, Some(id)) => self.pick(Want::Again(id), texts, pick, wake),
            (Ask::Unlink, Some(id)) => {
                let mut next = chart;
                next.link = None;
                // A table nothing shows does not stay in the project.
                let used = links::charts_of(&document, id)
                    .iter()
                    .any(|(page, node, _)| (*page, *node) != target);
                let tables = document.tables().iter();
                let tables = tables.filter(|t| used || t.id != id).cloned().collect();
                self.apply(
                    engine,
                    Applied {
                        tables,
                        charts: vec![(target.0, target.1, next)],
                        file: None,
                    },
                );
            }
            _ => {}
        }
    }

    /// «Guardar copia para compartir» says first what it leaves out.
    pub fn share(&mut self) {
        self.open = Some(Dialog::Share);
    }

    fn pick(
        &mut self,
        want: Want,
        texts: &Texts,
        pick: &dyn Fn() -> Option<PathBuf>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) {
        if let Some(file) = pick() {
            self.read(file, want, texts, wake);
        }
    }

    fn read(
        &mut self,
        file: PathBuf,
        want: Want,
        texts: &Texts,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) {
        let marks = (crate::sheets::marks(texts), true);
        self.open = None;
        self.reading = Some((Reading::start(file, marks, wake), want));
    }

    /// Takes the file read, once it was.
    pub fn poll(&mut self, texts: &Texts, document: Option<&Document>) {
        let Some(found) = self.reading.as_ref().and_then(|(r, _)| r.poll()) else {
            return;
        };
        let Some((reading, want)) = self.reading.take() else {
            return;
        };
        let file = reading.path;
        let name = file.file_name().unwrap_or_default();
        let name = name.to_string_lossy().into_owned();
        self.open = match (found, want) {
            (Err(failure), _) => Some(Dialog::Failed(name, texts.t(&failure.message()), want)),
            (Ok(sheets), Want::New(target)) => Some(Dialog::Sheet(Box::new(Sheet::new(
                target, file, sheets, texts,
            )))),
            (Ok(sheets), Want::Again(id)) => {
                let table = document.and_then(|d| d.table(id));
                let review = table
                    .and_then(|t| sheet_of(t, &sheets))
                    .zip(document)
                    .and_then(|(sheet, d)| Review::new(d, id, file, sheet));
                Some(match review {
                    Some(review) => Dialog::Review(Box::new(review)),
                    None => {
                        let sheet = table.and_then(|t| t.sheet.clone()).unwrap_or_default();
                        let args = vec![("sheet", sheet)];
                        Dialog::Failed(name, said(texts, "data_link.no_sheet", args), want)
                    }
                })
            }
        };
    }

    /// The dialog open; whether a copy to share was asked for.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        engine: &mut Gafira,
        (theme, texts): (&Theme, &Texts),
        pick: &dyn Fn() -> Option<PathBuf>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> bool {
        let document = engine.edit().document();
        self.poll(texts, document.as_deref());
        if self.reading.is_some() {
            let modal = widgets::dialog(ctx, theme, "data_link.reading").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(plain(texts, "data_link.reading"));
                });
            });
            // Escape stops waiting for it.
            if modal.should_close() {
                self.reading = None;
            }
            return false;
        }
        let (Some(open), Some(document)) = (self.open.as_mut(), document) else {
            return false;
        };
        let modal = widgets::dialog(ctx, theme, "data_link").show(ctx, |ui| match open {
            Dialog::Sheet(sheet) => sheet.show(ui, theme, texts),
            Dialog::Connect(connect) => connect.show(ui, theme, texts, &document),
            Dialog::Review(review) => review.show(ui, theme, texts, &document),
            Dialog::Failed(file, why, want) => failed(ui, theme, texts, (file, why, *want)),
            Dialog::Share => share(ui, theme, texts),
        });
        let answer = match modal.inner {
            Answer::Stay if modal.should_close() => Answer::Close,
            answer => answer,
        };
        match answer {
            Answer::Stay => {}
            Answer::Close => self.open = None,
            Answer::Next(next) => self.open = Some(next),
            Answer::Pick(want) => self.pick(want, texts, pick, wake),
            Answer::Apply(applied) => {
                self.open = None;
                self.apply(engine, *applied);
            }
            Answer::Share => {
                self.open = None;
                return true;
            }
        }
        false
    }

    /// Puts the tables and the charts in one step (S177-10).
    fn apply(&self, engine: &mut Gafira, applied: Applied) {
        let mut commands: Vec<Box<dyn gafira_edit::Command>> =
            vec![Box::new(gafira_edit::SetTables::new(applied.tables))];
        for (page, node, chart) in applied.charts {
            let property = gafira_edit::Property::Chart(Box::new(chart));
            let command = gafira_edit::SetProperty::new(page, vec![node], property, None);
            commands.push(Box::new(command));
        }
        let label = gafira_doc::msg::MessageKey("edit.set_tables");
        let step = gafira_edit::Transaction::new(label, commands);
        match engine.edit().execute(Box::new(step)) {
            Ok(_) => {
                if let (Some(places), Some((id, file))) = (&self.places, applied.file) {
                    places.keep(id, &file);
                }
            }
            Err(error) => eprintln!("linked data: {error}"),
        }
    }
}

fn failed(
    ui: &mut Ui,
    theme: &Theme,
    texts: &Texts,
    (file, why, want): (&str, &str, Want),
) -> Answer {
    ui.set_width(440.0);
    heading(ui, theme, plain(texts, "data_link.failed_title"));
    small(ui, theme, file.to_owned());
    ui.add_space(10.0);
    ui.add(egui::Label::new(RichText::new(why).font(theme.font("body"))).wrap());
    match buttons(ui, theme, texts, ("data_link.locate", true)) {
        (true, _) => Answer::Pick(want),
        (_, true) => Answer::Close,
        _ => Answer::Stay,
    }
}

fn share(ui: &mut Ui, theme: &Theme, texts: &Texts) -> Answer {
    ui.set_width(460.0);
    heading(ui, theme, plain(texts, "data_link.share_title"));
    ui.add_space(10.0);
    for key in ["data_link.share_out", "data_link.share_stays"] {
        let text = RichText::new(plain(texts, key)).font(theme.font("body"));
        ui.add(egui::Label::new(text).wrap());
        ui.add_space(6.0);
    }
    match buttons(ui, theme, texts, ("data_link.share_save", true)) {
        (true, _) => Answer::Share,
        (_, true) => Answer::Close,
        _ => Answer::Stay,
    }
}

/// The data of a chart in its panel: linked to what, since when, and what can
/// be done; whether it is linked.
pub(crate) fn section(
    ui: &mut Ui,
    theme: &Theme,
    texts: &Texts,
    (link, table): (Option<&DataLink>, Option<&DataTable>),
    ask: &mut Option<Ask>,
) {
    let button = |ui: &mut Ui, key: &'static str, what: Ask, ask: &mut Option<Ask>| {
        if widgets::quiet(ui, theme, plain(texts, key)).clicked() {
            *ask = Some(what);
        }
    };
    let Some(link) = link else {
        button(ui, "data_link.link", Ask::Link, ask);
        ui.add_space(10.0);
        return;
    };
    let line = match (table, record_of(link)) {
        (None, _) => plain(texts, "data_link.no_table"),
        (Some(t), Some(key)) => {
            let args = vec![("file", t.file.clone()), ("key", key.to_owned())];
            said(texts, "data_link.linked_record", args)
        }
        (Some(t), None) => said(texts, "data_link.linked", vec![("file", t.file.clone())]),
    };
    ui.add(egui::Label::new(RichText::new(line).font(theme.font("body"))).wrap());
    if let Some(table) = table {
        let args = vec![("day", day(texts, &table.updated))];
        small(ui, theme, said(texts, "data_link.since", args));
    }
    ui.add_space(6.0);
    // Two and two: the names are long in some languages.
    if table.is_some() {
        ui.horizontal(|ui| {
            button(ui, "data_link.refresh", Ask::Refresh, ask);
            button(ui, "data_link.locate", Ask::Locate, ask);
        });
    }
    ui.horizontal(|ui| {
        button(ui, "data_link.change", Ask::Link, ask);
        button(ui, "data_link.unlink", Ask::Unlink, ask);
    });
    ui.add_space(12.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_ports::i18n::Locale;

    const MONTH_1: &str = "region,ventas,meta\nNorte,72,100\nSur,45,60\n";
    const MONTH_2: &str = "region,ventas,meta\nSur,48,60\nNorte,90,100\n";

    fn sheet(csv: &str) -> Vec<ReadSheet> {
        let reach = gafira_io_xlsx::Reach {
            exact: true,
            ..gafira_io_xlsx::Reach::default()
        };
        vec![gafira_io_xlsx::read_csv_reach(csv.as_bytes(), "mes", reach).expect("reads")]
    }

    /// A project with a ring on its page, and where the ring is.
    fn ring(engine: &mut Gafira, texts: &Texts) -> Target {
        crate::shell::start(engine, crate::format::StartFormat::Social).expect("a document");
        let page = engine.edit().document().expect("a document").pages()[0].id;
        let template = crate::chart_templates::TEMPLATES
            .iter()
            .find(|t| t.kind == ChartKind::ProgressRing && t.key.starts_with("infographic"))
            .expect("the ring");
        let chart = template.chart(texts);
        let spec = crate::chart_templates::spec(chart, (1000.0, 1000.0), None, String::new());
        let insert = gafira_edit::InsertNodes::new(page, None, 0, vec![spec]);
        engine.edit().execute(Box::new(insert)).expect("inserts");
        let document = engine.edit().document().expect("a document");
        (page, document.pages()[0].roots[0])
    }

    fn shown(engine: &mut Gafira, target: Target) -> (Option<f64>, f64, String) {
        let document = engine.edit().document().expect("a document");
        let chart = chart_at(&document, target).expect("a chart");
        let figure = chart.figure().expect("a figure").clone();
        (figure.value, figure.max, figure.label)
    }

    /// The ring at `target` linked to the record `key` of `table`.
    fn link(engine: &mut Gafira, links: &Links, target: Target, key: &str, new: &DataTable) {
        let texts = Texts::new(Locale::Es);
        let document = engine.edit().document().expect("a document");
        let chart = chart_at(&document, target).expect("a chart");
        let mut link = proposal(&chart, new);
        if let DataLink::Figure(FigureLink {
            records: LinkedRecords::One { key: record, .. },
            ..
        }) = &mut link
        {
            key.clone_into(record);
        }
        let next = joined(&chart, &link, new, &texts).expect("links");
        links.apply(
            engine,
            Applied {
                tables: vec![Arc::new(new.clone())],
                charts: vec![(target.0, target.1, next)],
                file: None,
            },
        );
    }

    // S177-09, S177-10: the whole example: month 1, a page for Sur, month 2
    // in another order, undo, and a sheet with a mistake.
    #[test]
    fn s177_10_a_month_after_another() {
        let texts = Texts::new(Locale::Es);
        let mut engine = crate::editor::tests::engine();
        let norte = ring(&mut engine, &texts);
        let links = Links::default();
        let file = PathBuf::from("mes-1.csv");
        let table = Sheet::new(norte, file, sheet(MONTH_1), &texts).table();
        assert_eq!((table.name.as_str(), table.header), ("mes-1", 1));
        let goal = |engine: &mut Gafira| {
            let document = engine.edit().document().expect("a document");
            chart_at(&document, norte).and_then(|c| c.indicator?.goal)
        };
        assert_eq!(goal(&mut engine), Some(80.0), "the sample has one");
        link(&mut engine, &links, norte, "Norte", &table);
        assert_eq!(
            shown(&mut engine, norte),
            (Some(72.0), 100.0, "Norte".into())
        );
        assert_eq!(goal(&mut engine), None, "that does not stay");

        // The page twice: the copy shares the table and shows another record.
        let copy = gafira_edit::DuplicatePage::new(norte.0);
        engine.edit().execute(Box::new(copy)).expect("duplicates");
        let document = engine.edit().document().expect("a document");
        let page = &document.pages()[1];
        let sur = (page.id, page.roots[0]);
        link(&mut engine, &links, sur, "Sur", &table);
        assert_eq!(shown(&mut engine, sur), (Some(45.0), 60.0, "Sur".into()));
        assert_eq!(shown(&mut engine, norte).0, Some(72.0));

        let document = engine.edit().document().expect("a document");
        assert_eq!(document.tables().len(), 1);
        let file = PathBuf::from("/casa/mes-2.csv");
        let next = sheet(MONTH_2);
        let review = Review::new(&document, table.id, file, &next[0]).expect("a table");
        let found = review.found.expect("updates");
        links.apply(
            &mut engine,
            Applied {
                tables: found.tables,
                charts: found.charts,
                file: None,
            },
        );
        assert_eq!(shown(&mut engine, norte).0, Some(90.0));
        let (value, max, _) = shown(&mut engine, sur);
        assert_eq!((value, max), (Some(48.0), 60.0));
        let after = engine.edit().document().expect("a document");
        assert_eq!(after.tables()[0].file, "mes-2.csv");
        assert!(!after.to_json().expect("json").contains("casa"));

        engine.edit().undo().expect("one step back");
        assert_eq!(shown(&mut engine, norte).0, Some(72.0));
        assert_eq!(shown(&mut engine, sur).0, Some(45.0));

        // A key twice: nothing to apply, and it says where.
        let document = engine.edit().document().expect("a document");
        let bad = sheet("region,ventas,meta\nNorte,1,2\nSur,1,2\nNorte,1,2\n");
        let review = Review::new(&document, table.id, "x.csv".into(), &bad[0]).expect("a table");
        let wrong = review.found.expect_err("a key twice");
        assert_eq!(
            told(&texts, &wrong[0]),
            "Fila 4: «Norte» se repite en «region». Cada registro necesita un nombre distinto."
        );
    }

    // S177-10: «Desvincular» keeps what is seen, and a table nobody uses goes.
    #[test]
    fn s177_10_unlinking_keeps_what_is_seen() {
        let texts = Texts::new(Locale::Es);
        let mut engine = crate::editor::tests::engine();
        let target = ring(&mut engine, &texts);
        let mut links = Links::default();
        let table = Sheet::new(target, "mes-1.csv".into(), sheet(MONTH_1), &texts).table();
        link(&mut engine, &links, target, "Sur", &table);
        let before = shown(&mut engine, target);
        let ask = (target, Ask::Unlink);
        links.ask(&mut engine, ask, &texts, &|| None, Arc::new(|| {}));
        assert_eq!(shown(&mut engine, target), before);
        assert!(engine.edit().document().expect("one").tables().is_empty());
        // A table whose file is not here keeps the project as it is.
        engine.edit().undo().expect("undo");
        let ask = (target, Ask::Refresh);
        links.ask(&mut engine, ask, &texts, &|| None, Arc::new(|| {}));
        assert!(matches!(links.open, Some(Dialog::Failed(..))));
        assert_eq!(shown(&mut engine, target), before);
    }

    // S177-09: a sheet that starts lower down still says its own rows, and a
    // column left out does not travel.
    #[test]
    fn s177_09_the_sheet_of_a_new_table() {
        let texts = Texts::new(Locale::Es);
        let target = (PageId::new(1), NodeId::new(2));
        let csv = "\n\nregion;ventas;nota\nNorte;1,5;privada\n";
        let mut sheet = Sheet::new(target, "a.csv".into(), sheet(csv), &texts);
        assert_eq!((sheet.header, sheet.table.records[0].row), (3, 4));
        assert!(sheet.table.comma);
        sheet.kept[2] = false;
        let table = sheet.table();
        assert_eq!(names(&table), ["region", "ventas"]);
        assert!(!format!("{table:?}").contains("privada"));
        assert_eq!(table.key.as_deref(), Some("region"));
    }
}
