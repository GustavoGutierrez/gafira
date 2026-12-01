//! The I/O of an update (spec 131): reading the manifest, downloading and
//! checking an installer, putting it in place and starting the new version
//! once Gafira has closed.

use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use sha2::{Digest as _, Sha256};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use super::{Install, Progress, ReleaseFile, Step, UpdateError};

/// An HTTPS agent naming itself `Gafira/<version>`, with nothing about the
/// person; `whole` bounds a whole request (`None` for a long download,
/// which only bounds connecting and the first answer).
fn agent(version: &str, whole: Option<Duration>) -> ureq::Agent {
    let tls = TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(whole)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .user_agent(format!("Gafira/{version} (desktop design editor)"))
        .http_status_as_error(false)
        .https_only(true)
        .build()
        .into()
}

fn offline(error: &ureq::Error) -> UpdateError {
    match error {
        ureq::Error::Timeout(_) | ureq::Error::Io(_) | ureq::Error::HostNotFound => {
            UpdateError::Offline
        }
        other => UpdateError::Failed(other.to_string()),
    }
}

/// The body of `url`, at most `limit` bytes.
pub(super) fn fetch(url: &str, version: &str, limit: u64) -> Result<Vec<u8>, UpdateError> {
    let mut response = agent(version, Some(Duration::from_secs(20)))
        .get(url)
        .call()
        .map_err(|e| offline(&e))?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(UpdateError::Invalid(format!("HTTP {status}")));
    }
    response
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()
        .map_err(|e| offline(&e))
}

/// The SHA-256 of the file at `path`, in hexadecimal.
fn digest_of(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex(&hasher.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn write_error(error: &std::io::Error) -> UpdateError {
    UpdateError::Write(error.to_string())
}

/// Whether `path` already holds `file`, whole and checked (a download left
/// by «Más tarde» is not made again).
fn holds(path: &Path, file: &ReleaseFile) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.len() == file.size)
        && digest_of(path).is_ok_and(|d| d == file.sha256)
}

/// Downloads `file` to `to`, through `<to>.part`: nothing is at `to` unless
/// its size and SHA-256 are those of the manifest.
pub(super) fn download(
    file: &ReleaseFile,
    to: &Path,
    version: &str,
    progress: &Progress,
) -> Result<(), UpdateError> {
    progress.set_step(Step::Downloading);
    progress.set_total(file.size);
    if holds(to, file) {
        progress.set_done(file.size);
        return Ok(());
    }
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| write_error(&e))?;
    }
    let part = to.with_extension(to.extension().map_or_else(
        || "part".into(),
        |e| format!("{}.part", e.to_string_lossy()),
    ));
    let result = fetch_to(file, &part, version, progress);
    if let Err(error) = result {
        let _ = std::fs::remove_file(&part);
        return Err(error);
    }
    std::fs::rename(&part, to).map_err(|e| {
        let _ = std::fs::remove_file(&part);
        write_error(&e)
    })
}

fn fetch_to(
    file: &ReleaseFile,
    part: &Path,
    version: &str,
    progress: &Progress,
) -> Result<(), UpdateError> {
    let mut response = agent(version, None)
        .get(&file.url)
        .call()
        .map_err(|e| offline(&e))?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(UpdateError::Failed(format!("HTTP {status}")));
    }
    let mut body = response
        .body_mut()
        .with_config()
        .limit(file.size.saturating_add(1))
        .reader();
    let mut out = std::fs::File::create(part).map_err(|e| write_error(&e))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    let mut done = 0u64;
    loop {
        if progress.cancelled() {
            return Err(UpdateError::Cancelled);
        }
        let read = match body.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) if done > file.size => return Err(UpdateError::Damaged),
            Err(_) => return Err(UpdateError::Offline),
        };
        done += read as u64;
        if done > file.size {
            return Err(UpdateError::Damaged);
        }
        hasher.update(&buffer[..read]);
        out.write_all(&buffer[..read])
            .map_err(|e| write_error(&e))?;
        progress.set_done(done);
    }
    out.sync_all().map_err(|e| write_error(&e))?;
    progress.set_step(Step::Checking);
    if done != file.size || hex(&hasher.finalize()) != file.sha256 {
        return Err(UpdateError::Damaged);
    }
    Ok(())
}

