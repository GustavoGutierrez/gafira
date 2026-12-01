//! Updates (spec 131, D-140): a newer version of Gafira, its installers,
//! what the person chose about them, and the service that checks for one
//! and puts it in place (adapter: `gafira-platform`).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

/// A newer version and its installers.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Release {
    /// `major.minor.patch`.
    pub version: String,
    /// When it was published (RFC 3339), as the manifest gives it.
    #[serde(default)]
    pub published: String,
    /// Its release notes.
    pub notes: String,
    /// Its download page.
    pub page: String,
    /// Its installers, by [`Install::file_key`].
    pub files: BTreeMap<String, ReleaseFile>,
}

/// One installer of a release.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ReleaseFile {
    /// Its file name.
    pub name: String,
    /// Where it is downloaded from (HTTPS).
    pub url: String,
    /// Its size in bytes.
    pub size: u64,
    /// Its SHA-256, 64 lowercase hexadecimal digits.
    pub sha256: String,
}

/// Why an update could not be checked or installed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateError {
    /// The server could not be reached.
    Offline,
    /// The manifest is not one Gafira reads.
    Invalid(String),
    /// The manifest is not signed by a release key.
    Signature,
    /// The download is shorter, longer or other than the manifest says.
    Damaged,
    /// A folder or file could not be written (no permission, disk full).
    Write(String),
    /// The person stopped it (Cancel, or the password was not given).
    Cancelled,
    /// A step of the install failed.
    Failed(String),
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Offline => write!(f, "the update server could not be reached"),
            Self::Invalid(why) => write!(f, "the update manifest is not valid: {why}"),
            Self::Signature => write!(f, "the update manifest is not signed by Gafira"),
            Self::Damaged => write!(f, "the download is incomplete or damaged"),
            Self::Write(why) => write!(f, "the update could not be written: {why}"),
            Self::Cancelled => write!(f, "the update was cancelled"),
            Self::Failed(why) => write!(f, "the update could not be installed: {why}"),
        }
    }
}

impl std::error::Error for UpdateError {}

/// `major.minor.patch` as numbers, from a version or a `v` tag.
#[must_use]
pub fn parse_version(text: &str) -> Option<(u64, u64, u64)> {
    let text = text.trim().strip_prefix('v').unwrap_or(text.trim());
    let mut parts = text.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    parts.next().is_none().then_some((major, minor, patch))
}

/// Whether `candidate` is a later version than `current`; never when either
/// is not a plain `major.minor.patch`.
#[must_use]
pub fn is_newer(candidate: &str, current: &str) -> bool {
    matches!(
        (parse_version(candidate), parse_version(current)),
        (Some(a), Some(b)) if a > b
    )
}

/// What the person chose about updates, in `<data>/updates.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdatePrefs {
    /// Look for a newer version at every start.
    pub check: bool,
    /// The version «Omitir esta versión» set aside: it is not offered again,
    /// a later one is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skipped: Option<String>,
}

impl Default for UpdatePrefs {
    fn default() -> Self {
        Self {
            check: true,
            skipped: None,
        }
    }
}

impl UpdatePrefs {
    /// Whether `release` is to be offered: newer than `current` and not the
    /// version set aside.
    #[must_use]
    pub fn offers(&self, release: &Release, current: &str) -> bool {
        is_newer(&release.version, current) && self.skipped.as_deref() != Some(&release.version)
    }
}

/// Where an install is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The installer is being downloaded.
    Downloading,
    /// Its size and SHA-256 are being compared with the manifest.
    Checking,
    /// It is being put in place.
    Installing,
}

/// How far an install is, shared between its thread and the window.
#[derive(Debug, Default)]
pub struct Progress {
    done: AtomicU64,
    total: AtomicU64,
    step: AtomicU8,
    cancel: AtomicBool,
}

impl Progress {
    /// Nothing done yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The bytes downloaded and the bytes to download.
    #[must_use]
    pub fn bytes(&self) -> (u64, u64) {
        (
            self.done.load(Ordering::Relaxed),
            self.total.load(Ordering::Relaxed),
        )
    }

    /// The step the install is at.
    #[must_use]
    pub fn step(&self) -> Step {
        match self.step.load(Ordering::Relaxed) {
            1 => Step::Checking,
            2 => Step::Installing,
            _ => Step::Downloading,
        }
    }

    /// The bytes to download.
    pub fn set_total(&self, total: u64) {
        self.total.store(total, Ordering::Relaxed);
    }

    /// The bytes downloaded so far.
    pub fn set_done(&self, done: u64) {
        self.done.store(done, Ordering::Relaxed);
    }

    /// Asks the download to stop; a file being put in place is not stopped.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Whether the download was asked to stop.
    #[must_use]
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    /// Moves the install to `step`.
    pub fn set_step(&self, step: Step) {
        let value = match step {
            Step::Downloading => 0,
            Step::Checking => 1,
            Step::Installing => 2,
        };
        self.step.store(value, Ordering::Relaxed);
    }
}

/// Checking for a newer version and putting it in place.
pub trait UpdateService: Send + Sync {
    /// This version.
    fn current(&self) -> &str;

    /// The preferences; the defaults when none were kept.
    fn prefs(&self) -> UpdatePrefs;

    /// Keeps `prefs`.
    ///
    /// # Errors
    /// When they cannot be written.
    fn set_prefs(&self, prefs: &UpdatePrefs) -> std::io::Result<()>;

    /// Whether this copy can put `release` in place by itself; when not, the
    /// download page is offered.
    fn can_install(&self, release: &Release) -> bool;

    /// The latest release, if it is newer than this version (blocking).
    ///
    /// # Errors
    /// When it cannot be read or is not signed by Gafira.
    fn check(&self) -> Result<Option<Release>, UpdateError>;

    /// Downloads this copy's installer of `release`, checks it and puts it
    /// in place, reporting through `progress` (blocking; run it on a thread).
    ///
    /// # Errors
    /// When the download or the install fails or is cancelled.
    fn install_release(&self, release: &Release, progress: &Progress) -> Result<(), UpdateError>;

    /// Starts the new version once Gafira has closed.
    fn restart_after_exit(&self, release: &Release);
}
