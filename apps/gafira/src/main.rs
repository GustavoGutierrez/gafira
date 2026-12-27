#![forbid(unsafe_code)]
// No console behind the window of a release (spec 090).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

//! `gafira`: the desktop app (02 §2.1). Composition only: it builds the
//! ports from the adapters, the engine over them, and hands both to the
//! shell (spec 018).

mod brand;
mod diagrams;
mod packs;
mod templates;

use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gafira_assets::FsStore;
use gafira_engine::{
    EngineConfig, EventChannel, ExportPorts, Gafira, Ports, Registries, SettingsPorts, SystemPorts,
    Waker,
};
use gafira_format::{GafRepository, Limits, read_thumbnail};
use gafira_i18n::D08LocaleResolver;
use gafira_platform::{
    EnvLocale, ImportedFiles, JsonSettings, RandomIds, RecentProjects, StdFileSystem,
    StderrNotifier, SystemClock, SystemProcesses,
};
use gafira_ports::export::{Exporter, PageRenderers};
use gafira_ports::i18n::{LanguagePreference, Locale, LocaleResolver};
use gafira_ports::license::NoLicensing;
use gafira_ports::repository::RepositoryError;
use gafira_ports::store::ContentStore;
use gafira_ports::system::Clock;
use gafira_render::{FontBook, GraphPageRenderers};
use gafira_render_cpu::CpuBackend;

/// «Recientes» of Inicio over `<data_dir>/recent.json` (spec 025).
struct Recent {
    file: RecentProjects,
    clock: SystemClock,
}

/// The export settings kept per format, in `<data_dir>/export-presets.json`
/// (spec 074): `{"pdf": {"compress": true, "scale": 2.0}}`.
struct Presets {
    file: std::path::PathBuf,
}

impl Presets {
    fn read(&self) -> serde_json::Map<String, serde_json::Value> {
        std::fs::read(&self.file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }
}

impl gafira_ui::ExportPresets for Presets {
    fn load(&self, format: &str) -> Option<Vec<(String, gafira_ui::PresetValue)>> {
        use gafira_ui::PresetValue;
        let all = self.read();
        let kept = all.get(format)?.as_object()?;
        Some(
            kept.iter()
                .filter_map(|(id, value)| {
                    let value = match value {
                        serde_json::Value::Bool(v) => PresetValue::Bool(*v),
                        serde_json::Value::String(v) => PresetValue::Choice(v.clone()),
                        serde_json::Value::Number(n) if n.is_f64() => {
                            PresetValue::Float(n.as_f64()?)
                        }
                        serde_json::Value::Number(n) => PresetValue::Int(n.as_i64()?),
                        _ => return None,
                    };
                    Some((id.clone(), value))
                })
                .collect(),
        )
    }

    fn save(&self, format: &str, values: Option<Vec<(String, gafira_ui::PresetValue)>>) {
        use gafira_ui::PresetValue;
        let mut all = self.read();
        match values {
            Some(values) => {
                let kept: serde_json::Map<String, serde_json::Value> = values
                    .into_iter()
                    .filter_map(|(id, value)| {
                        let value = match value {
                            PresetValue::Bool(v) => serde_json::Value::Bool(v),
                            PresetValue::Choice(v) => serde_json::Value::String(v),
                            PresetValue::Float(v) => {
                                serde_json::Value::Number(serde_json::Number::from_f64(v)?)
                            }
                            PresetValue::Int(v) => serde_json::Value::Number(v.into()),
                        };
                        Some((id, value))
                    })
                    .collect();
                all.insert(format.to_owned(), serde_json::Value::Object(kept));
            }
            None => {
                all.remove(format);
            }
        }
        let written = serde_json::to_vec_pretty(&all)
            .map_err(std::io::Error::other)
            .and_then(|bytes| {
                if let Some(folder) = self.file.parent() {
                    std::fs::create_dir_all(folder)?;
                }
                std::fs::write(&self.file, bytes)
            });
        if let Err(error) = written {
            eprintln!("export presets: {error}");
        }
    }
}

/// Where the sheet of each table is on this computer, in
/// `<data_dir>/data-places.json` (spec 177): `{"123": "/…/mes-1.csv"}`.
struct Places {
    file: std::path::PathBuf,
}

impl Places {
    fn read(&self) -> std::collections::BTreeMap<String, std::path::PathBuf> {
        std::fs::read(&self.file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }
}

impl gafira_ui::DataPlaces for Places {
    fn place(&self, table: u64) -> Option<std::path::PathBuf> {
        self.read().remove(&table.to_string())
    }

