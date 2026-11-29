//! «Imprimir» (spec 124): the printers of the system, a PDF sent to one of
//! them and the system's printer settings. Linux and macOS go through CUPS
//! (`lpstat`, `lp`), read with `LC_ALL=C` so the output does not depend on
//! the language; Windows prints the PDF with the program it is associated
//! with («PrintTo»).

use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

use gafira_ports::print::{Duplex, Orientation, PrintOptions, Printer, Printing};

/// The printers in the output of `lpstat -e` (`names`, one per line) with
/// the default one of `lpstat -d` (`default`) marked and first.
#[must_use]
pub fn parse_lpstat(names: &str, default: &str) -> Vec<Printer> {
    let chosen = default
        .lines()
        .find_map(|line| line.split_once("system default destination:"))
        .map(|(_, name)| name.trim().to_owned());
    let mut out: Vec<Printer> = Vec::new();
    for name in names.lines().map(str::trim).filter(|n| !n.is_empty()) {
        if out.iter().any(|p| p.name == name) {
            continue;
        }
        out.push(Printer {
            name: name.to_owned(),
            default: chosen.as_deref() == Some(name),
        });
    }
    out.sort_by_key(|p| !p.default);
    out
}

/// The printers in the output of the Windows query, `True\tName` or
/// `False\tName` per line; the default one first.
#[must_use]
pub fn parse_windows(text: &str) -> Vec<Printer> {
    let mut out: Vec<Printer> = text
        .lines()
        .filter_map(|line| line.trim().split_once('\t'))
        .filter(|(_, name)| !name.trim().is_empty())
        .map(|(default, name)| Printer {
            name: name.trim().to_owned(),
            default: default.trim().eq_ignore_ascii_case("true"),
        })
        .collect();
    out.sort_by_key(|p| !p.default);
    out
}

fn run(program: &str, args: &[&str]) -> io::Result<String> {
    let out = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The printers of this system, the default one first.
///
/// # Errors
/// The I/O error when the system's tool cannot be started.
pub fn printers() -> io::Result<Vec<Printer>> {
    if cfg!(target_os = "windows") {
        let text = run(
            "powershell",
            &[
                "-NoProfile",
                "-Command",
                "Get-CimInstance Win32_Printer | ForEach-Object { \"$($_.Default)`t$($_.Name)\" }",
            ],
        )?;
        return Ok(parse_windows(&text));
    }
    let names = run("lpstat", &["-e"])?;
    // `lpstat -d` exits with an error when there is no default: its output
    // is still read.
    let default = run("lpstat", &["-d"]).unwrap_or_default();
    Ok(parse_lpstat(&names, &default))
}

/// The arguments of `lp` that print `path` as `options` say (S124-02).
#[must_use]
pub fn lp_args(path: &Path, options: &PrintOptions) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![
        "-d".into(),
        options.printer.clone().into(),
        "-n".into(),
        options.copies.clamp(1, 999).to_string().into(),
        "-t".into(),
        options.title.clone().into(),
    ];
    let mut option = |value: String| {
        args.push("-o".into());
        args.push(value.into());
    };
    if let Some(media) = &options.media {
        option(format!("media={media}"));
    }
    match options.orientation {
        Orientation::Auto => {}
        Orientation::Portrait => option("orientation-requested=3".to_owned()),
        Orientation::Landscape => option("orientation-requested=4".to_owned()),
    }
    if options.fit {
        option("fit-to-page".to_owned());
    } else {
        option("print-scaling=none".to_owned());
    }
    if options.gray {
        option("print-color-mode=monochrome".to_owned());
        option("ColorModel=Gray".to_owned());
    }
    option(
        match options.duplex {
            Duplex::Off => "sides=one-sided",
            Duplex::LongEdge => "sides=two-sided-long-edge",
            Duplex::ShortEdge => "sides=two-sided-short-edge",
        }
        .to_owned(),
    );
    args.push("--".into());
    args.push(path.as_os_str().to_owned());
    args
}

/// Sends the PDF at `path` to the printer as `options` say and waits for
/// the system to take it; what the system answered (`request id is …`).
///
/// # Errors
/// The I/O error when the job cannot be started, or what the system said
/// when it refused it.
pub fn print_pdf(path: &Path, options: &PrintOptions) -> io::Result<String> {
    let out = if cfg!(target_os = "windows") {
        // The program PDFs open with prints it; once per copy.
        let file = path.display().to_string().replace('\'', "''");
        let printer = options.printer.replace('\'', "''");
        let one = format!(
            "Start-Process -FilePath '{file}' -Verb PrintTo -ArgumentList '\"{printer}\"' -WindowStyle Hidden"
        );
        let script = vec![one; options.copies.clamp(1, 99) as usize].join("; ");
        Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .stdin(Stdio::null())
            .output()?
    } else {
        Command::new("lp")
            .args(lp_args(path, options))
            .env("LC_ALL", "C")
            .env("LANG", "C")
            .stdin(Stdio::null())
            .output()?
    };
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    } else {
        let said = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        Err(io::Error::other(if said.is_empty() {
            format!("the printer refused the job ({})", out.status)
        } else {
            said
        }))
    }
}

