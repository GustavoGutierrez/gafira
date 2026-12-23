//! Spec 167: the language a piece of text is spell checked in.

use gafira_color::{Color, Rgba};
use gafira_doc::{Document, Dpi, RichText, SpanStyle, TextNode};

fn style() -> SpanStyle {
    SpanStyle {
        font: "Inter".to_owned(),
        size: 32.0,
        color: Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0)),
        bold: false,
        italic: false,
        gradient: None,
    }
}

fn plain(text: &str) -> RichText {
    RichText::plain(text, &style())
}

// S167-05: only the letters chosen take the language, and it changes nothing
// of how the text is drawn.
#[test]
fn s167_05_a_language_is_of_the_letters_chosen() {
    let mut text = plain("La Summer collection llega\nhoy");
    text.set_language(3..20, Some("en"));
    assert_eq!(text.plain_text(), "La Summer collection llega\nhoy");
    assert_eq!(
        text.languages(0..text.char_count()),
        vec![(0..3, None), (3..20, Some("en")), (20..30, None)]
    );
    assert_eq!(text.languages(3..20), vec![(3..20, Some("en"))]);
    assert_eq!(text.language_at(3), Some("en"));
    assert_eq!(text.language_at(20), None);
    assert!(!text.mixed(), "one look");
    assert!(
        !TextNode {
            content: text.clone(),
            ..TextNode::plain("", &style())
        }
        .styled()
    );
    let same = text.clone();
    text.set_language(5..5, Some("fr"));
    assert_eq!(text, same, "an empty range changes nothing");
    text.set_language(0..30, None);
    assert_eq!(text, plain("La Summer collection llega\nhoy"), "taken off");
}

// S167-05: writing and restyling keep the languages; what is typed takes the
// one of the letter before, or the one chosen for it.
#[test]
fn s167_05_languages_stay_through_edits() {
    let mut text = plain("uno two tres");
    text.set_language(4..7, Some("en"));
    let typed = text.edited("uno twos tres");
    assert_eq!(
        typed.languages(0..13),
        vec![(0..4, None), (4..8, Some("en")), (8..13, None)]
    );
    let chosen = text.edited_in("uno two tres four", Some(Some("en")));
    assert_eq!(
        chosen.languages(8..17),
        vec![(8..12, None), (12..17, Some("en"))]
    );
    let inherited = text.edited_in("uno twoX tres", Some(None));
    assert_eq!(inherited.language_at(7), None);
    let mut bold = text.clone();
    bold.restyle(0..12, &|s| s.bold = true);
    assert_eq!(bold.languages(0..12), text.languages(0..12));
    // The first letters of an empty text, in the language chosen for them.
    let first = plain("").edited_in("Hi", Some(Some("en")));
    assert_eq!(first.languages(0..2), vec![(0..2, Some("en"))]);
}

// S167-06: the languages are written only when there are any, and a file
// without them reads as before.
#[test]
fn s167_06_languages_are_saved_and_older_files_inherit() {
    let old = serde_json::to_string(&plain("Hola")).expect("writes");
    assert!(!old.contains("lang"), "{old}");
    let mut text = plain("Hola friend");
    text.set_language(5..11, Some("en-GB"));
    let json = serde_json::to_string(&text).expect("writes");
    assert!(json.contains(r#""lang":"en-GB""#), "{json}");
    assert_eq!(
        serde_json::from_str::<RichText>(&json).expect("reads"),
        text
    );

    let document = Document::from_parts(1, Dpi::new(96), Vec::new()).expect("valid");
    assert_eq!(document.language(), None);
    let bytes = document.to_json().expect("writes");
    assert!(!bytes.contains("language"), "{bytes}");
    let spanish = document.with_language(Some("es-CO".to_owned()));
    let bytes = spanish.to_json().expect("writes");
    let back = Document::from_json(bytes.as_bytes()).expect("reads");
    assert_eq!(back.language(), Some("es-CO"));
    assert_eq!(back, spanish);
}

// S167-04: a correction takes the look and the language of the word it
// replaces, not of the blank before it.
#[test]
fn s167_04_a_correction_keeps_the_look_of_its_word() {
    let mut text = plain("Mi ermano, ya");
    text.restyle(3..9, &|s| s.bold = true);
    text.set_language(3..9, Some("es-CO"));
    let fixed = text.with_replaced(3..9, "hermano");
    assert_eq!(fixed.plain_text(), "Mi hermano, ya");
    assert!((3..10).all(|i| fixed.style_at(i).is_some_and(|s| s.bold)));
    assert!(!fixed.style_at(10).is_some_and(|s| s.bold), "the comma");
    assert_eq!(fixed.languages(3..10), vec![(3..10, Some("es-CO"))]);
    // Past the end it goes last; a break may come in.
    assert_eq!(plain("ab").with_replaced(9..12, "c").plain_text(), "abc");
    assert_eq!(plain("a  b").with_replaced(1..3, "\n").paragraphs.len(), 2);
    assert_eq!(plain("").with_replaced(0..0, "x").plain_text(), "x");
}
