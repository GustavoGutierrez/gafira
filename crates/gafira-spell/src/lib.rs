//! Spell checking for Gafira (spec 116): the words of a text, the ones a
//! Hunspell dictionary does not know, and suggestions for them, in Spanish
//! or English. Those dictionaries are part of the binary
//! (`assets/dictionaries`); the ones of other languages are read from the
//! files the person downloads (spec 167, [`catalog`]).
//!
//! Pure engine code: no I/O, no threads, no `unsafe`. The same text and
//! language always give the same answer.
#![forbid(unsafe_code)]

pub mod catalog;
pub mod rules;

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
/// spec 104) are not words, nor are web and e-mail addresses, mentions,
/// hashtags, variables (`{name}`, `my_name`) and codes of colours (spec 167).
pub fn words(text: &str) -> Vec<Range<usize>> {
    let chars: Vec<char> = text.chars().collect();
    let mut hidden = fields(&chars);
    hide_codes(&chars, &mut hidden);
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

/// Hides the pieces between blanks that are not prose: addresses, mentions,
/// hashtags, colours and variables.
fn hide_codes(chars: &[char], hidden: &mut [bool]) {
    let mut start = 0;
    while start < chars.len() {
        if chars[start].is_whitespace() {
            start += 1;
            continue;
        }
        let end = (start..chars.len())
            .find(|&i| chars[i].is_whitespace())
            .unwrap_or(chars.len());
        let piece = &chars[start..end];
        if is_address(piece) {
            hidden[start..end].fill(true);
        }
        let mut i = start;
        while i < end {
            let c = chars[i];
            let opens = i == start || !chars[i - 1].is_alphanumeric();
            if matches!(c, '@' | '#') && opens {
                let to = run(chars, i + 1, end);
                hidden[i..to].fill(true);
                i = to.max(i + 1);
            } else if c == '{' {
                let to = (i..end).find(|&j| chars[j] == '}').map_or(i + 1, |j| j + 1);
                if to > i + 1 {
                    hidden[i..to].fill(true);
                }
                i = to;
            } else if c.is_alphanumeric() || c == '_' {
                let to = run(chars, i, end);
                if chars[i..to].contains(&'_') {
                    hidden[i..to].fill(true);
                }
                i = to;
            } else {
                i += 1;
            }
        }
        start = end;
    }
}

/// The end of the run of letters, digits and `_` from `from`.
fn run(chars: &[char], from: usize, end: usize) -> usize {
    (from..end)
        .find(|&i| !(chars[i].is_alphanumeric() || chars[i] == '_'))
        .unwrap_or(end)
}

/// Whether `piece`, without blanks, is a web or e-mail address: it has a
/// scheme, an `@` inside, starts with `www.`, or is a name and a short
/// ending in small letters (`gafira.com`), not two sentences without the
/// blank between them (`fin.Otra`).
fn is_address(piece: &[char]) -> bool {
    let text: String = piece.iter().collect();
    let bare = text.trim_matches(|c: char| !c.is_alphanumeric());
    if bare.contains("://") || bare.starts_with("www.") {
        return true;
    }
    if let Some((name, host)) = bare.split_once('@') {
        return !name.is_empty() && host.contains('.');
    }
    let host = bare.split(['/', '?', ':']).next().unwrap_or_default();
    let Some((name, ending)) = host.rsplit_once('.') else {
        return false;
    };
    !name.is_empty()
        && ENDINGS.contains(&ending)
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.'))
}

/// The endings that make `name.ending` an address without `www.`.
const ENDINGS: &[&str] = &[
    "com", "net", "org", "io", "co", "app", "dev", "info", "edu", "gov", "shop", "store", "blog",
    "me", "tv", "ai",
];

/// How many of the words of `text` `speller` knows, and how many there are
/// (spec 167): what tells the language of a text.
#[must_use]
pub fn knows(speller: &Speller, text: &str) -> (usize, usize) {
    let all = words(text).len();
    (all - speller.misspelled(text).len(), all)
}

type Dictionary = spellbook::Dictionary<foldhash::fast::FixedState>;

/// The most lines of a dictionary left out because they cannot be read.
const ODD_LINES: usize = 20;

/// A dictionary, ready to check.
pub struct Speller {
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
        Self::from_files(aff, dic)
    }

    /// A dictionary from its Hunspell files, the rules and the words (spec
    /// 167). Some have a word or two written wrong: those lines are left
    /// out instead of losing the dictionary.
    ///
    /// # Errors
    /// When the rules, or many of the words, cannot be read.
    pub fn from_files(aff: &str, dic: &str) -> Result<Self, SpellError> {
        // A fixed seed: the same suggestions, in the same order, every run.
        let read = |dic: &str| {
            let hasher = foldhash::fast::FixedState::with_seed(0);
            Dictionary::new_with_hasher(aff, dic, hasher)
        };
        let mut error = match read(dic) {
            Ok(dictionary) => return Ok(Self { dictionary }),
            Err(error) => error,
        };
        let mut lines: Vec<&str> = dic.lines().collect();
        for _ in 0..ODD_LINES {
            // The first line is the number of words.
            let odd = match (error.source, error.line_number) {
                (spellbook::ParseDictionaryErrorSource::Dic, Some(line)) if line > 1 => line - 1,
                _ => break,
            };
            if odd >= lines.len() {
                break;
            }
            lines.remove(odd);
            match read(&lines.join("\n")) {
                Ok(dictionary) => return Ok(Self { dictionary }),
                Err(next) => error = next,
            }
        }
        Err(SpellError(error.to_string()))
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
