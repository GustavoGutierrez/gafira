//! The files a column names (spec 143): a cell becomes the name of a file in
//! the column's folder, by the rules of its [`FileSource`], and the name is
//! looked up in a listing of that folder. Pure: the interface reads the
//! folder and the files.

use gafira_doc::{FileCase, FileExtension, FileSource, FileSpaces};

/// Why a cell names no file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameError {
    /// The cell is empty, or nothing is left of it.
    Empty,
    /// The name would leave the folder: a slash, `..` or a drive.
    Path,
    /// The cell should end with an extension of the kind and does not.
    Extension,
}

/// What a lookup in the folder found (S143-07).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// The file, as the folder spells it.
    One(String),
    /// No file of that name.
    Missing,
    /// Several files that differ only in case; sorted.
    Duplicate(Vec<String>),
}

/// The names to try for `cell`, in order: one, or one per extension of the
/// kind with [`FileExtension::Any`] (S143-02..06).
///
/// # Errors
///
/// [`NameError`] when the cell names no file of the folder.
pub fn file_names(source: &FileSource, cell: &str) -> Result<Vec<String>, NameError> {
    let kinds = source.kind.extensions();
    if cell.trim().is_empty() {
        return Err(NameError::Empty);
    }
    // Plain names lose their slashes; any other name is checked whole.
    if !source.plain && leaves_folder(cell.trim()) {
        return Err(NameError::Path);
    }
    let (stem, extension) = match &source.extension {
        FileExtension::InCell => {
            let cell = cell.trim();
            let (stem, ext) = cell.rsplit_once('.').ok_or(NameError::Extension)?;
            let ext = ext.to_lowercase();
            if !kinds.contains(&ext.as_str()) {
                return Err(NameError::Extension);
            }
            (stem, vec![ext])
        }
        FileExtension::Add(ext) => (cell, vec![ext.to_lowercase()]),
        FileExtension::Any => (cell, kinds.iter().map(|e| (*e).to_owned()).collect()),
    };
    let stem = stem_name(source, stem);
    if stem.is_empty() {
        return Err(NameError::Empty);
    }
    if leaves_folder(&stem) {
        return Err(NameError::Path);
    }
    Ok(extension
        .into_iter()
        .map(|ext| format!("{stem}.{ext}"))
        .collect())
}

/// The name without its extension, after the rules: trim and join runs of
/// spaces, plain letters, case, then what the spaces become.
fn stem_name(source: &FileSource, stem: &str) -> String {
    let words: Vec<&str> = stem.split_whitespace().collect();
    let joined = words.join(" ");
    let plain = if source.plain {
        joined
            .chars()
            .flat_map(plain_letters)
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ' '))
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        joined
    };
    let cased = match source.case {
        FileCase::Keep => plain,
        FileCase::Lower => plain.to_lowercase(),
        FileCase::Upper => plain.to_uppercase(),
    };
    match source.spaces {
        FileSpaces::Keep => cased,
        FileSpaces::Underscore => cased.replace(' ', "_"),
        FileSpaces::Hyphen => cased.replace(' ', "-"),
        FileSpaces::Remove => cased.replace(' ', ""),
    }
}

/// Whether `name` could reach outside its folder.
fn leaves_folder(name: &str) -> bool {
    name.contains(['/', '\\', ':', '\0'])
        || name == "."
        || name.split('.').all(str::is_empty)
        || name.starts_with("..")
}

/// A letter as plain ASCII: the base letter of an accented Latin one, the
/// letters of a ligature, or the character itself.
pub(crate) fn plain_letters(c: char) -> Vec<char> {
    let base = match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => "a",
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'Ā' | 'Ă' | 'Ą' => "A",
        'æ' => "ae",
        'Æ' => "AE",
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'Ç' | 'Ć' | 'Ĉ' | 'Ċ' | 'Č' => "C",
        'ď' | 'đ' | 'ð' => "d",
        'Ď' | 'Đ' | 'Ð' => "D",
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
        'È' | 'É' | 'Ê' | 'Ë' | 'Ē' | 'Ĕ' | 'Ė' | 'Ę' | 'Ě' => "E",
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
        'Ĝ' | 'Ğ' | 'Ġ' | 'Ģ' => "G",
        'ĥ' | 'ħ' => "h",
        'Ĥ' | 'Ħ' => "H",
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => "i",
        'Ì' | 'Í' | 'Î' | 'Ï' | 'Ĩ' | 'Ī' | 'Ĭ' | 'Į' | 'İ' => "I",
        'ĵ' => "j",
        'Ĵ' => "J",
        'ķ' => "k",
        'Ķ' => "K",
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => "l",
        'Ĺ' | 'Ļ' | 'Ľ' | 'Ŀ' | 'Ł' => "L",
        'ñ' | 'ń' | 'ņ' | 'ň' => "n",
        'Ñ' | 'Ń' | 'Ņ' | 'Ň' => "N",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
        'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ō' | 'Ŏ' | 'Ő' => "O",
        'œ' => "oe",
        'Œ' => "OE",
        'ŕ' | 'ŗ' | 'ř' => "r",
        'Ŕ' | 'Ŗ' | 'Ř' => "R",
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => "s",
        'Ś' | 'Ŝ' | 'Ş' | 'Š' | 'Ș' => "S",
        'ß' => "ss",
        'ţ' | 'ť' | 'ŧ' | 'ț' => "t",
        'Ţ' | 'Ť' | 'Ŧ' | 'Ț' => "T",
        'þ' => "th",
        'Þ' => "TH",
        'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u",
        'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ũ' | 'Ū' | 'Ŭ' | 'Ů' | 'Ű' | 'Ų' => "U",
        'ŵ' => "w",
        'Ŵ' => "W",
        'ý' | 'ÿ' | 'ŷ' => "y",
        'Ý' | 'Ÿ' | 'Ŷ' => "Y",
        'ź' | 'ż' | 'ž' => "z",
        'Ź' | 'Ż' | 'Ž' => "Z",
        _ => return vec![c],
    };
    base.chars().collect()
}

/// The first of `names` in `listing`: the exact name, else the one that
/// differs only in case; two of those are a duplicate (S143-07).
#[must_use]
pub fn find_in(listing: &[String], names: &[String]) -> Found {
    for name in names {
        if listing.iter().any(|file| file == name) {
            return Found::One(name.clone());
        }
        let lower = name.to_lowercase();
        let mut close: Vec<String> = listing
            .iter()
            .filter(|file| file.to_lowercase() == lower)
            .cloned()
            .collect();
        match close.len() {
            0 => {}
            1 => return Found::One(close.remove(0)),
            _ => {
                close.sort();
                return Found::Duplicate(close);
            }
        }
    }
    Found::Missing
}
