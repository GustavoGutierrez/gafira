//! Charts linked to a table of the project (spec 177 I2): a sheet as a
//! table, what a link shows, and an update worked out whole before anything
//! changes. An error anywhere gives back nothing but where it is.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use gafira_doc::{
    ChartCombine, ChartKind, ChartNode, DataLink, DataTable, Document, FieldType, FigureLink,
    Indicator, LinkedMeasure, LinkedRecords, NodeId, NodeKind, PageId, SeriesLink, TableField,
    TableRecord,
};

use crate::import::Grid;
use crate::rules::{Decimal, number, plain_decimal};

/// What is wrong with a table for a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The sheet has no column with this name.
    NoField,
    /// The table is not in the project.
    NoTable,
    /// A record has no key.
    EmptyKey,
    /// Two records share a key.
    RepeatedKey,
    /// No record has the key of a link.
    NoRecord,
    /// A cell that has to be a number is not one.
    NotNumber,
    /// The total is empty, zero or below zero.
    NoTotal,
    /// More records than fit.
    TooMany,
    /// A slice of a value below zero.
    Negative,
    /// Slices that add nothing.
    NoSum,
}

/// A problem and where it is in the sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub problem: Problem,
    /// The row of the sheet, from 1.
    pub row: Option<usize>,
    pub field: String,
    /// What the cell says.
    pub value: String,
}

impl Issue {
    fn new(problem: Problem, row: Option<usize>, field: &str, value: &str) -> Self {
        Self {
            problem,
            row,
            field: field.to_owned(),
            value: value.to_owned(),
        }
    }
}

/// The records that are new, say something else or are gone, by their key or
/// the number of their row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
}

/// An update ready to apply in one step.
#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    pub tables: Vec<Arc<DataTable>>,
    /// The charts that change.
    pub charts: Vec<(PageId, NodeId, ChartNode)>,
    pub changes: Changes,
}

fn mark(comma: bool) -> Decimal {
    if comma {
        Decimal::Comma
    } else {
        Decimal::Point
    }
}

/// The number a cell says, without its currency or its `%`.
#[must_use]
pub fn amount(cell: &str, comma: bool) -> Option<f64> {
    let signs = ['$', '€', '£', '¥'];
    let words = cell.trim().trim_end_matches('%').trim();
    let (minus, words) = words
        .strip_prefix('-')
        .map_or(("", words), |rest| ("-", rest.trim_start()));
    let words = words.trim_start_matches(signs).trim_end_matches(signs);
    let value = number(&format!("{minus}{}", words.trim()), mark(comma))?;
    (value.abs() <= Indicator::MAX_VALUE).then_some(value)
}

/// Whether `cell` is a date: `2026-12-26` or `26/12/2026`.
fn is_date(cell: &str) -> bool {
    let split = if cell.contains('/') { '/' } else { '-' };
    let parts: Vec<&str> = cell.trim().split(split).collect();
    let digits = |p: &&str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    parts.len() == 3
        && parts.iter().all(digits)
        && [parts[0].len(), parts[2].len()].contains(&4)
        && parts[1].len() <= 2
}

/// Whether `cell` is a code: a number that would lose its zeros.
fn is_code(cell: &str) -> bool {
    let cell = cell.trim();
    cell.len() > 1 && cell.starts_with('0') && cell.bytes().all(|b| b.is_ascii_digit())
}

/// What the cells of a column are, all of them.
fn kind_of<'a>(cells: impl Iterator<Item = &'a str>, comma: bool) -> FieldType {
    let filled: Vec<&str> = cells.filter(|c| !c.trim().is_empty()).collect();
    if filled.is_empty() {
        FieldType::Text
    } else if filled
        .iter()
        .all(|c| !is_code(c) && amount(c, comma).is_some())
    {
        FieldType::Number
    } else if filled.iter().all(|c| is_date(c)) {
        FieldType::Date
    } else {
        FieldType::Text
    }
}

/// Whether the decimals of `grid` have a comma, when it says so.
fn says_comma(grid: &Grid) -> Option<bool> {
    let mut votes = 0_i64;
    for cell in grid.iter().flatten() {
        let digits = cell.trim().trim_start_matches(['-', '+', '$', '€']);
        if digits.starts_with(|c: char| c.is_ascii_digit())
            && digits
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b','))
        {
            votes += match plain_decimal(digits) {
                Some(',') => 1,
                Some(_) => -1,
                None => 0,
            };
        }
    }
    (votes != 0).then_some(votes > 0)
}

