//! Updates (spec 131, D-140): whether a newer Gafira is out, and putting it
//! in place of this copy.
//!
//! At start Gafira reads <https://gafira.com/latest.json>: the latest
//! version, where its installers are, their size and SHA-256, signed with
//! the release key. A manifest whose signature does not match one of
//! [`RELEASE_KEYS`] is refused, and so is a download whose size or SHA-256
//! differ from the manifest: nothing is replaced until both hold.
//!
//! How the new version goes in depends on how this copy was installed
//! ([`Install`]): an AppImage is replaced by the new one, a `.deb` is
//! installed with `pkexec dpkg -i`, the Windows setup runs once Gafira has
//! closed and a macOS app bundle is swapped for the one on the disk image.
//! A copy that cannot do it by itself (the portable zip, a build from the
//! sources) opens the download page instead.

pub(crate) mod install;

use std::path::{Path, PathBuf};

use serde::Deserialize;

pub use gafira_ports::update::{
    Progress, Release, ReleaseFile, Step, UpdateError, UpdatePrefs, UpdateService, is_newer,
    parse_version,
};
pub use install::relaunch_after_exit;

/// Where the signed manifest of the latest version is.
pub const MANIFEST_URL: &str = "https://gafira.com/latest.json";

/// The download page, for a copy that cannot update itself.
pub const DOWNLOAD_PAGE: &str = "https://gafira.com/#download";

/// The public keys a manifest may be signed with: its id and the key in
/// hexadecimal. A new key is added here before it signs anything, and an
/// old one stays until every copy has moved past it.
pub const RELEASE_KEYS: &[(&str, &str)] = &[(
    "gafira-release-2026",
    "3636c1aa49607b53bc1b21c6295265dda5115ab5f3d0b244be041c14b8f15cc8",
)];

/// The largest manifest read, in bytes.
const MANIFEST_LIMIT: u64 = 64 * 1024;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Signed {
    format: String,
    version: u32,
    algorithm: String,
    key_id: String,
    manifest: String,
    signature: String,
}

/// The release of the signed manifest `bytes`, checked against `keys`
/// (`(id, public key in hex)`): its format, its signature over the exact
/// text of the manifest, and each installer's name, address, size and
/// digest.
///
/// # Errors
/// [`UpdateError::Invalid`] for a manifest Gafira does not read and
/// [`UpdateError::Signature`] for one no key in `keys` signed.
pub fn verify(bytes: &[u8], keys: &[(&str, &str)]) -> Result<Release, UpdateError> {
    let signed: Signed =
        serde_json::from_slice(bytes).map_err(|e| UpdateError::Invalid(e.to_string()))?;
    if (
        signed.format.as_str(),
        signed.version,
        signed.algorithm.as_str(),
    ) != ("gafira-update", 1, "ed25519")
    {
        return Err(UpdateError::Invalid(format!(
            "{} {} {}",
            signed.format, signed.version, signed.algorithm
        )));
    }
    let key = keys
        .iter()
        .find(|(id, _)| *id == signed.key_id)
        .and_then(|(_, hex)| from_hex::<32>(hex))
        .and_then(|bytes| ed25519_dalek::VerifyingKey::from_bytes(&bytes).ok())
        .ok_or(UpdateError::Signature)?;
    let signature = from_hex::<64>(&signed.signature)
        .map(|bytes| ed25519_dalek::Signature::from_bytes(&bytes))
        .ok_or(UpdateError::Signature)?;
    key.verify_strict(signed.manifest.as_bytes(), &signature)
        .map_err(|_| UpdateError::Signature)?;
    let release: Release =
        serde_json::from_str(&signed.manifest).map_err(|e| UpdateError::Invalid(e.to_string()))?;
    if parse_version(&release.version).is_none() {
        return Err(UpdateError::Invalid(format!("version {}", release.version)));
    }
    for (key, file) in &release.files {
        let plain_name = !file.name.is_empty()
            && !file.name.contains(['/', '\\'])
            && !file.name.starts_with('.');
        let digest = file.sha256.len() == 64
            && file
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !plain_name || !file.url.starts_with("https://") || file.size == 0 || !digest {
            return Err(UpdateError::Invalid(format!("file {key}")));
        }
    }
    Ok(release)
}

