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

// S167-13: addresses, mentions, hashtags, variables and codes are not words;
// titles in capitals are.
#[test]
fn s167_13_what_is_not_a_word() {
    let of = |text: &str| at(text, &words(text));
    assert_eq!(
        of("Visita https://gafira.com/es?a=hola hoy"),
        ["Visita", "hoy"]
    );
    assert_eq!(of("mira www.gafira.com, dice"), ["mira", "dice"]);
    assert_eq!(of("y gafira.com."), ["y"]);
    assert_eq!(
        of("Escribe a ana.ruiz@correo.co ya"),
        ["Escribe", "a", "ya"]
    );
    assert_eq!(of("con @anaruiz y #VeranoLargo"), ["con", "y"]);
    assert_eq!(of("Hola {nombre_cliente}, bien"), ["Hola", "bien"]);
    assert_eq!(of("color #ff6b57 y #FACADE"), ["color", "y"]);
    assert_eq!(of("mi_variable suelta"), ["suelta"]);
    assert_eq!(of("GRAN VENTA"), ["GRAN", "VENTA"]);
    assert_eq!(of("fin.Otra frase"), ["fin", "Otra", "frase"]);
    assert_eq!(of("pan/vino y sí;no"), ["pan", "vino", "y", "sí", "no"]);
}

// S167-14: a dictionary from its files; a line it cannot read is left out
// instead of losing the dictionary, and rubbish is an error.
#[test]
fn s167_14_a_dictionary_from_files() {
    let aff = "SET UTF-8\nFLAG num\nTRY aeiou\n";
    let good = Speller::from_files(aff, "2\ncasa\nperro\n").expect("reads");
    assert!(good.check("casa") && !good.check("gato"));
    let odd = Speller::from_files(aff, "3\ncasa\nroto/2x,1\nperro\n").expect("reads the rest");
    assert!(odd.check("casa") && odd.check("perro"));
    assert!(Speller::from_files("SFX A Y 1\nSFX", "x").is_err());
}

// S167-15: the languages there are to download: each once, with a name in
// both languages, over HTTPS at a fixed version and with its digest.
#[test]
fn s167_15_the_catalogue_is_whole() {
    use gafira_spell::catalog::{LANGUAGES, find};
    let mut tags: Vec<&str> = LANGUAGES.iter().map(|l| l.tag).collect();
    tags.sort_unstable();
    let count = tags.len();
    tags.dedup();
    assert_eq!(tags.len(), count, "each once");
    for language in LANGUAGES {
        assert!(!language.es.is_empty() && !language.en.is_empty());
        assert!(!language.license.is_empty(), "{}", language.tag);
        assert_eq!(
            language.files.is_none(),
            ["es", "en-US"].contains(&language.tag)
        );
        for file in language.files.iter().flatten() {
            assert!(file.url.starts_with("https://") && file.url.contains('@'));
            assert!(file.sha256.len() == 64 && file.size > 0);
        }
    }
    assert_eq!(find("es-CO").map(|l| l.es), Some("Español (Colombia)"));
    assert_eq!(find("en").map(|l| l.tag), Some("en-US"));
    assert!(find("xx").is_none());
}

// S167-16: the language of a text: the one that knows most of its words,
// and only when it is clear.
#[test]
fn s167_16_the_language_of_a_text() {
    use gafira_spell::knows;
    let share = |s: &Speller, t: &str| knows(s, t);
    let text = "Welcome to our summer sale";
    assert_eq!(share(english(), text), (5, 5));
    assert!(share(spanish(), text).0 <= 2);
}