fn cut(words: &str, most: usize) -> String {
    let mut end = words.len().min(most);
    while !words.is_char_boundary(end) {
        end -= 1;
    }
    words[..end].to_owned()
}

/// The names of the row `header`, unique and never empty.
fn names(grid: &Grid, header: usize, unnamed: &dyn Fn(usize) -> String) -> Vec<String> {
    let row = grid.get(header).map_or(&[][..], Vec::as_slice);
    let width = grid[header.min(grid.len())..]
        .iter()
        .map(|r| {
            r.iter()
                .rposition(|c| !c.trim().is_empty())
                .map_or(0, |c| c + 1)
        })
        .max()
        .unwrap_or(0);
    let mut taken = BTreeSet::new();
    (0..width)
        .map(|c| {
            let said = row.get(c).map_or("", |name| name.trim());
            let name = if said.is_empty() {
                unnamed(c)
            } else {
                cut(said, DataTable::MAX_NAME - 16)
            };
            let mut next = name.clone();
            let mut n = 2;
            while !taken.insert(next.clone()) {
                next = format!("{name} ({n})");
                n += 1;
            }
            next
        })
        .collect()
}

/// The records under `header`, with the cells of `columns`.
fn records(grid: &Grid, header: usize, columns: &[usize]) -> Vec<TableRecord> {
    grid.iter()
        .enumerate()
        .skip(header + 1)
        .filter(|(_, row)| row.iter().any(|c| !c.trim().is_empty()))
        .map(|(at, row)| TableRecord {
            row: at + 1,
            cells: columns
                .iter()
                .map(|c| {
                    row.get(*c)
                        .map_or_else(String::new, |cell| cut(cell, DataTable::MAX_CELL))
                })
                .collect(),
        })
        .collect()
}

/// `grid` as a table with its names in the row `header`, from 0: the kind of
/// each field and the decimal sign are what the cells say, or `comma`. Who
/// asks gives it its id, its name and its day.
#[must_use]
pub fn table_of(
    grid: &Grid,
    header: usize,
    comma: bool,
    unnamed: &dyn Fn(usize) -> String,
) -> DataTable {
    let comma = says_comma(grid).unwrap_or(comma);
    let mut names = names(grid, header, unnamed);
    names.truncate(DataTable::MAX_FIELDS);
    let columns: Vec<usize> = (0..names.len()).collect();
    let records = records(grid, header, &columns);
    let fields: Vec<TableField> = names
        .into_iter()
        .enumerate()
        .map(|(c, name)| TableField {
            name,
            kind: kind_of(records.iter().map(|r| r.cells[c].as_str()), comma),
            unit: String::new(),
        })
        .collect();
    DataTable {
        header: header + 1,
        comma,
        key: likely_key(&fields, &records),
        fields,
        records,
        ..DataTable::default()
    }
}

/// The first field that names every record once; words before numbers.
fn likely_key(fields: &[TableField], records: &[TableRecord]) -> Option<String> {
    let names = |c: usize| {
        let mut seen = BTreeSet::new();
        records.iter().all(|r| {
            let key = r.cells[c].trim();
            !key.is_empty() && seen.insert(key)
        })
    };
    let of = |text: bool| {
        fields
            .iter()
            .enumerate()
            .find(|(c, f)| (f.kind == FieldType::Text) == text && names(*c))
            .map(|(_, f)| f.name.clone())
    };
    of(true).or_else(|| of(false))
}

/// `table` with the fields called `kept` only.
#[must_use]
pub fn only(table: &DataTable, kept: &dyn Fn(&str) -> bool) -> DataTable {
    let columns: Vec<usize> = (0..table.fields.len())
        .filter(|c| kept(&table.fields[*c].name))
        .collect();
    let mut next = table.clone();
    next.fields = columns.iter().map(|c| table.fields[*c].clone()).collect();
    for record in &mut next.records {
        record.cells = columns
            .iter()
            .map(|c| std::mem::take(&mut record.cells[*c]))
            .collect();
    }
    next.key = next.key.filter(|key| kept(key));
    next
}

/// The problems of `field` as the key of `table`.
#[must_use]
pub fn key_issues(table: &DataTable, field: &str) -> Vec<Issue> {
    let Some(c) = table.field(field) else {
        return vec![Issue::new(Problem::NoField, None, field, "")];
    };
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for record in &table.records {
        let key = record.cells[c].trim();
        if key.is_empty() {
            found.push(Issue::new(Problem::EmptyKey, Some(record.row), field, ""));
        } else if !seen.insert(key) {
            found.push(Issue::new(
                Problem::RepeatedKey,
                Some(record.row),
                field,
                key,
            ));
        }
    }
    found
}

