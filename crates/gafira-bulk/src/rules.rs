//! «Mostrar cuando…» (spec 144): whether a row meets the rule of an
//! element, read like a non-technical person writes it: text without case,
//! accents or the spaces around, and numbers with a comma or a point.

use std::collections::BTreeSet;

use gafira_doc::{Compare, Condition, DataSet, Document, NodeId, PageId, ShowWhen};

use crate::files::plain_letters;

/// The decimal mark of the numbers of a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decimal {
    Point,
    Comma,
}

impl Decimal {
    const fn char(self) -> char {
        match self {
            Self::Point => '.',
            Self::Comma => ',',
        }
    }
}

/// What a rule gives for a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// The rule holds: the element is shown.
    pub holds: bool,
    /// A condition that compares numbers met a cell that is not one (and
    /// not empty): told in Revisar (S144-04).
    pub not_number: bool,
}

/// The separator that is the decimal mark of `digits` (only digits and
/// `.`/`,`), when the text itself says so: the last kind when there are
/// both, or a lone one not followed by three digits.
pub(crate) fn plain_decimal(digits: &str) -> Option<char> {
    let points = digits.matches('.').count();
    let commas = digits.matches(',').count();
    match (points, commas) {
        (0, 0) => None,
        (_, 0) | (0, _) => {
            let sep = if points > 0 { '.' } else { ',' };
            let once = points + commas == 1;
            let after = digits.rsplit(sep).next().map_or(0, str::len);
            (once && after != 3).then_some(sep)
        }
        _ => digits.chars().rev().find(|c| matches!(c, '.' | ',')),
    }
}

/// `cell` as a number: an optional sign, digits, a decimal mark and
/// thousands separators in groups of three. A lone separator followed by
/// three digits is the table's `mark` when it is that mark, a thousands
/// separator otherwise (`1,234` is 1.234 with a comma table).
#[must_use]
pub fn number(cell: &str, mark: Decimal) -> Option<f64> {
    let text = cell.trim();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let first = digits.chars().next()?;
    let last = digits.chars().last()?;
    if !first.is_ascii_digit()
        || !last.is_ascii_digit()
        || !digits
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
    {
        return None;
    }
    let decimal = plain_decimal(digits).or_else(|| {
        let lone = digits.matches(['.', ',']).count() == 1;
        (lone && digits.contains(mark.char())).then_some(mark.char())
    });
    let (whole, fraction) = match decimal {
        Some(sep) => {
            if digits.matches(sep).count() != 1 {
                return None;
            }
            let (whole, fraction) = digits.split_once(sep)?;
            (whole, fraction)
        }
        None => (digits, ""),
    };
    if fraction.contains(['.', ',']) {
        return None;
    }
    // The thousands separators of the whole part: one kind, groups of three.
    let mut groups = whole.split(['.', ',']);
    let head = groups.next()?;
    if head.is_empty() {
        return None;
    }
    let mut plain = head.to_owned();
    let mut kinds = whole.chars().filter(|c| matches!(c, '.' | ','));
    if let Some(kind) = kinds.next()
        && (kinds.any(|c| c != kind) || head.len() > 3 || Some(kind) == decimal)
    {
        return None;
    }
    for group in groups {
        if group.len() != 3 {
            return None;
        }
        plain.push_str(group);
    }
    if !fraction.is_empty() {
        plain.push('.');
        plain.push_str(fraction);
    }
    let value: f64 = plain.parse().ok()?;
    value
        .is_finite()
        .then_some(if negative { -value } else { value })
}

/// The decimal mark most of the numbers of `set` use, a point when none
/// says (S144-04).
#[must_use]
pub fn decimal_mark(set: &DataSet) -> Decimal {
    let (mut points, mut commas) = (0usize, 0usize);
    for row in &set.rows {
        for cell in &row.values {
            let text = cell.trim();
            let digits = text.trim_start_matches(['-', '+']);
            if digits.is_empty()
                || !digits
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
            {
                continue;
            }
            match plain_decimal(digits) {
                Some('.') => points += 1,
                Some(',') => commas += 1,
                _ => {}
            }
        }
    }
    if commas > points {
        Decimal::Comma
    } else {
        Decimal::Point
    }
}

