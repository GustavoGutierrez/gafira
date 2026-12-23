//! The equation a shape draws (spec 166): its source, so it can be written
//! again, and the way its letters look. The outline of the shape is what is
//! drawn; nothing here is needed to show or export it.

use serde::{Deserialize, Serialize};

/// The letters of an equation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormulaStyle {
    /// Slanted letters with serifs, as in a book.
    #[default]
    Classic,
    /// Straight letters with serifs.
    Upright,
    /// Without serifs.
    Sans,
    Bold,
    /// As a typewriter.
    Typewriter,
}

impl FormulaStyle {
    pub const ALL: [Self; 5] = [
        Self::Classic,
        Self::Upright,
        Self::Sans,
        Self::Bold,
        Self::Typewriter,
    ];
}

/// What an equation says and how it looks.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Formula {
    /// In LaTeX, the usual way to write mathematics.
    pub source: String,
    #[serde(default)]
    pub style: FormulaStyle,
    /// A frame around it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub boxed: bool,
}

impl Formula {
    /// The longest source kept, in bytes.
    pub const MAX_SOURCE: usize = 4000;

    /// Whether it says something and is not too long.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        !self.source.trim().is_empty() && self.source.len() <= Self::MAX_SOURCE
    }
}
