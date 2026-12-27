//! The window, the screens and the way between them (03 §6.1).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gafira_engine::{AutosaveOutcome, EngineError, Gafira, RecoveryEntry, SaveRequest, Waker};
use gafira_ports::i18n::LanguagePreference;
use gafira_ports::i18n::Locale;
use gafira_ports::settings::Appearance;

use crate::app_icon;
use crate::settings::{self, Change, SettingsView};
use gafira_theme::ThemeTokens;

use crate::create::{Create, Tab, Thumbs};
use crate::design_sizes::Category;
use crate::dialogs::{self, LeaveChoice, RecoveryChoice};
use crate::editor::Editor;
use crate::export;
use crate::files::{self, FileAction, Outcome};
#[cfg(test)]
use crate::format::StartFormat;
use crate::home::Home;
use crate::recent::{self, RecentStore};
use crate::saving::{self, Ended, Saving};
use crate::splash;
use crate::style::Theme;
use crate::templates::Catalogue;
use crate::text::Texts;

/// Builds the engine once the window exists, with the waker that repaints
/// it when an event arrives (02 §5.2).
pub type EngineFactory = Box<dyn FnOnce(Arc<dyn Waker>) -> Result<Gafira, EngineError>>;

/// «Mostrar en carpeta» (spec 039): opens the system file manager on the
/// folder of a file, without waiting for it. The composition root gives it
/// from `gafira-platform`.
pub type ShowInFolder = Box<dyn Fn(&Path) -> std::io::Result<()>>;

/// Files a later launch of Gafira handed to the running one (spec 141): each
/// message is the files of one launch (none: only come to the front). The
/// window sets `waker` so a message wakes it even when it is idle.
pub struct OpenRequests {
    pub receiver: mpsc::Receiver<Vec<PathBuf>>,
    pub waker: Arc<std::sync::Mutex<Option<OpenWaker>>>,
}

/// What wakes the window when another launch hands it files (spec 141).
pub type OpenWaker = Box<dyn Fn() + Send>;

/// What the composition root hands the shell.
pub struct UiConfig {
    /// The interface language, resolved by the D-08 rule. `None` takes the
    /// one the engine's settings resolve to (spec 009).
    pub locale: Option<Locale>,
    /// The app version the Startup screen shows.
    pub version: &'static str,
    /// The engine, built inside the window's creation.
    pub engine: EngineFactory,
    /// The recent projects of Inicio (spec 025).
    pub recent: Box<dyn RecentStore>,
    /// The imported files of Biblioteca (spec 068).
    pub library: Box<dyn crate::LibraryStore>,
    /// «Mostrar en carpeta» after an export (spec 039).
    pub show_in_folder: ShowInFolder,
    /// The printers of the system (spec 124); `None` hides nothing but
    /// lists none.
    pub printing: Option<Arc<dyn gafira_ports::print::Printing>>,
    /// The fonts installed on the system, filled in the background (spec
    /// 062).
    pub system_fonts: crate::SystemFonts,
    /// The export settings kept per format (spec 074).
    pub export_presets: Box<dyn crate::ExportPresets>,
    /// Where the sheets the charts are linked to are (spec 177).
    pub data_places: Box<dyn crate::DataPlaces>,
    /// The remote photo catalogues of Elementos → Fotos (spec 071, D-111);
    /// `None` when the build has no network.
    pub photos: Option<std::sync::Arc<dyn gafira_ports::photos::PhotoCatalog>>,
    /// The vector illustrations of Elementos → Ilustraciones (spec 072).
    pub illustrations: Option<std::sync::Arc<dyn gafira_ports::photos::IllustrationCatalog>>,
    /// The models that work on images (spec 084); none without them.
    pub vision: Option<std::sync::Arc<dyn gafira_ports::vision::VisionModels>>,
    /// A project to open once the splash ends: the `.gaf` the system
    /// passed (a double click on a file, spec 078).
    pub open: Option<PathBuf>,
    /// The files later launches of Gafira hand to this one (spec 141), to
    /// open in tabs instead of a second window.
    pub open_requests: Option<OpenRequests>,
    /// The monitor the app opens on, `(x, y, width, height)` in desktop
    /// px: the one under the pointer (spec 078). The splash is centred on
    /// it; `None` leaves the centring to the windowing library.
    pub start_monitor: Option<(i32, i32, u32, u32)>,
    /// The templates of Inicio and Plantillas (spec 091); none without them.
    pub templates: Option<Arc<dyn crate::TemplateStore>>,
    /// The brand kits of Marca (spec 093).
    pub brand: Box<dyn crate::BrandStore>,
    /// The installed asset packages (spec 097).
    pub packs: Box<dyn crate::PackStore>,
    /// The diagrams the person saved (spec 154).
    pub diagrams: Box<dyn crate::DiagramStore>,
    /// The dictionaries downloaded and the words added (spec 167).
    pub dictionaries: Option<Arc<dyn gafira_ports::dictionaries::DictionaryStore>>,
    /// Updates of this copy (spec 131); none turns them off.
    pub updates: Option<Arc<dyn gafira_ports::update::UpdateService>>,
}

/// Wakes egui when the engine publishes, so the window repaints.
struct RepaintWaker(egui::Context);

impl Waker for RepaintWaker {
    fn wake(&self) {
        self.0.request_repaint();
    }
}

/// The default and minimum main window, in logical px (03 §7.1).
const MAIN_WINDOW: egui::Vec2 = egui::Vec2::new(1440.0, 900.0);
const MAIN_WINDOW_MIN: egui::Vec2 = egui::Vec2::new(1280.0, 720.0);

/// Turn the borderless splash window into the main window, centred on where
/// the splash was.
fn grow_into_main_window(ctx: &egui::Context) {
    let (outer, monitor) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().monitor_size));
    let size = splash::main_size(MAIN_WINDOW, MAIN_WINDOW_MIN, monitor);
    ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(MAIN_WINDOW_MIN));
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
    if let Some(outer) = outer {
        let at = splash::grown_from(outer, size).max(egui::Pos2::ZERO);
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(at));
    }
}

/// The screen on display.
enum Screen {
    Splash,
    /// Inicio and Plantillas (spec 091).
    Home(Home),
    /// «Crear un diseño» (spec 076), from a shortcut of Inicio.
    Create(Create),
    /// Marca (spec 093). Boxed: it holds its kits and thumbnails.
    Brand(Box<crate::brand_screen::BrandScreen>),
    /// Boxed: the editor holds the canvas state and its textures.
    Editor(Box<Editor>),
}