/// `text` without the spaces around, in lower case and without accents.
fn fold(text: &str) -> String {
    text.trim()
        .chars()
        .flat_map(plain_letters)
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether `cell` meets `condition`, and whether it failed for not being a
/// number.
fn meets(condition: &Condition, cell: &str, mark: Decimal) -> (bool, bool) {
    let text = fold(cell);
    let value = fold(&condition.value);
    let numbers = |a: &str| number(a, mark);
    match condition.compare {
        Compare::Empty => (text.is_empty(), false),
        Compare::NotEmpty => (!text.is_empty(), false),
        Compare::Equals | Compare::NotEquals => {
            let same = match (numbers(cell), numbers(&condition.value)) {
                (Some(a), Some(b)) => a == b,
                _ => text == value,
            };
            (same == (condition.compare == Compare::Equals), false)
        }
        Compare::Contains => (text.contains(&value), false),
        Compare::NotContains => (!text.contains(&value), false),
        Compare::StartsWith => (text.starts_with(&value), false),
        Compare::EndsWith => (text.ends_with(&value), false),
        numeric => {
            let Some(x) = numbers(cell) else {
                return (false, !text.is_empty());
            };
            let Some(v) = numbers(&condition.value) else {
                return (false, false);
            };
            let holds = match numeric {
                Compare::Greater => x > v,
                Compare::GreaterOrEqual => x >= v,
                Compare::Less => x < v,
                Compare::LessOrEqual => x <= v,
                _ => {
                    let Some(u) = numbers(&condition.upto) else {
                        return (false, false);
                    };
                    let (low, high) = if v <= u { (v, u) } else { (u, v) };
                    (low..=high).contains(&x)
                }
            };
            (holds, false)
        }
    }
}

/// Whether row `row` of `set` meets `rule`. A column the table does not
/// have reads as an empty cell; a rule with no conditions holds.
#[must_use]
pub fn shows(rule: &ShowWhen, set: &DataSet, row: usize, mark: Decimal) -> Shown {
    let mut not_number = false;
    let results: Vec<bool> = rule
        .conditions
        .iter()
        .map(|condition| {
            let cell = set
                .column_by_key(&condition.column)
                .and_then(|c| set.value(row, c.id))
                .unwrap_or_default();
            let (holds, wrong) = meets(condition, cell, mark);
            not_number |= wrong;
            holds
        })
        .collect();
    let holds = if rule.all {
        results.iter().all(|h| *h)
    } else {
        results.is_empty() || results.iter().any(|h| *h)
    };
    Shown { holds, not_number }
}

/// The template elements of `page` not shown for `row`, with every element
/// inside them: the ones whose rule does not hold, and the «otherwise» of
/// the ones whose rule does.
pub(crate) fn hidden(
    page: &gafira_doc::Page,
    set: &DataSet,
    row: usize,
    mark: Decimal,
) -> BTreeSet<NodeId> {
    let mut out = BTreeSet::new();
    for (id, node) in &page.nodes {
        let Some(rule) = &node.base.show_when else {
            continue;
        };
        if shows(rule, set, row, mark).holds {
            if let Some(other) = rule.otherwise
                && other != *id
                && page.nodes.contains_key(&other)
            {
                out.insert(other);
            }
        } else {
            out.insert(*id);
        }
    }
    let mut stack: Vec<NodeId> = out.iter().copied().collect();
    while let Some(id) = stack.pop() {
        if let Some(node) = page.nodes.get(&id) {
            for child in &node.children {
                if out.insert(*child) {
                    stack.push(*child);
                }
            }
        }
    }
    out
}

/// The elements of `pages` whose rule names a column `set` does not have,
/// with that column (S144-09): they block the run, like an unknown field.
#[must_use]
pub fn rule_columns_unknown(
    doc: &Document,
    set: &DataSet,
    pages: &[PageId],
) -> Vec<(PageId, NodeId, String)> {
    let mut out = Vec::new();
    for page in pages.iter().filter_map(|id| doc.page(*id)) {
        for (id, node) in &page.nodes {
            let Some(rule) = &node.base.show_when else {
                continue;
            };
            let mut seen = BTreeSet::new();
            for condition in &rule.conditions {
                if set.column_by_key(&condition.column).is_none()
                    && seen.insert(condition.column.as_str())
                {
                    out.push((page.id, *id, condition.column.clone()));
                }
            }
        }
    }
    out
}

/// For each element of `pages` with a rule: in how many of `rows` it is
/// shown, and in how many a cell was not the number a condition wanted
/// (S144-09).
#[must_use]
pub fn rule_counts(
    doc: &Document,
    set: &DataSet,
    pages: &[PageId],
    rows: &[usize],
) -> Vec<(PageId, NodeId, usize, usize)> {
    let mark = decimal_mark(set);
    let mut out = Vec::new();
    for page in pages.iter().filter_map(|id| doc.page(*id)) {
        for (id, node) in &page.nodes {
            let Some(rule) = &node.base.show_when else {
                continue;
            };
            let (mut shown, mut wrong) = (0, 0);
            for row in rows {
                let s = shows(rule, set, *row, mark);
                shown += usize::from(s.holds);
                wrong += usize::from(s.not_number);
            }
            out.push((page.id, *id, shown, wrong));
        }
    }
    out
}
