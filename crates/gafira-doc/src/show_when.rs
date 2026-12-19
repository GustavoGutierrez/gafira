//! «Mostrar cuando…» (spec 144): a rule on an element of a bulk-create
//! template that shows it in a row's page only when the row's data meets
//! it, like an IF of a spreadsheet.

use serde::{Deserialize, Serialize};

use crate::{DataSet, NodeId};

/// How a condition compares a cell with its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Compare {
    /// The same text, or the same number.
    Equals,
    NotEquals,
    Contains,
    NotContains,
    StartsWith,
    EndsWith,
    /// Nothing but spaces.
    Empty,
    NotEmpty,
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
    /// From `value` to `upto`, both included, in either order.
    Between,
}

impl Compare {
    /// Every comparison, in the order a menu lists them.
    pub const ALL: [Self; 13] = [
        Self::Equals,
        Self::NotEquals,
        Self::Contains,
        Self::NotContains,
        Self::StartsWith,
        Self::EndsWith,
        Self::Empty,
        Self::NotEmpty,
        Self::Greater,
        Self::GreaterOrEqual,
        Self::Less,
        Self::LessOrEqual,
        Self::Between,
    ];

    /// How many values it takes: none, one, or two for [`Self::Between`].
    #[must_use]
    pub const fn values(self) -> usize {
        match self {
            Self::Empty | Self::NotEmpty => 0,
            Self::Between => 2,
            _ => 1,
        }
    }

    /// Whether it compares numbers only.
    #[must_use]
    pub const fn numeric(self) -> bool {
        matches!(
            self,
            Self::Greater | Self::GreaterOrEqual | Self::Less | Self::LessOrEqual | Self::Between
        )
    }
}

/// «[column] [compare] [value]».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Condition {
    /// The key of the column.
    pub column: String,
    pub compare: Compare,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    /// The other end of [`Compare::Between`].
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub upto: String,
}

/// The rule of an element: its conditions, joined by «all of them» or «any
/// of them», and the element of the same page shown instead when it does
/// not hold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowWhen {
    #[serde(default = "yes")]
    pub all: bool,
    #[serde(default)]
    pub conditions: Vec<Condition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub otherwise: Option<NodeId>,
}

const fn yes() -> bool {
    true
}

impl ShowWhen {
    /// The most conditions of a rule.
    pub const MAX_CONDITIONS: usize = 16;
    /// The longest value, in bytes.
    pub const MAX_VALUE: usize = 1024;

    /// Whether the rule of the element `of` keeps its limits: columns that
    /// are keys, short values, not too many conditions, and not itself as
    /// «otherwise».
    #[must_use]
    pub fn is_valid(&self, of: NodeId) -> bool {
        self.otherwise != Some(of) && self.keeps_limits()
    }

    /// [`Self::is_valid`] for any element: columns that are keys, short
    /// values and not too many conditions.
    #[must_use]
    pub fn keeps_limits(&self) -> bool {
        self.conditions.len() <= Self::MAX_CONDITIONS
            && self.conditions.iter().all(|c| {
                DataSet::is_key(&c.column)
                    && c.value.len() <= Self::MAX_VALUE
                    && c.upto.len() <= Self::MAX_VALUE
            })
    }
}
