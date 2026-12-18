//! The messages of Gafira Clip (spec 140, S140-04): `ping` and `save`.
//! Every message gets one reply; bad input gets `{ok:false}`, never a
//! panic.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::clip::{self, ACCEPTED, Kind, Refusal};

/// The longest text kept from the page in the sidecar.
const MAX_META: usize = 2048;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Request {
    Ping,
    Save(Save),
}

#[derive(Deserialize)]
struct Save {
    #[serde(default)]
    filename: String,
    #[serde(default)]
    mime: String,
    #[serde(default)]
    source_url: String,
    #[serde(default)]
    page_url: String,
    #[serde(default)]
    page_title: String,
    data_base64: String,
}

fn refused(error: &str, message: impl Into<String>) -> Value {
    json!({ "ok": false, "error": error, "message": message.into() })
}

/// The reply to one message, given the app's data folder.
#[must_use]
pub fn handle(message: &[u8], data_dir: Option<&Path>) -> Value {
    let id = serde_json::from_slice::<Value>(message)
        .ok()
        .and_then(|v| v.get("id").cloned());
    let mut reply = match serde_json::from_slice::<Request>(message) {
        Ok(Request::Ping) => json!({
            "ok": true,
            "version": env!("CARGO_PKG_VERSION"),
            "accepted": ACCEPTED,
            "max_bytes": clip::MAX_FILE,
        }),
        Ok(Request::Save(save)) => match data_dir {
            Some(dir) => save_clip(&save, dir),
            None => refused("no_data_dir", "The Gafira data folder is unknown."),
        },
        Err(error) => refused("bad_request", format!("Unreadable message: {error}")),
    };
    if let (Some(id), Some(object)) = (id, reply.as_object_mut()) {
        object.insert("id".into(), id);
    }
    reply
}