/// The number at a cell: none when it is empty.
fn cell(table: &DataTable, record: &TableRecord, c: usize) -> Result<Option<f64>, Issue> {
    let words = record.cells[c].trim();
    if words.is_empty() {
        return Ok(None);
    }
    amount(words, table.comma).map(Some).ok_or_else(|| {
        let field = &table.fields[c].name;
        Issue::new(Problem::NotNumber, Some(record.row), field, words)
    })
}

/// The places after the decimal sign of `v`, as few as say it.
fn places(v: f64) -> i32 {
    let words = v.to_string();
    let count = words.split_once('.').map_or(0, |(_, d)| d.len());
    i32::try_from(count).unwrap_or(0).min(12)
}

/// The sum of `values` without the dust of binary fractions: 0.1 and 0.2
/// make 0.3.
fn sum(values: &[f64]) -> f64 {
    let unit = 10_f64.powi(values.iter().copied().map(places).max().unwrap_or(0));
    let total: f64 = values.iter().map(|v| (v * unit).round()).sum();
    total / unit
}

/// The field `name` of the records of `link` as one number.
fn figure_value(table: &DataTable, link: &FigureLink, name: &str) -> Result<Found, Vec<Issue>> {
    let Some(c) = table.field(name) else {
        return Err(vec![Issue::new(Problem::NoField, None, name, "")]);
    };
    match &link.records {
        LinkedRecords::One { field, key } => {
            let wrong = key_issues(table, field);
            if !wrong.is_empty() {
                return Err(wrong);
            }
            let k = table.field(field).unwrap_or_default();
            let record = table
                .records
                .iter()
                .find(|r| r.cells[k].trim() == key.trim())
                .ok_or_else(|| vec![Issue::new(Problem::NoRecord, None, field, key)])?;
            let value = cell(table, record, c).map_err(|issue| vec![issue])?;
            Ok((value, Some(record.row)))
        }
        LinkedRecords::All(how) => {
            let filled = |r: &&TableRecord| !r.cells[c].trim().is_empty();
            if *how == ChartCombine::Count {
                // Ten thousand records at most: the cast is exact.
                let count = table.records.iter().filter(filled).count() as f64;
                return Ok((Some(count), None));
            }
            let mut values = Vec::new();
            let mut wrong = Vec::new();
            for record in &table.records {
                match cell(table, record, c) {
                    Ok(value) => values.extend(value),
                    Err(issue) => wrong.push(issue),
                }
            }
            if !wrong.is_empty() {
                return Err(wrong);
            }
            if values.is_empty() {
                return Ok((None, None));
            }
            let total = sum(&values);
            let value = match how {
                ChartCombine::Mean => total / values.len() as f64,
                _ => total,
            };
            Ok((Some(value), None))
        }
    }
}

/// A number, if the cell has one, and the row it came from.
type Found = (Option<f64>, Option<usize>);

/// Gathers what goes well and every issue.
fn gather<T>(found: Result<T, Vec<Issue>>, issues: &mut Vec<Issue>) -> Option<T> {
    match found {
        Ok(value) => Some(value),
        Err(wrong) => {
            for issue in wrong {
                if !issues.contains(&issue) {
                    issues.push(issue);
                }
            }
            None
        }
    }
}

fn figure(table: &DataTable, link: &FigureLink, was: &Indicator) -> Result<Indicator, Vec<Issue>> {
    let mut issues = Vec::new();
    let mut next = was.clone();
    let mut take = |name: &str| gather(figure_value(table, link, name), &mut issues);
    let percent = |v: f64| match link.measure {
        LinkedMeasure::Share => (v * 1e12).round() / 1e10,
        _ => v,
    };
    let value = take(&link.value);
    next.value = value.and_then(|(v, _)| v).map(percent);
    if let Some(goal) = &link.goal {
        next.goal = take(goal).and_then(|(v, _)| v).map(percent);
    }
    if let Some(reference) = &link.reference {
        next.reference = take(reference).and_then(|(v, _)| v).map(percent);
    }
    match &link.measure {
        LinkedMeasure::Total(None) => {}
        LinkedMeasure::Total(Some(field)) => {
            next.min = 0.0;
            match take(field) {
                Some((Some(total), _)) if total > 0.0 => next.max = total,
                Some((total, row)) => {
                    let said = total.map_or_else(String::new, |v| v.to_string());
                    issues.push(Issue::new(Problem::NoTotal, row, field, &said));
                }
                None => {}
            }
        }
        LinkedMeasure::Percent | LinkedMeasure::Share => {
            (next.min, next.max) = (0.0, 100.0);
        }
    }
    if issues.is_empty() {
        Ok(next)
    } else {
        Err(issues)
    }
}

