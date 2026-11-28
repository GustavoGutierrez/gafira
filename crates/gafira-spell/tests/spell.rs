//! Spec 116: words, checking and suggestions.

use std::sync::OnceLock;

use gafira_spell::{Language, Speller, words};

fn spanish() -> &'static Speller {
    static S: OnceLock<Speller> = OnceLock::new();
    S.get_or_init(|| Speller::new(Language::Spanish).expect("the Spanish dictionary"))
}

fn english() -> &'static Speller {
    static S: OnceLock<Speller> = OnceLock::new();
    S.get_or_init(|| Speller::new(Language::English).expect("the English dictionary"))
}

/// The words of `text` at `ranges`.
fn at(text: &str, ranges: &[std::ops::Range<usize>]) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    ranges
        .iter()
        .map(|r| chars[r.clone()].iter().collect())
        .collect()
}

// S116-01: the words are the runs of letters, by char index; an apostrophe
// between letters stays inside; numbers, words with digits and the fields
// of bulk create ({{key}}, spec 104) are left out.
#[test]
fn s116_01_the_words_of_a_text() {
    assert_eq!(words("Hola, mundo"), vec![0..4, 6..11]);
    assert_eq!(
        at("Canción del árbol", &words("Canción del árbol")),
        ["Canción", "del", "árbol"]
    );
    assert_eq!(at("don't stop", &words("don't stop")), ["don't", "stop"]);
    assert_eq!(at("rock’n’roll!", &words("rock’n’roll!")), ["rock’n’roll"]);
    assert_eq!(
        at("'quote' here", &words("'quote' here")),
        ["quote", "here"]
    );
    let text = "Hola {{nombre}}, 25 años y mp3";
    assert_eq!(at(text, &words(text)), ["Hola", "años", "y"]);
    assert_eq!(at("dos\nlíneas", &words("dos\nlíneas")), ["dos", "líneas"]);
    assert!(words("").is_empty());
    assert!(words("  123 , ... ").is_empty());
}

// S116-02: Spanish knows its words, with accents, plurals and a capital at
// the start of a sentence; it marks what it does not know.
#[test]
fn s116_02_spanish_marks_what_it_does_not_know() {
    let es = spanish();
    assert_eq!(es.language(), Language::Spanish);
    assert!(
        es.misspelled("Hola mundo, la canción de los árboles")
            .is_empty()
    );
    assert!(es.misspelled("Casas pequeñas").is_empty());
    let text = "Hola munod, una cancion";
    assert_eq!(at(text, &es.misspelled(text)), ["munod", "cancion"]);
    assert!(!es.check("munod"));
    assert!(es.check("mundo"));
}

// S116-03: English the same.
#[test]
fn s116_03_english_marks_what_it_does_not_know() {
    let en = english();
    assert!(
        en.misspelled("Hello world, don't stop the songs")
            .is_empty()
    );
    let text = "Hello wrold and frends";
    assert_eq!(at(text, &en.misspelled(text)), ["wrold", "frends"]);
}

// S116-04: suggestions for a word it does not know, the likeliest first, at
// most `max`, and the same every time.
#[test]
fn s116_04_suggestions_are_bounded_and_stable() {
    let es = spanish();
    let found = es.suggestions("munod", 5);
    assert!(found.iter().any(|w| w == "mundo"), "{found:?}");
    assert!(found.len() <= 5);
    assert_eq!(es.suggestions("munod", 5), found, "stable");
    let en = english();
    let found = en.suggestions("wrold", 3);
    assert!(found.iter().any(|w| w == "world"), "{found:?}");
    assert!(found.len() <= 3);
    assert!(en.suggestions("wrold", 0).is_empty());
}