/// What a screen asks the shell to do after drawing.
pub(crate) enum Go {
    Stay,
    Home,
    /// A new document on this page: its size and guides (spec 076).
    Create(Box<gafira_doc::Page>),
    /// «Crear un diseño» on a category (spec 091).
    CreateIn(Category),
    /// Plantillas, on the templates of one kind if given (spec 091).
    Templates(Option<&'static str>),
    /// A new document with the content of the template at this path.
    FromTemplate(PathBuf),
    /// Marca, on the page of a kit if given (spec 093).
    Brand(Option<String>),
    /// Marca, importing this `.gafkit` (spec 094).
    ImportKit(PathBuf),
    /// Choose a `.gafpack` and show it before installing it (spec 097).
    InstallPack,
    File(FileAction),
    /// Open a project of «Recientes».
    OpenRecent(PathBuf),
    /// Switch the interface to dark (`true`) or light, and remember it.
    Dark(bool),
    /// Switch the interface to this language, and remember it.
    Language(Locale),
    /// Open Ajustes over the current screen (03 §7.8, spec 034).
    Settings,
    /// Open Ajustes on «Acerca de» (owner request: «Ayuda»).
    About,
    /// Open «Exportar» for the page of the selection, if any (spec 030).
    Export(Option<gafira_doc::PageId>),
    /// Open «Exportar» with «Dividir por guías» on (spec 156).
    ExportPieces(Option<gafira_doc::PageId>),
    /// Open «Exportar en lote» for the connected data (spec 104).
    BulkExport,
    /// Open «Imprimir» for the page of the selection, if any (spec 124).
    Print(Option<gafira_doc::PageId>),
    /// Open «Póster en varias hojas» for the page and selection (spec 145).
    Poster(Option<gafira_doc::PageId>, Vec<gafira_doc::NodeId>),
    /// Save a named version (spec 031), on its thread (spec 036).
    SaveVersion(String),
    /// «Copiar y redimensionar» (spec 108): open the copy saved at this
    /// path as a new design and resize it.
    CopyResized(PathBuf, crate::design_resize::Resize),
}

/// A print on its way (spec 124): the PDF being made, then the system
/// taking it.
enum Printing {
    Making {
        running: export::Running,
        options: gafira_ports::print::PrintOptions,
    },
    Sending {
        printer: String,
        answer: std::sync::mpsc::Receiver<std::io::Result<String>>,
    },
}

/// What to do once a save on its thread succeeded (spec 036).
struct AfterSave {
    /// Put the project in «Recientes» (not for a copy).
    remember: bool,
    /// Where «¿Guardar los cambios?» was going.
    then: Option<Leave>,
    /// The notice of a failure.
    failed: gafira_doc::msg::Message,
}

struct Shell {
    engine: Gafira,
    /// Ajustes, when open, drawn instead of the screen (spec 034).
    settings: Option<SettingsView>,
    /// «Acerca de Gafira» is open (spec 163).
    about: bool,
    recent: Box<dyn RecentStore>,
    /// The imported files of Biblioteca, shared with every editor (spec 068).
    library: std::rc::Rc<dyn crate::LibraryStore>,
    /// The photo catalogues, shared with every editor (spec 071).
    vision: Option<std::sync::Arc<dyn gafira_ports::vision::VisionModels>>,
    photos: Option<std::sync::Arc<dyn gafira_ports::photos::PhotoCatalog>>,
    illustrations: Option<std::sync::Arc<dyn gafira_ports::photos::IllustrationCatalog>>,
    export_presets: Box<dyn crate::ExportPresets>,
    data_places: std::rc::Rc<dyn crate::DataPlaces>,
    theme: Theme,
    texts: Texts,
    version: &'static str,
    screen: Screen,
    /// How long the Startup screen has been up, in seconds.
    elapsed: f32,
    /// The project to open when the splash ends (spec 078).
    open_at_start: Option<PathBuf>,
    /// Where later launches hand their files (spec 141).
    open_requests: Option<mpsc::Receiver<Vec<PathBuf>>>,
    /// The files they handed over, opened one per frame once nothing else
    /// is in the way.
    opened: std::collections::VecDeque<PathBuf>,
    /// The last failure, shown in the editor's status line until the next
    /// action.
    notice: Option<String>,
    /// The autosave job running on its thread, if any.
    autosave: Option<mpsc::Receiver<AutosaveOutcome>>,
    /// Whether the recovery scan already ran.
    scanned: bool,
    /// What Copiar or Cortar took last, for the whole session: a paste
    /// reaches the next project too (spec 043).
    clipboard: Option<std::sync::Arc<crate::clipboard::Clip>>,
    /// The projects a previous run left slots for (03 §7.9).
    recovery: Vec<RecoveryEntry>,
    /// The entry whose «Descartar» waits for confirmation.
    confirm_discard: Option<usize>,
    /// Why the last recovery action failed.
    recovery_failure: Option<String>,
    /// The destination «¿Guardar los cambios?» holds back.
    leaving: Option<Leave>,
    /// The editors of the tabs out of sight, by session key (spec 111).
    parked: std::collections::BTreeMap<String, Box<Editor>>,
    /// The tabs, in the order of the strip: session keys (spec 111).
    tabs: Vec<String>,
    /// The tabs still to close of «Cerrar todo» or «Cerrar otros», one
    /// after the other, each asking when it has changes.
    closing: Vec<String>,
    /// «Exportar» while its dialog is open (spec 030).
    export: Option<export::Dialog>,
    /// The export running on its thread (spec 035).
    exporting: Option<export::Running>,
    /// «Imprimir», while its dialog is open (spec 124).
    print: Option<crate::print::Dialog>,
    /// «Póster en varias hojas» (spec 145).
    poster: Option<crate::poster::Dialog>,
    /// The PDF of a print being made, then sent (spec 124).
    printing: Option<Printing>,
    /// The first file of the last export that ended well, while its card
    /// offers «Mostrar en carpeta» (spec 039).
    exported: Option<PathBuf>,
    /// «Exportar en lote» (spec 104): its dialog, its run and the card of
    /// the run that ended, with its details open or not.
    bulk_dialog: Option<crate::bulk_export::Dialog>,
    bulk_run: Option<crate::bulk_run::Run>,
    bulk_done: Option<(crate::bulk_run::Status, bool)>,
    show_in_folder: ShowInFolder,
    printers: Option<Arc<dyn gafira_ports::print::Printing>>,
    /// The save running on its thread and what follows it (spec 036).
    saving: Option<(Saving, AfterSave)>,
    /// Repaints the window from the threads of a save.
    waker: egui::Context,
    /// The textures of the thumbnails of «Recientes» (spec 033).
    thumbs: Thumbs,
    /// The templates of Inicio and Plantillas (spec 091).
    catalogue: std::rc::Rc<std::cell::RefCell<Catalogue>>,
    /// The brand kits (spec 093).
    brand: std::rc::Rc<dyn crate::BrandStore>,
    /// The installed asset packages (spec 097).
    packs: Arc<dyn crate::PackStore>,
    /// The diagrams the person saved (spec 154).
    diagrams: std::rc::Rc<dyn crate::DiagramStore>,
    /// The spell checker, one for every project open (spec 167).
    spelling: std::rc::Rc<std::cell::RefCell<crate::spell::Spelling>>,
    /// Where the templates come from, to read them again when a package
    /// adds or takes some (spec 097).
    template_store: Option<Arc<dyn crate::TemplateStore>>,
    /// The package shown before it is installed, over any screen.
    pack_dialog: Option<crate::pack_dialog::PackDialog>,
    /// A newer version: its check, its card and its install (spec 131).
    updates: crate::updates::Updates,
}

/// Open the main window and run until it closes (03 §7.1: minimum
/// 1280 × 720 logical px).
///
/// # Errors
/// When the window or its graphics context cannot be created.
pub fn run(config: UiConfig) -> eframe::Result {
    crate::system_fonts::install(config.system_fonts.clone());
    let tokens = ThemeTokens::embedded().map_err(|e| eframe::Error::AppCreation(Box::new(e)))?;
    // The window opens as the Startup screen (03 §7.10.2) and grows into
    // the main window when it ends (`Shell::grow_into_main_window`).
    let (w, h) = tokens.splash.window;
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Gafira")
        .with_app_id(app_icon::APP_ID)
        .with_inner_size([w as f32, h as f32])
        // Not `with_resizable(false)`: a borderless window has no handles to
        // resize it, and on X11 a window born fixed keeps the maximize
        // button disabled after it grows.
        .with_decorations(false);
    // Spec 046: an icon that cannot be decoded leaves the system's default.
    if let Some(icon) = app_icon::window_icon() {
        viewport = viewport.with_icon(icon);
    }
    // In the middle of the monitor the app opens on, both ways; the main
    // window then grows from the splash's centre.
    let at = config
        .start_monitor
        .map(|(x, y, mw, mh)| splash::centred_on((x, y, mw, mh), (w, h)));
    if let Some(at) = at {
        viewport = viewport.with_position(at);
    }
    let options = eframe::NativeOptions {
        viewport,
        centered: at.is_none(),
        ..Default::default()
    };
    eframe::run_native(
        "Gafira",
        options,
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            // The pointing hand over every button, menu and tab (03 §8.1).
            cc.egui_ctx.on_end_pass(
                "pointing-hand",
                Arc::new(|ctx: &egui::Context| crate::widgets::pointing_hand(ctx)),
            );
            // Ctrl+= / Ctrl+- / Ctrl+0 zoom the canvas (03 §9.2, spec 037),
            // not the whole interface.
            cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
            let mut theme = Theme::new(tokens);
            let engine = (config.engine)(Arc::new(RepaintWaker(cc.egui_ctx.clone())))
                .map_err(|e| e.to_string())?;
            // A store that cannot be read leaves the defaults in force and
            // announced; the error is only for the log (S9-04).
            let resolved = match engine.settings().start() {
                Ok(resolved) => resolved,
                Err(error) => {
                    eprintln!("settings: {error}");
                    engine.settings().locale()
                }
            };
            let system_dark = cc.egui_ctx.system_theme().map(|t| t == egui::Theme::Dark);
            theme.dark = settings::is_dark(engine.settings().get().appearance, system_dark);
            theme.apply(&cc.egui_ctx);
            crate::shortcuts::install(
                &cc.egui_ctx,
                crate::shortcuts::Keymap::read(&engine.settings().get().shortcuts),
            );
            Ok(Box::new(Shell {
                settings: None,
                about: false,
                engine,
                recent: config.recent,
                library: std::rc::Rc::from(config.library),
                photos: config.photos,
                export_presets: config.export_presets,
                data_places: std::rc::Rc::from(config.data_places),
                illustrations: config.illustrations,
                vision: config.vision,
                theme,
                texts: Texts::new(config.locale.unwrap_or(resolved.locale)),
                version: config.version,
                screen: Screen::Splash,
                elapsed: 0.0,
                open_at_start: config.open,
                open_requests: config.open_requests.map(|requests| {
                    let ctx = cc.egui_ctx.clone();
                    if let Ok(mut waker) = requests.waker.lock() {
                        *waker = Some(Box::new(move || ctx.request_repaint()));
                    }
                    requests.receiver
                }),
                opened: std::collections::VecDeque::new(),
                notice: None,
                autosave: None,
                scanned: false,
                recovery: Vec::new(),
                clipboard: None,
                confirm_discard: None,
                recovery_failure: None,
                leaving: None,
                parked: std::collections::BTreeMap::new(),
                tabs: Vec::new(),
                closing: Vec::new(),
                export: None,
                exporting: None,
                print: None,
                poster: None,
                printing: None,
                exported: None,
                bulk_dialog: None,
                bulk_run: None,
                bulk_done: None,
                show_in_folder: config.show_in_folder,
                printers: config.printing,
                saving: None,
                waker: cc.egui_ctx.clone(),
                thumbs: Thumbs::default(),
                brand: std::rc::Rc::from(config.brand),
                packs: Arc::from(config.packs),
                diagrams: std::rc::Rc::from(config.diagrams),
                spelling: {
                    crate::spell::read_apart(&cc.egui_ctx);
                    std::rc::Rc::new(std::cell::RefCell::new(crate::spell::Spelling::new(
                        config.dictionaries,
                    )))
                },
                pack_dialog: None,
                updates: crate::updates::Updates::new(config.updates),
                template_store: config.templates.clone(),
                catalogue: std::rc::Rc::new(std::cell::RefCell::new(Catalogue::new(
                    config.templates,
                    &cc.egui_ctx,
                ))),
            }))
        }),
    )
}