/// `v` as a cell of a chart, that reads it back without guessing.
fn written(v: f64, comma: bool) -> String {
    let mut words = v.to_string();
    // `1.234` may be thousands; `1.2340` may not.
    if words.split_once('.').is_some_and(|(_, d)| d.len() == 3) {
        words.push('0');
    }
    if comma {
        words = words.replace('.', ",");
    }
    words
}

fn series(table: &DataTable, link: &SeriesLink, slices: bool) -> Result<Vec<String>, Vec<Issue>> {
    let mut issues = Vec::new();
    let mut place = |name: &String| {
        let missing = || vec![Issue::new(Problem::NoField, None, name, "")];
        gather(table.field(name).ok_or_else(missing), &mut issues)
    };
    let labels = place(&link.labels);
    let values: Vec<usize> = link.values.iter().filter_map(&mut place).collect();
    if table.records.len() >= ChartNode::MAX_ROWS {
        let most = (ChartNode::MAX_ROWS - 1).to_string();
        issues.push(Issue::new(Problem::TooMany, None, &link.labels, &most));
    }
    let Some(labels) = labels.filter(|_| issues.is_empty()) else {
        return Err(issues);
    };
    let mut cells = vec![cut(&link.labels, ChartNode::MAX_WORDS)];
    cells.extend(link.values.iter().map(|v| cut(v, ChartNode::MAX_WORDS)));
    let mut whole = 0.0;
    for record in &table.records {
        cells.push(cut(record.cells[labels].trim(), ChartNode::MAX_WORDS));
        for c in &values {
            let value = cell(table, record, *c).map_err(|issue| vec![issue]);
            let value = gather(value, &mut issues).flatten();
            if let Some(v) = value.filter(|v| slices && *v < 0.0) {
                let (row, field) = (Some(record.row), &table.fields[*c].name);
                issues.push(Issue::new(Problem::Negative, row, field, &v.to_string()));
            }
            whole += value.unwrap_or(0.0);
            cells.push(value.map_or_else(String::new, |v| written(v, table.comma)));
        }
    }
    if slices && issues.is_empty() && whole <= 0.0 {
        let field = link.values.join(", ");
        issues.push(Issue::new(Problem::NoSum, None, &field, ""));
    }
    if issues.is_empty() {
        Ok(cells)
    } else {
        Err(issues)
    }
}

/// `chart` with what `link` takes from `table`; its looks stay.
///
/// # Errors
/// Every problem found, with its row and its field.
pub fn linked(
    chart: &ChartNode,
    link: &DataLink,
    table: &DataTable,
) -> Result<ChartNode, Vec<Issue>> {
    let mut next = chart.clone();
    match link {
        DataLink::Figure(link) => {
            let was = chart.indicator.as_deref().cloned().unwrap_or_default();
            next.indicator = Some(Box::new(figure(table, link, &was)?));
        }
        DataLink::Series(link) => {
            let slices = matches!(chart.kind, ChartKind::Pie | ChartKind::Donut);
            next.cells = series(table, link, slices)?;
            next.columns = link.values.len() + 1;
            next.labels = Some(0);
            next.values = (1..next.columns).collect();
        }
    }
    next.link = Some(Box::new(link.clone()));
    Ok(next)
}

/// The names in `grid` that `table` does not have: what a field that is
/// missing may be called now.
#[must_use]
pub fn new_names(table: &DataTable, grid: &Grid) -> Vec<String> {
    let header = header_of(table, grid, &[]);
    let mut found = names(grid, header, &|_| String::new());
    found.retain(|name| !name.is_empty() && table.field(name).is_none());
    found
}

/// The row of the names, from 0: where it was, or the first that has them
/// all.
fn header_of(table: &DataTable, grid: &Grid, renames: &[(String, String)]) -> usize {
    let was = table.header.saturating_sub(1);
    let has_all = |row: &usize| {
        let names = names(grid, *row, &|_| String::new());
        table
            .fields
            .iter()
            .all(|f| names.contains(&new_name(&f.name, renames).to_owned()))
    };
    std::iter::once(was)
        .chain(0..grid.len().min(20))
        .find(has_all)
        .unwrap_or(was)
}

fn new_name<'a>(name: &'a str, renames: &'a [(String, String)]) -> &'a str {
    renames
        .iter()
        .find(|(old, _)| old == name)
        .map_or(name, |(_, new)| new)
}

