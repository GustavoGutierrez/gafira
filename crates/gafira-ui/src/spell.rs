//! The spell checker of the words being written (spec 116): the language
//! of the interface picks the dictionary, the words it does not know get a
//! wavy line, and a right click on one offers its spellings.

use std::ops::Range;
use std::sync::OnceLock;

use egui::Pos2;
use gafira_ports::i18n::Locale;
use gafira_spell::{Language, Speller};

/// The dictionary for the language of the interface.
pub(crate) fn language(locale: Locale) -> Language {
    match locale {
        Locale::Es => Language::Spanish,
        Locale::En => Language::English,
    }
}

/// The speller of `language`, read once on first use; `None` if its
/// dictionary could not be read (then nothing is marked).
pub(crate) fn speller(language: Language) -> Option<&'static Speller> {
    static SPANISH: OnceLock<Option<Speller>> = OnceLock::new();
    static ENGLISH: OnceLock<Option<Speller>> = OnceLock::new();
    let cell = match language {
        Language::Spanish => &SPANISH,
        Language::English => &ENGLISH,
    };
    cell.get_or_init(|| match Speller::new(language) {
        Ok(speller) => Some(speller),
        Err(error) => {
            eprintln!("spell: {error}");
            None
        }
    })
    .as_ref()
}

/// The words being written and the ones the dictionary does not know, so
/// they are checked again only when the words change.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Marks {
    pub(crate) language: Language,
    pub(crate) words: String,
    pub(crate) wrong: Vec<Range<usize>>,
}

/// A right click on a word the dictionary does not know.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Menu {
    pub(crate) range: Range<usize>,
    pub(crate) word: String,
    pub(crate) spellings: Vec<String>,
}

/// How many spellings the menu offers.
pub(crate) const SPELLINGS: usize = 5;

/// `words` with the chars at `range` replaced by `with`.
pub(crate) fn replaced(words: &str, range: Range<usize>, with: &str) -> String {
    let chars: Vec<char> = words.chars().collect();
    let end = range.end.min(chars.len());
    let start = range.start.min(end);
    chars[..start]
        .iter()
        .copied()
        .chain(with.chars())
        .chain(chars[end..].iter().copied())
        .collect()
}

/// The chars at `range` of `words`.
pub(crate) fn word_at(words: &str, range: Range<usize>) -> String {
    words.chars().skip(range.start).take(range.len()).collect()
}

/// The wavy line under a word from `from` to `to` on one row: up and down
/// by `height` every `step` px.
pub(crate) fn wave(from: Pos2, to: Pos2, height: f32, step: f32) -> Vec<Pos2> {
    let mut points = vec![from];
    if step <= 0.0 || to.x <= from.x {
        points.push(to);
        return points;
    }
    let mut x = from.x;
    let mut up = true;
    while x + step < to.x {
        x += step;
        let y = if up { from.y - height } else { from.y };
        points.push(Pos2::new(x, y));
        up = !up;
    }
    points.push(Pos2::new(to.x, if up { from.y - height } else { from.y }));
    points
}

/// The rows of `galley` the chars at `range` lie on, as underline ends in
/// galley coordinates: one segment per row a wrapped word spans.
pub(crate) fn underlines(galley: &egui::Galley, range: Range<usize>) -> Vec<(Pos2, Pos2)> {
    let at = |i: usize| galley.pos_from_cursor(egui::text::CCursor::new(i));
    let mut out: Vec<(Pos2, Pos2)> = Vec::new();
    for i in range {
        let (a, b) = (at(i), at(i + 1));
        // A char at the end of a row: the next one starts the next row.
        if (a.max.y - b.max.y).abs() > 0.5 {
            continue;
        }
        let y = a.max.y;
        match out.last_mut() {
            Some((_, end)) if (end.y - y).abs() <= 0.5 && (end.x - a.min.x).abs() <= 0.5 => {
                end.x = b.min.x;
            }
            _ => out.push((Pos2::new(a.min.x, y), Pos2::new(b.min.x, y))),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // S116-05: replacing a word by its spelling keeps the rest, by chars.
    #[test]
    fn s116_05_a_spelling_replaces_only_its_word() {
        assert_eq!(replaced("Hola munod!", 5..10, "mundo"), "Hola mundo!");
        assert_eq!(replaced("canción mal", 8..11, "bien"), "canción bien");
        assert_eq!(replaced("ab", 0..2, ""), "");
        assert_eq!(replaced("ab", 5..9, "c"), "abc", "past the end appends");
        assert_eq!(word_at("Hola munod!", 5..10), "munod");
        assert_eq!(language(Locale::Es), Language::Spanish);
        assert_eq!(language(Locale::En), Language::English);
    }

    // S116-05: the wavy line runs from one end to the other, up and down.
    #[test]
    fn s116_05_the_wave_spans_the_word() {
        let points = wave(Pos2::new(0.0, 10.0), Pos2::new(10.0, 10.0), 2.0, 3.0);
        assert_eq!(points.first(), Some(&Pos2::new(0.0, 10.0)));
        assert_eq!(points.last().map(|p| p.x), Some(10.0));
        assert!(points.iter().any(|p| p.y == 8.0) && points.iter().all(|p| p.y >= 8.0));
        assert!(points.windows(2).all(|w| w[0].x <= w[1].x));
        assert_eq!(wave(Pos2::ZERO, Pos2::ZERO, 2.0, 3.0).len(), 2);
    }
}