/// Where the person was going when «¿Guardar los cambios?» stopped them:
/// with tabs (spec 111), only closing one asks; going to Inicio or opening
/// another project keeps every tab open.
#[derive(Clone)]
enum Leave {
    /// Close the tab of this session.
    CloseTab(String),
}

impl Shell {
    /// A new editor with the shared Biblioteca (spec 068).
    /// The interface in `language` from the next frame on, and remembered.
    fn set_language(&mut self, language: gafira_ports::i18n::LanguagePreference) {
        match self.engine.settings().set_language(language) {
            Ok(resolved) => self.texts.locale = resolved.locale,
            Err(error) => eprintln!("settings: {error}"),
        }
    }

    fn new_editor(&self) -> Box<Editor> {
        let mut editor = Box::<Editor>::default();
        editor.library = Some(std::rc::Rc::clone(&self.library));
        editor.links.places = Some(std::rc::Rc::clone(&self.data_places));
        editor.templates = Some(std::rc::Rc::clone(&self.catalogue));
        editor.brand = Some(std::rc::Rc::clone(&self.brand));
        editor.packs = Some(Arc::clone(&self.packs));
        editor.diagrams = Some(std::rc::Rc::clone(&self.diagrams));
        editor.set_spelling(std::rc::Rc::clone(&self.spelling));
        editor
            .photo_panel
            .get_mut()
            .set_catalog(self.photos.clone());
        editor
            .illustration_panel
            .get_mut()
            .set_catalog(self.illustrations.clone());
        editor.studio.set_models(self.vision.clone());
        editor
            .illustration_panel
            .get_mut()
            .set_photos(self.photos.clone());
        editor
    }

