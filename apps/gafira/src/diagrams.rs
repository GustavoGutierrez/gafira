//! The diagrams the person saved (spec 154), in the data folder: each one a
//! `gafira.diagram` file, `diagrams/<time>-<n>.json`.

use std::path::{Path, PathBuf};

/// The largest file that is read, in bytes.
const MOST: u64 = 2 * 1024 * 1024;

/// The saved diagrams, under `dir`.
pub(crate) struct Diagrams {
    dir: PathBuf,
}

impl Diagrams {
    pub(crate) fn new(dir: PathBuf) -> Self {
        Self { dir }
    }
}

/// Whether `id` is a name this store gives: digits and a hyphen, so it
/// stays in the folder.
fn valid(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit() || b == b'-')
}

fn id_of(path: &Path) -> Option<String> {
    let id = path.file_stem()?.to_str()?;
    (path.extension()? == "json" && valid(id)).then(|| id.to_owned())
}

impl gafira_ui::DiagramStore for Diagrams {
    fn list(&self) -> Vec<(String, Vec<u8>)> {
        let Ok(read) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut out: Vec<(String, Vec<u8>)> = read
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= MOST))
            .filter_map(|path| Some((id_of(&path)?, std::fs::read(&path).ok()?)))
            .collect();
        out.sort();
        out
    }

    fn add(&self, bytes: &[u8]) -> Result<(), String> {
        let said = |e: std::io::Error| e.to_string();
        std::fs::create_dir_all(&self.dir).map_err(said)?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let path = (0..1000)
            .map(|n| self.dir.join(format!("{now:015}-{n:03}.json")))
            .find(|path| !path.exists())
            .ok_or_else(|| "no free name".to_owned())?;
        // Whole or not at all: a file half written is never one of them.
        let draft = path.with_extension("tmp");
        std::fs::write(&draft, bytes)
            .and_then(|()| std::fs::rename(&draft, &path))
            .map_err(|e| {
                let _ = std::fs::remove_file(&draft);
                e.to_string()
            })
    }

    fn remove(&self, id: &str) -> Result<(), String> {
        if !valid(id) {
            return Err(format!("not a diagram: {id}"));
        }
        std::fs::remove_file(self.dir.join(format!("{id}.json"))).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use gafira_ui::DiagramStore as _;

    use super::*;

    // S154-08: what is saved is there for another start of the app, in the
    // order it was saved, until it is deleted; nothing else is touched.
    #[test]
    fn s154_08_saved_diagrams_stay_until_deleted() {
        let dir = std::env::temp_dir().join(format!("gafira-diagrams-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = Diagrams::new(dir.join("diagrams"));
        assert!(store.list().is_empty());
        store.add(b"one").expect("saved");
        store.add(b"two").expect("saved");
        std::fs::write(dir.join("diagrams/notes.json"), b"mine").expect("written");
        let found = Diagrams::new(dir.join("diagrams")).list();
        let said: Vec<&[u8]> = found.iter().map(|(_, b)| b.as_slice()).collect();
        assert_eq!(said, [b"one".as_slice(), b"two".as_slice()]);
        store.remove(&found[0].0).expect("deleted");
        assert_eq!(store.list().len(), 1);
        assert!(store.remove("../notes").is_err());
        assert!(store.remove("notes").is_err());
        assert!(dir.join("diagrams/notes.json").exists());
        std::fs::remove_dir_all(&dir).expect("cleaned");
    }
}