/// The bytes written as hexadecimal digits, if they are exactly `N`.
fn from_hex<const N: usize>(hex: &str) -> Option<[u8; N]> {
    if hex.len() != 2 * N || !hex.is_ascii() {
        return None;
    }
    let mut out = [0u8; N];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

/// How this copy of Gafira was installed, which decides how an update goes
/// in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Install {
    /// Linux, run as an AppImage: the file it runs from.
    AppImage(PathBuf),
    /// Linux, installed from the `.deb`: the program dpkg put in place.
    Deb(PathBuf),
    /// Windows, installed with the setup: the program in its folder.
    WindowsSetup(PathBuf),
    /// macOS, an app bundle (`Gafira.app`) in a folder that can be written.
    MacApp(PathBuf),
    /// A copy that cannot update itself: the portable zip, a build from the
    /// sources, a package of another system.
    Manual,
}

impl Install {
    /// The key of this copy's installer in a manifest; `None` for a copy
    /// that cannot update itself.
    #[must_use]
    pub fn file_key(&self) -> Option<&'static str> {
        match self {
            Self::AppImage(_) => Some("appimage-x86_64"),
            Self::Deb(_) => Some("deb-amd64"),
            Self::WindowsSetup(_) => Some("windows-setup-x64"),
            Self::MacApp(_) => Some("macos-dmg-arm64"),
            Self::Manual => None,
        }
    }

    /// The installer of `release` for this copy, if it has one.
    #[must_use]
    pub fn file_in<'a>(&self, release: &'a Release) -> Option<&'a ReleaseFile> {
        release.files.get(self.file_key()?)
    }
}

/// The app bundle `exe` runs from (`X.app/Contents/MacOS/<program>`).
#[must_use]
pub fn bundle_of(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let named = |path: &Path, name: &str| path.file_name().is_some_and(|n| n == name);
    let app = bundle
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("app"));
    (named(macos, "MacOS") && named(contents, "Contents") && app).then(|| bundle.to_path_buf())
}

/// Updates for this copy: its preferences, its kind of install and where
/// downloads wait.
#[derive(Clone, Debug)]
pub struct Updater {
    current: String,
    prefs: PathBuf,
    staging: PathBuf,
    install: Install,
}

impl Updater {
    /// The updater of the version `current`, keeping its files under `data`;
    /// how this copy was installed is worked out once, here.
    #[must_use]
    pub fn new(data: &Path, current: &str) -> Self {
        Self {
            current: current.to_owned(),
            prefs: data.join("updates.json"),
            staging: data.join("updates"),
            install: install::detect(),
        }
    }

    /// The same, for an install given rather than found (tests).
    #[must_use]
    pub fn with_install(data: &Path, current: &str, install: Install) -> Self {
        Self {
            install,
            ..Self::new(data, current)
        }
    }

    /// How this copy was installed.
    #[must_use]
    pub fn install(&self) -> &Install {
        &self.install
    }
}

impl UpdateService for Updater {
    /// This version.
    fn current(&self) -> &str {
        &self.current
    }

    /// Whether this copy can put `release` in place by itself.
    fn can_install(&self, release: &Release) -> bool {
        self.install.file_in(release).is_some()
    }

