//! Punctuation and common mistakes (spec 167): what a dictionary cannot see,
//! because each word is right by itself. A few rules that are rarely wrong,
//! not a grammar: a mark on a right text costs more than one missed.
//!
//! Like the rest of the crate, the same text always gives the same answer
//! and nothing leaves the computer.

use std::ops::Range;

use crate::catalog::base;

/// What a rule found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// More than one blank between two words.
    Spaces,
    /// A blank before a mark, or none after it.
    Mark,
    /// The opening `¿` or `¡` is missing.
    Opening,
    /// The same word twice.
    Repeated,
    /// Right words in the wrong place («haber si»).
    Mistake,
}

/// A piece of the text, by char indices, and what goes in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub range: Range<usize>,
    pub kind: Kind,
    pub fix: String,
}

/// What the rules of `language` (a tag) find in `text`, in order and apart
/// from each other.
#[must_use]
pub fn check(text: &str, language: &str) -> Vec<Finding> {
    let chars: Vec<char> = text.chars().collect();
    let language = base(language);
    let words = words(&chars);
    let mut out = Vec::new();
    spaces(&chars, &mut out);
    if language != "fr" {
        marks(&chars, &mut out);
    }
    if language == "es" {
        openings(&chars, &mut out);
    }
    repeated(&chars, &words, language, &mut out);
    mistakes(&chars, &words, language, &mut out);
    if language == "en" {
        articles(&chars, &words, &mut out);
    }
    out.sort_by_key(|f| (f.range.start, f.range.end));
    // One thing at a time: a finding over another waits for the next check.
    let mut end = 0;
    out.retain(|f| {
        let apart = f.range.start >= end;
        if apart {
            end = f.range.end;
        }
        apart
    });
    out
}

/// The runs of letters of the text, digits and codes left out.
fn words(chars: &[char]) -> Vec<Range<usize>> {
    let text: String = chars.iter().collect();
    crate::words(&text)
}

