//! What a chart of one figure says (spec 177): its value, the scale it is
//! measured on, its goal and how the number is written. `gafira-chart` draws
//! it.

use serde::{Deserialize, Serialize};

/// The picture a pictogram repeats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Symbol {
    #[default]
    Person,
    Circle,
    Square,
    Star,
    Heart,
    Drop,
    House,
}

impl Symbol {
    pub const ALL: [Self; 7] = [
        Self::Person,
        Self::Circle,
        Self::Square,
        Self::Star,
        Self::Heart,
        Self::Drop,
        Self::House,
    ];
}

/// The words an indicator writes by itself, in the language of the design.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct IndicatorWords {
    /// «Sin dato».
    pub no_data: String,
    /// «Sin base de comparación».
    pub no_base: String,
    /// «Antes» and «Después».
    pub before: String,
    pub after: String,
}

/// The figure of an indicator. What is missing is `None`, never zero.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Indicator {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// The scale the value is measured on: the total is `max`.
    #[serde(default)]
    pub min: f64,
    pub max: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<f64>,
    /// The value it is compared with: the month before, the first of two.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<f64>,
    /// What the figure is about.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub prefix: String,
    /// The unit, after the number.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub suffix: String,
    /// The decimals shown, or the ones the value has; the value keeps all of
    /// its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimals: Option<u8>,
    /// Whether decimals are written with a comma and thousands with a point.
    #[serde(default)]
    pub comma: bool,
    #[serde(default)]
    pub symbol: Symbol,
    /// How many symbols stand for the whole scale.
    #[serde(default = "ten")]
    pub symbols: u8,
    #[serde(default)]
    pub words: IndicatorWords,
}

fn ten() -> u8 {
    10
}

impl Default for Indicator {
    fn default() -> Self {
        Self {
            value: None,
            min: 0.0,
            max: 100.0,
            goal: None,
            reference: None,
            label: String::new(),
            prefix: String::new(),
            suffix: String::new(),
            decimals: None,
            comma: false,
            symbol: Symbol::default(),
            symbols: ten(),
            words: IndicatorWords::default(),
        }
    }
}

/// The share of the scale `value` has gone, 0 to 1 (S177-01); `None` without
/// a scale. Only the drawing is limited: the number is written as it is.
#[must_use]
pub fn proportion(value: f64, min: f64, max: f64) -> Option<f64> {
    let share = share(value, min, max)?;
    Some(share.clamp(0.0, 1.0))
}

/// [`proportion`] without its limits: 1.2 for 120 of 100.
fn share(value: f64, min: f64, max: f64) -> Option<f64> {
    let length = max - min;
    if !(value.is_finite() && length.is_finite() && length > 0.0) {
        return None;
    }
    let share = (value - min) / length;
    share.is_finite().then_some(share)
}

impl Indicator {
    pub const MAX_DECIMALS: u8 = 6;
    pub const MAX_SYMBOLS: u8 = 100;
    /// The most bytes of each of its words.
    pub const MAX_WORDS: usize = 256;
    /// The largest number it holds, either side of zero.
    pub const MAX_VALUE: f64 = 1e15;

    /// The share of the scale to draw.
    #[must_use]
    pub fn proportion(&self) -> Option<f64> {
        proportion(self.value?, self.min, self.max)
    }

    /// The share of the scale to write: it may be over one.
    #[must_use]
    pub fn share(&self) -> Option<f64> {
        share(self.value?, self.min, self.max)
    }

    /// Where the goal lies on the scale, if it is on it.
    #[must_use]
    pub fn goal_at(&self) -> Option<f64> {
        share(self.goal?, self.min, self.max).filter(|at| (0.0..=1.0).contains(at))
    }

    /// Whether the value went past its goal, or past the scale without one.
    #[must_use]
    pub fn is_past(&self) -> bool {
        self.value
            .is_some_and(|value| value > self.goal.unwrap_or(self.max))
    }

