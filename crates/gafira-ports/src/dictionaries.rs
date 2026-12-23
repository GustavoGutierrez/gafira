//! The dictionaries of the spell checker the person downloads, and what the
//! person chose about it (spec 167).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::update::{Progress, ReleaseFile, UpdateError};

/// What the person chose about the spell checker, for every document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpellPrefs {
    /// A text without a language of its own is checked in the one its words
    /// are written in.
    pub detect: bool,
    /// The words the person added, by language (`"es"`), in small letters.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub words: BTreeMap<String, BTreeSet<String>>,
}

impl Default for SpellPrefs {
    fn default() -> Self {
        Self {
            detect: true,
            words: BTreeMap::new(),
        }
    }
}

/// Where the downloaded dictionaries are.
pub trait DictionaryStore: Send + Sync {
    /// The tags of the dictionaries there are, in order.
    fn installed(&self) -> Vec<String>;

    /// The rules and the words of the dictionary of `tag`.
    fn read(&self, tag: &str) -> Option<(String, String)>;

    /// Downloads the rules and the words of `tag` and keeps them once both
    /// are what they should be (blocking). A download that fails leaves
    /// nothing behind.
    ///
    /// # Errors
    /// [`UpdateError::Offline`] without a connection,
    /// [`UpdateError::Damaged`] when a file is another one, and the ones of
    /// writing.
    fn install(
        &self,
        tag: &str,
        files: &[ReleaseFile; 2],
        progress: &Progress,
    ) -> Result<(), UpdateError>;

    /// What the person chose; the defaults when nothing was kept.
    fn prefs(&self) -> SpellPrefs;

    /// Keeps `prefs`.
    ///
    /// # Errors
    /// When they cannot be written.
    fn set_prefs(&self, prefs: &SpellPrefs) -> std::io::Result<()>;
}