    /// Pump the autosave (02 §7.2): hand the due job to a thread and account
    /// for it when it comes back. The engine schedules; the host runs (P13).
    fn pump_autosave(&mut self, ctx: &egui::Context) {
        if let Some(pending) = &self.autosave {
            match pending.try_recv() {
                Ok(outcome) => {
                    if let Some(error) = outcome.error() {
                        eprintln!("autosave: {error}");
                    }
                    self.engine.projects().autosave_finished(outcome);
                    self.autosave = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => self.autosave = None,
            }
        }
        if self.autosave.is_none()
            && let Some(job) = self.engine.projects().autosave_due()
        {
            let (sender, receiver) = mpsc::channel();
            let waker = ctx.clone();
            std::thread::spawn(move || {
                let _ = sender.send(job.run());
                waker.request_repaint();
            });
            self.autosave = Some(receiver);
        }
        // The engine has no timer: look again in a second.
        ctx.request_repaint_after(Duration::from_secs(1));
    }

    /// Go on to `to`, past «¿Guardar los cambios?»: the session ends and
    /// its slots go with it.
    fn proceed(&mut self, to: Leave) {
        match to {
            Leave::CloseTab(key) => self.close_tab_now(&key),
        }
    }

    /// Put the active project behind, its editor kept for when its tab is
    /// shown again (spec 111); its key, if there was one.
    fn park_current(&mut self) -> Option<String> {
        let key = self.engine.projects().active_key()?;
        if matches!(self.screen, Screen::Editor(_)) {
            let screen = std::mem::replace(&mut self.screen, Screen::Splash);
            if let Screen::Editor(mut editor) = screen {
                editor.park();
                self.parked.insert(key.clone(), editor);
            }
            self.screen = self.home();
        }
        self.engine.projects().park();
        Some(key)
    }

    /// Show the tab of `key`, parking the one on display (spec 111).
    fn switch_to(&mut self, key: &str) {
        let showing = matches!(self.screen, Screen::Editor(_));
        if showing && self.engine.projects().active_key().as_deref() == Some(key) {
            return;
        }
        self.park_current();
        match self.engine.projects().activate(key) {
            Ok(()) => {
                let editor = self.parked.remove(key).unwrap_or_else(|| self.new_editor());
                self.screen = Screen::Editor(editor);
            }
            Err(error) => eprintln!("tab {key}: {error}"),
        }
    }

    /// After something that may have opened a project in a new tab: when
    /// nothing opened, the tab of `before` comes back (spec 111).
    fn back_to(&mut self, before: Option<String>) {
        if self.engine.projects().active_key().is_none()
            && let Some(key) = before
        {
            self.switch_to(&key);
        }
    }

    /// Close the tab of `key`, asking first when it has unsaved changes.
    fn close_tab(&mut self, key: &str) {
        self.switch_to(key);
        if self.engine.projects().is_modified() {
            self.leaving = Some(Leave::CloseTab(key.to_owned()));
        } else {
            self.close_tab_now(key);
        }
    }

    /// Close the tab of `key` (its session ends, its slots go) and show the
    /// one on its left, or Inicio when it was the last.
    fn close_tab_now(&mut self, key: &str) {
        self.switch_to(key);
        let at = self.tabs.iter().position(|k| k == key).unwrap_or(0);
        self.engine.projects().close();
        self.parked.remove(key);
        self.tabs.retain(|k| k != key);
        self.screen = self.home();
        if let Some(next) = crate::tabs::after_close(&self.tabs, at) {
            self.switch_to(&next);
        }
    }

    /// The strip follows the engine: a tab for every open session, in the
    /// order they opened, none for a session that ended.
    fn sync_tabs(&mut self) {
        let open: Vec<String> = self
            .engine
            .projects()
            .sessions()
            .into_iter()
            .map(|s| s.key)
            .collect();
        self.tabs.retain(|k| open.contains(k));
        for key in &open {
            if !self.tabs.contains(key) {
                self.tabs.push(key.clone());
            }
        }
        self.parked.retain(|k, _| open.contains(k));
    }

    /// The tabs as the strip draws them.
    fn tab_views(&self) -> Vec<crate::tabs::TabView> {
        let sessions = self.engine.projects().sessions();
        let in_editor = matches!(self.screen, Screen::Editor(_));
        self.tabs
            .iter()
            .filter_map(|key| {
                let s = sessions.iter().find(|s| &s.key == key)?;
                Some(crate::tabs::TabView {
                    key: key.clone(),
                    name: files::project_name(s.path.as_deref())
                        .unwrap_or_else(|| self.texts.t(&gafira_doc::msg!("editor.untitled"))),
                    modified: s.modified,
                    active: s.active && in_editor,
                    saved: s.path.is_some(),
                })
            })
            .collect()
    }

    /// The copy saved at `path` as a new design without a file, resized as
    /// `resize` asks in its first undo step (S108-07); the copy file is
    /// removed.
    fn open_resized_copy(&mut self, path: &std::path::Path, resize: crate::design_resize::Resize) {
        self.notice = None;
        let opened = self.engine.projects().new_document_from_template(path);
        let _ = std::fs::remove_file(path);
        if let Err(error) = opened {
            eprintln!("resized copy {}: {error}", path.display());
            return;
        }
        let command = self
            .engine
            .edit()
            .document()
            .and_then(|document| crate::design_resize::command(&document, resize));
        if let Some(command) = command
            && let Err(error) = self.engine.edit().execute(Box::new(command))
        {
            eprintln!("resize copy: {error}");
        }
        self.screen = Screen::Editor(self.new_editor());
    }

    /// Inicio with the recent projects as they are now, and the thumbnails
    /// of the ones it shows (spec 033).
    fn home(&self) -> Screen {
        let (list, thumbs) = self.recents();
        Screen::Home(Home::new(list, thumbs, Tab::Home, None))
    }

    /// The recent projects and the thumbnails of the ones Inicio shows.
    fn recents(
        &self,
    ) -> (
        Vec<recent::RecentProject>,
        std::collections::BTreeMap<PathBuf, recent::RecentThumbnail>,
    ) {
        let list = self.recent.list();
        let thumbs = recent::shown(&list)
            .iter()
            .filter_map(|project| {
                let thumb = self.recent.thumbnail(&project.path)?;
                Some((project.path.clone(), thumb))
            })
            .collect();
        (list, thumbs)
    }

    /// Put the open project in «Recientes» (spec 025).
    fn remember(&self) {
        if let Some(path) = self.engine.projects().path() {
            recent::remember(self.recent.as_ref(), &path);
        }
    }

    /// Open a project of «Recientes». When it fails, Inicio reads the list
    /// again, so a file that went away leaves it.
    fn open_recent(&mut self, path: &Path) {
        self.notice = None;
        match self.engine.projects().open(path) {
            Ok(()) => {
                self.remember();
                self.screen = Screen::Editor(self.new_editor());
            }
            Err(error) => {
                eprintln!("open recent: {error}");
                self.screen = self.home();
            }
        }
    }

    /// Run `action` of the Archivo menu; a save goes to its thread and
    /// `then` follows it once it succeeded.
    fn file(&mut self, action: FileAction, then: Option<Leave>, window: Option<&eframe::Frame>) {
        self.notice = None;
        if action != FileAction::Open && self.saving.is_some() {
            self.notice = Some(self.texts.t(&gafira_doc::msg!("file.busy")));
            return;
        }
        match files::plan(&self.engine, action, window) {
            files::Plan::Cancelled | files::Plan::Opened(Outcome::Cancelled) => {}
            files::Plan::Opened(Outcome::Done) => {
                self.remember();
                self.screen = Screen::Editor(self.new_editor());
            }
            files::Plan::Opened(Outcome::Shown(key)) => self.switch_to(&key),
            files::Plan::Opened(Outcome::Failed(message, detail)) => {
                eprintln!("{action:?}: {detail}");
                self.notice = Some(self.texts.t(&message));
            }
            files::Plan::Save(request) => self.start_save(
                request,
                AfterSave {
                    remember: recent::records(action),
                    then,
                    failed: gafira_doc::msg!("file.save_failed"),
                },
            ),
        }
    }

    /// «Guardar versión» with `name`; a project never saved asks for its
    /// file first, because a version lives inside the file (spec 031).
    fn save_version(&mut self, name: String, window: Option<&eframe::Frame>) {
        self.notice = None;
        if self.saving.is_some() {
            self.notice = Some(self.texts.t(&gafira_doc::msg!("file.busy")));
            return;
        }
        let at = if self.engine.projects().path().is_some() {
            None
        } else {
            let Some(path) = files::pick_new(&self.engine, window) else {
                return;
            };
            Some(path)
        };
        self.start_save(
            SaveRequest::Version { name, at },
            AfterSave {
                remember: true,
                then: None,
                failed: gafira_doc::msg!("versions.save_failed"),
            },
        );
    }

    /// Check `request` with the engine and run it on its thread.
    fn start_save(&mut self, request: SaveRequest, after: AfterSave) {
        match self.engine.projects().prepare_save(request) {
            Ok(job) => {
                let waker = self.waker.clone();
                let saving = saving::spawn(job, Arc::new(move || waker.request_repaint()));
                self.saving = Some((saving, after));
            }
            Err(error) => {
                eprintln!("save: {error}");
                self.notice = Some(self.texts.t(&after.failed));
            }
        }
    }

    /// The save on its thread (spec 036): its card while it runs; when it
    /// ends the engine accounts for it, and what waited for it follows.
    fn pump_save(&mut self, ctx: &egui::Context) {
        let Some((running, _)) = self.saving.as_mut() else {
            return;
        };
        let Some(ended) = running.poll() else {
            saving::card(ctx, &self.theme, &self.texts);
            return;
        };
        if let Some((_, after)) = self.saving.take() {
            self.save_ended(ended, after);
        }
        ctx.request_repaint();
    }

    /// Account for a save that ended, then do what waited for it.
    fn save_ended(&mut self, ended: Ended, after: AfterSave) {
        let result = match ended {
            Ended::Ran(outcome) => self
                .engine
                .projects()
                .save_finished(outcome)
                .map_err(|error| error.to_string()),
            Ended::Lost => Err("the save thread stopped without an answer".to_owned()),
        };
        match result {
            Ok(()) => {
                if after.remember {
                    self.remember();
                }
                if let Some(to) = after.then {
                    self.proceed(to);
                }
            }
            Err(detail) => {
                eprintln!("save: {detail}");
                self.notice = Some(self.texts.t(&after.failed));
            }
        }
    }

    /// The instants the images that move show in the design in view.
    fn motion_instants(&mut self) -> Option<std::collections::BTreeMap<gafira_doc::NodeId, u64>> {
        match &self.screen {
            Screen::Editor(editor) => editor.motion_instants(&mut self.engine),
            _ => None,
        }
    }

    /// Opens «Exportar» for `page`, cut by its guides when `split`.
    fn open_export(&mut self, page: Option<gafira_doc::PageId>, split: bool) {
        self.notice = None;
        let mut dialog = export::Dialog::new(export::formats(&self.engine), page)
            .with_presets(self.export_presets.as_ref())
            .at_instants(self.motion_instants());
        dialog.split.on = split;
        self.export = Some(dialog);
    }

    /// The export dialog, then the save dialog and the export (spec 030).
    fn export(&mut self, ctx: &egui::Context, window: &eframe::Frame) {
        let Some(dialog) = self.export.as_mut() else {
            return;
        };
        match export::show(ctx, &self.theme, &self.texts, &mut self.engine, dialog) {
            export::Answer::Open => {}
            export::Answer::Cancel => self.export = None,
            export::Answer::ChooseFolder => dialog.choose_folder(&mut self.engine, window),
            export::Answer::Export => {
                // The pieces go to a folder, chosen once, and never over
                // other files unasked (spec 156): the dialog stays.
                if !dialog.folder_ready(&mut self.engine, window) {
                    return;
                }
                let Some(dialog) = self.export.take() else {
                    return;
                };
                // Keep or forget this format's settings (spec 074).
                if let Some((format, kept)) = dialog.preset() {
                    self.export_presets.save(&format, kept);
                }
                if self.exporting.is_some() {
                    self.notice = Some(self.texts.t(&gafira_doc::msg!("export.busy")));
                    return;
                }
                match export::start(&mut self.engine, &dialog, ctx, window) {
                    export::Start::Cancelled => {}
                    export::Start::Running(running) => {
                        self.notice = None;
                        self.exported = None;
                        self.exporting = Some(running);
                    }
                    export::Start::Failed(message, detail) => {
                        eprintln!("export: {detail}");
                        self.notice = Some(self.texts.t(&message));
                    }
                }
            }
        }
    }

    /// «Póster en varias hojas» (spec 145): the dialog, then the save
    /// dialog and the PDF on its thread, as an export.
    fn poster_dialog(&mut self, ctx: &egui::Context, window: &eframe::Frame) {
        let Some(dialog) = self.poster.as_mut() else {
            return;
        };
        match crate::poster::show(ctx, &self.theme, &self.texts, &mut self.engine, dialog) {
            crate::poster::Answer::Open => {}
            crate::poster::Answer::Cancel => self.poster = None,
            crate::poster::Answer::Export => {
                let Some(dialog) = self.poster.take() else {
                    return;
                };
                if self.exporting.is_some() || self.printing.is_some() {
                    self.notice = Some(self.texts.t(&gafira_doc::msg!("export.busy")));
                    return;
                }
                let Some(document) = self.engine.edit().document() else {
                    return;
                };
                let Some((doc, request)) = dialog.request(&document) else {
                    return;
                };
                let start = self.engine.projects().path();
                let mut picker = rfd::FileDialog::new()
                    .set_parent(window)
                    .add_filter("PDF", &["pdf"]);
                if let Some(folder) = start.as_deref().and_then(std::path::Path::parent) {
                    picker = picker.set_directory(folder);
                }
                let name = start
                    .as_deref()
                    .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
                    .unwrap_or_else(|| "Gafira".to_owned());
                let Some(path) = picker
                    .set_file_name(format!("{name}-poster.pdf"))
                    .save_file()
                else {
                    return;
                };
                let path = if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
                {
                    path
                } else {
                    path.with_extension("pdf")
                };
                match self.engine.export().prepare_document(doc, request, path) {
                    Ok(job) => {
                        let waker = ctx.clone();
                        self.notice = None;
                        self.exported = None;
                        self.exporting = Some(export::spawn(
                            job,
                            Arc::new(move || waker.request_repaint()),
                        ));
                    }
                    Err(error) => {
                        eprintln!("poster: {error}");
                        self.notice = Some(self.texts.t(&gafira_doc::msg!("export.failed")));
                    }
                }
            }
        }
    }

    /// «Imprimir» (spec 124): the dialog; «Imprimir» makes the PDF of the
    /// pages on its thread, as an export does, and the system prints it.
    fn print_dialog(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.print.as_mut() else {
            return;
        };
        match crate::print::show(ctx, &self.theme, &self.texts, &mut self.engine, dialog) {
            crate::print::Answer::Open => {}
            crate::print::Answer::Cancel => self.print = None,
            crate::print::Answer::Refresh => {
                if let Some(printing) = &self.printers {
                    dialog.refresh(printing.as_ref());
                }
            }
            crate::print::Answer::Configure => {
                if let Some(Err(error)) = self.printers.as_ref().map(|p| p.open_settings()) {
                    eprintln!("printer settings: {error}");
                    self.notice = Some(self.texts.t(&gafira_doc::msg!("print.settings_failed")));
                }
            }
            crate::print::Answer::Print => {
                let Some(dialog) = self.print.take() else {
                    return;
                };
                if self.printing.is_some() || self.exporting.is_some() {
                    self.notice = Some(self.texts.t(&gafira_doc::msg!("export.busy")));
                    return;
                }
                let title = self
                    .engine
                    .projects()
                    .path()
                    .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
                    .unwrap_or_else(|| "Gafira".to_owned());
                let Some(options) = dialog.options(title) else {
                    return;
                };
                let path = std::env::temp_dir().join(format!(
                    "gafira-print-{}-{}.pdf",
                    std::process::id(),
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_millis())
                ));
                match export::prepare(&mut self.engine, dialog.export(), path) {
                    Ok(job) => {
                        let waker = ctx.clone();
                        let running = export::spawn(job, Arc::new(move || waker.request_repaint()));
                        self.printing = Some(Printing::Making { running, options });
                    }
                    Err(error) => {
                        eprintln!("print: {error}");
                        self.notice = Some(self.texts.t(&gafira_doc::msg!(
                            "print.failed",
                            reason = Text(error.to_string())
                        )));
                    }
                }
            }
        }
    }