    /// The preferences; the defaults when the file is missing or unreadable.
    fn prefs(&self) -> UpdatePrefs {
        std::fs::read(&self.prefs)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// Keeps `prefs`.
    ///
    /// # Errors
    /// When the file cannot be written.
    fn set_prefs(&self, prefs: &UpdatePrefs) -> std::io::Result<()> {
        if let Some(dir) = self.prefs.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let bytes = serde_json::to_vec_pretty(prefs).map_err(std::io::Error::other)?;
        let temporary = self.prefs.with_extension("json.tmp");
        std::fs::write(&temporary, bytes)?;
        std::fs::rename(&temporary, &self.prefs)
    }

    /// The latest release, if it is newer than this version (blocking: one
    /// small HTTPS request).
    ///
    /// # Errors
    /// [`UpdateError::Offline`] without a connection, and the errors of
    /// [`verify`].
    fn check(&self) -> Result<Option<Release>, UpdateError> {
        let bytes = install::fetch(MANIFEST_URL, &self.current, MANIFEST_LIMIT)?;
        let release = verify(&bytes, RELEASE_KEYS)?;
        Ok(is_newer(&release.version, &self.current).then_some(release))
    }

    /// Downloads this copy's installer of `release`, checks it and puts it
    /// in place, reporting through `progress` (blocking; run it on a
    /// thread). Then `restart_after_exit` starts the new version once the
    /// window has closed.
    ///
    /// # Errors
    /// [`UpdateError::Failed`] when this copy has no installer in `release`,
    /// and the errors of the download and the install.
    fn install_release(&self, release: &Release, progress: &Progress) -> Result<(), UpdateError> {
        let file = self
            .install
            .file_in(release)
            .ok_or_else(|| UpdateError::Failed("no installer for this copy".to_owned()))?;
        install::install(&self.install, file, &self.staging, &self.current, progress)
    }

    /// Starts the new version once Gafira has closed: the app calls
    /// [`relaunch_after_exit`] after its window is gone.
    fn restart_after_exit(&self, release: &Release) {
        if let Some(file) = self.install.file_in(release) {
            install::plan_relaunch(&self.install, file, &self.staging);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer as _, SigningKey};

    const SEED: [u8; 32] = [7; 32];

    fn public_hex() -> String {
        SigningKey::from_bytes(&SEED)
            .verifying_key()
            .as_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn manifest() -> String {
        serde_json::json!({
            "version": "1.3.0",
            "published": "2026-12-02T10:00:00Z",
            "notes": "https://github.com/GustavoGutierrez/gafira/releases/tag/v1.3.0",
            "page": "https://gafira.com/#download",
            "files": {
                "appimage-x86_64": {
                    "name": "Gafira-1.3.0-x86_64.AppImage",
                    "url": "https://github.com/GustavoGutierrez/gafira/releases/download/v1.3.0/Gafira-1.3.0-x86_64.AppImage",
                    "size": 1000,
                    "sha256": "ab".repeat(32),
                }
            }
        })
        .to_string()
    }

    fn signed(manifest: &str, key: &str, sign_over: &str) -> Vec<u8> {
        let signature = SigningKey::from_bytes(&SEED).sign(sign_over.as_bytes());
        let hex: String = signature
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        serde_json::json!({
            "format": "gafira-update",
            "version": 1,
            "algorithm": "ed25519",
            "keyId": key,
            "manifest": manifest,
            "signature": hex,
        })
        .to_string()
        .into_bytes()
    }

    #[test]
    fn s131_01_versions_compare_as_numbers() {
        assert_eq!(parse_version("1.2.0"), Some((1, 2, 0)));
        assert_eq!(parse_version("v10.0.3"), Some((10, 0, 3)));
        assert_eq!(parse_version("1.2"), None);
        assert_eq!(parse_version("1.2.0-rc1"), None);
        assert_eq!(parse_version("1.2.0.1"), None);
        assert!(is_newer("1.10.0", "1.9.9"));
        assert!(is_newer("2.0.0", "1.99.99"));
        assert!(!is_newer("1.2.0", "1.2.0"));
        assert!(!is_newer("1.1.9", "1.2.0"));
        assert!(!is_newer("nightly", "1.2.0"));
    }

    #[test]
    fn s131_02_a_manifest_signed_by_a_release_key_is_read() {
        let public = public_hex();
        let keys = [("test-key", public.as_str())];
        let text = manifest();
        let release = verify(&signed(&text, "test-key", &text), &keys).expect("valid");
        assert_eq!(release.version, "1.3.0");
        let file = &release.files["appimage-x86_64"];
        assert_eq!(file.size, 1000);
        assert_eq!(
            Install::AppImage(PathBuf::from("/x")).file_in(&release),
            Some(file)
        );
        assert_eq!(Install::Manual.file_in(&release), None);
        assert_eq!(
            Install::WindowsSetup(PathBuf::from("x")).file_in(&release),
            None
        );
    }

    #[test]
    fn s131_02_a_changed_or_foreign_manifest_is_refused() {
        let public = public_hex();
        let keys = [("test-key", public.as_str())];
        let text = manifest();
        // A manifest changed after it was signed.
        let changed = text.replace("1000", "2000");
        assert_eq!(
            verify(&signed(&changed, "test-key", &text), &keys),
            Err(UpdateError::Signature)
        );
        // A key Gafira does not hold.
        assert_eq!(
            verify(&signed(&text, "other-key", &text), &keys),
            Err(UpdateError::Signature)
        );
        // The real keys never accept the test key's signature.
        assert_eq!(
            verify(&signed(&text, "gafira-release-2026", &text), RELEASE_KEYS),
            Err(UpdateError::Signature)
        );
        // Not a manifest at all.
        assert!(matches!(
            verify(b"<html>", &keys),
            Err(UpdateError::Invalid(_))
        ));
    }

    #[test]
    fn s131_02_a_signed_manifest_with_a_bad_file_is_refused() {
        let public = public_hex();
        let keys = [("test-key", public.as_str())];
        for (from, to) in [
            ("https://github.com", "http://github.com"),
            (
                "\"name\":\"Gafira-1.3.0-x86_64.AppImage\"",
                "\"name\":\"../evil\"",
            ),
            (&"ab".repeat(32), "short"),
            ("\"size\":1000", "\"size\":0"),
            ("\"version\":\"1.3.0\"", "\"version\":\"latest\""),
        ] {
            let text = manifest().replace(from, to);
            assert_ne!(text, manifest(), "{from}");
            assert!(
                matches!(
                    verify(&signed(&text, "test-key", &text), &keys),
                    Err(UpdateError::Invalid(_))
                ),
                "{from} -> {to}"
            );
        }
    }

    // The manifest the website serves, written by
    // `scripts/release_manifest.py`, is read with the key Gafira holds.
    #[test]
    fn s131_02_the_published_manifest_is_signed_by_the_release_key() {
        let bytes = include_bytes!("../../../../website/public/latest.json");
        let release = verify(bytes, RELEASE_KEYS).expect("signed by the release key");
        assert!(parse_version(&release.version).is_some());
        for key in [
            "appimage-x86_64",
            "deb-amd64",
            "windows-setup-x64",
            "macos-dmg-arm64",
        ] {
            let file = release.files.get(key).expect(key);
            assert!(file.name.contains(&release.version), "{key}");
        }
    }

    #[test]
    fn s131_03_a_skipped_version_is_not_offered_again() {
        let public = public_hex();
        let keys = [("test-key", public.as_str())];
        let text = manifest();
        let release = verify(&signed(&text, "test-key", &text), &keys).expect("valid");
        let mut prefs = UpdatePrefs::default();
        assert!(prefs.check);
        assert!(prefs.offers(&release, "1.2.0"));
        assert!(!prefs.offers(&release, "1.3.0"));
        prefs.skipped = Some("1.3.0".to_owned());
        assert!(!prefs.offers(&release, "1.2.0"));
        prefs.skipped = Some("1.2.5".to_owned());
        assert!(prefs.offers(&release, "1.2.0"));
    }

    #[test]
    fn s131_03_prefs_are_kept_in_the_data_folder() {
        let dir = std::env::temp_dir().join(format!("gafira-s131-{}", std::process::id()));
        let updater = Updater::with_install(&dir, "1.2.0", Install::Manual);
        assert_eq!(updater.prefs(), UpdatePrefs::default());
        let prefs = UpdatePrefs {
            check: false,
            skipped: Some("1.3.0".to_owned()),
        };
        updater.set_prefs(&prefs).expect("written");
        assert_eq!(updater.prefs(), prefs);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn s131_04_the_bundle_of_a_mac_program() {
        assert_eq!(
            bundle_of(Path::new("/Applications/Gafira.app/Contents/MacOS/gafira")),
            Some(PathBuf::from("/Applications/Gafira.app"))
        );
        assert_eq!(bundle_of(Path::new("/usr/bin/gafira")), None);
        assert_eq!(
            bundle_of(Path::new("/tmp/Gafira/Contents/MacOS/gafira")),
            None
        );
    }
}
