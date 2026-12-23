//! Layer-4 adapter `gafira-platform` (02 §2.1, spec 018): the operating
//! system behind the ports the engine needs to run in the desktop app —
//! files, time, project identities, processes, the system language, notices,
//! the settings file, the recent projects (spec 025), the app's data folder
//! «Mostrar en carpeta» (spec 039), «Imprimir» (spec 124) and updates
//! (spec 131).

#![forbid(unsafe_code)]

#[cfg(not(any(
    all(target_arch = "x86_64", target_os = "windows"),
    all(target_arch = "x86_64", target_os = "linux"),
    all(target_arch = "aarch64", target_os = "macos"),
)))]
compile_error!("Gafira targets only x86_64 Windows, x86_64 Linux and aarch64 macOS (ARQ-03)");

mod clip_bridge;
mod clock;
#[cfg(feature = "updates")]
mod dictionaries;
mod dirs;
mod fonts;
mod fs;
mod ids;
pub mod instance;
mod library;
mod locale;
mod monitor;
mod notify;
mod print;
mod processes;
mod recent;
mod reveal;
mod settings;
#[cfg(feature = "updates")]
pub mod update;

pub use clip_bridge::{
    Refresh, bridge_copy, bundled_bridge, refresh_bridge_copy, registered_marker, should_register,
};
pub use clock::SystemClock;
#[cfg(feature = "updates")]
pub use dictionaries::Dictionaries;
pub use dirs::data_dir;
pub use fonts::{SystemFace, face_of, faces_of_files, font_dirs, scan_fonts, system_fonts};
pub use fs::StdFileSystem;
pub use ids::RandomIds;
pub use library::{ImportedFile, ImportedFiles, MAX_IMPORTED};
pub use locale::EnvLocale;
pub use monitor::{MonitorBox, pointer_monitor};
pub use notify::StderrNotifier;
pub use print::{SystemPrinting, open_printer_settings, print_pdf, printers};
pub use processes::SystemProcesses;
pub use recent::{MAX_RECENT, RecentProject, RecentProjects, push};
pub use reveal::{reveal_command, show_in_folder};
pub use settings::JsonSettings;