    /// The print on its way: the progress of its PDF, then the answer of
    /// the system (S124-06).
    fn pump_print(&mut self, ctx: &egui::Context) {
        match self.printing.as_mut() {
            None => {}
            Some(Printing::Making { running, options }) => {
                let Some(outcome) = running.poll() else {
                    if export::progress(ctx, &self.theme, &self.texts, running.fraction()) {
                        running.cancel();
                    }
                    return;
                };
                let path = running.path().to_path_buf();
                let options = options.clone();
                self.printing = None;
                match outcome {
                    Outcome::Done => {
                        let (tx, rx) = std::sync::mpsc::channel();
                        let printer = options.printer.clone();
                        let waker = ctx.clone();
                        let Some(printing) = self.printers.clone() else {
                            return;
                        };
                        std::thread::spawn(move || {
                            let answer = printing.print_pdf(&path, &options);
                            // CUPS has its own copy once `lp` returned.
                            if !cfg!(target_os = "windows") {
                                let _ = std::fs::remove_file(&path);
                            }
                            let _ = tx.send(answer);
                            waker.request_repaint();
                        });
                        self.printing = Some(Printing::Sending {
                            printer,
                            answer: rx,
                        });
                    }
                    Outcome::Cancelled | Outcome::Shown(_) => {
                        let _ = std::fs::remove_file(&path);
                    }
                    Outcome::Failed(message, detail) => {
                        eprintln!("print: {detail}");
                        let _ = std::fs::remove_file(&path);
                        self.notice = Some(self.texts.t(&message));
                    }
                }
                ctx.request_repaint();
            }
            Some(Printing::Sending { printer, answer }) => {
                let Ok(result) = answer.try_recv() else {
                    return;
                };
                self.notice = Some(match result {
                    Ok(said) => {
                        eprintln!("print: {said}");
                        crate::print::sent(&self.texts, printer)
                    }
                    Err(error) => {
                        eprintln!("print: {error}");
                        self.texts.t(&gafira_doc::msg!(
                            "print.failed",
                            reason = Text(error.to_string())
                        ))
                    }
                });
                self.printing = None;
            }
        }
    }

    /// The export on its thread (spec 035): its card while it runs, and the
    /// notice when it ends; one that ended well leaves its card with
    /// «Mostrar en carpeta» (spec 039).
    fn pump_export(&mut self, ctx: &egui::Context) {
        let Some(running) = self.exporting.as_mut() else {
            self.pump_exported(ctx);
            return;
        };
        if let Some(outcome) = running.poll() {
            let path = running.path().to_path_buf();
            self.exporting = None;
            self.notice = match outcome {
                Outcome::Cancelled => Some(self.texts.t(&gafira_doc::msg!("export.cancelled"))),
                Outcome::Done => {
                    self.exported = Some(path);
                    None
                }
                Outcome::Failed(message, detail) => {
                    eprintln!("export: {detail}");
                    Some(self.texts.t(&message))
                }
                // Only «Abrir» shows a tab already open.
                Outcome::Shown(_) => None,
            };
            ctx.request_repaint();
            return;
        }
        if export::progress(ctx, &self.theme, &self.texts, running.fraction()) {
            running.cancel();
        }
    }

    /// The card of the export that ended well, until it is closed.
    fn pump_exported(&mut self, ctx: &egui::Context) {
        let Some(path) = self.exported.as_ref() else {
            return;
        };
        match export::finished(ctx, &self.theme, &self.texts) {
            export::Finished::Open => {}
            export::Finished::Close => self.exported = None,
            export::Finished::ShowInFolder => {
                if let Err(error) = (self.show_in_folder)(path) {
                    eprintln!("show in folder {}: {error}", path.display());
                    self.notice = Some(self.texts.t(&gafira_doc::msg!("export.folder_failed")));
                }
                self.exported = None;
            }
        }
    }