    /// How much the value changed from its reference.
    #[must_use]
    pub fn change(&self) -> Option<f64> {
        Some(self.value? - self.reference?)
    }

    /// [`Self::change`] as a share of the reference; `None` from zero, that
    /// is no base to compare with.
    #[must_use]
    pub fn growth(&self) -> Option<f64> {
        let reference = self.reference.filter(|r| *r != 0.0)?;
        let growth = self.change()? / reference.abs();
        growth.is_finite().then_some(growth)
    }

    /// Whether a document holds it.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let number = |v: f64| v.is_finite() && v.abs() <= Self::MAX_VALUE;
        let words = [
            &self.label,
            &self.prefix,
            &self.suffix,
            &self.words.no_data,
            &self.words.no_base,
            &self.words.before,
            &self.words.after,
        ];
        [self.value, self.goal, self.reference]
            .into_iter()
            .flatten()
            .chain([self.min, self.max])
            .all(number)
            && self.decimals.is_none_or(|n| n <= Self::MAX_DECIMALS)
            && (1..=Self::MAX_SYMBOLS).contains(&self.symbols)
            && words.iter().all(|text| text.len() <= Self::MAX_WORDS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s177_01_the_share_of_a_scale() {
        assert_eq!(proportion(45.0, 0.0, 60.0), Some(0.75));
        assert_eq!(proportion(120.0, 0.0, 100.0), Some(1.0));
        assert_eq!(proportion(-5.0, 0.0, 100.0), Some(0.0));
        assert_eq!(proportion(15.0, 10.0, 20.0), Some(0.5));
        for (value, min, max) in [
            (2.0, 0.0, 0.0),
            (2.0, 5.0, 1.0),
            (f64::NAN, 0.0, 1.0),
            (f64::INFINITY, 0.0, 1.0),
            (1.0, 0.0, f64::INFINITY),
            (1.0, f64::NAN, 1.0),
        ] {
            assert_eq!(proportion(value, min, max), None, "{value} {min} {max}");
        }
    }

    #[test]
    fn s177_01_what_is_written_has_no_limit() {
        let past = Indicator {
            value: Some(120.0),
            ..Indicator::default()
        };
        assert_eq!(past.proportion(), Some(1.0));
        assert_eq!(past.share(), Some(1.2));
        assert!(past.is_past());
        let goal = Indicator {
            value: Some(80.0),
            goal: Some(80.0),
            ..Indicator::default()
        };
        assert!(!goal.is_past(), "reached is not past");
        assert_eq!(goal.goal_at(), Some(0.8));
    }

    #[test]
    fn s177_03_growth_needs_a_base() {
        let from = |reference: Option<f64>, value: Option<f64>| Indicator {
            value,
            reference,
            ..Indicator::default()
        };
        assert_eq!(from(Some(72.0), Some(90.0)).growth(), Some(0.25));
        assert_eq!(from(Some(-10.0), Some(-5.0)).growth(), Some(0.5));
        assert_eq!(from(Some(0.0), Some(5.0)).growth(), None);
        assert_eq!(from(Some(0.0), Some(5.0)).change(), Some(5.0));
        assert_eq!(from(None, Some(5.0)).change(), None);
        assert_eq!(from(Some(5.0), None).growth(), None);
    }

    #[test]
    fn s177_06_what_a_document_does_not_hold() {
        assert!(Indicator::default().is_valid());
        let wrong = |change: fn(&mut Indicator)| {
            let mut i = Indicator::default();
            change(&mut i);
            assert!(!i.is_valid());
        };
        wrong(|i| i.value = Some(f64::NAN));
        wrong(|i| i.goal = Some(f64::INFINITY));
        wrong(|i| i.max = 1e300);
        wrong(|i| i.symbols = 0);
        wrong(|i| i.decimals = Some(7));
        wrong(|i| i.label = "x".repeat(257));
    }
}
