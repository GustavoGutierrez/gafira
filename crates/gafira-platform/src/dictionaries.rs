//! The downloaded dictionaries of the spell checker (spec 167), a folder for
//! each language: `<data>/dictionaries/<tag>/index.aff` and `index.dic`, and
//! what the person chose in `<data>/spelling.json`.

use std::path::{Path, PathBuf};

use gafira_ports::dictionaries::{DictionaryStore, SpellPrefs};
use gafira_ports::update::{Progress, ReleaseFile, UpdateError};

use crate::update::install::download;

const NAMES: [&str; 2] = ["index.aff", "index.dic"];

/// The dictionaries in the data folder.
pub struct Dictionaries {
    folder: PathBuf,
    prefs: PathBuf,
    version: String,
}

impl Dictionaries {
    /// The ones of the data folder `data`, for Gafira `version`.
    #[must_use]
    pub fn at(data: &Path, version: &str) -> Self {
        Self {
            folder: data.join("dictionaries"),
            prefs: data.join("spelling.json"),
            version: version.to_owned(),
        }
    }

    /// The folder of `tag`; none for a text that is not a tag, which would
    /// name a folder elsewhere.
    fn of(&self, tag: &str) -> Option<PathBuf> {
        let fine = !tag.is_empty()
            && tag.len() <= 35
            && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        fine.then(|| self.folder.join(tag))
    }
}

impl DictionaryStore for Dictionaries {
    fn installed(&self) -> Vec<String> {
        let mut tags: Vec<String> = std::fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| NAMES.iter().all(|name| entry.path().join(name).is_file()))
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|tag| self.of(tag).is_some())
            .collect();
        tags.sort_unstable();
        tags
    }

    fn read(&self, tag: &str) -> Option<(String, String)> {
        let folder = self.of(tag)?;
        let [aff, dic] = NAMES.map(|name| std::fs::read_to_string(folder.join(name)).ok());
        aff.zip(dic)
    }

    fn install(
        &self,
        tag: &str,
        files: &[ReleaseFile; 2],
        progress: &Progress,
    ) -> Result<(), UpdateError> {
        let to = self
            .of(tag)
            .ok_or_else(|| UpdateError::Failed(format!("{tag} is not a language")))?;
        // Both files, or none: they come into a folder of their own first.
        // Its name is no tag, so it is never read.
        let part = self.folder.join(format!("{tag}.part"));
        let made = files
            .iter()
            .zip(NAMES)
            .try_for_each(|(file, name)| download(file, &part.join(name), &self.version, progress))
            .and_then(|()| {
                if to.exists() {
                    std::fs::remove_dir_all(&to).map_err(|e| UpdateError::Write(e.to_string()))?;
                }
                std::fs::rename(&part, &to).map_err(|e| UpdateError::Write(e.to_string()))
            });
        if made.is_err() {
            let _ = std::fs::remove_dir_all(&part);
        }
        made
    }

    fn prefs(&self) -> SpellPrefs {
        std::fs::read(&self.prefs)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn set_prefs(&self, prefs: &SpellPrefs) -> std::io::Result<()> {
        if let Some(folder) = self.prefs.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let bytes = serde_json::to_vec_pretty(prefs).map_err(std::io::Error::other)?;
        let temporary = self.prefs.with_extension("json.tmp");
        std::fs::write(&temporary, bytes)?;
        std::fs::rename(&temporary, &self.prefs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own for a test.
    fn folder(name: &str) -> PathBuf {
        let at = std::env::temp_dir().join(format!("gafira-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        at
    }

    // S167-17: what the person chose is kept; without a file, a text is
    // checked in the language it is written in.
    #[test]
    fn s167_17_the_preferences_are_kept() {
        let at = folder("spell-prefs");
        let store = Dictionaries::at(&at, "0");
        let mut prefs = store.prefs();
        assert!(prefs.detect && prefs.words.is_empty());
        prefs.detect = false;
        prefs
            .words
            .entry("es".to_owned())
            .or_default()
            .insert("gafira".to_owned());
        store.set_prefs(&prefs).expect("written");
        assert_eq!(Dictionaries::at(&at, "0").prefs(), prefs);
        let _ = std::fs::remove_dir_all(&at);
    }

    // S167-18: a dictionary counts once it has its two files; one that
    // cannot be downloaded leaves nothing, and a tag never names a folder
    // elsewhere.
    #[test]
    fn s167_18_only_whole_dictionaries_count() {
        let at = folder("spell-store");
        let store = Dictionaries::at(&at, "0");
        assert!(store.installed().is_empty());
        let french = at.join("dictionaries/fr");
        std::fs::create_dir_all(&french).expect("a folder");
        std::fs::write(french.join("index.aff"), "SET UTF-8").expect("written");
        assert!(store.installed().is_empty(), "half of it");
        std::fs::write(french.join("index.dic"), "1\nsalut").expect("written");
        assert_eq!(store.installed(), ["fr"]);
        assert!(store.read("fr").is_some() && store.read("it").is_none());
        assert!(store.read("../fr").is_none());
        // Not HTTPS: refused before any connection.
        let file = ReleaseFile {
            name: "index.aff".to_owned(),
            url: "http://127.0.0.1:9/index.aff".to_owned(),
            size: 1,
            sha256: String::new(),
        };
        let files = [file.clone(), file];
        assert!(store.install("it", &files, &Progress::new()).is_err());
        assert!(store.install("../it", &files, &Progress::new()).is_err());
        assert_eq!(store.installed(), ["fr"]);
        assert!(!at.join("dictionaries/it.part").exists());
        let _ = std::fs::remove_dir_all(&at);
    }
}
