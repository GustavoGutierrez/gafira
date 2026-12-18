//! The copy of the Gafira Clip bridge (spec 140, S140-08). From an AppImage,
//! `gafira-bridge --install` copies itself to `<data_dir>/bridge/`, because
//! the AppImage's mount does not last, and the browsers' manifests point at
//! that copy. When a newer AppImage starts, it brings the copy up to date,
//! so the browser never keeps launching an old bridge. It never installs
//! the bridge on the user's behalf: without a copy, nothing happens.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The bridge's file name on this system.
const NAME: &str = if cfg!(windows) {
    "gafira-bridge.exe"
} else {
    "gafira-bridge"
};

/// Where `gafira-bridge --install` keeps its copy.
#[must_use]
pub fn bridge_copy(data_dir: &Path) -> PathBuf {
    data_dir.join("bridge").join(NAME)
}

/// The note `gafira-bridge --install` leaves once it has registered itself.
/// The app registers the bridge at its first start only while the note is
/// missing, so a later `--uninstall` is respected.
#[must_use]
pub fn registered_marker(data_dir: &Path) -> PathBuf {
    data_dir.join("bridge").join("registered")
}

/// Whether the app registers the bridge at start (Windows and macOS,
/// S140-09): only when it ships a bridge and it was never registered.
#[must_use]
pub fn should_register(registered: bool, bundled: bool) -> bool {
    bundled && !registered
}

/// The bridge that ships next to the executable `exe`.
#[must_use]
pub fn bundled_bridge(exe: &Path) -> Option<PathBuf> {
    exe.parent().map(|folder| folder.join(NAME))
}

/// What to do with the copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refresh {
    /// The user never installed the bridge (or took it out): leave it so.
    NotInstalled,
    /// This build carries no bridge to copy.
    NoBundledBridge,
    /// The copy is the bundled bridge, byte for byte.
    UpToDate,
    /// The copy differs: replace it with the bundled bridge.
    Replace,
}

/// The decision, from the bytes of the copy and of the bundled bridge.
#[must_use]
pub fn decide(copy: Option<&[u8]>, bundled: Option<&[u8]>) -> Refresh {
    match (copy, bundled) {
        (None, _) => Refresh::NotInstalled,
        (Some(_), None) => Refresh::NoBundledBridge,
        (Some(copy), Some(bundled)) if copy == bundled => Refresh::UpToDate,
        (Some(_), Some(_)) => Refresh::Replace,
    }
}

/// Bring the copy in `data_dir` up to date with the bridge at `bundled`;
/// what was done. The copy is replaced atomically: a temporary file in the
/// same folder, executable, renamed over it.
///
/// # Errors
/// When a file cannot be read or written.
pub fn refresh_bridge_copy(data_dir: &Path, bundled: &Path) -> io::Result<Refresh> {
    let copy_path = bridge_copy(data_dir);
    let copy = read_if_present(&copy_path)?;
    if copy.is_none() {
        return Ok(Refresh::NotInstalled);
    }
    let fresh = read_if_present(bundled)?;
    let decision = decide(copy.as_deref(), fresh.as_deref());
    if let (Refresh::Replace, Some(fresh)) = (decision, fresh) {
        let folder = copy_path.parent().unwrap_or(data_dir);
        let tmp = folder.join(format!(".{NAME}.{}.tmp", std::process::id()));
        let written = fs::write(&tmp, &fresh)
            .and_then(|()| make_executable(&tmp))
            .and_then(|()| fs::rename(&tmp, &copy_path));
        if let Err(error) = written {
            let _ = fs::remove_file(&tmp);
            return Err(error);
        }
    }
    Ok(decision)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> io::Result<()> {
    Ok(())
}

fn read_if_present(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("gafira-clip-bridge-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a folder");
        dir
    }

    // S140-09: the first start registers a bundled bridge once, and never
    // again after the user took it out.
    #[test]
    fn s140_09_first_start_registration() {
        assert!(should_register(false, true));
        assert!(!should_register(true, true));
        assert!(!should_register(false, false));
        assert!(!should_register(true, false));
        assert!(registered_marker(Path::new("/d")).ends_with("bridge/registered"));
    }

    // S140-08: only an installed copy is refreshed, only from a bundled
    // bridge, and only when the bytes differ.
    #[test]
    fn s140_08_decision() {
        assert_eq!(decide(None, Some(b"new")), Refresh::NotInstalled);
        assert_eq!(decide(None, None), Refresh::NotInstalled);
        assert_eq!(decide(Some(b"old"), None), Refresh::NoBundledBridge);
        assert_eq!(decide(Some(b"same"), Some(b"same")), Refresh::UpToDate);
        assert_eq!(decide(Some(b"old"), Some(b"new")), Refresh::Replace);
        assert_eq!(decide(Some(b""), Some(b"new")), Refresh::Replace);
    }

    // S140-08: a stale copy is replaced and stays executable; an equal one
    // is left alone; without a copy nothing is created.
    #[test]
    fn s140_08_refresh_replaces_only_a_stale_copy() {
        let dir = scratch("refresh");
        let bundled = dir.join("app").join(NAME);
        fs::create_dir_all(bundled.parent().expect("parent")).expect("app");
        fs::write(&bundled, b"bridge 2").expect("bundled");
        let data = dir.join("data");
        assert_eq!(
            refresh_bridge_copy(&data, &bundled).expect("runs"),
            Refresh::NotInstalled
        );
        assert!(!data.join("bridge").exists(), "never installs");
        let copy = bridge_copy(&data);
        fs::create_dir_all(copy.parent().expect("parent")).expect("bridge dir");
        fs::write(&copy, b"bridge 1").expect("stale");
        assert_eq!(
            refresh_bridge_copy(&data, &bundled).expect("runs"),
            Refresh::Replace
        );
        assert_eq!(fs::read(&copy).expect("copy"), b"bridge 2");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = fs::metadata(&copy).expect("meta").permissions().mode();
            assert_eq!(mode & 0o777, 0o755);
        }
        assert_eq!(
            refresh_bridge_copy(&data, &bundled).expect("runs"),
            Refresh::UpToDate
        );
        let leftovers: Vec<_> = fs::read_dir(copy.parent().expect("parent"))
            .expect("list")
            .collect();
        assert_eq!(leftovers.len(), 1, "no temporary file left");
        fs::remove_dir_all(dir).expect("clean up");
    }
}