/// A hidden file named after `path` in its folder: `.<name><suffix>`.
fn beside(path: &Path, suffix: &str) -> Option<PathBuf> {
    let name = path.file_name()?.to_string_lossy();
    Some(path.with_file_name(format!(".{name}{suffix}")))
}

/// Downloads `file` and puts it in place for `install`.
pub(super) fn install(
    install: &Install,
    file: &ReleaseFile,
    staging: &Path,
    version: &str,
    progress: &Progress,
) -> Result<(), UpdateError> {
    match install {
        Install::AppImage(target) => {
            let fresh = beside(target, ".update")
                .ok_or_else(|| UpdateError::Failed("no AppImage path".to_owned()))?;
            download(file, &fresh, version, progress)?;
            progress.set_step(Step::Installing);
            // The new file takes the running one's permissions and its name;
            // the running program keeps its open file until it closes.
            let replaced = std::fs::metadata(target)
                .and_then(|m| std::fs::set_permissions(&fresh, m.permissions()))
                .and_then(|()| std::fs::rename(&fresh, target));
            replaced.map_err(|e| {
                let _ = std::fs::remove_file(&fresh);
                write_error(&e)
            })
        }
        Install::Deb(_) => {
            let package = staging.join(&file.name);
            download(file, &package, version, progress)?;
            progress.set_step(Step::Installing);
            let done = run_deb(&package);
            let _ = std::fs::remove_file(&package);
            done
        }
        // The setup runs once Gafira has closed (`plan_relaunch`).
        Install::WindowsSetup(_) => download(file, &staging.join(&file.name), version, progress),
        Install::MacApp(bundle) => {
            let image = staging.join(&file.name);
            download(file, &image, version, progress)?;
            progress.set_step(Step::Installing);
            let done = install_bundle(&image, bundle, staging);
            let _ = std::fs::remove_file(&image);
            done
        }
        Install::Manual => Err(UpdateError::Failed(
            "this copy cannot update itself".to_owned(),
        )),
    }
}

/// `pkexec dpkg -i <package>`: the system asks for the password.
fn run_deb(package: &Path) -> Result<(), UpdateError> {
    let out = std::process::Command::new("pkexec")
        .arg("dpkg")
        .arg("-i")
        .arg(package)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| UpdateError::Failed(format!("pkexec: {e}")))?;
    match out.status.code() {
        Some(0) => Ok(()),
        // The authentication dialog was dismissed or refused.
        Some(126 | 127) => Err(UpdateError::Cancelled),
        _ => Err(UpdateError::Failed(
            String::from_utf8_lossy(&out.stderr).trim().to_owned(),
        )),
    }
}

fn run_tool(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), UpdateError> {
    let out = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| UpdateError::Failed(format!("{program}: {e}")))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(UpdateError::Failed(format!(
            "{program}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )))
    }
}

/// The disk image `image` mounted hidden and read-only, its app copied
/// next to `bundle` with `ditto` (keeping its signature), the two swapped by
/// renaming (the old one comes back if the new one cannot move in), and
/// the image unmounted on every outcome.
fn install_bundle(image: &Path, bundle: &Path, staging: &Path) -> Result<(), UpdateError> {
    let mount = staging.join(format!("mount-{}", std::process::id()));
    std::fs::create_dir_all(&mount).map_err(|e| write_error(&e))?;
    run_tool(
        "hdiutil",
        &[
            "attach".as_ref(),
            "-nobrowse".as_ref(),
            "-readonly".as_ref(),
            "-noautoopen".as_ref(),
            "-mountpoint".as_ref(),
            mount.as_os_str(),
            image.as_os_str(),
        ],
    )?;
    let copied = copy_app(&mount, bundle);
    let _ = run_tool(
        "hdiutil",
        &["detach".as_ref(), "-force".as_ref(), mount.as_os_str()],
    );
    let _ = std::fs::remove_dir(&mount);
    let fresh = copied?;
    let old = beside(bundle, ".old").ok_or_else(|| UpdateError::Failed("no bundle".to_owned()))?;
    let _ = std::fs::remove_dir_all(&old);
    std::fs::rename(bundle, &old).map_err(|e| {
        let _ = std::fs::remove_dir_all(&fresh);
        write_error(&e)
    })?;
    if let Err(error) = std::fs::rename(&fresh, bundle) {
        let _ = std::fs::rename(&old, bundle);
        let _ = std::fs::remove_dir_all(&fresh);
        return Err(write_error(&error));
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(())
}

/// The app on the mounted image copied next to `bundle`.
fn copy_app(mount: &Path, bundle: &Path) -> Result<PathBuf, UpdateError> {
    let app = std::fs::read_dir(mount)
        .map_err(|e| UpdateError::Failed(e.to_string()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|e| e == "app"))
        .ok_or_else(|| UpdateError::Failed("no app on the disk image".to_owned()))?;
    let fresh =
        beside(bundle, ".update").ok_or_else(|| UpdateError::Failed("no bundle".to_owned()))?;
    let _ = std::fs::remove_dir_all(&fresh);
    run_tool("ditto", &[app.as_os_str(), fresh.as_os_str()])?;
    Ok(fresh)
}

/// What to start once the window has closed.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Launch {
    program: PathBuf,
    args: Vec<std::ffi::OsString>,
}

static RELAUNCH: Mutex<Option<Launch>> = Mutex::new(None);

/// A PowerShell string literal of `path`.
fn quoted(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "''"))
}

