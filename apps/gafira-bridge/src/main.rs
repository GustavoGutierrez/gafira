#![forbid(unsafe_code)]

//! `gafira-bridge`: the native messaging host of the Gafira Clip browser
//! extension (spec 140, D-141). The browser starts it and talks to it over
//! its standard input and output; it opens no network connection. It saves
//! the files the extension sends under `<data_dir>/clips/` and lists them in
//! Biblioteca.
//!
//! `gafira-bridge --install [--extension-id <id>]...` registers it with
//! Chrome, Chromium, Edge and Brave for the current user;
//! `gafira-bridge --uninstall` takes it out.

mod clip;
mod framing;
mod install;
mod protocol;

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "Usage:\n  gafira-bridge --install [--extension-id <id>]...\n  gafira-bridge --uninstall\n  gafira-bridge --version | --help\n\n\
The browser starts gafira-bridge itself; you only run it to install or uninstall.\n";

/// What the process does for its arguments.
#[derive(Debug, PartialEq, Eq)]
enum Action {
    /// Talk to the browser (it passes the extension's origin, and on
    /// Windows a parent window, as arguments).
    Serve,
    Install(Vec<String>),
    Uninstall,
    Version,
    Help,
    Usage(String),
}

fn parse(args: &[String]) -> Action {
    match args.first().map(String::as_str) {
        Some("--version") if args.len() == 1 => Action::Version,
        Some("--help" | "-h") if args.len() == 1 => Action::Help,
        Some("--uninstall") if args.len() == 1 => Action::Uninstall,
        Some("--install") => {
            let mut ids = Vec::new();
            let mut rest = args[1..].iter();
            while let Some(arg) = rest.next() {
                let id = match arg.strip_prefix("--extension-id=") {
                    Some(id) => id.to_owned(),
                    None if arg == "--extension-id" => match rest.next() {
                        Some(id) => id.clone(),
                        None => return Action::Usage("--extension-id needs an ID".into()),
                    },
                    None => return Action::Usage(format!("unknown argument: {arg}")),
                };
                if !install::valid_extension_id(&id) {
                    return Action::Usage(format!("not an extension ID: {id}"));
                }
                ids.push(id);
            }
            if ids.is_empty() {
                ids.push(install::DEFAULT_EXTENSION_ID.to_owned());
            }
            Action::Install(ids)
        }
        Some(flag @ ("--version" | "--help" | "-h" | "--uninstall")) => {
            Action::Usage(format!("{flag} takes no other argument"))
        }
        _ => Action::Serve,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse(&args) {
        Action::Serve => serve(),
        Action::Install(ids) => report(run_install(&ids)),
        Action::Uninstall => report(run_uninstall()),
        Action::Version => {
            println!("gafira-bridge {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Action::Help => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Action::Usage(problem) => {
            eprint!("gafira-bridge: {problem}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Answer the browser's messages until it closes the pipe. Only frames go
/// to the standard output; notes go to the standard error, which the
/// browser logs.
fn serve() -> ExitCode {
    let data_dir = gafira_platform::data_dir();
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    loop {
        let reply = match framing::read_frame(&mut input) {
            Ok(framing::Incoming::End) => return ExitCode::SUCCESS,
            Ok(framing::Incoming::Message(message)) => {
                protocol::handle(&message, data_dir.as_deref())
            }
            Ok(framing::Incoming::TooLarge(len)) => serde_json::json!({
                "ok": false,
                "error": "too_large",
                "message": format!("The message is {len} bytes, over the browser's limit."),
            }),
            Err(error) => {
                eprintln!("gafira-bridge: {error}");
                return ExitCode::FAILURE;
            }
        };
        let bytes = serde_json::to_vec(&reply).unwrap_or_else(|_| b"{\"ok\":false}".to_vec());
        if let Err(error) = framing::write_frame(&mut output, &bytes) {
            eprintln!("gafira-bridge: {error}");
            return ExitCode::FAILURE;
        }
    }
}

fn report(result: io::Result<Vec<String>>) -> ExitCode {
    match result {
        Ok(lines) => {
            let mut out = io::stdout().lock();
            for line in lines {
                let _ = writeln!(out, "{line}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("gafira-bridge: {error}");
            ExitCode::FAILURE
        }
    }
}

fn missing(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, format!("{what} is unknown"))
}

/// The bridge the manifests point at: this executable, or a copy in the
/// data folder when it runs from an AppImage, whose mount goes away, or from
/// a macOS bundle, which an unsigned app may run from a temporary place.
fn bridge_path(data_dir: &Path) -> io::Result<PathBuf> {
    // Windows' canonical form starts with `\\?\`, which the browsers do not
    // launch; `current_exe` is already absolute there.
    let exe = if cfg!(windows) {
        std::env::current_exe()?
    } else {
        std::env::current_exe()?.canonicalize()?
    };
    if std::env::var_os("APPIMAGE").is_none() && !cfg!(target_os = "macos") {
        return Ok(exe);
    }
    let copy = gafira_platform::bridge_copy(data_dir);
    if let Some(folder) = copy.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::copy(&exe, &copy)?;
    Ok(copy)
}

fn run_install(ids: &[String]) -> io::Result<Vec<String>> {
    let data_dir = gafira_platform::data_dir().ok_or_else(|| missing("the data folder"))?;
    let exe = bridge_path(&data_dir)?;
    let manifest = install::manifest(&exe, ids);
    let mut lines = vec![format!("Gafira Clip bridge: {}", exe.display())];
    if cfg!(windows) {
        let file = data_dir
            .join("NativeMessagingHosts")
            .join(format!("{}.json", install::HOST_NAME));
        install::write_manifests(&manifest, &[("", file.clone())])?;
        #[cfg(windows)]
        for (browser, key) in install::BROWSERS.iter().zip(install::REGISTRY_KEYS) {
            install::registry(key, Some(&file))?;
            lines.push(format!("{}: HKCU\\{key}", browser.name));
        }
        lines.push(format!("Manifest: {}", file.display()));
    } else {
        let (base, macos) = config_base()?;
        let paths = install::manifest_paths(&base, macos);
        install::write_manifests(&manifest, &paths)?;
        for (name, path) in &paths {
            lines.push(format!("{name}: {}", path.display()));
        }
    }
    // The app registers the bridge at its first start only without this
    // note (S140-09).
    let marker = gafira_platform::registered_marker(&data_dir);
    if let Some(folder) = marker.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(&marker, b"")?;
    lines.push("Restart the browser if Gafira Clip was already open.".into());
    Ok(lines)
}

fn run_uninstall() -> io::Result<Vec<String>> {
    let data_dir = gafira_platform::data_dir().ok_or_else(|| missing("the data folder"))?;
    let mut lines = Vec::new();
    if cfg!(windows) {
        #[cfg(windows)]
        for key in install::REGISTRY_KEYS {
            install::registry(key, None)?;
        }
        let file = data_dir
            .join("NativeMessagingHosts")
            .join(format!("{}.json", install::HOST_NAME));
        lines.extend(
            install::remove_manifests(&[file])?
                .iter()
                .map(|p| format!("Removed {}", p.display())),
        );
    } else {
        let (base, macos) = config_base()?;
        lines.extend(
            install::remove_manifests(&install::all_manifest_paths(&base, macos))?
                .iter()
                .map(|p| format!("Removed {}", p.display())),
        );
    }
    let copy = gafira_platform::bridge_copy(&data_dir);
    if copy.is_file() {
        std::fs::remove_file(&copy)?;
        lines.push(format!("Removed {}", copy.display()));
    }
    // An empty folder is left behind by nothing: the app refreshes only a
    // copy that exists (S140-08).
    if let Some(folder) = copy.parent() {
        let _ = std::fs::remove_dir(folder);
    }
    if lines.is_empty() {
        lines.push("Gafira Clip bridge was not installed.".into());
    }
    Ok(lines)
}

/// The folder the browsers keep their settings under, and whether it is
/// macOS's `Application Support`.
fn config_base() -> io::Result<(PathBuf, bool)> {
    let var = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if cfg!(target_os = "macos") {
        let home = var("HOME").ok_or_else(|| missing("the home folder"))?;
        Ok((home.join("Library/Application Support"), true))
    } else {
        let base = var("XDG_CONFIG_HOME")
            .or_else(|| var("HOME").map(|home| home.join(".config")))
            .ok_or_else(|| missing("the configuration folder"))?;
        Ok((base, false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    // S140-06: the browser's own arguments mean serve; install takes
    // well-formed IDs only and defaults to Gafira Clip's.
    #[test]
    fn s140_06_arguments() {
        assert_eq!(parse(&[]), Action::Serve);
        assert_eq!(
            parse(&args(&["chrome-extension://abc/", "--parent-window=0"])),
            Action::Serve
        );
        assert_eq!(
            parse(&args(&["--install"])),
            Action::Install(vec![install::DEFAULT_EXTENSION_ID.into()])
        );
        let other = "abcdefghijklmnopabcdefghijklmnop";
        assert_eq!(
            parse(&args(&[
                "--install",
                "--extension-id",
                other,
                &format!("--extension-id={other}")
            ])),
            Action::Install(vec![other.into(), other.into()])
        );
        assert!(matches!(
            parse(&args(&["--install", "--extension-id", "x\"y"])),
            Action::Usage(_)
        ));
        assert!(matches!(
            parse(&args(&["--install", "--extension-id"])),
            Action::Usage(_)
        ));
        assert!(matches!(
            parse(&args(&["--uninstall", "x"])),
            Action::Usage(_)
        ));
        assert_eq!(parse(&args(&["--uninstall"])), Action::Uninstall);
        assert_eq!(parse(&args(&["--version"])), Action::Version);
    }
}