    /// «Exportar en lote»: the dialog, then where the files go and the run
    /// on its thread (spec 104).
    fn bulk_export(&mut self, ctx: &egui::Context, window: &eframe::Frame) {
        use crate::bulk_export::{Answer, show, target};
        let Some(dialog) = self.bulk_dialog.as_mut() else {
            return;
        };
        match show(ctx, &self.theme, &self.texts, &mut self.engine, dialog) {
            Answer::Open => {}
            Answer::Cancel => self.bulk_dialog = None,
            Answer::Export => {
                let Some(dialog) = self.bulk_dialog.take() else {
                    return;
                };
                if self.bulk_run.is_some() {
                    self.notice = Some(self.texts.t(&gafira_doc::msg!("export.busy")));
                    return;
                }
                if let Some((format, kept)) = dialog.preset() {
                    self.export_presets.save(&format, kept);
                }
                let Some(document) = self.engine.edit().document() else {
                    return;
                };
                let Some(set) = document.data() else { return };
                // The choices stay with the document for next time (§11.1).
                let mut kept = set.clone();
                kept.profile = dialog.profile();
                kept.template_pages.clone_from(&dialog.pages);
                if kept != *set {
                    let command = gafira_edit::SetData::new(Some(std::sync::Arc::new(kept)));
                    if let Err(error) = self.engine.edit().execute(Box::new(command)) {
                        eprintln!("bulk profile: {error}");
                    }
                }
                let Some(document) = self.engine.edit().document() else {
                    return;
                };
                let Some(set) = document.data() else { return };
                let Some((to, gaf)) = target(Some(window), &dialog, set) else {
                    return;
                };
                let rows = dialog.rows(set);
                let job = crate::bulk_run::job(
                    &self.engine,
                    &document,
                    (rows, to, gaf),
                    dialog.written(),
                );
                match job {
                    Ok(job) => {
                        let ctx = ctx.clone();
                        let wake = std::sync::Arc::new(move || ctx.request_repaint());
                        self.bulk_done = None;
                        self.bulk_run = Some(crate::bulk_run::Run::start(job, wake));
                    }
                    Err(error) => {
                        eprintln!("bulk export: {error}");
                        self.notice = Some(self.texts.t(&gafira_doc::msg!("export.failed")));
                    }
                }
            }
        }
    }

    /// The card of «Exportar en lote» while it runs and once it ended, until
    /// it is closed (spec 104 §10.3).
    fn pump_bulk(&mut self, ctx: &egui::Context) {
        let above = self.exporting.is_some() || self.exported.is_some();
        let pair = (&self.theme, &self.texts);
        if let Some(run) = self.bulk_run.as_mut() {
            if run.poll() {
                let mut status = run.status();
                status.took = Some(status.started.elapsed());
                self.bulk_run = None;
                self.bulk_done = Some((status, false));
            } else {
                let status = run.status();
                if crate::bulk_export::running(ctx, pair, &status, (run.is_cancelling(), above)) {
                    run.cancel();
                }
                // The time and the counts move on.
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
                return;
            }
        }
        let Some((status, details)) = self.bulk_done.as_mut() else {
            return;
        };
        match crate::bulk_export::finished(ctx, pair, status, (details, above)) {
            crate::bulk_export::Finished::Open => {}
            crate::bulk_export::Finished::Close => self.bulk_done = None,
            crate::bulk_export::Finished::ShowInFolder => {
                if let Some(path) = status.first.clone()
                    && let Err(error) = (self.show_in_folder)(&path)
                {
                    eprintln!("show in folder {}: {error}", path.display());
                    self.notice = Some(self.texts.t(&gafira_doc::msg!("export.folder_failed")));
                }
                self.bulk_done = None;
            }
        }
    }

    /// The dialogs over the screen; `true` when one is open.
    fn dialogs(&mut self, ctx: &egui::Context, window: &eframe::Frame) -> bool {
        if self.bulk_dialog.is_some() {
            self.bulk_export(ctx, window);
            return true;
        }
        if self.export.is_some() {
            self.export(ctx, window);
            return true;
        }
        if self.poster.is_some() {
            self.poster_dialog(ctx, window);
            return true;
        }
        if self.print.is_some() {
            self.print_dialog(ctx);
            return true;
        }
        if let Some(to) = self.leaving.clone() {
            match dialogs::leave(ctx, &self.theme, &self.texts) {
                LeaveChoice::None => {}
                LeaveChoice::Cancel => {
                    // Cancelling one question stops «Cerrar todo» too.
                    self.leaving = None;
                    self.closing.clear();
                }
                LeaveChoice::Discard => {
                    self.leaving = None;
                    self.proceed(to);
                }
                LeaveChoice::Save => {
                    self.leaving = None;
                    // The way on follows the save, once it succeeded.
                    self.file(FileAction::Save, Some(to), Some(window));
                }
            }
            return true;
        }
        if self.recovery.is_empty() {
            return false;
        }
        let failure = self.recovery_failure.clone();
        match dialogs::recovery(
            ctx,
            &self.theme,
            &self.texts,
            &self.recovery,
            self.confirm_discard,
            failure.as_deref(),
        ) {
            RecoveryChoice::None => {}
            RecoveryChoice::CancelDiscard => self.confirm_discard = None,
            RecoveryChoice::AskDiscard(index) => self.confirm_discard = Some(index),
            RecoveryChoice::Discard(index) => {
                let entry = self.recovery.remove(index);
                self.engine.projects().discard_recovery(entry.project_id);
                self.confirm_discard = None;
            }
            RecoveryChoice::Recover(index) => {
                let id = self.recovery[index].project_id;
                match self.engine.projects().recover(id) {
                    Ok(()) => {
                        self.remember();
                        self.recovery.clear();
                        self.screen = Screen::Editor(self.new_editor());
                    }
                    Err(error) => {
                        eprintln!("recover: {error}");
                        self.recovery_failure =
                            Some(self.texts.t(&gafira_doc::msg!("recovery.failed")));
                    }
                }
            }
            RecoveryChoice::OpenSaved(index) => {
                let entry = self.recovery[index].clone();
                if let Some(origin) = &entry.origin {
                    match self.engine.projects().open(origin) {
                        Ok(()) => {
                            self.remember();
                            self.engine.projects().discard_recovery(entry.project_id);
                            self.recovery.clear();
                            self.screen = Screen::Editor(self.new_editor());
                        }
                        Err(error) => {
                            eprintln!("open: {error}");
                            self.recovery_failure =
                                Some(self.texts.t(&gafira_doc::msg!("file.open_failed")));
                        }
                    }
                }
            }
        }
        true
    }
}

impl Shell {
    /// Ajustes over the whole window; a change applies at once and persists
    /// through `SettingsService` (03 §7.8, §16.1).
    /// «Instalar paquete»: a `.gafpack` chosen, shown before it is
    /// installed (spec 097).
    fn pick_pack(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let chosen = crate::files::picker(Some(frame))
            .add_filter("Gafira", &[crate::PACK_EXTENSION])
            .pick_file();
        if let Some(path) = chosen {
            self.pack_dialog = Some(crate::pack_dialog::PackDialog::open(&self.packs, path, ctx));
        }
    }

    /// The packages changed: the panels and the templates read them again.
    fn packs_changed(&mut self, ctx: &egui::Context) {
        if let Screen::Editor(editor) = &mut self.screen {
            editor.packs_changed();
        }
        *self.catalogue.borrow_mut() = Catalogue::new(self.template_store.clone(), ctx);
    }

    /// The package window over whatever is on display (spec 097).
    fn show_pack(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.pack_dialog.as_mut() else {
            return;
        };
        match dialog.show(ctx, &self.theme, &self.texts, &self.packs) {
            crate::pack_dialog::PackAsk::Stay => {}
            crate::pack_dialog::PackAsk::Close => self.pack_dialog = None,
            crate::pack_dialog::PackAsk::Installed => {
                self.pack_dialog = None;
                self.packs_changed(ctx);
            }
        }
    }

