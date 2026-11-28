//! Spell checking for Gafira (spec 116): the words of a text, the ones a
//! Hunspell dictionary does not know, and suggestions for them, in Spanish
//! or English. The dictionaries are part of the binary (`assets/dictionaries`).
//!
//! Pure engine code: no I/O, no threads, no `unsafe`. The same text and
//! language always give the same answer.
#![forbid(unsafe_code)]

use std::ops::Range;

/// A language with a dictionary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Language {
    Spanish,
    English,
}

/// The dictionary of a language could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpellError(pub String);

impl std::fmt::Display for SpellError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "dictionary: {}", self.0)
    }
}

impl std::error::Error for SpellError {}

/// The words of `text` worth checking, as ranges of char indices: runs of
/// letters, with an apostrophe kept between two letters (`don't`). A run
/// with a digit (`mp3`, `25`) and the fields of bulk create (`{{key}}`,
/// spec 104) are not words.
pub fn words(text: &str) -> Vec<Range<usize>> {
    let chars: Vec<char> = text.chars().collect();
    let hidden = fields(&chars);
    let letter_at = |i: usize| chars.get(i).is_some_and(|c| c.is_alphabetic());
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if hidden[i] || !chars[i].is_alphanumeric() {
            i += 1;
            continue;
        }
        let start = i;
        let mut digit = false;
        while i < chars.len() && !hidden[i] {
            let c = chars[i];
            if c.is_alphanumeric() {
                digit |= !c.is_alphabetic();
                i += 1;
            } else if is_apostrophe(c) && i > start && letter_at(i - 1) && letter_at(i + 1) {
                i += 1;
            } else {
                break;
            }
        }
        if !digit {
            out.push(start..i);
        }
    }
    out
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '\u{2019}')
}

/// Which chars are inside a field `{{...}}`, braces included.
fn fields(chars: &[char]) -> Vec<bool> {
    let mut hidden = vec![false; chars.len()];
    let mut i = 0;
    while i + 1 < chars.len() {
        if chars[i] == '{' && chars[i + 1] == '{' {
            let close = (i + 2..chars.len().saturating_sub(1))
                .find(|&j| chars[j] == '}' && chars[j + 1] == '}');
            if let Some(j) = close {
                hidden[i..=j + 1].iter_mut().for_each(|h| *h = true);
                i = j + 2;
                continue;
            }
        }
        i += 1;
    }
    hidden
}

type Dictionary = spellbook::Dictionary<foldhash::fast::FixedState>;

/// A dictionary, ready to check.
pub struct Speller {
    language: Language,
    dictionary: Dictionary,
}

impl Speller {
    /// The dictionary of `language`, parsed from the embedded files. Parsing
    /// takes a moment (a fraction of a second): keep the speller.
    pub fn new(language: Language) -> Result<Self, SpellError> {
        let (aff, dic) = match language {
            Language::Spanish => (
                include_str!("../../../assets/dictionaries/es/index.aff"),
                include_str!("../../../assets/dictionaries/es/index.dic"),
            ),
            Language::English => (
                include_str!("../../../assets/dictionaries/en/index.aff"),
                include_str!("../../../assets/dictionaries/en/index.dic"),
            ),
        };
        // A fixed seed: the same suggestions, in the same order, every run.
        let hasher = foldhash::fast::FixedState::with_seed(0);
        let dictionary = Dictionary::new_with_hasher(aff, dic, hasher)
            .map_err(|error| SpellError(error.to_string()))?;
        Ok(Self {
            language,
            dictionary,
        })
    }

    pub fn language(&self) -> Language {
        self.language
    }

    /// Whether `word` is spelled right; a typographic apostrophe counts as
    /// a straight one.
    pub fn check(&self, word: &str) -> bool {
        self.dictionary.check(&word.replace('\u{2019}', "'"))
    }

    /// The words of `text` the dictionary does not know, as char ranges.
    pub fn misspelled(&self, text: &str) -> Vec<Range<usize>> {
        let chars: Vec<char> = text.chars().collect();
        words(text)
            .into_iter()
            .filter(|range| {
                let word: String = chars[range.clone()].iter().collect();
                !self.check(&word)
            })
            .collect()
    }

    /// At most `max` spellings for `word`, the likeliest first.
    pub fn suggestions(&self, word: &str, max: usize) -> Vec<String> {
        if max == 0 {
            return Vec::new();
        }
        let mut found = Vec::new();
        self.dictionary
            .suggest(&word.replace('\u{2019}', "'"), &mut found);
        found.truncate(max);
        found
    }
}