/// What starts the new version of `install` once Gafira has closed.
fn launch_of(install: &Install, file: &ReleaseFile, staging: &Path, pid: u32) -> Option<Launch> {
    match install {
        Install::AppImage(path) | Install::Deb(path) => Some(Launch {
            program: path.clone(),
            args: Vec::new(),
        }),
        // Wait for this Gafira to end, run the setup silently over the
        // same folder (Windows asks for permission), then start Gafira.
        Install::WindowsSetup(exe) => {
            let setup = staging.join(&file.name);
            let folder = exe.parent()?;
            let script = format!(
                "Wait-Process -Id {pid} -ErrorAction SilentlyContinue; \
                 Start-Process -FilePath {} -ArgumentList '/S',{} -Verb RunAs -Wait; \
                 Remove-Item -LiteralPath {} -ErrorAction SilentlyContinue; \
                 Start-Process -FilePath {}",
                quoted(&setup),
                quoted(Path::new(&format!("/D={}", folder.to_string_lossy()))),
                quoted(&setup),
                quoted(exe),
            );
            Some(Launch {
                program: PathBuf::from("powershell"),
                args: [
                    "-NoProfile",
                    "-NonInteractive",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                ]
                .into_iter()
                .map(Into::into)
                .chain(std::iter::once(script.into()))
                .collect(),
            })
        }
        Install::MacApp(bundle) => Some(Launch {
            program: PathBuf::from("open"),
            args: vec!["-n".into(), bundle.clone().into_os_string()],
        }),
        Install::Manual => None,
    }
}

/// Remembers what starts the new version once the window has closed.
pub(super) fn plan_relaunch(install: &Install, file: &ReleaseFile, staging: &Path) {
    let launch = launch_of(install, file, staging, std::process::id());
    if let Ok(mut planned) = RELAUNCH.lock() {
        *planned = launch;
    }
}

/// Starts the new version, if an update asked for it: the app calls this
/// once its window has closed.
pub fn relaunch_after_exit() {
    let Some(launch) = RELAUNCH.lock().ok().and_then(|mut l| l.take()) else {
        return;
    };
    let mut command = std::process::Command::new(&launch.program);
    command
        .args(&launch.args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        // No console window for PowerShell.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    if let Err(error) = command.spawn() {
        eprintln!(
            "update: could not start {}: {error}",
            launch.program.display()
        );
    }
}

/// How this copy was installed.
pub(super) fn detect() -> Install {
    let Ok(exe) = std::env::current_exe() else {
        return Install::Manual;
    };
    detect_for(&exe)
}

#[cfg(target_os = "linux")]
fn detect_for(exe: &Path) -> Install {
    if let Some(image) = std::env::var_os("APPIMAGE").map(PathBuf::from)
        && image.is_file()
    {
        return Install::AppImage(image);
    }
    // The `.deb` lists its files in dpkg's database.
    let listed = std::fs::read_to_string("/var/lib/dpkg/info/gafira.list")
        .is_ok_and(|list| list.lines().any(|line| Path::new(line) == exe));
    if exe.starts_with("/usr") && listed && on_path("pkexec") {
        return Install::Deb(exe.to_path_buf());
    }
    Install::Manual
}