fn save_clip(save: &Save, data_dir: &Path) -> Value {
    // Base64 is 4 characters per 3 bytes: refuse before decoding.
    if save.data_base64.len() > clip::MAX_FILE / 3 * 4 + 8 {
        return too_large();
    }
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(save.data_base64.trim())
    else {
        return refused("invalid_data", "The file data is not valid Base64.");
    };
    let declared = Path::new(&save.filename)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .filter(|e| ACCEPTED.contains(&e.as_str()))
        .or_else(|| clip::ext_of_mime(&save.mime).map(str::to_owned));
    let format = match clip::format_of(&bytes, declared.as_deref()) {
        Ok(format) => format,
        Err(Refusal::Empty) => return refused("invalid_data", "The file is empty."),
        Err(Refusal::TooLarge) => return too_large(),
        Err(Refusal::Unsupported) => {
            return refused(
                "unsupported",
                "Gafira opens PNG, JPEG, WebP, AVIF, SVG, PDF, GLB and OBJ files.",
            );
        }
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
    let folder = data_dir.join("clips").join(clip::month(now));
    let name = clip::safe_name(&save.filename, format.ext);
    let path = match write_new(&folder, &name, &bytes) {
        Ok(path) => path,
        Err(error) => return refused("io", format!("Could not save the file: {error}")),
    };
    let sidecar = json!({
        "source_url": cut(&save.source_url),
        "page_url": cut(&save.page_url),
        "page_title": cut(&save.page_title),
        "mime": cut(&save.mime),
        "bytes": bytes.len(),
        "saved": now,
        "kind": format.kind.name(),
    });
    let mut sidecar_path = path.clone().into_os_string();
    sidecar_path.push(".clip.json");
    if let Ok(text) = serde_json::to_vec_pretty(&sidecar) {
        // The sidecar is a courtesy: the clip stands without it.
        if let Err(error) = fs::write(PathBuf::from(sidecar_path), text) {
            eprintln!("gafira-bridge: sidecar: {error}");
        }
    }
    let library = gafira_platform::ImportedFiles::at(data_dir.join("library.json"));
    if let Err(error) = library.record(&path, format.kind == Kind::Design) {
        return refused(
            "io",
            format!("Saved, but Biblioteca could not list it: {error}"),
        );
    }
    json!({ "ok": true, "path": path, "kind": format.kind.name() })
}

fn too_large() -> Value {
    refused(
        "too_large",
        format!("The file is over {} MB.", clip::MAX_FILE / (1024 * 1024)),
    )
}

/// `text` cut to [`MAX_META`] characters.
fn cut(text: &str) -> String {
    text.chars().take(MAX_META).collect()
}

/// Write `bytes` to the first free name for `name` in `folder`.
fn write_new(folder: &Path, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    for path in clip::candidates(folder, name) {
        match fs::File::options().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                if let Err(error) = file.write_all(bytes).and_then(|()| file.sync_all()) {
                    drop(file);
                    let _ = fs::remove_file(&path);
                    return Err(error);
                }
                return Ok(path);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "too many files with this name",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gafira-bridge-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a folder");
        dir
    }

    fn save(filename: &str, mime: &str, bytes: &[u8]) -> Vec<u8> {
        serde_json::to_vec(&json!({
            "type": "save",
            "id": 7,
            "filename": filename,
            "mime": mime,
            "source_url": "https://example.org/a.png",
            "page_url": "https://example.org/",
            "page_title": "Example",
            "data_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
        }))
        .expect("json")
    }

    // S140-04: ping names the version and the formats.
    #[test]
    fn s140_04_ping() {
        let reply = handle(br#"{"type":"ping"}"#, None);
        assert_eq!(reply["ok"], true);
        assert_eq!(reply["version"], env!("CARGO_PKG_VERSION"));
        assert!(
            reply["accepted"]
                .as_array()
                .expect("a list")
                .contains(&json!("svg"))
        );
    }

    // S140-04: a save writes the file in the month's folder, its sidecar,
    // and lists it in Biblioteca (an SVG as a design); the same name twice
    // gets a number; the reply carries the message's id.
    #[test]
    fn s140_04_save_writes_file_sidecar_and_library() {
        let dir = scratch("save");
        let first = handle(&save("foto.png", "image/png", PNG), Some(&dir));
        assert_eq!(first["ok"], true, "{first}");
        assert_eq!(first["kind"], "image");
        assert_eq!(first["id"], 7);
        let path = PathBuf::from(first["path"].as_str().expect("a path"));
        assert!(path.starts_with(dir.join("clips")));
        assert_eq!(fs::read(&path).expect("saved"), PNG);
        let sidecar: Value = serde_json::from_slice(
            &fs::read(format!("{}.clip.json", path.display())).expect("sidecar"),
        )
        .expect("json");
        assert_eq!(sidecar["page_title"], "Example");
        let second = handle(&save("foto.png", "image/png", PNG), Some(&dir));
        assert!(
            second["path"]
                .as_str()
                .expect("a path")
                .ends_with("foto (2).png")
        );
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg"/>"#;
        let third = handle(&save("logo", "image/svg+xml", svg), Some(&dir));
        assert_eq!(third["kind"], "design", "{third}");
        let listed = gafira_platform::ImportedFiles::at(dir.join("library.json")).load();
        assert_eq!(listed.len(), 3);
        assert!(listed[0].design && listed[0].path.ends_with("logo.svg"));
        assert!(!listed[2].design);
        fs::remove_dir_all(dir).expect("clean up");
    }

    // S140-04: bad input gets a refusal with a code, never a panic, and
    // writes nothing.
    #[test]
    fn s140_04_bad_input_is_refused() {
        let dir = scratch("bad");
        let code = |message: &[u8]| handle(message, Some(&dir))["error"].clone();
        assert_eq!(code(b"\xff\xfe"), "bad_request");
        assert_eq!(code(br#"{"type":"format-disk"}"#), "bad_request");
        assert_eq!(code(br#"{"type":"save"}"#), "bad_request");
        assert_eq!(
            code(br#"{"type":"save","data_base64":"@@@"}"#),
            "invalid_data"
        );
        assert_eq!(code(&save("a.gif", "image/gif", b"GIF89a")), "unsupported");
        assert_eq!(code(&save("a.png", "image/png", b"")), "invalid_data");
        let huge = json!({"type":"save","data_base64": "A".repeat(clip::MAX_FILE / 3 * 4 + 12)});
        assert_eq!(code(&serde_json::to_vec(&huge).expect("json")), "too_large");
        assert_eq!(
            handle(&save("a.png", "image/png", PNG), None)["error"],
            "no_data_dir"
        );
        assert!(!dir.join("clips").exists(), "nothing written");
        fs::remove_dir_all(dir).expect("clean up");
    }
}
