//! The tables of a project and what a chart takes from them (spec 177 I2).
//!
//! A table is a copy of the sheet it came from, so the project works without
//! it. The document never holds where the file is: that is a preference of
//! each computer.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::ChartCombine;

/// What the cells of a field are read as.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FieldType {
    /// Words and codes, as they are: `007` keeps its zeros.
    #[default]
    Text,
    Number,
    Date,
}

/// A column of a table.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableField {
    /// Its name in the sheet, unique in the table.
    pub name: String,
    #[serde(default, rename = "type")]
    pub kind: FieldType,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unit: String,
}

/// A record of a table: the row of the sheet it came from, from 1, and its
/// cells as the sheet has them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableRecord {
    pub row: usize,
    pub cells: Vec<String>,
}

/// The last copy of a sheet.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataTable {
    /// Its identity: the same in every copy of the project.
    pub id: u64,
    pub name: String,
    /// The name of the file, without its folder.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<String>,
    /// The row of the names in the sheet, from 1.
    pub header: usize,
    /// The field that names each record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Whether decimals are written with a comma.
    #[serde(default)]
    pub comma: bool,
    /// The day the copy was made, `2026-12-26`.
    pub updated: String,
    pub fields: Vec<TableField>,
    pub records: Vec<TableRecord>,
}

impl DataTable {
    pub const MAX_FIELDS: usize = 100;
    pub const MAX_RECORDS: usize = 10_000;
    /// The most tables of a project.
    pub const MAX_TABLES: usize = 50;
    /// The most bytes of a name, and of a cell.
    pub const MAX_NAME: usize = 1024;
    pub const MAX_CELL: usize = 32 * 1024;

    /// The place of the field called `name`.
    #[must_use]
    pub fn field(&self, name: &str) -> Option<usize> {
        self.fields.iter().position(|f| f.name == name)
    }

    /// Whether a document holds it.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let short = |text: &str| text.len() <= Self::MAX_NAME;
        let mut names = BTreeSet::new();
        [&self.name, &self.file, &self.updated]
            .into_iter()
            .chain(&self.sheet)
            .chain(&self.key)
            .all(|text| short(text))
            // A folder never travels with a project.
            && !self.file.contains(['/', '\\'])
            && (1..=Self::MAX_FIELDS).contains(&self.fields.len())
            && self.records.len() <= Self::MAX_RECORDS
            && self.fields.iter().all(|f| {
                !f.name.is_empty() && short(&f.name) && short(&f.unit) && names.insert(&f.name)
            })
            && self.records.iter().all(|r| {
                r.cells.len() == self.fields.len()
                    && r.cells.iter().all(|c| c.len() <= Self::MAX_CELL)
            })
    }
}

/// The records a figure is made of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LinkedRecords {
    /// The one whose `field` says `key`.
    One { field: String, key: String },
    /// All of them, as one number: a sum, a mean or a count, always chosen.
    All(ChartCombine),
}

/// What the value of a figure is measured with: a total of its own field, or
/// a percentage. Never both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LinkedMeasure {
    /// «72 of 100»; without a field the total is the one of the design.
    Total(Option<String>),
    /// «72 %» written as 72.
    Percent,
    /// «72 %» written as 0.72.
    Share,
}

/// A figure taken from a table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FigureLink {
    pub table: u64,
    pub records: LinkedRecords,
    pub value: String,
    pub measure: LinkedMeasure,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
}

/// The data of a chart taken from a table, in the order of its records.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesLink {
    pub table: u64,
    pub labels: String,
    pub values: Vec<String>,
}

/// What a chart takes from a table of the project.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DataLink {
    Figure(FigureLink),
    Series(SeriesLink),
}

impl DataLink {
    /// The table it reads.
    #[must_use]
    pub const fn table(&self) -> u64 {
        match self {
            Self::Figure(link) => link.table,
            Self::Series(link) => link.table,
        }
    }

    /// The fields it reads.
    #[must_use]
    pub fn fields(&self) -> Vec<&str> {
        match self {
            Self::Figure(link) => {
                let mut all = Vec::new();
                if let LinkedRecords::One { field, .. } = &link.records {
                    all.push(field.as_str());
                }
                all.push(&link.value);
                if let LinkedMeasure::Total(Some(total)) = &link.measure {
                    all.push(total);
                }
                all.extend(link.goal.as_deref());
                all.extend(link.reference.as_deref());
                all
            }
            Self::Series(link) => std::iter::once(link.labels.as_str())
                .chain(link.values.iter().map(String::as_str))
                .collect(),
        }
    }

    /// The same link with the field `from` called `to`.
    #[must_use]
    pub fn renamed(&self, from: &str, to: &str) -> Self {
        let mut next = self.clone();
        let swap = |name: &mut String| {
            if name == from {
                to.clone_into(name);
            }
        };
        match &mut next {
            Self::Figure(link) => {
                if let LinkedRecords::One { field, .. } = &mut link.records {
                    swap(field);
                }
                swap(&mut link.value);
                if let LinkedMeasure::Total(Some(total)) = &mut link.measure {
                    swap(total);
                }
                link.goal.iter_mut().for_each(swap);
                link.reference.iter_mut().for_each(swap);
            }
            Self::Series(link) => {
                swap(&mut link.labels);
                link.values.iter_mut().for_each(swap);
            }
        }
        next
    }

    /// Whether a document holds it.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let named = match self {
            Self::Figure(link) => match &link.records {
                LinkedRecords::One { key, .. } => {
                    !key.trim().is_empty() && key.len() <= DataTable::MAX_CELL
                }
                LinkedRecords::All(how) => matches!(
                    how,
                    ChartCombine::Sum | ChartCombine::Mean | ChartCombine::Count
                ),
            },
            Self::Series(link) => {
                (1..=crate::ChartNode::MAX_COLUMNS - 1).contains(&link.values.len())
            }
        };
        named
            && self
                .fields()
                .iter()
                .all(|name| !name.is_empty() && name.len() <= DataTable::MAX_NAME)
    }
}
