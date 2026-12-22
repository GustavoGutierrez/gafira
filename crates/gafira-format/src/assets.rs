//! The `assets/<blake3-hex>.<ext>` entries of a `.gaf` (02 §7.1, spec 026).

use std::collections::BTreeSet;

use gafira_doc::AssetRef;
use serde_json::{Map, Value};
use zip::CompressionMethod;

/// The folder of the embedded assets.
pub(crate) const FOLDER: &str = "assets/";

/// The extension written when an asset's name has none that is usable.
const FALLBACK: &str = "bin";

/// The longest extension an entry name may carry.
const MAX_EXT: usize = 10;

/// Formats whose bytes are already compressed: DEFLATE would only cost time.
const COMPRESSED: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "gif", "avif", "heic", "mp4", "m4v", "m4a", "mov", "webm", "mkv",
    "mp3", "aac", "ogg", "opus", "flac", "zip", "gz", "woff", "woff2",
];

/// An extension an entry name may carry: 1 to 10 lowercase ASCII letters or
/// digits.
fn usable(ext: &str) -> bool {
    (1..=MAX_EXT).contains(&ext.len())
        && ext
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// The extension of the entry for an asset called `name`: its own, in
/// lowercase, or `bin` when it has none that is usable.
pub(crate) fn extension(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .filter(|ext| usable(ext))
        .unwrap_or_else(|| FALLBACK.to_owned())
}

/// The entry name of an asset.
pub(crate) fn entry_name(reference: AssetRef, name: &str) -> String {
    format!("{FOLDER}{}.{}", reference.hex(), extension(name))
}

/// How an asset with this extension is stored.
pub(crate) fn method(ext: &str) -> CompressionMethod {
    if COMPRESSED.contains(&ext) {
        CompressionMethod::Stored
    } else {
        CompressionMethod::Deflated
    }
}

/// The reference an `assets/` entry name carries, or `None` when the name is
/// not exactly `assets/<64 lowercase hex>.<ext>`.
pub(crate) fn parse(entry: &str) -> Option<AssetRef> {
    let (hex, ext) = entry.strip_prefix(FOLDER)?.split_once('.')?;
    let reference = AssetRef::from_hex(hex)?;
    (reference.hex() == hex && usable(ext)).then_some(reference)
}

/// How many hex digits a hash is written with.
const HEX: usize = 64;

/// Adds to `used` the hashes of `table` that `value` names, in any key or
/// text of it and also inside a longer one (spec 155). A reference is always
/// written as its hash, and this looks for it without knowing what holds it,
/// so data of an extension or of a later version keeps its assets too.
pub(crate) fn named(value: &Value, table: &Map<String, Value>, used: &mut BTreeSet<String>) {
    match value {
        Value::String(text) => named_in(text, table, used),
        Value::Array(items) => items.iter().for_each(|item| named(item, table, used)),
        Value::Object(fields) => {
            for (key, item) in fields {
                named_in(key, table, used);
                named(item, table, used);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// [`named`] of one text.
fn named_in(text: &str, table: &Map<String, Value>, used: &mut BTreeSet<String>) {
    if text.len() < HEX {
        return;
    }
    // The runs of hex digits are ASCII: cutting them is safe.
    for run in text.split(|c: char| !c.is_ascii_hexdigit()) {
        for at in 0..(run.len() + 1).saturating_sub(HEX) {
            let hash = run[at..at + HEX].to_ascii_lowercase();
            if table.contains_key(&hash) {
                used.insert(hash);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gafira_doc::ContentHash;

    use super::*;

    #[test]
    fn s26_05_the_extension_comes_from_the_name() {
        assert_eq!(extension("Clip.MP4"), "mp4");
        assert_eq!(extension("a.tar.gz"), "gz");
        assert_eq!(extension("README"), "bin");
        assert_eq!(extension("odd.m p4"), "bin");
        assert_eq!(extension("trailing."), "bin");
        assert_eq!(extension("long.abcdefghijk"), "bin");
        assert_eq!(method("png"), CompressionMethod::Stored);
        assert_eq!(method("svg"), CompressionMethod::Deflated);
    }

    // S155-02: a hash is found wherever it is written, in either case and
    // next to other hex digits.
    #[test]
    fn s155_02_a_hash_is_found_wherever_it_is() {
        let hash = |n: u8| AssetRef::new(ContentHash([n; 32])).hex();
        let mut table = Map::new();
        for n in 1..=6 {
            table.insert(hash(n), Value::Null);
        }
        let value = serde_json::json!({
            "a": [hash(1), null, 4, { "b": format!("é/{}.png", hash(2)) }],
            hash(3): hash(0xEE),
            "upper": hash(4).to_uppercase(),
            "long": format!("abc{}def", hash(5)),
            "short": hash(6)[1..].to_owned(),
        });
        let mut used = BTreeSet::new();
        named(&value, &table, &mut used);
        assert_eq!(used, (1..=5).map(hash).collect());
    }

    #[test]
    fn s26_09_only_exact_entry_names_parse() {
        let reference = AssetRef::new(ContentHash([0xAB; 32]));
        let name = entry_name(reference, "x.png");
        assert_eq!(parse(&name), Some(reference));
        assert_eq!(parse(&name.to_uppercase()), None);
        assert_eq!(parse(&format!("assets/{}.p.ng", reference.hex())), None);
        assert_eq!(parse("assets/ab.png"), None);
        assert_eq!(parse(&name.replace("assets/", "pages/")), None);
    }
}
