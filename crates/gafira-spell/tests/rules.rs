//! Spec 167: punctuation and common mistakes.

use gafira_spell::rules::{Kind, check};

/// What `check` finds in `text`: its kind, the letters and their fix.
fn found(text: &str, language: &str) -> Vec<(Kind, String, String)> {
    let chars: Vec<char> = text.chars().collect();
    check(text, language)
        .into_iter()
        .map(|f| (f.kind, chars[f.range].iter().collect(), f.fix))
        .collect()
}

/// `text` with every fix applied.
fn fixed(text: &str, language: &str) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    for f in check(text, language).into_iter().rev() {
        chars.splice(f.range, f.fix.chars());
    }
    chars.into_iter().collect()
}

// S167-20: spaces and punctuation.
#[test]
fn s167_20_spaces_and_punctuation() {
    assert_eq!(
        found("Hola  mundo", "es"),
        [(Kind::Spaces, "  ".to_owned(), " ".to_owned())]
    );
    assert_eq!(fixed("Hola , mundo .", "es"), "Hola, mundo.");
    assert_eq!(fixed("pan,vino y sal", "es"), "pan, vino y sal");
    assert_eq!(fixed("one ,two", "en-US"), "one, two");
    for fine in [
        "Hola, mundo. Adiós: 3,5 y 10.000",
        "10:30 a. m.",
        "Oferta... ¡ya!",
        "  sangrado al inicio",
        "Uno\n\nDos",
        "Precio .com",
    ] {
        assert_eq!(found(fine, "es"), [], "{fine}");
    }
    // French puts a blank before some marks.
    assert_eq!(found("Bonjour !", "fr"), []);
}

// S167-21: the opening marks of Spanish, and only of Spanish.
#[test]
fn s167_21_opening_marks() {
    assert_eq!(fixed("Qué tal?", "es-CO"), "¿Qué tal?");
    assert_eq!(fixed("Hola. Vamos ya!", "es"), "Hola. ¡Vamos ya!");
    assert_eq!(
        fixed("Llegó el verano\nCompra ya!", "es"),
        "Llegó el verano\n¡Compra ya!"
    );
    for fine in [
        "¿Qué tal?",
        "¡Vamos ya!",
        "Pero, ¿qué tal?",
        "¡¿Cómo?!",
        "¿Sí? ¡No!",
        "!",
        "¡Hola, qué tal?",
        "¿Listo\npara el verano?",
        "ella la arma",
    ] {
        assert_eq!(found(fine, "es"), [], "{fine}");
    }
    assert_eq!(found("How are you?", "en-US"), []);
}

// S167-22: a word twice, but not where it is said twice.
#[test]
fn s167_22_a_word_twice() {
    assert_eq!(
        found("Gafira es para para ti", "es"),
        [(Kind::Repeated, "para para".to_owned(), "para".to_owned())]
    );
    assert_eq!(fixed("The the end", "en-GB"), "The end");
    for fine in [
        "¡Ya, ya!",
        "no no",
        "sí sí",
        "muy muy bueno",
        "poco a poco",
        "para\npara",
    ] {
        assert_eq!(found(fine, "es"), [], "{fine}");
    }
    assert_eq!(found("I had had it", "en-US"), []);
}

// S167-23: common mistakes of right words in the wrong place; the first
// letter keeps its case.
#[test]
fn s167_23_common_mistakes() {
    for (wrong, right) in [
        ("Haber si vienes", "A ver si vienes"),
        ("vamos haber qué pasa", "vamos a ver qué pasa"),
        ("voy ha comprar", "voy a comprar"),
        ("lo a hecho bien", "lo ha hecho bien"),
        ("ha echo todo", "ha hecho todo"),
        ("la casa de el pueblo", "la casa del pueblo"),
        ("¿Porque no vienes?", "¿Por qué no vienes?"),
        ("la agua fría", "el agua fría"),
        ("hubieron fiestas", "hubo fiestas"),
        ("más mejor", "mejor"),
    ] {
        assert_eq!(fixed(wrong, "es"), right);
    }
    for (wrong, right) in [
        ("You could of won", "You could have won"),
        ("Your welcome!", "You're welcome!"),
        ("a apple and an book", "an apple and a book"),
        ("better then ever", "better than ever"),
    ] {
        assert_eq!(fixed(wrong, "en-US"), right);
    }
    for fine in [
        "Puede haber si acaso",
        "Va a haber fiesta",
        "vino de El Salvador",
        "porque no vienes",
    ] {
        assert_eq!(found(fine, "es"), [], "{fine}");
    }
    for fine in ["a unique one", "an hour", "a user", "an MP3", "a European"] {
        assert_eq!(found(fine, "en-US"), [], "{fine}");
    }
}

// S167-24: it never fails, and what it finds is inside the text, in order.
#[test]
fn s167_24_the_findings_are_inside_the_text() {
    for text in [
        "",
        " ",
        "?",
        "¿",
        ",,,",
        "a ,",
        "  ?!",
        "é é\n\n , ",
        "{{a}} {{a}}",
    ] {
        for language in ["es", "en-US", "fr", "zxx", ""] {
            let all = check(text, language);
            let count = text.chars().count();
            assert!(
                all.iter()
                    .all(|f| f.range.start <= f.range.end && f.range.end <= count)
            );
            assert!(
                all.windows(2).all(|w| w[0].range.end <= w[1].range.start),
                "{text:?} {all:?}"
            );
        }
    }
}