fn on_path(program: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|dir| dir.join(program).is_file()))
}

/// The program and arguments that open the printer settings of this
/// system (S124-05), `has` telling which programs are installed.
#[must_use]
pub fn settings_command(has: &dyn Fn(&str) -> bool) -> (&'static str, Vec<OsString>) {
    if cfg!(target_os = "windows") {
        (
            "cmd",
            vec![
                "/C".into(),
                "start".into(),
                "".into(),
                "ms-settings:printers".into(),
            ],
        )
    } else if cfg!(target_os = "macos") {
        (
            "open",
            vec!["x-apple.systempreferences:com.apple.Print-Scan-Settings.extension".into()],
        )
    } else if has("system-config-printer") {
        ("system-config-printer", Vec::new())
    } else if has("gnome-control-center") {
        ("gnome-control-center", vec!["printers".into()])
    } else {
        ("xdg-open", vec!["http://localhost:631/printers/".into()])
    }
}

/// Opens the printer settings of the system and leaves them running.
///
/// # Errors
/// The I/O error when the program cannot be started.
pub fn open_printer_settings() -> io::Result<()> {
    let (program, args) = settings_command(&on_path);
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::Builder::new()
        .name("gafira-printers".to_owned())
        .spawn(move || {
            let _ = child.wait();
        })?;
    Ok(())
}

/// The printers of this system behind the port (spec 124).
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemPrinting;

impl Printing for SystemPrinting {
    fn printers(&self) -> io::Result<Vec<Printer>> {
        printers()
    }

    fn print_pdf(&self, path: &Path, options: &PrintOptions) -> io::Result<String> {
        print_pdf(path, options)
    }

    fn open_settings(&self) -> io::Result<()> {
        open_printer_settings()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    // S124-01: the printers of `lpstat`, the default one first and marked.
    #[test]
    fn s124_01_printers_are_read_from_lpstat() {
        let list = parse_lpstat(
            "Office\nBrother_HL\nOffice\n",
            "system default destination: Brother_HL\n",
        );
        assert_eq!(
            list,
            vec![
                Printer {
                    name: "Brother_HL".into(),
                    default: true
                },
                Printer {
                    name: "Office".into(),
                    default: false
                },
            ]
        );
        let none = parse_lpstat("Office\n", "no system default destination\n");
        assert_eq!(none.len(), 1);
        assert!(!none[0].default);
        assert!(parse_lpstat("", "").is_empty());
        let windows = parse_windows("False\tFax\r\nTrue\tHP Laser\r\n");
        assert_eq!(windows[0].name, "HP Laser");
        assert!(windows[0].default);
    }

    // S124-02: every option of the dialog reaches `lp`.
    #[test]
    fn s124_02_options_become_lp_arguments() {
        let options = PrintOptions {
            printer: "Brother_HL".into(),
            title: "Póster".into(),
            copies: 2,
            media: Some("A4".into()),
            orientation: Orientation::Landscape,
            fit: true,
            gray: true,
            duplex: Duplex::LongEdge,
        };
        let args: Vec<String> = lp_args(&PathBuf::from("/tmp/job.pdf"), &options)
            .into_iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let joined = args.join(" ");
        for want in [
            "-d Brother_HL",
            "-n 2",
            "-t Póster",
            "-o media=A4",
            "-o orientation-requested=4",
            "-o fit-to-page",
            "-o print-color-mode=monochrome",
            "-o sides=two-sided-long-edge",
        ] {
            assert!(joined.contains(want), "{want} in {joined}");
        }
        assert_eq!(args[args.len() - 2..], ["--", "/tmp/job.pdf"]);
        let actual = PrintOptions {
            fit: false,
            media: None,
            copies: 0,
            ..options
        };
        let joined = lp_args(Path::new("a.pdf"), &actual)
            .into_iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(joined.contains("-o print-scaling=none") && joined.contains("-n 1"));
        assert!(!joined.contains("media="));
    }

    // S124-05: the printer settings of each system; on Linux the first
    // tool installed, the CUPS page in the browser without any.
    #[cfg(target_os = "linux")]
    #[test]
    fn s124_05_settings_command_per_system() {
        assert_eq!(
            settings_command(&|p| p == "system-config-printer").0,
            "system-config-printer"
        );
        let (program, args) = settings_command(&|p| p == "gnome-control-center");
        assert_eq!(
            (program, args),
            ("gnome-control-center", vec![OsString::from("printers")])
        );
        assert_eq!(settings_command(&|_| false).0, "xdg-open");
    }
}
