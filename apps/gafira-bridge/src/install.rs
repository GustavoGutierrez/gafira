//! `--install` and `--uninstall` (spec 140, S140-06): the native messaging
//! host manifest, per user, for Chrome, Chromium, Edge and Brave. On Linux
//! and macOS it is a file in each browser's `NativeMessagingHosts` folder;
//! on Windows a file in the data folder named by a key under `HKCU`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The host name the extension connects to.
pub const HOST_NAME: &str = "com.gafira.clip";

/// The ID of the Gafira Clip extension: the SHA-256 of the public key in
/// its manifest, first 32 hex digits written with `a`..`p` (S140-06).
pub const DEFAULT_EXTENSION_ID: &str = "knaoofenkekcangpghiibihnadhbnhkp";

/// A browser the host is installed for: its folder under the user's
/// configuration (Linux) and under `Application Support` (macOS).
pub struct Browser {
    pub name: &'static str,
    pub linux: &'static str,
    pub macos: &'static str,
}

/// The browsers' keys under `HKCU` on Windows, in the order of [`BROWSERS`].
#[cfg(windows)]
pub const REGISTRY_KEYS: [&str; 4] = [
    r"Software\Google\Chrome\NativeMessagingHosts",
    r"Software\Chromium\NativeMessagingHosts",
    r"Software\Microsoft\Edge\NativeMessagingHosts",
    r"Software\BraveSoftware\Brave-Browser\NativeMessagingHosts",
];

pub const BROWSERS: [Browser; 4] = [
    Browser {
        name: "Google Chrome",
        linux: "google-chrome",
        macos: "Google/Chrome",
    },
    Browser {
        name: "Chromium",
        linux: "chromium",
        macos: "Chromium",
    },
    Browser {
        name: "Microsoft Edge",
        linux: "microsoft-edge",
        macos: "Microsoft Edge",
    },
    Browser {
        name: "Brave",
        linux: "BraveSoftware/Brave-Browser",
        macos: "BraveSoftware/Brave-Browser",
    },
];

/// Whether `id` has the form of an extension ID: 32 letters `a`..`p`.
#[must_use]
pub fn valid_extension_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| (b'a'..=b'p').contains(&b))
}

/// The host manifest for the bridge at `exe`, open to the extensions `ids`.
#[must_use]
pub fn manifest(exe: &Path, ids: &[String]) -> Value {
    let mut origins: Vec<String> = Vec::new();
    for id in ids {
        let origin = format!("chrome-extension://{id}/");
        if !origins.contains(&origin) {
            origins.push(origin);
        }
    }
    json!({
        "name": HOST_NAME,
        "description": "Gafira Clip: saves what you find online to Gafira",
        "path": exe,
        "type": "stdio",
        "allowed_origins": origins,
    })
}

/// Where the manifest goes on Linux and macOS: `base` is the user's
/// configuration folder (Linux) or `~/Library/Application Support`
/// (macOS). The folder of a browser that is not there is skipped, except
/// Chrome's, so a later install of Chrome still finds the host.
#[must_use]
pub fn manifest_paths(base: &Path, macos: bool) -> Vec<(&'static str, PathBuf)> {
    BROWSERS
        .iter()
        .enumerate()
        .filter_map(|(i, browser)| {
            let root = base.join(if macos { browser.macos } else { browser.linux });
            (i == 0 || root.is_dir()).then(|| {
                (
                    browser.name,
                    root.join("NativeMessagingHosts")
                        .join(format!("{HOST_NAME}.json")),
                )
            })
        })
        .collect()
}

/// Every place a manifest may have been written on Linux and macOS, to
/// take them all out.
#[must_use]
pub fn all_manifest_paths(base: &Path, macos: bool) -> Vec<PathBuf> {
    BROWSERS
        .iter()
        .map(|browser| {
            base.join(if macos { browser.macos } else { browser.linux })
                .join("NativeMessagingHosts")
                .join(format!("{HOST_NAME}.json"))
        })
        .collect()
}

/// Write `manifest` to each of `paths`; the paths written.
///
/// # Errors
/// When one cannot be written.
pub fn write_manifests(manifest: &Value, paths: &[(&str, PathBuf)]) -> io::Result<Vec<PathBuf>> {
    let text = serde_json::to_vec_pretty(manifest).map_err(io::Error::other)?;
    let mut written = Vec::new();
    for (_, path) in paths {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(path, &text)?;
        written.push(path.clone());
    }
    Ok(written)
}

