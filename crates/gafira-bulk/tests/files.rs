//! Spec 143: the names of the files a column points at, and finding them
//! in their folder.

use gafira_bulk::{Found, NameError, file_names, find_in};
use gafira_doc::{FileCase, FileExtension, FileKind, FileSource, FileSpaces};

fn image(extension: FileExtension) -> FileSource {
    FileSource {
        extension,
        ..FileSource::new(FileKind::Image)
    }
}

fn png() -> FileExtension {
    FileExtension::Add("png".to_owned())
}

fn one(source: &FileSource, cell: &str) -> String {
    let names = file_names(source, cell).unwrap();
    assert_eq!(names.len(), 1, "{names:?}");
    names[0].clone()
}

// S143-02: the cell brings its extension, one is added, or any of the kind
// is tried in order.
#[test]
fn s143_02_extension() {
    assert_eq!(one(&image(FileExtension::InCell), "ana.jpg"), "ana.jpg");
    assert_eq!(one(&image(FileExtension::InCell), "Foto.PNG"), "Foto.png");
    assert_eq!(one(&image(png()), "12b25"), "12b25.png");
    assert_eq!(
        file_names(&image(FileExtension::Any), "ana").unwrap(),
        ["ana.png", "ana.jpg", "ana.jpeg", "ana.webp", "ana.avif"]
    );
    let svg = FileSource {
        extension: FileExtension::Add("svg".to_owned()),
        ..FileSource::new(FileKind::Svg)
    };
    assert_eq!(one(&svg, "logo"), "logo.svg");
    // The cell must end with an extension of the kind.
    assert_eq!(
        file_names(&image(FileExtension::InCell), "ana"),
        Err(NameError::Extension)
    );
    assert_eq!(
        file_names(&image(FileExtension::InCell), "logo.svg"),
        Err(NameError::Extension)
    );
}

// S143-03: spaces become one character, or none; runs count as one and the
// ends are trimmed.
#[test]
fn s143_03_spaces() {
    let with = |spaces| FileSource {
        spaces,
        ..image(png())
    };
    assert_eq!(
        one(&with(FileSpaces::Keep), " Ana  María "),
        "Ana María.png"
    );
    assert_eq!(
        one(&with(FileSpaces::Underscore), "Ana  María "),
        "Ana_María.png"
    );
    assert_eq!(one(&with(FileSpaces::Hyphen), "Ana María"), "Ana-María.png");
    assert_eq!(
        one(&with(FileSpaces::Remove), "Ana \tMaría"),
        "AnaMaría.png"
    );
}

// S143-04: the case of the name; the added extension stays lower case.
#[test]
fn s143_04_case() {
    let with = |case| FileSource {
        case,
        ..image(png())
    };
    assert_eq!(one(&with(FileCase::Keep), "Ana María"), "Ana María.png");
    assert_eq!(one(&with(FileCase::Lower), "Ana María"), "ana maría.png");
    assert_eq!(one(&with(FileCase::Upper), "Ana María"), "ANA MARÍA.png");
}

// S143-05: accents become their base letter and other symbols go.
#[test]
fn s143_05_plain() {
    let plain = FileSource {
        spaces: FileSpaces::Underscore,
        case: FileCase::Lower,
        plain: true,
        ..image(png())
    };
    assert_eq!(one(&plain, "Ana María Peña"), "ana_maria_pena.png");
    assert_eq!(one(&plain, "Ünïcödé Çà"), "unicode_ca.png");
    assert_eq!(one(&plain, "Groß & Søn!"), "gross_son.png");
    assert_eq!(one(&plain, "Łódź-2024_v1"), "lodz-2024_v1.png");
    let kept = FileSource {
        plain: true,
        ..image(FileExtension::InCell)
    };
    assert_eq!(one(&kept, "José (1).JPG"), "Jose 1.jpg");
}

// S143-06: a name never leaves the folder, and an empty cell names nothing.
#[test]
fn s143_06_stays_in_the_folder() {
    let source = image(FileExtension::InCell);
    for bad in [
        "../x.png",
        "/etc/a.png",
        "a/b.png",
        "a\\b.png",
        "..",
        "C:x.png",
    ] {
        assert_eq!(file_names(&source, bad), Err(NameError::Path), "{bad}");
    }
    assert_eq!(file_names(&image(png()), "  "), Err(NameError::Empty));
    // Plain mode removes the slashes before the check.
    let plain = FileSource {
        plain: true,
        ..image(png())
    };
    assert_eq!(one(&plain, "a/b"), "ab.png");
}

// S143-07: the exact name first, then one that differs only in case; two
// such files are a duplicate.
#[test]
fn s143_07_find_in_folder() {
    let listing: Vec<String> = ["ana_maria.png", "Luis.JPG", "pepe.png", "PEPE.png"]
        .map(str::to_owned)
        .to_vec();
    let find = |names: &[&str]| {
        let names: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
        find_in(&listing, &names)
    };
    assert_eq!(
        find(&["ana_maria.png"]),
        Found::One("ana_maria.png".to_owned())
    );
    assert_eq!(
        find(&["Ana_Maria.PNG"]),
        Found::One("ana_maria.png".to_owned())
    );
    assert_eq!(find(&["luis.jpg"]), Found::One("Luis.JPG".to_owned()));
    assert_eq!(find(&["pepe.png"]), Found::One("pepe.png".to_owned()));
    assert_eq!(
        find(&["Pepe.png"]),
        Found::Duplicate(vec!["PEPE.png".to_owned(), "pepe.png".to_owned()])
    );
    assert_eq!(find(&["nadie.png"]), Found::Missing);
    // «Any» takes the first candidate found.
    assert_eq!(
        find(&["luis.png", "luis.jpg"]),
        Found::One("Luis.JPG".to_owned())
    );
}