    fn keep(&self, table: u64, file: &std::path::Path) {
        let mut all = self.read();
        all.insert(table.to_string(), file.to_owned());
        let written = serde_json::to_vec_pretty(&all)
            .map_err(std::io::Error::other)
            .and_then(|bytes| {
                if let Some(folder) = self.file.parent() {
                    std::fs::create_dir_all(folder)?;
                }
                std::fs::write(&self.file, bytes)
            });
        if let Err(error) = written {
            eprintln!("data places: {error}");
        }
    }
}

/// Biblioteca over `<data_dir>/library.json` (spec 068).
struct Library {
    file: ImportedFiles,
}

impl gafira_ui::LibraryStore for Library {
    fn existing(&self) -> Vec<gafira_ui::LibraryEntry> {
        let list = self.file.existing().unwrap_or_else(|error| {
            eprintln!("library: {error}");
            self.file.load()
        });
        list.into_iter()
            .map(|entry| gafira_ui::LibraryEntry {
                path: entry.path,
                design: entry.design,
                added: entry.added,
            })
            .collect()
    }

    fn record(&self, file: &std::path::Path, design: bool) {
        if let Err(error) = self.file.record(file, design) {
            eprintln!("library: {error}");
        }
    }

    fn remove(&self, entries: &[(std::path::PathBuf, bool)]) {
        if let Err(error) = self.file.remove(entries) {
            eprintln!("library: {error}");
        }
    }
}

impl gafira_ui::RecentStore for Recent {
    fn list(&self) -> Vec<gafira_ui::RecentProject> {
        let list = self.file.existing().unwrap_or_else(|error| {
            eprintln!("recent: {error}");
            let mut list = self.file.load();
            list.retain(|project| project.path.exists());
            list
        });
        list.into_iter()
            .map(|project| gafira_ui::RecentProject {
                path: project.path,
                name: project.name,
                opened_at: project.opened_at,
            })
            .collect()
    }

    fn record(&self, path: &Path, name: &str) {
        let project = gafira_platform::RecentProject {
            path: path.to_path_buf(),
            name: name.to_owned(),
            opened_at: self.clock.now().0,
        };
        if let Err(error) = self.file.record(project) {
            eprintln!("recent: {error}");
        }
    }

    /// Spec 033: `thumbs/<first page>.webp` of the file, read without
    /// opening the project.
    fn thumbnail(&self, path: &Path) -> Option<gafira_ui::RecentThumbnail> {
        let read = std::fs::File::open(path)
            .map_err(RepositoryError::Io)
            .and_then(|file| read_thumbnail(BufReader::new(file), Limits::default()));
        match read {
            Ok(thumb) => thumb.map(|thumb| gafira_ui::RecentThumbnail {
                width: thumb.width,
                height: thumb.height,
                rgba: thumb.rgba,
            }),
            Err(error) => {
                eprintln!("recent thumbnail {}: {error}", path.display());
                None
            }
        }
    }
}

/// The files the system passed (a double click on a `.gaf`, `.gafpack` or
/// `.gafkit`, spec 078): every argument that is not a flag or a flag's
/// value and is a file, made absolute, since another Gafira may open them
/// (spec 141).
fn file_arguments() -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--lang" {
            args.next();
            continue;
        }
        if arg.to_string_lossy().starts_with("--") {
            continue;
        }
        let path = std::path::PathBuf::from(arg);
        if path.is_file() {
            files.push(std::fs::canonicalize(&path).unwrap_or(path));
        }
    }
    files
}

/// `--lang` and a language tag override the language for this run without saving it.
fn language_flag() -> Option<LanguagePreference> {
    let args: Vec<String> = std::env::args().collect();
    args.windows(2)
        .find(|w| w[0] == "--lang")
        .and_then(|w| Locale::from_tag(&w[1]))
        .map(LanguagePreference::Only)
}