/// `table` read again from its sheet: the same fields, by their names or the
/// new ones `renames` gives them, wherever their columns are now.
///
/// # Errors
/// The fields the sheet does not have, or that it has too many records.
pub fn read_again(
    table: &DataTable,
    grid: &Grid,
    renames: &[(String, String)],
    today: &str,
) -> Result<DataTable, Vec<Issue>> {
    let header = header_of(table, grid, renames);
    let found = names(grid, header, &|_| String::new());
    let mut issues = Vec::new();
    let mut next = table.clone();
    let mut columns = Vec::new();
    for field in &mut next.fields {
        let name = new_name(&field.name, renames).to_owned();
        match found.iter().position(|n| *n == name) {
            Some(c) => columns.push(c),
            None => issues.push(Issue::new(Problem::NoField, None, &field.name, "")),
        }
        field.name = name;
    }
    next.key = table
        .key
        .as_ref()
        .map(|key| new_name(key, renames).to_owned());
    if !issues.is_empty() {
        return Err(issues);
    }
    next.records = records(grid, header, &columns);
    if next.records.len() > DataTable::MAX_RECORDS {
        let most = DataTable::MAX_RECORDS.to_string();
        return Err(vec![Issue::new(Problem::TooMany, None, "", &most)]);
    }
    next.header = header + 1;
    today.clone_into(&mut next.updated);
    Ok(next)
}

/// What sets the records of `next` apart from the ones of `was`.
#[must_use]
pub fn changes(was: &DataTable, next: &DataTable) -> Changes {
    let by_key = |table: &DataTable, key: Option<usize>| -> BTreeMap<String, Vec<String>> {
        table
            .records
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let name = key.map_or_else(|| (i + 1).to_string(), |c| r.cells[c].trim().into());
                (name, r.cells.clone())
            })
            .collect()
    };
    let key = |t: &DataTable| t.key.as_ref().and_then(|k| t.field(k));
    let (old, new) = (by_key(was, key(was)), by_key(next, key(next)));
    Changes {
        added: new
            .keys()
            .filter(|k| !old.contains_key(*k))
            .cloned()
            .collect(),
        changed: new
            .iter()
            .filter(|(k, cells)| old.get(*k).is_some_and(|was| was != *cells))
            .map(|(k, _)| k.clone())
            .collect(),
        removed: old
            .keys()
            .filter(|k| !new.contains_key(*k))
            .cloned()
            .collect(),
    }
}

/// The charts of `document` linked to the table `id`.
#[must_use]
pub fn charts_of(document: &Document, id: u64) -> Vec<(PageId, NodeId, ChartNode)> {
    document
        .pages()
        .iter()
        .flat_map(|page| page.nodes.iter().map(move |(node, n)| (page.id, *node, n)))
        .filter_map(|(page, node, n)| match &n.kind {
            NodeKind::Chart(c) if c.link.as_ref().is_some_and(|l| l.table() == id) => {
                Some((page, node, (**c).clone()))
            }
            _ => None,
        })
        .collect()
}

/// Puts `next` in place of the table with its id and works out every chart
/// linked to it, on copies. `renames` are the fields that changed name.
///
/// # Errors
/// Every problem found: then nothing is to change.
pub fn update(
    document: &Document,
    next: DataTable,
    renames: &[(String, String)],
) -> Result<Update, Vec<Issue>> {
    let Some(was) = document.table(next.id) else {
        return Err(vec![Issue::new(Problem::NoTable, None, "", &next.name)]);
    };
    let mut issues = Vec::new();
    let mut charts = Vec::new();
    for (page, node, chart) in charts_of(document, next.id) {
        let Some(link) = chart.link.as_deref() else {
            continue;
        };
        let link = renames
            .iter()
            .fold(link.clone(), |link, (old, new)| link.renamed(old, new));
        if let Some(new) = gather(linked(&chart, &link, &next), &mut issues)
            && new != chart
        {
            charts.push((page, node, new));
        }
    }
    // A key that no longer names one record would mix them up later on.
    if let Some(key) = &next.key {
        let _ = gather(
            match key_issues(&next, key) {
                wrong if wrong.is_empty() => Ok(()),
                wrong => Err(wrong),
            },
            &mut issues,
        );
    }
    if !issues.is_empty() {
        return Err(issues);
    }
    let changes = changes(was, &next);
    let next = Arc::new(next);
    let tables = document
        .tables()
        .iter()
        .map(|t| Arc::clone(if t.id == next.id { &next } else { t }))
        .collect();
    Ok(Update {
        tables,
        charts,
        changes,
    })
}