    /// The update card (spec 131); «Reiniciar ahora» closes the window and
    /// the new version starts once it has closed.
    fn show_update(&mut self, ctx: &egui::Context, blocked: bool) {
        let unsaved = self
            .engine
            .projects()
            .sessions()
            .iter()
            .filter(|s| s.modified)
            .count();
        let ask = self
            .updates
            .card(ctx, &self.theme, &self.texts, (blocked, unsaved));
        if ask == Some(crate::updates::UpdateAsk::Restart) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn show_about(&mut self, ctx: &egui::Context) {
        if self.about {
            let closed = crate::about::show(
                ctx,
                &self.theme,
                &self.texts,
                self.version,
                &mut self.updates,
            );
            // The card of a new version takes its place.
            self.about = !closed && !self.updates.card_open();
        }
    }

    fn show_settings(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let Some(view) = self.settings.as_mut() else {
            return;
        };
        let current = self.engine.settings().get();
        let system = self.engine.settings().preview(LanguagePreference::System);
        let packs = self.packs.installed();
        let change = settings::show(
            ctx,
            &self.theme,
            &self.texts,
            view,
            &current,
            &system,
            (self.version, &packs, &mut self.updates),
        );
        match change {
            Change::InstallPack => self.pick_pack(ctx, frame),
            Change::Uninstall(id) => {
                if let Err(problem) = self.packs.uninstall(&id) {
                    eprintln!("uninstall {id}: {}", problem.key);
                }
                self.packs_changed(ctx);
            }
            Change::None => {}
            Change::Back => {
                self.settings = None;
                ctx.request_repaint();
            }
            Change::Language(language) => self.set_language(language),
            Change::Appearance(appearance) => {
                let system_dark = ctx.system_theme().map(|t| t == egui::Theme::Dark);
                self.theme.dark = settings::is_dark(appearance, system_dark);
                self.theme.apply(ctx);
                if let Err(error) = self
                    .engine
                    .settings()
                    .set(current.with_appearance(appearance))
                {
                    eprintln!("settings: {error}");
                }
            }
        }
    }
}

impl Shell {
    /// The files later launches handed over (spec 141): queued, and the
    /// window comes to the front.
    fn take_open_requests(&mut self, ctx: &egui::Context) {
        let Some(receiver) = &self.open_requests else {
            return;
        };
        let mut asked = false;
        while let Ok(paths) = receiver.try_recv() {
            asked = true;
            self.opened.extend(paths);
        }
        if asked {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                egui::UserAttentionType::Informational,
            ));
            ctx.request_repaint();
        }
    }

    /// Where a file opened from the system goes: a kit to Marca, a package
    /// shown over the screen (`Go::Stay`), a project in a tab of its own,
    /// or the tab it already has.
    fn route_opened(&mut self, path: PathBuf, ctx: &egui::Context) -> Go {
        match opened_kind(&path) {
            Opened::Kit => Go::ImportKit(path),
            Opened::Pack => {
                self.pack_dialog =
                    Some(crate::pack_dialog::PackDialog::open(&self.packs, path, ctx));
                Go::Stay
            }
            Opened::Project => Go::OpenRecent(path),
        }
    }
}