fn main() -> eframe::Result {
    // What a package is checked with (spec 090).
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("gafira {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let data_dir =
        gafira_platform::data_dir().unwrap_or_else(|| std::env::temp_dir().join("gafira"));
    // Spec 141: one Gafira at a time. A launch while another runs hands its
    // files to it, which opens each in a tab, and ends here; if nobody takes
    // them in time this launch opens them itself. `--new-instance` opts out.
    let files = file_arguments();
    let separate = std::env::args().any(|arg| arg == "--new-instance");
    let instance_dir = data_dir.join("instance");
    if !separate {
        use gafira_platform::instance::{Forward, forward};
        match forward(&instance_dir, &files, std::time::Duration::from_secs(3)) {
            Ok(Forward::Delivered) => return Ok(()),
            Ok(Forward::NoPrimary | Forward::NotAnswered) => {}
            Err(error) => eprintln!("instance: {error}"),
        }
    }
    let open_waker: Arc<std::sync::Mutex<Option<gafira_ui::OpenWaker>>> = Arc::default();
    let (open_sender, open_receiver) = std::sync::mpsc::channel();
    let mut files = files.into_iter();
    let open_first = files.next();
    let rest: Vec<std::path::PathBuf> = files.collect();
    if !rest.is_empty() {
        let _ = open_sender.send(rest);
    }
    let primary = if separate {
        None
    } else {
        let waker = Arc::clone(&open_waker);
        gafira_platform::instance::become_primary(&instance_dir, move |paths| {
            let _ = open_sender.send(paths);
            if let Some(wake) = waker.lock().ok().as_deref().and_then(Option::as_ref) {
                wake();
            }
        })
        .map_err(|error| eprintln!("instance: {error}"))
        .ok()
    };
    let resolver = Arc::new(D08LocaleResolver::new(Arc::new(EnvLocale)));
    let locale: Option<Locale> = language_flag().map(|pref| resolver.resolve(pref).locale);
    // Spec 062: the fonts installed on the system, looked for in the
    // background so the window opens at once; the export reads a face of
    // theirs only when a text uses it.
    let system_fonts = gafira_ui::SystemFonts::new();
    let scanning = system_fonts.clone();
    std::thread::spawn(move || {
        let faces = gafira_platform::system_fonts()
            .into_iter()
            .map(|face| gafira_ui::SystemFont {
                family: face.family,
                bold: face.bold,
                italic: face.italic,
                path: face.path,
            })
            .collect();
        scanning.set(faces);
    });
    let for_export = system_fonts.clone();
    let brand_fonts = system_fonts.clone();
    let catalog = Arc::new(gafira_photos::Catalog::new(Box::new(
        gafira_photos::online::UreqHttp::new(env!("CARGO_PKG_VERSION")),
    )));
    // Spec 140 (S140-08): an AppImage brings the Gafira Clip bridge copy
    // the browsers launch up to date, if the user installed it; off the UI
    // thread, and a failure only leaves a note.
    // On Windows and macOS (S140-09) the first start also registers the
    // bridge that ships with the app, once: a later `--uninstall` stays.
    let first_start = cfg!(any(windows, target_os = "macos"));
    if first_start || std::env::var_os("APPIMAGE").is_some() {
        let data_dir = data_dir.clone();
        std::thread::spawn(move || {
            let Some(bundled) = std::env::current_exe()
                .ok()
                .and_then(|exe| gafira_platform::bundled_bridge(&exe))
            else {
                return;
            };
            let registered = gafira_platform::registered_marker(&data_dir).exists();
            if first_start && gafira_platform::should_register(registered, bundled.is_file()) {
                register_bridge(&bundled);
                return;
            }
            match gafira_platform::refresh_bridge_copy(&data_dir, &bundled) {
                Ok(gafira_platform::Refresh::Replace) => {
                    eprintln!("gafira-bridge: copy brought up to date");
                }
                Ok(_) => {}
                Err(error) => eprintln!("gafira-bridge: copy not refreshed: {error}"),
            }
        });
    }
    // Spec 131: a newer version offered at start, and put in place.
    // A development build can pretend to be an older version, to try the
    // card against the published manifest; a release never reads it.
    let pretend = std::env::var("GAFIRA_PRETEND_VERSION")
        .ok()
        .filter(|_| cfg!(debug_assertions));
    let current = pretend.as_deref().unwrap_or(env!("CARGO_PKG_VERSION"));
    let updates: Option<Arc<dyn gafira_ports::update::UpdateService>> = Some(Arc::new(
        gafira_platform::update::Updater::new(&data_dir, current),
    ));
    let ran = gafira_ui::run(gafira_ui::UiConfig {
        updates,
        // Spec 167: the dictionaries of other languages, in the data folder.
        dictionaries: Some(Arc::new(gafira_platform::Dictionaries::at(
            &data_dir,
            env!("CARGO_PKG_VERSION"),
        ))),
        open: open_first,
        open_requests: Some(gafira_ui::OpenRequests {
            receiver: open_receiver,
            waker: open_waker,
        }),
        start_monitor: gafira_platform::pointer_monitor().map(|m| (m.x, m.y, m.width, m.height)),
        locale,
        version: env!("CARGO_PKG_VERSION"),
        recent: Box::new(Recent {
            file: RecentProjects::at(data_dir.join("recent.json")),
            clock: SystemClock::new(),
        }),
        library: Box::new(Library {
            file: ImportedFiles::at(data_dir.join("library.json")),
        }),
        data_places: Box::new(Places {
            file: data_dir.join("data-places.json"),
        }),
        export_presets: Box::new(Presets {
            file: data_dir.join("export-presets.json"),
        }),
        // Spec 039: «Mostrar en carpeta» opens the system file manager.
        show_in_folder: Box::new(gafira_platform::show_in_folder),
        // Spec 124: «Imprimir» on the system's printers.
        printing: Some(std::sync::Arc::new(gafira_platform::SystemPrinting)),
        system_fonts,
        // Spec 093: the brand kits, in the data folder.
        brand: Box::new(brand::Brand::new(data_dir.join("brand"), brand_fonts)),
        // Spec 097: the installed asset packages, in the data folder.
        packs: Box::new(packs::Packs::new(
            data_dir.join("packages"),
            env!("CARGO_PKG_VERSION"),
        )),
        // Spec 154: the diagrams the person saved, in the data folder.
        diagrams: Box::new(diagrams::Diagrams::new(data_dir.join("diagrams"))),
        // Spec 091: the templates the app carries, written out once.
        templates: Some(Arc::new(templates::Templates {
            dir: data_dir.join("templates").join("bundled"),
            packs: Some(data_dir.join("packages")),
        })),
        // D-111: Openverse and Wikimedia Commons, and the illustrations of
        // Iconify (spec 072), without an API key.
        photos: Some(Arc::clone(&catalog) as Arc<dyn gafira_ports::photos::PhotoCatalog>),
        illustrations: Some(catalog as Arc<dyn gafira_ports::photos::IllustrationCatalog>),
        // D-115: the image models, the light ones inside and the others
        // downloaded when the person asks.
        vision: Some(Arc::new(gafira_vision::Vision::new(
            data_dir.join("models"),
            Box::new(gafira_vision::online::UreqFetch::new(env!(
                "CARGO_PKG_VERSION"
            ))),
            gafira_vision::detect(),
        ))),
        engine: Box::new(move |waker: Arc<dyn Waker>| {
            let clock = Arc::new(SystemClock::new());
            // Spec 026: imported and opened assets live in the content store,
            // and the repository reads and writes their bytes through it.
            let store: Arc<dyn ContentStore> = Arc::new(FsStore::new(store_dir(&data_dir)));
            // The materials of «Textura» come with the app and are read from
            // the store like any image (spec 119, D-134).
            if let Err(error) = gafira_assets::seed_materials(store.as_ref()) {
                eprintln!("materials: {error}");
            }
            let ports = Ports::new(
                Arc::new(GafRepository::new(Limits::default(), Arc::clone(&store))),
                store,
                SystemPorts::new(
                    Arc::new(StdFileSystem),
                    clock.clone(),
                    Arc::new(RandomIds),
                    Arc::new(SystemProcesses::new(data_dir.join("instances"))),
                ),
                Arc::new(StderrNotifier),
                // D-62: the first version ships without a licence.
                Arc::new(NoLicensing),
                SettingsPorts::new(
                    Arc::new(JsonSettings::at(settings_file(&data_dir))),
                    resolver,
                ),
                // Spec 032: the image assets an export draws decode in io-image;
                // spec 100: 3D models are drawn by the CPU rasterizer (D-130).
                ExportPorts::new(
                    export_pages(clock.clone(), for_export.clone()),
                    Arc::new(gafira_io_model3d::ModelDecoder::new(
                        gafira_io_image::RasterDecoder::new(),
                    )),
                ),
            );
            Gafira::new(
                ports,
                registries(),
                EngineConfig::new(data_dir)?,
                EventChannel::new(waker, clock),
            )
        }),
    });
    // The window is gone: a later launch starts a Gafira of its own.
    drop(primary);
    // «Reiniciar ahora»: the new version starts once the window is gone.
    gafira_platform::update::relaunch_after_exit();
    ran
}

/// The pages of an export (spec 030): the render graph on the CPU backend,
/// with the fonts the theme embeds.
fn export_pages(clock: Arc<SystemClock>, system: gafira_ui::SystemFonts) -> Arc<dyn PageRenderers> {
    // The interface fonts, then every face of the library under its name
    // (spec 062): a face of the library replaces the interface subset of
    // the same family.
    let fonts = gafira_theme::fonts().iter().fold(
        FontBook::new().with_symbols(gafira_theme::SYMBOLS.bytes),
        |book, font| book.with(font.family, font.bytes),
    );
    let fonts = gafira_theme::library().iter().fold(fonts, |book, face| {
        book.with(
            &gafira_theme::face_key(face.family, face.bold, face.italic),
            face.bytes,
        )
    });
    // A face of the system is read the first time a text asks for it.
    let fonts = fonts.with_loader(Arc::new(move |key: &str| {
        let bytes = std::fs::read(system.path(key)?).ok()?;
        Some(Arc::from(bytes))
    }));
    Arc::new(GraphPageRenderers::new(
        Box::new(|| Box::new(CpuBackend::new())),
        clock,
        Arc::new(fonts),
    ))
}

/// The formats of this build: PNG and PDF export (spec 030), JPEG and
/// WebP (spec 039), in the order the export dialog lists them.
fn registries() -> Registries {
    let mut registries = Registries::new();
    let exporters: [Arc<dyn Exporter>; 10] = [
        Arc::new(gafira_io_image::PngExporter::new()),
        Arc::new(gafira_io_image::JpegExporter::new()),
        Arc::new(gafira_io_image::WebpExporter::new()),
        // Spec 087: AVIF.
        Arc::new(gafira_io_image::AvifExporter::new()),
        // Spec 175: TIFF, for print.
        Arc::new(gafira_io_image::TiffExporter::new()),
        Arc::new(gafira_io_pdf::PdfExporter::new()),
        // Spec 145: a page as a poster over several sheets.
        Arc::new(gafira_io_pdf::poster::PosterExporter::new()),
        // Spec 074: SVG, vectors and real text.
        Arc::new(gafira_io_svg::SvgExporter::new()),
        // Spec 075: PowerPoint, editable.
        Arc::new(gafira_io_pptx::PptxExporter::new()),
        // Spec 081: the tables, for Excel.
        Arc::new(gafira_io_xlsx::XlsxExporter::new()),
    ];
    for exporter in exporters {
        if let Err(error) = registries.formats.register_exporter(exporter) {
            eprintln!("formats: {error}");
        }
    }
    registries
}

fn settings_file(data_dir: &Path) -> PathBuf {
    data_dir.join("settings.json")
}

fn store_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("store")
}

/// Run the bundled Gafira Clip bridge with `--install` (spec 140, S140-09),
/// without a console window; a failure only leaves a note.
fn register_bridge(bridge: &Path) {
    let mut command = std::process::Command::new(bridge);
    command
        .arg("--install")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    match command.status() {
        Ok(status) if status.success() => eprintln!("gafira-bridge: registered"),
        Ok(status) => eprintln!("gafira-bridge: not registered ({status})"),
        Err(error) => eprintln!("gafira-bridge: not registered: {error}"),
    }
}