fn small(chars: &[char], range: &Range<usize>) -> String {
    chars[range.clone()]
        .iter()
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn blank(c: char) -> bool {
    c == ' ' || c == '\u{a0}'
}

/// Whether only blanks are between two words, on one line.
fn beside(chars: &[char], a: &Range<usize>, b: &Range<usize>) -> bool {
    a.end < b.start && chars[a.end..b.start].iter().all(|c| blank(*c))
}

fn spaces(chars: &[char], out: &mut Vec<Finding>) {
    let mut i = 0;
    while i < chars.len() {
        if !blank(chars[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && blank(chars[i]) {
            i += 1;
        }
        // Not at the ends of a line: there they place the words.
        let inside = start > 0
            && chars[start - 1] != '\n'
            && chars
                .get(i)
                .is_some_and(|c| *c != '\n' && !",.;:!?".contains(*c));
        if inside && i - start > 1 {
            out.push(Finding {
                range: start..i,
                kind: Kind::Spaces,
                fix: " ".to_owned(),
            });
        }
    }
}

fn marks(chars: &[char], out: &mut Vec<Finding>) {
    for (i, c) in chars.iter().enumerate() {
        if !",;:.!?".contains(*c) {
            continue;
        }
        let start = (0..i)
            .rev()
            .find(|&j| !blank(chars[j]))
            .map_or(0, |j| j + 1);
        let after = chars.get(i + 1).copied();
        let ends = after.is_none_or(|c| c.is_whitespace());
        let word_before = start > 0 && chars[start - 1].is_alphanumeric();
        let joined = matches!(c, ',' | ';') && after.is_some_and(char::is_alphabetic);
        let before = start < i && word_before && (ends || joined);
        let glued = joined && i > 0 && (chars[i - 1].is_alphabetic() || before);
        if before || glued {
            out.push(Finding {
                range: start..i + 1,
                kind: Kind::Mark,
                fix: if glued {
                    format!("{c} ")
                } else {
                    c.to_string()
                },
            });
        }
    }
}

/// A question or an exclamation of Spanish without its opening mark: from
/// the start of the sentence.
fn openings(chars: &[char], out: &mut Vec<Finding>) {
    let mut start = 0;
    let mut opened = false;
    for (i, c) in chars.iter().enumerate() {
        match c {
            '¿' | '¡' => opened = true,
            // A question may go on in the next line of a design.
            '\n' if !opened => start = i + 1,
            '.' | '…' if chars.get(i + 1).is_none_or(|c| c.is_whitespace()) => {
                (start, opened) = (i + 1, false);
            }
            '?' | '!' => {
                let first = (start..i).find(|&j| chars[j].is_alphanumeric());
                if let (false, Some(first)) = (opened, first) {
                    let open = if *c == '?' { '¿' } else { '¡' };
                    let end = (first..i)
                        .find(|&j| !chars[j].is_alphanumeric())
                        .unwrap_or(i);
                    let word: String = chars[first..end].iter().collect();
                    out.push(Finding {
                        range: first..end,
                        kind: Kind::Opening,
                        fix: format!("{open}{word}"),
                    });
                }
                // «?!» closes both.
                if !chars.get(i + 1).is_some_and(|c| matches!(c, '?' | '!')) {
                    (start, opened) = (i + 1, false);
                } else {
                    opened = true;
                }
            }
            _ => {}
        }
    }
}

/// Words said twice on purpose.
const TWICE: &[&str] = &[
    "no", "sí", "si", "ya", "muy", "bla", "ja", "je", "jo", "ha", "he", "hey", "hola", "casi",
    "bye", "had", "that", "so", "very", "yes", "go", "nos", "chan", "tan", "toc", "clic",
];

fn repeated(chars: &[char], words: &[Range<usize>], language: &str, out: &mut Vec<Finding>) {
    if !matches!(
        language,
        "es" | "en" | "pt" | "fr" | "it" | "ca" | "gl" | "de"
    ) {
        return;
    }
    for pair in words.windows(2) {
        let word = small(chars, &pair[0]);
        // «nous nous», «vous vous» and «die die» are right.
        let right = TWICE.contains(&word.as_str())
            || (language == "fr" && matches!(word.as_str(), "nous" | "vous"))
            || (language == "de" && matches!(word.as_str(), "die" | "der" | "das" | "sie"));
        if beside(chars, &pair[0], &pair[1]) && !right && word == small(chars, &pair[1]) {
            out.push(Finding {
                range: pair[0].start..pair[1].end,
                kind: Kind::Repeated,
                fix: chars[pair[0].clone()].iter().collect(),
            });
        }
    }
}

/// Words in a row that are wrong together, and what they should be.
const SPANISH: &[(&[&str], &str)] = &[
    (&["vamos", "haber"], "vamos a ver"),
    (&["voy", "ha"], "voy a"),
    (&["vas", "ha"], "vas a"),
    (&["va", "ha"], "va a"),
    (&["vamos", "ha"], "vamos a"),
    (&["van", "ha"], "van a"),
    (&["a", "hecho"], "ha hecho"),
    (&["a", "echo"], "ha hecho"),
    (&["ha", "echo"], "ha hecho"),
    (&["he", "echo"], "he hecho"),
    (&["has", "echo"], "has hecho"),
    (&["han", "echo"], "han hecho"),
    (&["hemos", "echo"], "hemos hecho"),
    (&["había", "echo"], "había hecho"),
    (&["de", "el"], "del"),
    (&["la", "agua"], "el agua"),
    (&["la", "águila"], "el águila"),
    (&["hubieron", "fiestas"], "hubo fiestas"),
    (&["hubieron", "muchos"], "hubo muchos"),
    (&["hubieron", "muchas"], "hubo muchas"),
    (&["más", "mejor"], "mejor"),
    (&["más", "peor"], "peor"),
    (&["atravez", "de"], "a través de"),
];

const ENGLISH: &[(&[&str], &str)] = &[
    (&["could", "of"], "could have"),
    (&["should", "of"], "should have"),
    (&["would", "of"], "would have"),
    (&["must", "of"], "must have"),
    (&["your", "welcome"], "you're welcome"),
    (&["better", "then"], "better than"),
    (&["more", "then"], "more than"),
    (&["less", "then"], "less than"),
    (&["alot", "of"], "a lot of"),
];

fn mistakes(chars: &[char], words: &[Range<usize>], language: &str, out: &mut Vec<Finding>) {
    let table = match language {
        "es" => SPANISH,
        "en" => ENGLISH,
        _ => return,
    };
    let small: Vec<String> = words.iter().map(|w| small(chars, w)).collect();
    let in_a_row = |at: usize, count: usize| {
        words[at..at + count]
            .windows(2)
            .all(|pair| beside(chars, &pair[0], &pair[1]))
    };
    let mut push = |range: Range<usize>, fix: &str| {
        let capital = chars[range.start].is_uppercase();
        out.push(Finding {
            range,
            kind: Kind::Mistake,
            fix: if capital {
                capitalised(fix)
            } else {
                fix.to_owned()
            },
        });
    };
    for at in 0..words.len() {
        for (wrong, right) in table {
            let count = wrong.len();
            if at + count > words.len()
                || !small[at..at + count]
                    .iter()
                    .zip(*wrong)
                    .all(|(a, b)| a == b)
                || !in_a_row(at, count)
            {
                continue;
            }
            // «de El Salvador» is a name.
            if *wrong == ["de", "el"] && chars[words[at + 1].start].is_uppercase() {
                continue;
            }
            push(words[at].start..words[at + count - 1].end, right);
        }
        if language != "es" {
            continue;
        }
        // «Haber si» at the start of a sentence; «puede haber si…» is right.
        let first = !chars[..words[at].start]
            .iter()
            .rev()
            .take_while(|c| !matches!(c, '.' | '\n' | '¡' | '¿' | '!' | '?' | ',' | ':'))
            .any(|c| !c.is_whitespace());
        if small[at] == "haber"
            && first
            && at + 1 < words.len()
            && matches!(small[at + 1].as_str(), "si" | "qué" | "cuándo" | "cómo")
            && in_a_row(at, 2)
        {
            push(words[at].clone(), "a ver");
        }
        // A question that starts with «porque».
        if small[at] == "porque" && words[at].start > 0 && chars[words[at].start - 1] == '¿' {
            push(words[at].clone(), "por qué");
        }
    }
}

fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// `a` before a vowel and `an` before a consonant, by the letter, leaving
/// alone the words whose sound is another.
fn articles(chars: &[char], words: &[Range<usize>], out: &mut Vec<Finding>) {
    for pair in words.windows(2) {
        let (article, next) = (small(chars, &pair[0]), small(chars, &pair[1]));
        if !matches!(article.as_str(), "a" | "an")
            || !beside(chars, &pair[0], &pair[1])
            || next.chars().count() < 3
            // Initials are said by their letters.
            || chars[pair[1].clone()].iter().skip(1).any(|c| c.is_uppercase())
            // «A» may be a name or a note.
            || ["h", "u", "eu", "ew", "one", "once"].iter().any(|s| next.starts_with(s))
        {
            continue;
        }
        let vowel = next.starts_with(['a', 'e', 'i', 'o']);
        if vowel == (article == "an") {
            continue;
        }
        let right = if vowel { "an" } else { "a" };
        out.push(Finding {
            range: pair[0].clone(),
            kind: Kind::Mistake,
            fix: if chars[pair[0].start].is_uppercase() {
                capitalised(right)
            } else {
                right.to_owned()
            },
        });
    }
}