impl eframe::App for Shell {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // A closing window stops its export: no temporary is left behind.
        if let Some(run) = self.bulk_run.take() {
            run.stop();
        }
        if let Some(running) = self.exporting.take() {
            running.stop();
        }
        // A save is never cut short: wait for it, and let the engine account
        // for it (its lock and its recovery slots).
        if let Some((running, after)) = self.saving.take() {
            let ended = running.wait();
            self.save_ended(
                ended,
                AfterSave {
                    then: None,
                    ..after
                },
            );
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        crate::shortcuts::filter(ctx, raw);
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // The window reads the document from snapshots each frame; the events
        // only wake it (02 §5.2), so the queue is drained and dropped.
        while self.engine.events().try_recv().is_ok() {}
        self.take_open_requests(ctx);
        self.pump_autosave(ctx);
        // «Tomar un color» (spec 098), on every screen with a colour picker.
        crate::eyedropper::frame(
            ctx,
            self.texts.t(&gafira_doc::msg!("eyedropper.name")),
            (self.theme.c("text"), self.theme.c("selection.bg")),
        );
        self.updates.pump(ctx);
        if self.settings.is_some() {
            self.show_settings(ctx, frame);
            self.show_pack(ctx);
            let blocked = self.pack_dialog.is_some();
            self.show_update(ctx, blocked);
            return;
        }
        // The tabs of the open projects, over every screen but the splash
        // (spec 111), and their shortcuts.
        self.sync_tabs();
        let mut tab_ask = None;
        // The top bar of each screen draws them under itself (owner request).
        let views = if matches!(self.screen, Screen::Splash) {
            Vec::new()
        } else {
            self.tab_views()
        };
        let t = |key: &'static str| {
            self.texts.t(&gafira_doc::msg::Message {
                key: gafira_doc::msg::MessageKey(key),
                args: Vec::new(),
            })
        };
        let words = crate::tabs::Words {
            new: t("tabs.new"),
            close: t("tabs.close"),
            close_all: t("tabs.close_all"),
            close_others: t("tabs.close_others"),
            new_document: t("tabs.new_document"),
            open: t("tabs.open"),
            reveal: t("tabs.reveal"),
        };
        crate::tabs::offer(ctx, views, words);
        if !self.tabs.is_empty() && !matches!(self.screen, Screen::Splash) {
            let (next, back, close) = ctx.input_mut(|i| {
                (
                    i.consume_shortcut(&crate::shortcuts::TAB_NEXT),
                    i.consume_shortcut(&crate::shortcuts::TAB_BACK),
                    i.consume_shortcut(&crate::shortcuts::TAB_CLOSE),
                )
            });
            let active = self.engine.projects().active_key();
            if let Some(active) = &active {
                if next || back {
                    if let Some(key) = crate::tabs::next(&self.tabs, active, next) {
                        tab_ask = Some(crate::tabs::TabAsk::Show(key));
                    }
                } else if close && matches!(self.screen, Screen::Editor(_)) {
                    tab_ask = Some(crate::tabs::TabAsk::Close(active.clone()));
                }
            }
        }
        let go = match &mut self.screen {
            Screen::Splash => {
                self.elapsed += ctx.input(|i| i.unstable_dt);
                let progress = splash::progress(self.elapsed);
                splash::show(ctx, &self.theme, &self.texts, self.version, progress);
                if progress >= 1.0 {
                    grow_into_main_window(ctx);
                    match self.open_at_start.take() {
                        Some(path) => match self.route_opened(path, ctx) {
                            // A package over Inicio (spec 097).
                            Go::Stay => Go::Home,
                            go => go,
                        },
                        None => Go::Home,
                    }
                } else {
                    ctx.request_repaint_after(Duration::from_millis(16));
                    Go::Stay
                }
            }
            Screen::Home(home) => home.show(
                ctx,
                &self.theme,
                &self.texts,
                unix_now(),
                &mut self.thumbs,
                &mut self.catalogue.borrow_mut(),
            ),
            Screen::Create(create) => {
                create.show(ctx, &self.theme, &self.texts, unix_now(), &mut self.thumbs)
            }
            Screen::Brand(screen) => screen.show(
                ctx,
                &self.theme,
                &self.texts,
                self.brand.as_ref(),
                Some(frame),
            ),
            Screen::Editor(editor) => editor.show(
                ctx,
                &mut self.engine,
                &self.theme,
                &self.texts,
                &mut self.clipboard,
                (self.notice.as_deref(), Some(frame)),
            ),
        };
        // What the strip under the top bar was asked, unless a shortcut asked
        // first.
        if tab_ask.is_none() {
            tab_ask = crate::tabs::take_ask(ctx);
        }
        // A package uninstalled from a panel of the editor (spec 098).
        if let Screen::Editor(editor) = &mut self.screen
            && std::mem::take(&mut editor.packs_touched)
        {
            self.packs_changed(ctx);
        }
        // A package dropped on the window, on any screen (spec 097).
        let dropped = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .find(|p| is_pack(p))
        });
        if let Some(path) = dropped
            && !matches!(self.screen, Screen::Splash)
        {
            self.pack_dialog = Some(crate::pack_dialog::PackDialog::open(&self.packs, path, ctx));
        }
        self.show_pack(ctx);
        self.show_about(ctx);
        let blocked = self.dialogs(ctx, frame);
        // The check at start, once the splash is gone; its card waits for
        // the other dialogs and for the recovery of unsaved work.
        if !matches!(self.screen, Screen::Splash) {
            self.updates.start(ctx);
            let waiting = blocked
                || self.pack_dialog.is_some()
                || self.leaving.is_some()
                || !self.recovery.is_empty();
            self.show_update(ctx, waiting);
        }
        self.pump_export(ctx);
        self.pump_print(ctx);
        self.pump_bulk(ctx);
        self.pump_save(ctx);
        let go = if blocked { Go::Stay } else { go };
        // A file another launch handed over (spec 141), once nothing else
        // is in the way: one per frame, each in its own tab.
        let free = !blocked
            && !matches!(self.screen, Screen::Splash)
            && self.pack_dialog.is_none()
            && self.leaving.is_none()
            && self.recovery.is_empty();
        let go = match go {
            Go::Stay if free => match self.opened.pop_front() {
                Some(path) => self.route_opened(path, ctx),
                None => Go::Stay,
            },
            go => go,
        };
        if !self.opened.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if !matches!(go, Go::Stay) {
            // The new screen draws on the next frame; without this request
            // it would wait for the next input event.
            ctx.request_repaint();
        }
        if !blocked && let Some(ask) = tab_ask {
            match ask {
                crate::tabs::TabAsk::Show(key) => self.switch_to(&key),
                crate::tabs::TabAsk::Close(key) => self.close_tab(&key),
                crate::tabs::TabAsk::Move(key, to) => crate::tabs::moved(&mut self.tabs, &key, to),
                crate::tabs::TabAsk::CloseAll => self.closing = self.tabs.clone(),
                crate::tabs::TabAsk::CloseOthers(key) => {
                    self.closing = self.tabs.iter().filter(|k| **k != key).cloned().collect();
                }
                crate::tabs::TabAsk::Open => {
                    let before = self.park_current();
                    self.file(FileAction::Open, None, Some(frame));
                    self.back_to(before);
                }
                crate::tabs::TabAsk::Reveal(key) => {
                    let path = self
                        .engine
                        .projects()
                        .sessions()
                        .into_iter()
                        .find(|s| s.key == key)
                        .and_then(|s| s.path);
                    if let Some(path) = path
                        && let Err(error) = (self.show_in_folder)(&path)
                    {
                        eprintln!("show in folder {}: {error}", path.display());
                    }
                }
                crate::tabs::TabAsk::New => {
                    self.park_current();
                    self.screen = self.home();
                }
            }
            ctx.request_repaint();
        }
        // «Cerrar todo» / «Cerrar otros»: the next tab, once no question is
        // open.
        if self.leaving.is_none() && !self.closing.is_empty() {
            let key = self.closing.remove(0);
            if self.tabs.contains(&key) {
                self.close_tab(&key);
            }
            ctx.request_repaint();
        }
        match go {
            Go::Stay => {}
            Go::Home => {
                // The projects stay open in their tabs (spec 111).
                self.park_current();
                self.screen = self.home();
                // Once, as Inicio first appears (03 §6.1).
                if !self.scanned {
                    self.scanned = true;
                    match self.engine.projects().recoverable() {
                        Ok(entries) => self.recovery = entries,
                        Err(error) => eprintln!("recovery scan: {error}"),
                    }
                }
            }
            Go::File(FileAction::Open) => {
                // A new tab; the one on display comes back if nothing opens.
                let before = self.park_current();
                self.file(FileAction::Open, None, Some(frame));
                self.back_to(before);
            }
            Go::File(action) => self.file(action, None, Some(frame)),
            Go::SaveVersion(name) => self.save_version(name, Some(frame)),
            Go::OpenRecent(path) => match self.engine.projects().key_of(&path) {
                Some(key) => self.switch_to(&key),
                None => {
                    let before = self.park_current();
                    self.open_recent(&path);
                    self.back_to(before);
                }
            },
            Go::Settings => self.settings = Some(SettingsView::default()),
            Go::About => self.about = true,
            Go::Language(locale) => {
                self.set_language(locale.into());
                ctx.request_repaint();
            }
            Go::Dark(dark) => {
                self.theme.dark = dark;
                self.theme.apply(ctx);
                let appearance = if dark {
                    Appearance::Dark
                } else {
                    Appearance::Light
                };
                let settings = self.engine.settings().get().with_appearance(appearance);
                if let Err(error) = self.engine.settings().set(settings) {
                    eprintln!("settings: {error}");
                }
            }
            Go::BulkExport => {
                self.notice = None;
                let document = self.engine.edit().document();
                if let Some(set) = document.as_deref().and_then(gafira_doc::Document::data) {
                    self.bulk_dialog = Some(crate::bulk_export::Dialog::new(
                        export::formats(&self.engine),
                        self.export_presets.as_ref(),
                        set,
                    ));
                }
            }
            Go::Poster(page, nodes) => {
                self.notice = None;
                if let Some(document) = self.engine.edit().document() {
                    self.poster = crate::poster::Dialog::new(&document, page, &nodes);
                }
            }
            Go::Print(page) => {
                self.notice = None;
                if let Some(printing) = self.printers.clone() {
                    let instants = self.motion_instants();
                    let dialog = crate::print::Dialog::new(&self.engine, printing.as_ref(), page);
                    self.print = Some(dialog.at_instants(instants));
                }
            }
            Go::Export(page) => self.open_export(page, false),
            Go::ExportPieces(page) => self.open_export(page, true),
            Go::Create(page) => {
                let before = self.park_current();
                match self.engine.projects().new_document_from(*page) {
                    Ok(()) => self.screen = Screen::Editor(self.new_editor()),
                    Err(error) => eprintln!("new document: {error}"),
                }
                self.back_to(before);
            }
            Go::CreateIn(category) => {
                let (list, thumbs) = self.recents();
                self.screen = Screen::Create(Create::new(list, thumbs, category));
            }
            Go::Templates(kind) => {
                let (list, thumbs) = self.recents();
                self.screen = Screen::Home(Home::new(list, thumbs, Tab::Templates, kind));
            }
            Go::ImportKit(path) => {
                self.screen = Screen::Brand(Box::new(crate::brand_screen::BrandScreen::importing(
                    self.brand.as_ref(),
                    path,
                )));
            }
            Go::InstallPack => self.pick_pack(ctx, frame),
            Go::Brand(kit) => {
                self.screen = Screen::Brand(Box::new(crate::brand_screen::BrandScreen::new(
                    self.brand.as_ref(),
                    kit,
                )));
            }
            Go::CopyResized(path, resize) => {
                // The copy opens in a tab of its own (spec 111).
                let before = self.park_current();
                self.open_resized_copy(&path, resize);
                self.back_to(before);
            }
            Go::FromTemplate(path) => {
                self.notice = None;
                let before = self.park_current();
                let opened = self.engine.projects().new_document_from_template(&path);
                self.back_to(before.filter(|_| opened.is_err()));
                match opened {
                    Ok(()) => self.screen = Screen::Editor(self.new_editor()),
                    Err(error) => {
                        eprintln!("template {}: {error}", path.display());
                        self.notice = Some(self.texts.t(&gafira_doc::msg!("templates.failed")));
                    }
                }
            }
        }
    }
}

/// A new document whose first page has the size of `format` (03 §6.2,
/// «Elegir»); the page is part of the document, so undo keeps it (spec 016).
#[cfg(test)]
pub(crate) fn start(engine: &mut Gafira, format: StartFormat) -> Result<(), EngineError> {
    engine.projects().new_document_with(format.page_size())
}

/// Seconds since the Unix epoch, for the relative times of Inicio.
fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_secs()).ok())
        .unwrap_or(0)
}

/// What a file opened from the system is (specs 078, 094, 097, 141).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Opened {
    /// A `.gafkit`: imported into Marca.
    Kit,
    /// A `.gafpack`: shown before it is installed.
    Pack,
    /// Anything else: a project, opened in a tab.
    Project,
}

fn opened_kind(path: &Path) -> Opened {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(crate::brand::KIT_EXTENSION))
    {
        Opened::Kit
    } else if is_pack(path) {
        Opened::Pack
    } else {
        Opened::Project
    }
}

/// Whether `path` is a `.gafpack` (spec 097).
fn is_pack(path: &std::path::Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(crate::PACK_EXTENSION))
}

#[cfg(test)]
mod opened_tests {
    use super::{Opened, opened_kind};
    use std::path::Path;

    // S141-04: a file handed over by another launch goes where a double
    // click at start sends it: a kit to Marca, a package to its dialog,
    // anything else to a tab.
    #[test]
    fn s141_04_handed_over_files_by_kind() {
        assert_eq!(opened_kind(Path::new("/x/marca.GAFKIT")), Opened::Kit);
        assert_eq!(opened_kind(Path::new("/x/iconos.gafpack")), Opened::Pack);
        assert_eq!(opened_kind(Path::new("/x/cartel.gaf")), Opened::Project);
    }
}