/// Remove the manifests among `paths` that exist; the paths removed.
///
/// # Errors
/// When one that exists cannot be removed.
pub fn remove_manifests(paths: &[PathBuf]) -> io::Result<Vec<PathBuf>> {
    let mut removed = Vec::new();
    for path in paths {
        match fs::remove_file(path) {
            Ok(()) => removed.push(path.clone()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(removed)
}

/// Set (or with `None`, delete) the default value of the key `key` under
/// `HKCU` with `reg.exe`, a part of Windows.
///
/// # Errors
/// When `reg.exe` cannot run or fails.
#[cfg(windows)]
pub fn registry(key: &str, value: Option<&Path>) -> io::Result<()> {
    let key = format!(r"HKCU\{key}\{HOST_NAME}");
    let mut command = std::process::Command::new("reg");
    match value {
        Some(path) => command
            .args(["add", &key, "/ve", "/t", "REG_SZ", "/d"])
            .arg(path)
            .arg("/f"),
        None => command.args(["delete", &key, "/f"]),
    };
    // CREATE_NO_WINDOW: no console flashes when the installer or the app
    // runs the bridge.
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    let status = command
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()?;
    if status.success() || value.is_none() {
        Ok(())
    } else {
        Err(io::Error::other(format!("reg.exe failed for {key}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;
    use sha2::{Digest, Sha256};

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("gafira-install-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a folder");
        dir
    }

    // S140-06: the default ID is the one Chrome derives from the public key
    // in the extension's manifest, so the unpacked extension and the host
    // agree without configuration.
    #[test]
    fn s140_06_default_id_matches_the_manifest_key() {
        let text = include_str!("../../gafira-clip/manifest.json");
        let manifest: Value = serde_json::from_str(text).expect("manifest json");
        let der = base64::engine::general_purpose::STANDARD
            .decode(manifest["key"].as_str().expect("a key"))
            .expect("base64");
        let id: String = Sha256::digest(&der)
            .iter()
            .take(16)
            .flat_map(|b| [b >> 4, b & 15])
            .map(|n| char::from(b'a' + n))
            .collect();
        assert_eq!(id, DEFAULT_EXTENSION_ID);
        assert!(valid_extension_id(&id));
    }

    // S140-06: only well-formed IDs are accepted, so nothing else reaches
    // the manifest or the registry.
    #[test]
    fn s140_06_extension_ids() {
        assert!(valid_extension_id("abcdefghijklmnopabcdefghijklmnop"));
        assert!(!valid_extension_id("abcdefghijklmnopabcdefghijklmnoq"));
        assert!(!valid_extension_id("ABCDEFGHIJKLMNOPABCDEFGHIJKLMNOP"));
        assert!(!valid_extension_id("abc"));
        assert!(!valid_extension_id("abcdefghijklmnopabcdefghijklmno/"));
    }

    // S140-06: the manifest is a stdio host at an absolute path, open to
    // each extension once.
    #[test]
    fn s140_06_manifest() {
        let ids = vec![
            DEFAULT_EXTENSION_ID.to_owned(),
            DEFAULT_EXTENSION_ID.to_owned(),
        ];
        let m = manifest(Path::new("/opt/gafira/gafira-bridge"), &ids);
        assert_eq!(m["name"], HOST_NAME);
        assert_eq!(m["type"], "stdio");
        assert_eq!(m["path"], "/opt/gafira/gafira-bridge");
        assert_eq!(
            m["allowed_origins"],
            json!([format!("chrome-extension://{DEFAULT_EXTENSION_ID}/")])
        );
    }

    // S140-06: install writes Chrome's manifest and those of the browsers
    // present; uninstall takes every one out.
    #[test]
    fn s140_06_install_and_uninstall_per_browser() {
        let base = scratch("browsers");
        fs::create_dir_all(base.join("BraveSoftware/Brave-Browser")).expect("brave");
        let paths = manifest_paths(&base, false);
        let names: Vec<&str> = paths.iter().map(|(n, _)| *n).collect();
        assert_eq!(names, ["Google Chrome", "Brave"]);
        let m = manifest(
            Path::new("/x/gafira-bridge"),
            &[DEFAULT_EXTENSION_ID.to_owned()],
        );
        let written = write_manifests(&m, &paths).expect("writes");
        assert!(written[0].ends_with("google-chrome/NativeMessagingHosts/com.gafira.clip.json"));
        let read: Value =
            serde_json::from_slice(&fs::read(&written[1]).expect("read")).expect("json");
        assert_eq!(read, m);
        assert!(!base.join("chromium").exists(), "absent browsers untouched");
        let removed = remove_manifests(&all_manifest_paths(&base, false)).expect("removes");
        assert_eq!(removed.len(), 2);
        assert!(!written[0].exists() && !written[1].exists());
        let mac = manifest_paths(&base, true);
        assert!(
            mac[0]
                .1
                .ends_with("Google/Chrome/NativeMessagingHosts/com.gafira.clip.json")
        );
        fs::remove_dir_all(base).expect("clean up");
    }
}