#[cfg(target_os = "windows")]
fn detect_for(exe: &Path) -> Install {
    // The setup leaves its uninstaller beside the program; the portable zip
    // has none.
    match exe.parent() {
        Some(folder) if folder.join("Uninstall.exe").is_file() => {
            Install::WindowsSetup(exe.to_path_buf())
        }
        _ => Install::Manual,
    }
}

#[cfg(target_os = "macos")]
fn detect_for(exe: &Path) -> Install {
    let text = exe.to_string_lossy();
    // Run from the disk image or from the system's translocated copy: there
    // is nothing to replace.
    if text.starts_with("/Volumes/") || text.contains("/AppTranslocation/") {
        return Install::Manual;
    }
    super::bundle_of(exe).map_or(Install::Manual, Install::MacApp)
}

#[cfg(target_os = "linux")]
fn on_path(name: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|dir| dir.join(name).is_file()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(bytes: &[u8]) -> ReleaseFile {
        ReleaseFile {
            name: "Gafira-9.9.9-x86_64.AppImage".to_owned(),
            url: "https://example.invalid/x".to_owned(),
            size: bytes.len() as u64,
            sha256: hex(&Sha256::digest(bytes)),
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gafira-s131-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn s131_05_a_checked_download_is_reused_and_a_damaged_one_is_not() {
        let dir = temp("reuse");
        let bytes = b"the new Gafira";
        let wanted = file(bytes);
        let at = dir.join(&wanted.name);
        std::fs::write(&at, bytes).expect("written");
        assert!(holds(&at, &wanted));
        // Already whole: nothing is fetched (the address cannot be reached).
        let progress = Progress::new();
        download(&wanted, &at, "0.0.0", &progress).expect("reused");
        assert_eq!(progress.bytes(), (bytes.len() as u64, bytes.len() as u64));
        // Same size, other bytes: not the file of the manifest.
        std::fs::write(&at, b"the old Gafira").expect("written");
        assert!(!holds(&at, &wanted));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn s131_05_the_new_version_starts_by_kind_of_install() {
        let wanted = file(b"x");
        let staging = PathBuf::from("/data/updates");
        let image = PathBuf::from("/home/a/Apps/Gafira.AppImage");
        assert_eq!(
            launch_of(&Install::AppImage(image.clone()), &wanted, &staging, 1),
            Some(Launch {
                program: image,
                args: Vec::new()
            })
        );
        assert_eq!(launch_of(&Install::Manual, &wanted, &staging, 1), None);
        let mac = launch_of(
            &Install::MacApp(PathBuf::from("/Applications/Gafira.app")),
            &wanted,
            &staging,
            1,
        )
        .expect("a launch");
        assert_eq!(mac.program, PathBuf::from("open"));
        let setup = launch_of(
            &Install::WindowsSetup(PathBuf::from("C:/Program Files/Gafira/gafira.exe")),
            &wanted,
            &staging,
            42,
        )
        .expect("a launch");
        let script = setup
            .args
            .last()
            .expect("a script")
            .to_string_lossy()
            .into_owned();
        assert!(script.starts_with("Wait-Process -Id 42"), "{script}");
        assert!(script.contains("-Verb RunAs -Wait"), "{script}");
        assert!(script.contains("'/D=C:/Program Files/Gafira'"), "{script}");
        assert!(
            script.ends_with("'C:/Program Files/Gafira/gafira.exe'"),
            "{script}"
        );
    }

    #[test]
    fn s131_05_a_quote_in_a_path_cannot_end_the_powershell_string() {
        assert_eq!(quoted(Path::new("C:/O'Brien/x.exe")), "'C:/O''Brien/x.exe'");
    }

    #[test]
    fn s131_05_an_appimage_is_replaced_in_place_with_its_permissions() {
        let dir = temp("appimage");
        let target = dir.join("Gafira.AppImage");
        std::fs::write(&target, b"old").expect("written");
        let bytes = b"new version";
        let wanted = file(bytes);
        // The checked download waits beside it, as `download` leaves it.
        let fresh = beside(&target, ".update").expect("a name");
        std::fs::write(&fresh, bytes).expect("written");
        install(
            &Install::AppImage(target.clone()),
            &wanted,
            &dir.join("staging"),
            "0.0.0",
            &Progress::new(),
        )
        .expect("installed");
        assert_eq!(std::fs::read(&target).expect("read"), bytes);
        assert!(!fresh.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
