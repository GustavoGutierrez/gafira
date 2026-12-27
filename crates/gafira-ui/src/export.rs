//! «Exportar» (03 §7.5, specs 030, 035 and 039): the dialog, the system
//! save dialog and the engine call behind them, the export on its thread
//! and the card that offers «Mostrar en carpeta» when it ends.
//!
//! The dialog lists the formats of the registry and builds their options
//! from `Exporter::options_schema`: the scale in steps of 1× to 4× within
//! the range of the schema, a check box per boolean option and a slider per
//! whole number (the JPEG quality). The pages are all of them, the current
//! one or a range such as `1-3, 5`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::JoinHandle;

use egui::{Color32, RichText};
use gafira_doc::contract::{
    CancelToken, ParamDef, ParamKind, ParamSchema, ParamValue, ParamValues, Progress,
};
use gafira_doc::msg::{Message, MsgArg, ToMessage};
use gafira_doc::{Document, NodeId, Page, PageId};
use gafira_engine::{EngineError, Gafira, PreparedExport};
use gafira_ports::export::{ExportError, ExportPiece, ExportRequest, ExportScope, Exporter};
use gafira_ports::store::ContentStore;

use crate::export_desk::{self, Desk, Plan, Weight, shown};
use crate::export_split::{self, Problem, Split};
use crate::files::{Outcome, project_name};
use crate::guide_panel::Sheet;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// The option ids the dialog draws in its own way (`gafira-io-image`,
/// `gafira-io-pdf`): the scale as a slider (spec 074), the background over
/// the preview.
const SCALE: &str = "scale";
const TRANSPARENT: &str = "transparent";

/// One format of the dialog, as its exporter describes it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Format {
    /// The format id of the exporter.
    pub(crate) id: &'static str,
    /// The extension of the file, without the dot.
    pub(crate) extension: &'static str,
    /// One file for every page (PDF), not one file per page.
    pub(crate) multipage: bool,
    /// It can write the pieces of a page (spec 156).
    pub(crate) pieces: bool,
    pub(crate) schema: ParamSchema,
}

impl Format {
    fn of(exporter: &dyn Exporter) -> Self {
        let descriptor = exporter.descriptor();
        Self {
            id: descriptor.id,
            extension: descriptor
                .extensions
                .first()
                .copied()
                .unwrap_or(descriptor.id),
            multipage: exporter.capabilities().multipage,
            pieces: exporter.capabilities().pieces,
            schema: exporter.options_schema().clone(),
        }
    }
}

/// The formats the engine can write, in the order of the registry.
pub(crate) fn formats(engine: &Gafira) -> Vec<Format> {
    engine
        .export()
        .exporters()
        // The poster has its own dialog (spec 145).
        .filter(|exporter| exporter.descriptor().id != crate::poster::FORMAT)
        .map(|exporter| Format::of(exporter.as_ref()))
        .collect()
}

/// Which pages go out (FD-57).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pages {
    All,
    Current,
    /// The text of [`Dialog::range`].
    Range,
}

/// The dialog while it is open.
/// One option value kept by «Recordar esta configuración» (spec 074): the
/// kinds an export option has, a password never among them.
#[derive(Clone, Debug, PartialEq)]
pub enum PresetValue {
    Float(f64),
    Int(i64),
    Bool(bool),
    Choice(String),
}

/// The settings kept for one format: option id and value.
pub type Preset = Vec<(String, PresetValue)>;

/// Where the export settings of each format are kept between sessions (the
/// app's `export-presets.json`, spec 074).
pub trait ExportPresets {
    /// The settings kept for `format`, if any.
    fn load(&self, format: &str) -> Option<Vec<(String, PresetValue)>>;
    /// Keep `values` for `format`, or forget them with `None`.
    fn save(&self, format: &str, values: Option<Vec<(String, PresetValue)>>);
}

/// The values of `values` worth keeping: no secret text (a password).
pub(crate) fn preset_of(values: &ParamValues, schema: &ParamSchema) -> Vec<(String, PresetValue)> {
    schema
        .params()
        .iter()
        .filter_map(|def| {
            let value = match &def.kind {
                ParamKind::Float { .. } => PresetValue::Float(values.float(def.id)?),
                ParamKind::Int { .. } => PresetValue::Int(values.int(def.id)?),
                ParamKind::Bool { .. } => PresetValue::Bool(values.bool(def.id)?),
                ParamKind::Choice { .. } => PresetValue::Choice(values.choice(def.id)?.to_owned()),
                ParamKind::Color { .. } | ParamKind::Text { .. } => return None,
            };
            Some((def.id.to_owned(), value))
        })
        .collect()
}

pub(crate) struct Dialog {
    pub(crate) formats: Vec<Format>,
    /// The index of the chosen format in `formats`.
    format: usize,
    /// The options of the chosen format, from the defaults of its schema.
    pub(crate) values: ParamValues,
    pub(crate) pages: Pages,
    /// The range as the person types it: `1-3, 5`.
    pub(crate) range: String,
    /// Whether the person chose the pages; until then they follow the
    /// format (all for a PDF, the current one for an image).
    chose_pages: bool,
    /// The page of the selected element, if any: «Página actual».
    pub(crate) page: Option<PageId>,
    /// The page chosen in the strip of the preview (spec 164).
    view: Option<PageId>,
    /// What draws and weighs, from the first time it is shown (spec 164).
    desk: Option<Desk>,
    /// «Opciones avanzadas» is open (spec 164).
    advanced: bool,
    /// «Proteger con contraseña»: shows the password field (spec 073).
    protect: bool,
    /// The settings kept for each format, read when the dialog opens.
    presets: std::collections::HashMap<String, Vec<(String, PresetValue)>>,
    /// «Recordar esta configuración para este formato» (spec 074).
    pub(crate) remember: bool,
    /// «Dividir por guías» (spec 156).
    pub(crate) split: Split,
    /// The instant of each image that moves when it was opened, and whether
    /// they go out as they start instead (spec 173).
    instants: Option<BTreeMap<NodeId, u64>>,
    from_start: bool,
}

impl Dialog {
    /// The dialog on the first format, at its defaults.
    pub(crate) fn new(formats: Vec<Format>, page: Option<PageId>) -> Self {
        let mut dialog = Self {
            formats,
            format: 0,
            values: ParamValues::new(),
            pages: Pages::Current,
            range: String::new(),
            chose_pages: false,
            page,
            view: None,
            desk: None,
            advanced: false,
            protect: false,
            presets: std::collections::HashMap::new(),
            remember: false,
            split: Split::default(),
            instants: None,
            from_start: false,
        };
        dialog.pick(0);
        dialog
    }

    /// The images that move, at these instants (spec 173).
    pub(crate) fn at_instants(mut self, instants: Option<BTreeMap<NodeId, u64>>) -> Self {
        self.instants = instants;
        self
    }

    /// `document` with what moves in it stopped where the person chose, and
    /// where its images are; as it is when nothing moves.
    pub(crate) fn posed(
        &self,
        document: Arc<Document>,
        store: &Arc<dyn ContentStore>,
    ) -> (Arc<Document>, Arc<dyn ContentStore>) {
        let pose = self.instants.as_ref().and_then(|instants| {
            crate::motions::Motions::pose(&document, store, |node, motion| {
                let start = motion.still.unwrap_or(motion.segment().0);
                let now = instants.get(&node).copied().unwrap_or(start);
                if self.from_start { start } else { now }
            })
        });
        pose.unwrap_or_else(|| (document, Arc::clone(store)))
    }

    /// The dialog with the settings kept for each format (spec 074): the
    /// first format opens with its own.
    pub(crate) fn with_presets(mut self, presets: &dyn ExportPresets) -> Self {
        for format in &self.formats {
            if let Some(kept) = presets.load(format.id) {
                self.presets.insert(format.id.to_owned(), kept);
            }
        }
        let at = self.format;
        self.pick(at);
        self
    }

    /// What «Exportar» keeps for the chosen format: its settings when
    /// «Recordar» is on, or `None` to forget them.
    pub(crate) fn preset(&self) -> Option<(String, Option<Preset>)> {
        let format = self.format()?;
        let kept = self
            .remember
            .then(|| preset_of(&self.values, &format.schema));
        Some((format.id.to_owned(), kept))
    }

    /// The chosen format, if the registry has any.
    pub(crate) fn format(&self) -> Option<&Format> {
        self.formats.get(self.format)
    }

    /// Choose format `index`: its options go back to their defaults, and the
    /// pages follow it until the person chose them.
    pub(crate) fn pick(&mut self, index: usize) {
        let Some(format) = self.formats.get(index) else {
            return;
        };
        self.format = index;
        self.values = format.schema.defaults();
        // The settings kept for this format, over its defaults (spec 074);
        // a value the schema no longer takes is skipped.
        self.remember = false;
        if let Some(kept) = self.presets.get(format.id) {
            self.remember = true;
            for (id, value) in kept {
                let Some(def) = format.schema.params().iter().find(|d| d.id == id.as_str()) else {
                    continue;
                };
                let value = match value {
                    PresetValue::Float(v) => ParamValue::Float(*v),
                    PresetValue::Int(v) => ParamValue::Int(*v),
                    PresetValue::Bool(v) => ParamValue::Bool(*v),
                    PresetValue::Choice(v) => ParamValue::Choice(v.clone()),
                };
                let mut trial = self.values.clone();
                trial.set(def.id, value);
                if format.schema.check_values(&trial).is_ok() {
                    self.values = trial;
                }
            }
        }
        self.follow_quality();
        if !self.chose_pages {
            let format = &self.formats[index];
            self.pages = if format.multipage {
                Pages::All
            } else {
                Pages::Current
            };
        }
    }

    /// The advanced quality shows what Baja, Media or Alta mean (S164-05).
    pub(crate) fn follow_quality(&mut self) {
        let Some(format) = self.format() else {
            return;
        };
        let levels: Vec<_> = format
            .schema
            .params()
            .iter()
            .filter_map(|def| quality_values(def.id, self.values.choice(def.id)?))
            .flatten()
            .collect();
        for (id, value) in levels {
            self.values.set(id, value);
        }
    }

    /// The page the preview shows: one that goes out (S164-01).
    fn viewed(&self, document: &Document) -> Option<PageId> {
        let edited = current(document, self.page);
        if self.splits() {
            return edited;
        }
        let pages = scope(self, document).unwrap_or_default();
        shown(&pages, self.view, self.page).or(edited)
    }

    /// Choose the pages.
    pub(crate) fn choose_pages(&mut self, pages: Pages) {
        self.pages = pages;
        self.chose_pages = true;
    }

    /// Whether the page goes out in pieces: asked for, and the format can.
    pub(crate) fn splits(&self) -> bool {
        self.split.on && self.format().is_some_and(|format| format.pieces)
    }

    /// The pieces to write, with the scale of an image format.
    fn pieces(&self, document: &Document) -> Result<Vec<ExportPiece>, Problem> {
        let raster = self.format().filter(|f| !f.multipage);
        let raster = raster.filter(|f| {
            f.schema.get(SCALE).is_some() || f.schema.get(gafira_io_image::TIFF_DPI).is_some()
        });
        let scale = raster.and_then(|_| {
            let page = document.page(current(document, self.page)?)?;
            let scale = gafira_io_image::drawn_scale(&self.values, document.dpi());
            let (w, h) = pixels(page, document, scale)?;
            let side = |px| u32::try_from(px).unwrap_or(u32::MAX);
            Some((scale, (side(w), side(h))))
        });
        self.split.files(scale)
    }

    /// The files of the pieces, once their folder is chosen.
    fn piece_paths(&self, document: &Document) -> Option<Vec<PathBuf>> {
        let pieces = self.pieces(document).ok()?;
        let target = self.split_target(document)?;
        Some(gafira_engine::piece_paths(&target, &pieces))
    }

    /// The first file of the pieces: the export writes the others beside it.
    pub(crate) fn split_target(&self, document: &Document) -> Option<PathBuf> {
        let first = self.pieces(document).ok()?.into_iter().next()?;
        let ext = self.format()?.extension;
        Some(
            self.split
                .folder
                .as_ref()?
                .join(format!("{}.{ext}", first.name)),
        )
    }

    /// The system dialog that chooses the folder of the pieces.
    pub(crate) fn choose_folder(&mut self, engine: &mut Gafira, window: &eframe::Frame) {
        let mut picker = crate::files::picker(Some(window));
        let near = self.split.folder.clone().or_else(|| {
            let path = engine.projects().path()?;
            path.parent().map(Path::to_path_buf)
        });
        if let Some(near) = near {
            picker = picker.set_directory(near);
        }
        if let Some(folder) = picker.pick_folder() {
            self.split.folder = Some(folder);
        }
    }

    /// Whether the export can start: a page in one piece always; the pieces
    /// once they have a folder and replace no file unasked.
    pub(crate) fn folder_ready(&mut self, engine: &mut Gafira, window: &eframe::Frame) -> bool {
        if !self.splits() {
            return true;
        }
        if self.split.folder.is_none() {
            self.choose_folder(engine, window);
        }
        let Some(document) = engine.edit().document() else {
            return false;
        };
        self.piece_paths(&document)
            .is_some_and(|paths| self.split.may_write(paths))
    }

    /// Whether the chosen format draws the page without its background.
    fn transparent(&self) -> bool {
        self.format()
            .is_some_and(|format| format.schema.get(TRANSPARENT).is_some())
            && self.values.bool(TRANSPARENT).unwrap_or(false)
    }
}

/// Why a range of pages is refused (FD-57).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RangeError {
    /// Nothing but spaces and commas.
    Empty,
    /// A part that is not a number or `a-b`.
    Syntax,
    /// A page 0, past the last page, or a range that ends before it starts.
    OutOfRange,
}

/// The pages of `text`, such as `1-3, 5`, for a document of `count` pages:
/// their indices from 0, in document order, each once (FD-57 (a)).
pub(crate) fn parse_range(text: &str, count: usize) -> Result<Vec<usize>, RangeError> {
    let number = |part: &str| -> Result<usize, RangeError> {
        let part = part.trim();
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(RangeError::Syntax);
        }
        // Only digits: a number too large for `usize` is past the last page.
        let page = part.parse::<usize>().unwrap_or(usize::MAX);
        if page == 0 || page > count {
            return Err(RangeError::OutOfRange);
        }
        Ok(page - 1)
    };
    let mut pages = BTreeSet::new();
    for part in text.split(',').filter(|part| !part.trim().is_empty()) {
        match part.split_once('-') {
            Some((first, last)) => {
                let (first, last) = (number(first)?, number(last)?);
                if first > last {
                    return Err(RangeError::OutOfRange);
                }
                pages.extend(first..=last);
            }
            None => {
                pages.insert(number(part)?);
            }
        }
    }
    if pages.is_empty() {
        return Err(RangeError::Empty);
    }
    Ok(pages.into_iter().collect())
}

/// Why the dialog cannot build a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// No format, or a document with no page.
    Nothing,
    Range(RangeError),
    /// An Excel file of pages with no table (S81-14).
    NoTables,
    /// The pieces of «Dividir por guías» (spec 156).
    Split(Problem),
}

/// The page «Página actual» means: the page of the selection when it is
/// still there, else the first one.
fn current(document: &Document, page: Option<PageId>) -> Option<PageId> {
    page.filter(|id| document.page(*id).is_some())
        .or_else(|| document.pages().first().map(|page| page.id))
}

/// The pages of the request `dialog` builds over `document`, in document
/// order.
pub(crate) fn scope(dialog: &Dialog, document: &Document) -> Result<Vec<PageId>, Refusal> {
    let all = || document.pages().iter().map(|page| page.id);
    let pages: Vec<PageId> = match dialog.pages {
        Pages::All => all().collect(),
        Pages::Current => current(document, dialog.page).into_iter().collect(),
        Pages::Range => parse_range(&dialog.range, document.pages().len())
            .map_err(Refusal::Range)?
            .into_iter()
            .filter_map(|index| document.pages().get(index).map(|page| page.id))
            .collect(),
    };
    // A hidden page is not exported (FD-02 b); a range still counts it.
    let pages: Vec<PageId> = pages
        .into_iter()
        .filter(|id| document.page(*id).is_some_and(|page| !page.hidden))
        .collect();
    if pages.is_empty() {
        return Err(Refusal::Nothing);
    }
    Ok(pages)
}

/// The export request of `dialog` over `document`: its format, its pages
/// and the options of the schema of the format, and nothing else (S39-04).
pub(crate) fn request(dialog: &Dialog, document: &Document) -> Result<ExportRequest, Refusal> {
    let format = dialog.format().ok_or(Refusal::Nothing)?;
    let scope = if dialog.splits() {
        ExportScope::Pieces {
            // A hidden page is not exported (FD-02 b).
            page: current(document, dialog.page)
                .filter(|id| document.page(*id).is_some_and(|page| !page.hidden))
                .ok_or(Refusal::Nothing)?,
            pieces: dialog.pieces(document).map_err(Refusal::Split)?,
        }
    } else {
        let pages = scope(dialog, document)?;
        if format.id == "xlsx" && !gafira_io_xlsx::has_tables(document, &pages) {
            return Err(Refusal::NoTables);
        }
        ExportScope::Pages(pages)
    };
    let mut options = ParamValues::new();
    for def in format.schema.params() {
        if let Some(value) = dialog.values.get(def.id) {
            options.set(def.id, value.clone());
        }
    }
    Ok(ExportRequest {
        format_id: format.id.to_owned(),
        scope,
        options,
    })
}

/// The size in whole pixels of `page` at `scale`, each side rounded and at
/// least one pixel, as the image exporters compute it (S39-06).
pub(crate) fn pixels(page: &Page, document: &Document, scale: f64) -> Option<(u64, u64)> {
    let size = page.size.to_px(document.dpi()).ok()?;
    let side = |px: f64| {
        let scaled = (px * scale).round();
        // A side past `u64` is far past every limit; it reads as unknown.
        (scaled.is_finite() && scaled < u64::MAX as f64).then(|| (scaled as u64).max(1))
    };
    Some((side(size.width())?, side(size.height())?))
}

/// `path` with the extension of `format`, added when the person typed none
/// or another one. `jpeg` stands for `jpg`, and `tiff` for `tif`.
pub(crate) fn with_extension(path: PathBuf, format: &Format) -> PathBuf {
    let ext = format.extension;
    let same = |current: &std::ffi::OsStr| {
        current.eq_ignore_ascii_case(ext)
            || (ext == "jpg" && current.eq_ignore_ascii_case("jpeg"))
            || (ext == "tif" && current.eq_ignore_ascii_case("tiff"))
    };
    if path.extension().is_some_and(same) {
        path
    } else {
        let mut name = path.into_os_string();
        name.push(".");
        name.push(ext);
        PathBuf::from(name)
    }
}

/// Export the open document as `dialog` says, to `path`, on this thread.
#[cfg(test)]
pub(crate) fn export_to(
    engine: &mut Gafira,
    dialog: &Dialog,
    path: &Path,
) -> Result<(), EngineError> {
    let document = engine.edit().document().ok_or(EngineError::NoSession)?;
    let request = request(dialog, &document).map_err(|_| EngineError::NoSession)?;
    engine
        .export()
        .export(
            &request,
            path,
            &gafira_doc::contract::NoProgress,
            &CancelToken::new(),
        )
        .map(drop)
}

/// The progress of the export thread, read by the window each frame; every
/// report wakes the window (spec 035).
pub(crate) struct Fraction {
    bits: AtomicU32,
    wake: Box<dyn Fn() + Send + Sync>,
}

impl Fraction {
    fn new(wake: Box<dyn Fn() + Send + Sync>) -> Self {
        Self {
            bits: AtomicU32::new(0.0_f32.to_bits()),
            wake,
        }
    }

    /// The last fraction reported, in `[0, 1]`.
    pub(crate) fn get(&self) -> f32 {
        f32::from_bits(self.bits.load(Ordering::Relaxed))
    }
}

impl Progress for Fraction {
    fn report(&self, fraction: f32) {
        let fraction = if fraction.is_finite() {
            fraction.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.bits.store(fraction.to_bits(), Ordering::Relaxed);
        (self.wake)();
    }
}

/// An export running on its thread (spec 035): the window keeps drawing and
/// answering while it runs.
pub(crate) struct Running {
    receiver: mpsc::Receiver<Result<(), EngineError>>,
    progress: Arc<Fraction>,
    cancel: CancelToken,
    thread: Option<JoinHandle<()>>,
    /// The first file the export writes.
    path: PathBuf,
}

impl Running {
    /// The fraction done, in `[0, 1]`.
    pub(crate) fn fraction(&self) -> f32 {
        self.progress.get()
    }

    /// The first file the export writes, for «Mostrar en carpeta».
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Ask the export to stop; it ends as [`Outcome::Cancelled`] and leaves
    /// no file.
    pub(crate) fn cancel(&self) {
        self.cancel.cancel();
    }

    /// How the export ended, once it did. A thread that stopped without an
    /// answer (a panic in a renderer or an exporter) is a failure, never a
    /// crash of the window.
    pub(crate) fn poll(&mut self) -> Option<Outcome> {
        let result = match self.receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.join();
                return Some(Outcome::Failed(
                    gafira_doc::msg!("export.failed"),
                    "the export thread stopped without an answer".to_owned(),
                ));
            }
        };
        self.join();
        Some(match result {
            Ok(()) => Outcome::Done,
            Err(EngineError::Export(ExportError::Cancelled(_))) => Outcome::Cancelled,
            Err(error) => Outcome::Failed(failure(&error), error.to_string()),
        })
    }

    /// Cancel and wait for the thread: the window is closing.
    pub(crate) fn stop(mut self) {
        self.cancel();
        self.join();
    }

    fn join(&mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Run `job` on a new thread; `wake` is called on every progress report and
/// when it ends.
pub(crate) fn spawn(job: PreparedExport, wake: Arc<dyn Fn() + Send + Sync>) -> Running {
    let (sender, receiver) = mpsc::channel();
    let tick = Arc::clone(&wake);
    let progress = Arc::new(Fraction::new(Box::new(move || tick())));
    let cancel = CancelToken::new();
    let path = job.path().to_path_buf();
    let thread = {
        let progress = Arc::clone(&progress);
        let cancel = cancel.clone();
        std::thread::Builder::new()
            .name("gafira-export".to_owned())
            .spawn(move || {
                let result = job.run(progress.as_ref(), &cancel).map(drop);
                let _ = sender.send(result);
                wake();
            })
    };
    Running {
        receiver,
        progress,
        cancel,
        // No thread: the receiver reads as disconnected, a failure.
        thread: thread.ok(),
        path,
    }
}

/// How starting an export went.
pub(crate) enum Start {
    /// The person closed the save dialog.
    Cancelled,
    /// The export runs on its thread.
    Running(Running),
    /// It was refused before it ran: the message and the detail for the log.
    Failed(Message, String),
}

/// The system save dialog, the checks of the engine and the export on its
/// thread (spec 035).
pub(crate) fn start(
    engine: &mut Gafira,
    dialog: &Dialog,
    ctx: &egui::Context,
    window: &eframe::Frame,
) -> Start {
    let Some(format) = dialog.format() else {
        return Start::Cancelled;
    };
    let ext = format.extension;
    let split = engine.edit().document().filter(|_| dialog.splits());
    if let Some(document) = split {
        return match dialog.split_target(&document) {
            Some(path) => begin(engine, dialog, path, ctx),
            None => Start::Cancelled,
        };
    }
    let start = engine.projects().path();
    // Over Gafira's window, centred on it (owner report: it opened behind).
    let mut picker = rfd::FileDialog::new()
        .set_parent(window)
        .add_filter(ext.to_ascii_uppercase(), &[ext]);
    if let Some(folder) = start.as_deref().and_then(Path::parent) {
        picker = picker.set_directory(folder);
    }
    let name = project_name(start.as_deref()).unwrap_or_else(|| "Gafira".to_owned());
    picker = picker.set_file_name(format!("{name}.{ext}"));
    let Some(path) = picker.save_file().map(|path| with_extension(path, format)) else {
        return Start::Cancelled;
    };
    begin(engine, dialog, path, ctx)
}

/// The checks of the engine and the export to `path` on its thread.
fn begin(engine: &mut Gafira, dialog: &Dialog, path: PathBuf, ctx: &egui::Context) -> Start {
    match prepare(engine, dialog, path) {
        Ok(job) => {
            let waker = ctx.clone();
            Start::Running(spawn(job, Arc::new(move || waker.request_repaint())))
        }
        Err(error) => Start::Failed(failure(&error), error.to_string()),
    }
}

/// The checked export of the open document as `dialog` says, to `path`.
pub(crate) fn prepare(
    engine: &mut Gafira,
    dialog: &Dialog,
    path: PathBuf,
) -> Result<PreparedExport, EngineError> {
    let document = engine.edit().document().ok_or(EngineError::NoSession)?;
    let request = request(dialog, &document).map_err(|_| EngineError::NoSession)?;
    let store = Arc::clone(&engine.ports().store);
    let (document, store) = dialog.posed(document, &store);
    // PowerPoint has no text on a path of any shape: it takes its letters as
    // shapes (spec 171).
    if request.format_id == "pptx"
        && let Some(shapes) = crate::vector_ops::on_path::as_shapes(&document)
    {
        return engine
            .export()
            .prepare_over((Arc::new(shapes), store), request, path);
    }
    engine
        .export()
        .prepare_over((document, store), request, path)
}

/// The card of a running export, over the bottom right of the window and
/// never modal: the progress and «Cancelar» (03 §8.1). `true` when the
/// person pressed «Cancelar».
pub(crate) fn progress(ctx: &egui::Context, theme: &Theme, texts: &Texts, fraction: f32) -> bool {
    let mut cancel = false;
    card(ctx, |ui| {
        ui.label(
            RichText::new(texts.t(&gafira_doc::msg!("export.running")))
                .font(theme.font("ui-label")),
        );
        ui.add(egui::ProgressBar::new(fraction).show_percentage());
        if widgets::secondary(ui, theme, texts.t(&gafira_doc::msg!("export.cancel"))).clicked() {
            cancel = true;
        }
    });
    cancel
}

/// What the person did with the card of a finished export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Finished {
    Open,
    ShowInFolder,
    Close,
}

/// The card of a finished export (03 §7.5): «Tu diseño está listo para
/// compartir», «Mostrar en carpeta» and «Cerrar», never modal.
pub(crate) fn finished(ctx: &egui::Context, theme: &Theme, texts: &Texts) -> Finished {
    let mut answer = Finished::Open;
    card(ctx, |ui| {
        ui.label(
            RichText::new(texts.t(&gafira_doc::msg!("export.done"))).font(theme.font("ui-label")),
        );
        ui.horizontal(|ui| {
            if widgets::primary(
                ui,
                theme,
                texts.t(&gafira_doc::msg!("export.show_in_folder")),
            )
            .clicked()
            {
                answer = Finished::ShowInFolder;
            }
            if widgets::secondary(ui, theme, texts.t(&gafira_doc::msg!("export.close"))).clicked() {
                answer = Finished::Close;
            }
        });
    });
    answer
}

/// A card over the bottom right of the window.
fn card(ctx: &egui::Context, body: impl FnOnce(&mut egui::Ui)) {
    egui::Area::new(egui::Id::new("export-progress"))
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-16.0, -48.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(280.0);
                body(ui);
            });
        });
}

/// What the status line says when an export fails.
fn failure(error: &EngineError) -> Message {
    match error {
        EngineError::ExportNotAllowed => gafira_doc::msg!("export.not_allowed"),
        EngineError::ExportBlocked(_) => error.to_message(),
        _ => gafira_doc::msg!("export.failed"),
    }
}

/// What the person did with the dialog this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Open,
    Cancel,
    Export,
    /// «Cambiar…» of the folder of the pieces (spec 156).
    ChooseFolder,
}

/// The message of a catalog key with no arguments.
fn label(key: gafira_doc::msg::MessageKey) -> Message {
    Message {
        key,
        args: Vec::new(),
    }
}

/// The dialog over the screen (03 §7.5): the preview and its size on the
/// left, the format, the pages and the options on the right.
pub(crate) fn show(
    ctx: &egui::Context,
    theme: &Theme,
    texts: &Texts,
    engine: &mut Gafira,
    dialog: &mut Dialog,
) -> Answer {
    let mut answer = Answer::Open;
    let document = engine.edit().document();
    if dialog.desk.is_none() {
        let store = Arc::clone(&engine.ports().store);
        dialog.desk = document
            .clone()
            .map(|document| Desk::new(ctx, engine, dialog.posed(document, &store)));
    }
    let viewed = document.as_deref().and_then(|d| dialog.viewed(d));
    let transparent = dialog.transparent();
    if let Some(desk) = &mut dialog.desk {
        desk.turn(ctx, viewed, transparent);
    }
    let mut cut = None;
    if let Some(sheet) = document.as_deref().and_then(|d| sheet(dialog.page, d)) {
        let path = engine.projects().path();
        let shown = document
            .as_deref()
            .and_then(|d| d.page(current(d, dialog.page)?));
        let flow = shown.and_then(|page| page.flow.as_ref());
        dialog
            .split
            .sync(&sheet, &export_split::base_name(path.as_deref()), flow);
        if dialog.split.folder.is_none() {
            let folder = path.as_deref().and_then(Path::parent);
            dialog.split.folder = folder.map(Path::to_path_buf);
        }
    }
    let splits = dialog.splits();
    // Room inside the window (owner request): nothing touches its edges.
    let frame = egui::Frame::popup(&ctx.style())
        .inner_margin(egui::Margin::same(24))
        .corner_radius(theme.radius_md());
    egui::Modal::new(egui::Id::new("export"))
        .frame(frame)
        .show(ctx, |ui| {
            let side = if splits { 380.0 } else { VIEW };
            ui.set_width(440.0 + side);
            ui.label(
                RichText::new(texts.t(&gafira_doc::msg!("export.title"))).font(theme.font("h3")),
            );
            ui.add_space(16.0);
            let refused = document
                .as_deref()
                .map_or(Err(Refusal::Nothing), |document| request(dialog, document));
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(side);
                    cut = preview_column(
                        ui,
                        theme,
                        texts,
                        dialog,
                        (document.as_deref(), viewed),
                        refused.as_ref().ok(),
                    );
                });
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    if options_column(ui, theme, texts, dialog, document.as_deref(), &refused) {
                        answer = Answer::ChooseFolder;
                    }
                });
            });
            ui.add_space(20.0);
            ui.separator();
            ui.add_space(12.0);
            // The actions at the bottom right: «Exportar» the one that leads.
            // Their own height and no more: a layout centred in the height
            // left would keep the dialog as tall as it ever was.
            let row = egui::vec2(ui.available_width(), 40.0);
            let actions = egui::Layout::right_to_left(egui::Align::Center);
            ui.allocate_ui_with_layout(row, actions, |ui| {
                let ready = refused.is_ok();
                let action = if splits {
                    let paths = document.as_deref().and_then(|d| dialog.piece_paths(d));
                    dialog.split.action(texts, paths.as_deref())
                } else {
                    texts.t(&gafira_doc::msg!("export.action"))
                };
                let export = ui.add_enabled_ui(ready, |ui| {
                    let button = egui::Button::new(
                        RichText::new(action)
                            .font(theme.font("ui-label"))
                            .color(theme.c("primary.fg")),
                    )
                    .fill(theme.c("primary.bg"))
                    .corner_radius(theme.radius_md())
                    .min_size(egui::vec2(140.0, 40.0));
                    ui.add(button)
                });
                if export.inner.hovered() && ready {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if export.inner.clicked() {
                    answer = Answer::Export;
                }
                ui.add_space(8.0);
                let cancel = ui.add(
                    egui::Button::new(
                        RichText::new(texts.t(&gafira_doc::msg!("leave.cancel")))
                            .font(theme.font("ui-label")),
                    )
                    .corner_radius(theme.radius_md())
                    .min_size(egui::vec2(110.0, 40.0)),
                );
                if cancel.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if cancel.clicked() {
                    answer = Answer::Cancel;
                }
            });
        });
    // «Dividir» with no guides on the page: they are made here.
    if let (Some(by), Some(document)) = (cut, document.as_deref())
        && let Some(sheet) = sheet(dialog.page, document)
        && let Some(page) = current(document, dialog.page)
    {
        export_split::cut(engine, &sheet, page, &by);
        ctx.request_repaint();
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        answer = Answer::Cancel;
    }
    answer
}

/// The guides and the size of the page the dialog shows.
fn sheet(page: Option<PageId>, document: &Document) -> Option<Sheet<'_>> {
    Sheet::of(document, document.page(current(document, page)?)?)
}

/// The side of the preview.
const VIEW: f32 = 260.0;

/// The preview of a page that goes out, on a checkerboard when the
/// background is transparent, the strip of the others, and the size and the
/// weight of the files; with «Dividir por guías» the
/// pieces over it and their list. The equal cut asked for, if any.
fn preview_column(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    dialog: &mut Dialog,
    (document, viewed): (Option<&Document>, Option<PageId>),
    request: Option<&ExportRequest>,
) -> Option<export_split::Cut> {
    let splits = dialog.splits();
    ui.label(
        RichText::new(texts.t(&gafira_doc::msg!("export.preview"))).font(theme.font("ui-label")),
    );
    let side = if splits { 380.0 } else { VIEW };
    // A click on a piece switches it; the keyboard has the list for it.
    let sense = if splits {
        egui::Sense::CLICK
    } else {
        egui::Sense::hover()
    };
    let (frame, pressed) = ui.allocate_exact_size(egui::vec2(side, VIEW), sense);
    let painter = ui.painter_at(frame);
    painter.rect_filled(frame, 0.0, theme.c("surface.sunken"));
    let transparent = dialog.transparent();
    let desk = dialog.desk.as_ref().zip(viewed);
    let texture = desk.and_then(|(desk, page)| desk.picture(page, transparent));
    if let Some(texture) = texture {
        let size = texture.size_vec2();
        // The small picture stands in at the size of the large one.
        let page = document
            .zip(viewed)
            .and_then(|(document, page)| pixels(document.page(page)?, document, 1.0));
        let most = page.map_or(1.0, |(w, h)| w.max(h) as f32 / size.x.max(size.y));
        let fit = (side / size.x).min(VIEW / size.y).min(most.max(1.0));
        let at = egui::Rect::from_center_size(frame.center(), size * fit);
        if transparent {
            checkerboard(&painter, at, theme.c("surface"), theme.c("border"));
        }
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(texture.id(), at, uv, Color32::WHITE);
        painter.rect_stroke(
            at,
            0.0,
            egui::Stroke::new(1.0, theme.c("border")),
            egui::StrokeKind::Outside,
        );
        if splits && let Some(sheet) = document.and_then(|d| sheet(dialog.page, d)) {
            let clicked = pressed
                .clicked()
                .then(|| pressed.interact_pointer_pos())
                .flatten();
            dialog
                .split
                .over_preview((&painter, theme), (at, sheet.size), clicked);
        }
    } else if desk.is_some_and(|(desk, page)| desk.awaits(page, transparent)) {
        let at = egui::Rect::from_center_size(frame.center(), egui::Vec2::splat(24.0));
        egui::Spinner::new()
            .color(theme.c("text.secondary"))
            .paint_at(ui, at);
    }
    ui.add_space(8.0);
    let going = document.and_then(|document| scope(dialog, document).ok());
    if let (false, Some(document), Some(pages), Some(view), Some(desk)) =
        (splits, document, &going, viewed, &mut dialog.desk)
        && pages.len() > 1
    {
        let look = (view, transparent);
        let chosen = export_desk::pages_row(ui, theme, texts, desk, (document, pages), look);
        if chosen.is_some() {
            dialog.view = chosen;
        }
    }
    let scale = document.map_or(1.0, |document| {
        gafira_io_image::drawn_scale(&dialog.values, document.dpi())
    });
    let size = document.and_then(|document| pixels(document.page(viewed?)?, document, scale));
    let multipage = dialog.format().is_some_and(|format| format.multipage);
    let (weight, busy) = match (request, &mut dialog.desk) {
        (Some(request), Some(desk)) => {
            desk.weight(ui.ctx(), &Plan::new(request, viewed, multipage))
        }
        _ => (Weight::default(), false),
    };
    let several = going.as_ref().filter(|pages| pages.len() > 1);
    let line = |ui: &mut egui::Ui, words: String, bytes: Option<u64>| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(RichText::new(words).color(theme.c("text.secondary")));
            if let Some(bytes) = bytes {
                let words = RichText::new(texts.t(&export_desk::size_text(bytes)));
                let color = theme.c(if busy { "text.muted" } else { "text" });
                ui.label(words.font(theme.font("ui-label")).color(color));
            }
            if busy {
                let hint = texts.t(&gafira_doc::msg!("export.weighing"));
                let spinner = egui::Spinner::new().size(12.0).color(theme.c("text.muted"));
                ui.add(spinner).on_hover_text(hint);
            }
        });
    };
    if let Some((width, height)) = size {
        let words = texts.t(&gafira_doc::msg!(
            "export.pixels",
            width = Count(width),
            height = Count(height)
        ));
        // The page has a file of its own, or is all there is.
        let one = weight
            .page
            .or(weight.total.filter(|_| several.is_none() || splits));
        if several.is_none() || splits || !multipage {
            line(ui, words, one);
        } else {
            ui.label(RichText::new(words).color(theme.c("text.secondary")));
        }
    }
    if splits {
        // A PDF has the size of the page: its scale is of flattening.
        let scale = if multipage { 1.0 } else { scale };
        let size = document.and_then(|document| pixels(document.page(viewed?)?, document, scale));
        let (w, h) = size.unwrap_or((1, 1));
        let side = |px| u32::try_from(px).unwrap_or(u32::MAX);
        let full = (side(w), side(h));
        return dialog.split.list(ui, theme, texts, |area| {
            gafira_geom::cuts::pixel_bounds(*area, scale, full)
                .map_or((0, 0), |px| (px.width().into(), px.height().into()))
        });
    }
    if let Some(pages) = several {
        let count = pages.len() as u64;
        let words = if multipage {
            gafira_doc::msg!("export.one_file", count = Count(count))
        } else {
            gafira_doc::msg!("export.files", count = Count(count))
        };
        line(ui, texts.t(&words), weight.total);
    }
    None
}

/// A checkerboard of 8 px squares over `rect`: what a transparent
/// background looks like.
fn checkerboard(painter: &egui::Painter, rect: egui::Rect, light: Color32, dark: Color32) {
    const SQUARE: f32 = 8.0;
    painter.rect_filled(rect, 0.0, light);
    let mut y = rect.top();
    let mut row = 0;
    while y < rect.bottom() {
        let mut x = rect.left() + if row % 2 == 0 { 0.0 } else { SQUARE };
        while x < rect.right() {
            let square = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(SQUARE, SQUARE))
                .intersect(rect);
            painter.rect_filled(square, 0.0, dark.gamma_multiply(0.35));
            x += 2.0 * SQUARE;
        }
        y += SQUARE;
        row += 1;
    }
}

/// The format, the pages and the options of the schema.
fn options_column(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    dialog: &mut Dialog,
    document: Option<&Document>,
    refused: &Result<ExportRequest, Refusal>,
) -> bool {
    let mut choose = false;
    // Two columns: what each choice is, and its control (owner request:
    // drop-down lists and switches, with room between rows).
    let name = |ui: &mut egui::Ui, key: &Message| {
        ui.label(RichText::new(texts.t(key)).font(theme.font("ui-label")));
    };
    const WIDE: f32 = 220.0;
    egui::Grid::new("export.options")
        .num_columns(2)
        .spacing([16.0, 14.0])
        .min_col_width(110.0)
        .show(ui, |ui| {
            name(ui, &gafira_doc::msg!("export.format"));
            let shown = dialog
                .format()
                .map(|f| texts.t(&format_label(f.id)))
                .unwrap_or_default();
            let mut picked = None;
            egui::ComboBox::from_id_salt("export.format")
                .width(WIDE)
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (index, format) in dialog.formats.iter().enumerate() {
                        let label = texts.t(&format_label(format.id));
                        if ui.selectable_label(index == dialog.format, label).clicked() {
                            picked = Some(index);
                        }
                    }
                });
            if let Some(index) = picked.filter(|i| *i != dialog.format) {
                dialog.pick(index);
                dialog.protect = false;
            }
            ui.end_row();

            // The images that move go out still: as they were, or as they
            // start (spec 173).
            if dialog.instants.is_some() {
                name(ui, &gafira_doc::msg!("motion.export_when"));
                let word = |start: bool| {
                    texts.t(&if start {
                        gafira_doc::msg!("motion.export_start")
                    } else {
                        gafira_doc::msg!("motion.export_now")
                    })
                };
                let before = dialog.from_start;
                egui::ComboBox::from_id_salt("export.motion")
                    .width(WIDE)
                    .selected_text(word(before))
                    .show_ui(ui, |ui| {
                        for start in [false, true] {
                            ui.selectable_value(&mut dialog.from_start, start, word(start));
                        }
                    });
                if dialog.from_start != before {
                    dialog.desk = None;
                }
                ui.end_row();
            }

            // «Dividir por guías» (spec 156): of the page in view, so the
            // pages are not asked for.
            name(ui, &gafira_doc::msg!("export.split"));
            let can = dialog.format().is_some_and(|f| f.pieces);
            ui.horizontal(|ui| {
                let mut on = dialog.splits();
                let toggle = ui.add_enabled_ui(can, |ui| widgets::toggle(ui, theme, &mut on));
                if toggle.inner.changed() {
                    dialog.split.on = on;
                }
                let split = texts.t(&gafira_doc::msg!("export.split"));
                toggle.inner.widget_info(|| {
                    egui::WidgetInfo::selected(egui::WidgetType::Checkbox, can, on, &split)
                });
                info(
                    ui,
                    theme,
                    texts.t(&if can {
                        gafira_doc::msg!("export.split_hint")
                    } else {
                        gafira_doc::msg!("export.split_unavailable")
                    }),
                );
            });
            ui.end_row();
            if dialog.splits() {
                let problem = match refused {
                    Err(Refusal::Split(problem)) => Some(*problem),
                    _ => None,
                };
                let paths = document.and_then(|d| dialog.piece_paths(d));
                choose = dialog
                    .split
                    .rows(ui, theme, texts, problem, paths.as_deref());
                format_options(ui, theme, texts, dialog, WIDE);
                return;
            }

            name(ui, &gafira_doc::msg!("export.pages"));
            let pages = [
                (Pages::All, gafira_doc::msg!("export.pages_all")),
                (Pages::Current, gafira_doc::msg!("export.pages_current")),
                (Pages::Range, gafira_doc::msg!("export.pages_range")),
            ];
            let shown = pages
                .iter()
                .find(|(p, _)| *p == dialog.pages)
                .map(|(_, key)| texts.t(key))
                .unwrap_or_default();
            egui::ComboBox::from_id_salt("export.pages")
                .width(WIDE)
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (choice, key) in &pages {
                        if ui
                            .selectable_label(dialog.pages == *choice, texts.t(key))
                            .clicked()
                        {
                            dialog.choose_pages(*choice);
                        }
                    }
                });
            ui.end_row();
            if dialog.pages == Pages::Range {
                ui.label("");
                ui.vertical(|ui| {
                    ui.add(
                        widgets::field(
                            &mut dialog.range,
                            texts.t(&gafira_doc::msg!("export.range_hint")),
                        )
                        .desired_width(WIDE),
                    );
                    if let Err(Refusal::Range(_)) = refused {
                        let count = document.map_or(0, |document| document.pages().len());
                        ui.label(
                            RichText::new(texts.t(&gafira_doc::msg!(
                                "export.range_invalid",
                                count = Count(count as u64)
                            )))
                            .color(theme.c("error.fg")),
                        );
                    }
                });
                ui.end_row();
            }
            if matches!(refused, Err(Refusal::NoTables)) {
                ui.label("");
                ui.label(
                    RichText::new(texts.t(&gafira_doc::msg!("export.no_tables")))
                        .color(theme.c("error.fg")),
                );
                ui.end_row();
            }
            format_options(ui, theme, texts, dialog, WIDE);
        });
    choose
}

/// The options of the chosen format, rows of a two-column grid already open:
/// the controls of its schema and «Recordar esta configuración» (spec 074).
/// The bulk export dialog shows the same (spec 104).
pub(crate) fn format_options(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    dialog: &mut Dialog,
    wide: f32,
) {
    let name = |ui: &mut egui::Ui, key: &Message| {
        ui.label(RichText::new(texts.t(key)).font(theme.font("ui-label")));
    };
    let Some(format) = dialog.format().cloned() else {
        return;
    };
    let flatten = dialog.values.bool("flatten").unwrap_or(false);
    for def in format.schema.params() {
        // The resolution of a PDF only counts when it is flattened;
        // the password only once «Proteger con contraseña» is on.
        if format.id == "pdf" && def.id == SCALE && !flatten {
            continue;
        }
        if def.id == "password" {
            name(ui, &gafira_doc::msg!("export.pdf_protect"));
            ui.horizontal(|ui| {
                if widgets::toggle(ui, theme, &mut dialog.protect).changed() && !dialog.protect {
                    dialog.values.set(def.id, ParamValue::Text(String::new()));
                }
                info(
                    ui,
                    theme,
                    texts.t(&label(gafira_doc::msg::MessageKey(
                        "export.pdf_password_hint",
                    ))),
                );
            });
            ui.end_row();
            if !dialog.protect {
                continue;
            }
        }
        if advanced(def.id) || !applies(def.id, &dialog.values) {
            continue;
        }
        name(ui, &label(def.label));
        let before = dialog.values.choice(def.id).map(str::to_owned);
        control(ui, theme, texts, def, &mut dialog.values, wide);
        ui.end_row();
        let after = dialog.values.choice(def.id);
        if def.id.ends_with("quality") && before.as_deref() != after {
            // «Comprimir» and «Personalizada» are to be seen (S164-04).
            dialog.advanced |= matches!(after, Some("compress" | "custom"));
            dialog.follow_quality();
        }
        if def.id == "compress" && !dialog.values.bool("compress").unwrap_or(false) {
            dialog.advanced = false;
        }
    }
    let more: Vec<&ParamDef> = format
        .schema
        .params()
        .iter()
        .filter(|def| advanced(def.id) && applies(def.id, &dialog.values))
        .collect();
    if !more.is_empty() {
        let words = texts.t(&gafira_doc::msg!("export.advanced"));
        if fold(ui, theme, &words, dialog.advanced).clicked() {
            dialog.advanced = !dialog.advanced;
        }
        ui.end_row();
        for def in more.iter().filter(|_| dialog.advanced) {
            name(ui, &label(def.label));
            let before = dialog.values.get(def.id).cloned();
            control(ui, theme, texts, def, &mut dialog.values, wide);
            ui.end_row();
            if let Some(quality) = quality_over(def.id)
                && dialog.values.get(def.id) != before.as_ref()
            {
                let custom = ParamValue::Choice("custom".to_owned());
                dialog.values.set(quality, custom);
            }
        }
    }
    // «Recordar esta configuración»: these settings next time this
    // format is chosen (spec 074).
    name(ui, &gafira_doc::msg!("export.remember"));
    ui.horizontal(|ui| {
        widgets::toggle(ui, theme, &mut dialog.remember);
        info(
            ui,
            theme,
            texts.t(&label(gafira_doc::msg::MessageKey("export.remember_hint"))),
        );
    });
    // The row ends here: what the caller adds goes on a row of its own.
    ui.end_row();
}

/// Whether an option waits inside «Opciones avanzadas» (S164-04).
fn advanced(id: &str) -> bool {
    matches!(
        id,
        "jpeg_level"
            | "jpeg_color"
            | "jpeg_progressive"
            | "webp_lossless"
            | "webp_level"
            | "avif_level"
            | "avif_effort"
            | "png_colors"
            | "png_dither"
            | "image_quality"
            | "image_resolution"
            | "color_space"
            | "tiff_compression"
    )
}

/// Whether an advanced option changes anything with the others as they are.
fn applies(id: &str, values: &ParamValues) -> bool {
    let compress = values.choice("png_quality") == Some("compress");
    let gray = values.choice("color_space") == Some("gray");
    match id {
        // Without colour there is no detail of it to keep.
        "jpeg_color" => !gray,
        // One channel of grey needs no palette.
        "png_colors" => compress && !gray,
        "png_dither" => {
            compress && !gray && values.choice("png_colors").is_some_and(|c| c != "all")
        }
        "webp_level" => !values.bool("webp_lossless").unwrap_or(false),
        // Spec 175: the resolution typed, and no transparency in CMYK.
        "tiff_dpi_custom" => values.choice("tiff_dpi") == Some("custom"),
        "transparent" => values.choice("color_space") != Some("cmyk"),
        "image_quality" | "image_resolution" => values.bool("compress").unwrap_or(false),
        _ => true,
    }
}

/// The quality list an advanced option belongs to: moving it is choosing
/// «Personalizada» (S164-05).
fn quality_over(id: &str) -> Option<&'static str> {
    match id {
        "jpeg_level" => Some(gafira_io_image::QUALITY),
        "webp_level" | "webp_lossless" => Some(gafira_io_image::WEBP_QUALITY),
        "avif_level" => Some(gafira_io_image::AVIF_QUALITY),
        _ => None,
    }
}

/// The advanced options `choice` of the quality list `id` stands for, if it
/// stands for any.
fn quality_values(id: &str, choice: &str) -> Option<Vec<(&'static str, ParamValue)>> {
    use gafira_io_image as io;
    if choice == io::CUSTOM {
        return None;
    }
    let level = |id, level: u8| (id, ParamValue::Int(i64::from(level)));
    match id {
        io::QUALITY => Some(vec![level(io::JPEG_LEVEL, io::jpeg_quality(choice))]),
        io::AVIF_QUALITY => Some(vec![level(io::AVIF_LEVEL, io::avif_quality(choice))]),
        io::WEBP_QUALITY => Some(vec![
            (io::WEBP_LOSSLESS, ParamValue::Bool(choice == "high")),
            level(io::WEBP_LEVEL, io::webp_quality(choice)),
        ]),
        _ => None,
    }
}

/// The heading that opens and closes a part of the options.
fn fold(ui: &mut egui::Ui, theme: &Theme, words: &str, open: bool) -> egui::Response {
    let galley =
        ui.painter()
            .layout_no_wrap(words.to_owned(), theme.font("ui-label"), theme.c("text"));
    let size = egui::vec2(galley.size().x + 22.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::CLICK);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, open, words)
    });
    let color = theme.c(if response.hovered() || response.has_focus() {
        "text"
    } else {
        "text.secondary"
    });
    let middle = egui::pos2(rect.left() + 7.0, rect.center().y);
    // A small arrow: to the side when closed, down when open.
    let points = if open {
        [(-4.0, -2.0), (0.0, 2.0), (4.0, -2.0)]
    } else {
        [(-2.0, -4.0), (2.0, 0.0), (-2.0, 4.0)]
    };
    let points = points.map(|(x, y)| middle + egui::vec2(x, y)).to_vec();
    let line = egui::Shape::line(points, egui::Stroke::new(1.6, color));
    ui.painter().add(line);
    let at = egui::pos2(rect.left() + 22.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, color);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// The catalog key of the name of format `id`.
pub(crate) fn format_label(id: &str) -> Message {
    match id {
        "png" => gafira_doc::msg!("export.png"),
        "jpeg" => gafira_doc::msg!("export.jpeg"),
        "webp" => gafira_doc::msg!("export.webp"),
        "avif" => gafira_doc::msg!("export.avif"),
        "tiff" => gafira_doc::msg!("export.tiff"),
        "pdf" => gafira_doc::msg!("export.pdf"),
        "svg" => gafira_doc::msg!("export.svg"),
        "pptx" => gafira_doc::msg!("export.pptx"),
        "xlsx" => gafira_doc::msg!("export.xlsx"),
        other => Message {
            key: gafira_doc::msg::MessageKey("export.format"),
            args: vec![("format", MsgArg::Text(other.to_owned()))],
        },
    }
}

/// The control of one option of the schema, by its kind, `wide` across:
/// a switch, a drop-down list, a slider or a field, with its «i» when it
/// has an explanation.
fn control(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    def: &ParamDef,
    values: &mut ParamValues,
    wide: f32,
) {
    let name = texts.t(&label(def.label));
    let hint = |ui: &mut egui::Ui| {
        if let Some(key) = hint_of(def.id) {
            info(ui, theme, texts.t(&label(gafira_doc::msg::MessageKey(key))));
        }
    };
    ui.horizontal(|ui| match &def.kind {
        // The scale is dragged (owner request), in steps of a quarter.
        ParamKind::Float { min, max, default } => {
            let mut value = values.float(def.id).unwrap_or(*default);
            // The scale is dragged in steps of a quarter.
            let (step, decimals, suffix) = if def.id == SCALE {
                (0.25, 2, "×")
            } else {
                (0.0, 2, "")
            };
            let slider = crate::slider::Slider::new(name.clone(), &mut value, (*min, *max))
                .rest(*default)
                .step(step, decimals)
                .suffix(suffix)
                .unnamed();
            if ui
                .vertical(|ui| {
                    ui.set_width(wide - 40.0);
                    slider.show(ui, theme)
                })
                .inner
            {
                values.set(def.id, ParamValue::Float(value));
            }
            hint(ui);
        }
        ParamKind::Int { min, max, default } => {
            // A whole number in an i64 well inside f64's exact range.
            let (mut value, range, rest) = (
                values.int(def.id).unwrap_or(*default) as f64,
                (*min as f64, *max as f64),
                *default as f64,
            );
            let slider = crate::slider::Slider::new(name.clone(), &mut value, range)
                .rest(rest)
                .unnamed();
            if ui
                .vertical(|ui| {
                    ui.set_width(wide - 40.0);
                    slider.show(ui, theme)
                })
                .inner
            {
                // Rounded within the range: the cast is exact.
                values.set(def.id, ParamValue::Int(value.round() as i64));
            }
            hint(ui);
        }
        ParamKind::Bool { default } => {
            let mut value = values.bool(def.id).unwrap_or(*default);
            if widgets::toggle(ui, theme, &mut value).changed() {
                values.set(def.id, ParamValue::Bool(value));
            }
            hint(ui);
        }
        ParamKind::Choice { options, default } => {
            let current = values.choice(def.id).unwrap_or(default).to_owned();
            let shown = options
                .iter()
                .find(|o| o.id == current)
                .map(|o| texts.t(&label(o.label)))
                .unwrap_or_default();
            // A list remembers its height: another number of choices, in
            // another format, is another list.
            egui::ComboBox::from_id_salt(("export.option", def.id, options.len()))
                .width(wide)
                .height(240.0)
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for choice in *options {
                        let name = texts.t(&label(choice.label));
                        if ui.selectable_label(current == choice.id, name).clicked() {
                            values.set(def.id, ParamValue::Choice(choice.id.to_owned()));
                        }
                    }
                });
            hint(ui);
        }
        // No export format has a colour option yet.
        ParamKind::Color { .. } => {}
        // A line of text; a secret one (a password) is hidden as it is typed.
        ParamKind::Text { max_len, secret } => {
            let mut value = values.text(def.id).unwrap_or_default().to_owned();
            let field = widgets::field(&mut value, String::new())
                .password(*secret)
                .char_limit(*max_len)
                .desired_width(wide);
            if ui.add(field).changed() {
                values.set(def.id, ParamValue::Text(value));
            }
        }
    });
}

/// The catalog key of the explanation an option shows on its «i» icon
/// (spec 073), by option id.
fn hint_of(id: &str) -> Option<&'static str> {
    match id {
        "compress" => Some("export.pdf_compress_hint"),
        "flatten" => Some("export.pdf_flatten_hint"),
        "password" => Some("export.pdf_password_hint"),
        "tiff_dpi" => Some("export.dpi_hint"),
        "tiff_compression" => Some("export.tiff_compression_hint"),
        "color_profile" => Some("export.pdf_color_hint"),
        "color_space" => Some("export.space_hint"),
        "text_as_paths" => Some("export.svg_text_as_paths_hint"),
        "png_quality" => Some("export.png_quality_hint"),
        "quality" => Some("export.jpeg_quality_hint"),
        "webp_quality" => Some("export.webp_quality_hint"),
        "avif_quality" => Some("export.avif_quality_hint"),
        "jpeg_level" | "webp_level" | "avif_level" | "image_quality" => Some("export.level_hint"),
        "jpeg_color" => Some("export.jpeg_color_hint"),
        "jpeg_progressive" => Some("export.jpeg_progressive_hint"),
        "webp_lossless" => Some("export.lossless_hint"),
        "avif_effort" => Some("export.effort_hint"),
        "png_colors" => Some("export.png_colors_hint"),
        "png_dither" => Some("export.png_dither_hint"),
        "image_resolution" => Some("export.image_resolution_hint"),
        _ => None,
    }
}

/// A small «i» in a circle that shows `hint` on hover.
pub(crate) fn info(ui: &mut egui::Ui, theme: &Theme, hint: String) {
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(16.0), egui::Sense::hover());
    let colour = theme.c("text.secondary");
    let painter = ui.painter();
    painter.circle_stroke(rect.center(), 7.0, egui::Stroke::new(1.2, colour));
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "i",
        egui::FontId::proportional(10.0),
        colour,
    );
    response.on_hover_text(hint);
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use gafira_engine::Registries;
    use gafira_io_image::{AvifExporter, JpegExporter, PngExporter, TiffExporter, WebpExporter};
    use gafira_io_pdf::PdfExporter;
    use gafira_ports::common::UnixTime;
    use gafira_ports::export::{Exporter, PageRenderers};
    use gafira_ports::system::Clock;
    use gafira_render::{FontBook, GraphPageRenderers};
    use gafira_render_cpu::CpuBackend;

    use super::*;
    use crate::editor::tests::engine;
    use crate::format::StartFormat;
    use crate::shell::start;

    struct Zero;

    impl Clock for Zero {
        fn now(&self) -> UnixTime {
            UnixTime(0)
        }

        fn monotonic(&self) -> Duration {
            Duration::ZERO
        }
    }

    /// The renderers the app composes: the graph on the CPU backend, with the
    /// fonts of the theme.
    pub(crate) fn pages() -> Arc<dyn PageRenderers> {
        let mut fonts = FontBook::new();
        for font in gafira_theme::fonts() {
            fonts = fonts.with(font.family, font.bytes);
        }
        Arc::new(GraphPageRenderers::new(
            Box::new(|| Box::new(CpuBackend::new())),
            Arc::new(Zero),
            Arc::new(fonts),
        ))
    }

    /// The registries the app composes: PNG, JPEG, WebP and PDF (spec 039),
    /// SVG (spec 074) and PowerPoint (spec 075).
    pub(crate) fn registries() -> Registries {
        let mut registries = Registries::new();
        for exporter in [
            Arc::new(PngExporter::new()) as Arc<dyn Exporter>,
            Arc::new(JpegExporter::new()),
            Arc::new(WebpExporter::new()),
            Arc::new(AvifExporter::new()),
            Arc::new(TiffExporter::new()),
            Arc::new(PdfExporter::new()),
            Arc::new(gafira_io_pdf::poster::PosterExporter::new()),
            Arc::new(gafira_io_svg::SvgExporter::new()),
            Arc::new(gafira_io_pptx::PptxExporter::new()),
            Arc::new(gafira_io_xlsx::XlsxExporter::new()),
        ] {
            registries
                .formats
                .register_exporter(exporter)
                .expect("the exporters register");
        }
        registries
    }

    /// An engine with a new Redes document of `pages` pages.
    fn document_engine(pages: usize) -> crate::editor::tests::TestEngine {
        let mut engine = engine();
        start(&mut engine, StartFormat::Social).expect("a document");
        for at in 1..pages {
            let size = engine.edit().document().expect("a document").pages()[0].size;
            engine
                .edit()
                .execute(Box::new(gafira_edit::InsertPage::new(
                    at,
                    String::new(),
                    size,
                )))
                .expect("a page");
        }
        engine
    }

    /// The dialog of `engine` on format `id`.
    pub(crate) fn dialog_on(engine: &Gafira, id: &str, page: Option<PageId>) -> Dialog {
        let mut dialog = Dialog::new(formats(engine), page);
        let index = dialog
            .formats
            .iter()
            .position(|format| format.id == id)
            .expect("the format is registered");
        dialog.pick(index);
        dialog
    }

    /// Export settings kept in memory.
    #[derive(Default)]
    struct Kept(std::cell::RefCell<std::collections::HashMap<String, Vec<(String, PresetValue)>>>);

    impl ExportPresets for Kept {
        fn load(&self, format: &str) -> Option<Vec<(String, PresetValue)>> {
            self.0.borrow().get(format).cloned()
        }

        fn save(&self, format: &str, values: Option<Vec<(String, PresetValue)>>) {
            match values {
                Some(values) => self.0.borrow_mut().insert(format.to_owned(), values),
                None => self.0.borrow_mut().remove(format),
            };
        }
    }

    // S74-03: «Recordar esta configuración» keeps a format's settings, not
    // its password, and the next dialog opens with them; off, it forgets.
    #[test]
    fn s74_03_the_settings_of_a_format_are_kept() {
        let engine = document_engine(1);
        let kept = Kept::default();
        let mut dialog = dialog_on(&engine, "pdf", None).with_presets(&kept);
        assert!(!dialog.remember);
        dialog.values.set("compress", ParamValue::Bool(true));
        dialog
            .values
            .set("color_profile", ParamValue::Choice("cmyk".to_owned()));
        dialog
            .values
            .set("password", ParamValue::Text("secreto".to_owned()));
        dialog.remember = true;
        let (format, values) = dialog.preset().expect("a format");
        kept.save(&format, values);
        let saved = kept.load("pdf").expect("kept");
        assert!(
            saved.iter().all(|(id, _)| id != "password"),
            "never the password"
        );
        let again = Dialog::new(formats(&engine), None).with_presets(&kept);
        let index = again
            .formats
            .iter()
            .position(|f| f.id == "pdf")
            .expect("pdf");
        let mut again = again;
        again.pick(index);
        assert!(again.remember);
        assert_eq!(again.values.bool("compress"), Some(true));
        assert_eq!(again.values.choice("color_profile"), Some("cmyk"));
        assert_eq!(again.values.text("password"), Some(""));
        again.remember = false;
        let (format, values) = again.preset().expect("a format");
        kept.save(&format, values);
        assert!(kept.load("pdf").is_none(), "forgotten");
    }

    /// The text of `code`, drawn in `placement`, in the exported `image`.
    fn scanned(
        image: &image::DynamicImage,
        code: &gafira_doc::QrNode,
        placement: &gafira_doc::Placement,
    ) -> Option<String> {
        let drawing = gafira_qr::draw(code).expect("drawn");
        let (k, (x0, y0)) = drawing.fit(placement.w, placement.h).expect("a box");
        let grey = image.to_luma8();
        let px = |v: f64, most: u32| (v.max(0.0) as u32).min(most - 1);
        gafira_testkit::qr::read(drawing.size as usize, |x, y| {
            let (x, y) = (placement.x + x0 + x * k, placement.y + y0 + y * k);
            grey.get_pixel(px(x, grey.width()), px(y, grey.height()))[0]
        })
    }

    // Spec 169, V20: what the vector operations make is saved, opened again
    // and exported with the same surfaces, holes and open pieces.
    #[test]
    fn s169_v20_the_pieces_are_saved_and_exported() {
        use crate::vector_ops::{VectorOp, plan};
        use gafira_doc::{NodeKind, PatternKind, Placement, ShapeGeometry, ShapeNode};
        use gafira_edit::NodeSpec;
        let dir = std::env::temp_dir().join(format!("gafira-s169-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let mut engine =
            crate::editor::tests::engine_over(Arc::new(gafira_format::GafRepository::default()));
        start(&mut engine, StartFormat::Social).expect("a document");
        let colour = |hex| crate::colors::gradient(hex, hex, 0.0).stops[0].color;
        let shape = |geometry, hex, at: (f64, f64, f64)| {
            let mut shape = ShapeNode::new(geometry);
            shape.fill = Some(colour(hex));
            let at = Placement::new(at.0, at.1, at.2, at.2);
            NodeSpec::new(NodeKind::Shape(shape), at)
        };
        let mut painted = shape(ShapeGeometry::Rect, 0x0018_243b, (100.0, 100.0, 300.0));
        painted.placement.rotation_deg = 20.0;
        if let NodeKind::Shape(shape) = &mut painted.kind {
            shape.gradient = Some(crate::colors::gradient(0x0018_243b, 0x00ff_6b57, 40.0));
            shape.pattern = Some(Box::new(gafira_doc::ShapePattern::new(
                PatternKind::Isometric,
                colour(0x00ff_ffff),
            )));
        }
        let page = engine.edit().document().expect("a document").pages()[0].id;
        let round = ShapeGeometry::Ellipse;
        let specs = vec![
            painted,
            shape(round.clone(), 0x003f_bfa9, (260.0, 160.0, 260.0)),
            shape(round.clone(), 0x00ff_6b57, (600.0, 100.0, 300.0)),
            shape(round.clone(), 0x003f_bfa9, (670.0, 170.0, 160.0)),
            shape(round.clone(), 0x0018_243b, (200.0, 600.0, 300.0)),
            shape(ShapeGeometry::Rect, 0x003f_bfa9, (350.0, 500.0, 400.0)),
        ];
        let first = engine.edit().document().expect("a document").next_id();
        let insert = gafira_edit::InsertNodes::new(page, None, 0, specs);
        engine.edit().execute(Box::new(insert)).expect("shapes");
        for (at, op) in [
            (0, VectorOp::Fracture),
            (2, VectorOp::Difference),
            (4, VectorOp::Cut),
        ] {
            let nodes = [first + at, first + at + 1].map(gafira_doc::NodeId::new);
            let document = engine.edit().document().expect("a document");
            let on = document.page(page).expect("the page");
            // A gradient alone is opaque too; the pattern goes with it.
            let made = plan(on, &nodes, op).expect("a plan");
            let (command, _) = made.command(on, document.next_id()).expect("a command");
            engine.edit().execute(command).expect("it runs");
        }
        let before = engine.edit().document().expect("a document");
        let path = dir.join("pieces.gaf");
        engine.projects().save_as(&path).expect("saves");
        engine.projects().new_document().expect("another document");
        engine.projects().open(&path).expect("opens");
        assert_eq!(*engine.edit().document().expect("a document"), *before);

        let file = |engine: &mut Gafira, id: &str| {
            let dialog = dialog_on(engine, id, None);
            let path = dir.join(format!("pieces.{id}"));
            export_to(engine, &dialog, &path).expect(id);
            std::fs::read(&path).expect("the file")
        };
        let png = image::load_from_memory(&file(&mut engine, "png")).expect("an image");
        let png = png.to_rgba8();
        // The hole of the ring, and beside the open arcs where a side that
        // closes them would be.
        for (x, y) in [(750, 250), (425, 750)] {
            assert_eq!(png.get_pixel(x, y).0, [255; 4], "{x}, {y} is empty");
        }
        let svg = file(&mut engine, "svg");
        {
            use resvg::{tiny_skia, usvg};
            let text = String::from_utf8_lossy(&svg);
            assert!(!text.contains("<image"), "vectors only");
            let tree = usvg::Tree::from_data(&svg, &usvg::Options::default()).expect("an SVG");
            let (w, h) = png.dimensions();
            let mut pixmap = tiny_skia::Pixmap::new(w, h).expect("a size");
            pixmap.fill(tiny_skia::Color::WHITE);
            let scale = w as f32 / tree.size().width();
            let at = tiny_skia::Transform::from_scale(scale, scale);
            resvg::render(&tree, at, &mut pixmap.as_mut());
            let apart = png
                .pixels()
                .zip(pixmap.data().chunks(4))
                .filter(|(a, b)| (0..3).any(|k| a.0[k].abs_diff(b[k]) > 60))
                .count();
            assert!(apart < 600, "{apart} px differ");
        }
        let pdf = file(&mut engine, "pdf");
        assert!(pdf.starts_with(b"%PDF"));
        if std::env::var_os("GAFIRA_KEEP_EXPORTS").is_none() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    // S80-12: a QR code with shapes, a gradient and a logo goes out in every
    // format of the app, from the engine, and the files are read back.
    #[test]
    fn s80_12_a_qr_code_exports_in_every_format() {
        use gafira_doc::{QrBody, QrEyeBall, QrEyeFrame, QrFill, QrLogo};
        let dir = std::env::temp_dir().join(format!("gafira-s80-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let logo = dir.join("logo.png");
        image::RgbaImage::from_pixel(32, 24, image::Rgba([220, 40, 40, 255]))
            .save(&logo)
            .expect("a png");
        let store = Arc::new(gafira_assets::FsStore::new(dir.join("store")));
        let mut engine =
            crate::editor::tests::engine_with(Arc::new(crate::editor::tests::Nothing), store);
        start(&mut engine, StartFormat::Social).expect("a document");
        let asset = engine.assets().import(&logo).expect("imports");
        let text = "https://example.com/gafira?qr=1";
        let mut code = crate::qr::fresh();
        code.content = gafira_doc::QrContent::Url {
            url: text.to_owned(),
        };
        code.style.body = QrBody::FluidCorners;
        code.style.eye_frame = QrEyeFrame::Leaf;
        code.style.eye_ball = QrEyeBall::Flower;
        code.style.fill = QrFill::Gradient(crate::colors::gradient(0x0018_243b, 0x004a_2c82, 90.0));
        code.logo = Some(QrLogo {
            asset,
            natural: (32, 24),
            share: 0.22,
            clear_behind: true,
        });
        let document = engine.edit().document().expect("a document");
        let page = &document.pages()[0];
        let size = page.size.to_px(document.dpi()).expect("px");
        let spec = crate::qr::spec(code.clone(), (size.width(), size.height()), None);
        let placement = spec.placement;
        engine
            .edit()
            .execute(Box::new(gafira_edit::InsertNodes::new(
                page.id,
                None,
                0,
                vec![spec],
            )))
            .expect("the code");
        for id in ["png", "pdf", "svg", "pptx"] {
            let dialog = dialog_on(&engine, id, None);
            let path = dir.join(format!("code.{id}"));
            export_to(&mut engine, &dialog, &path).expect(id);
            let bytes = std::fs::read(&path).expect("the file");
            match id {
                "png" | "jpeg" => {
                    let image = image::load_from_memory(&bytes).expect("an image");
                    assert_eq!(
                        scanned(&image, &code, &placement).as_deref(),
                        Some(text),
                        "{id}"
                    );
                }
                "webp" => assert_eq!(&bytes[8..12], b"WEBP"),
                "avif" => assert_eq!(&bytes[4..12], b"ftypavif"),
                "pdf" => assert!(bytes.starts_with(b"%PDF")),
                "svg" => {
                    use resvg::{tiny_skia, usvg};
                    let options = usvg::Options::default();
                    let tree = usvg::Tree::from_data(&bytes, &options).expect("an SVG");
                    let side = tree.size().to_int_size();
                    let mut pixmap =
                        tiny_skia::Pixmap::new(side.width(), side.height()).expect("a size");
                    let at = tiny_skia::Transform::identity();
                    resvg::render(&tree, at, &mut pixmap.as_mut());
                    let image = image::RgbaImage::from_raw(
                        side.width(),
                        side.height(),
                        pixmap.data().to_vec(),
                    );
                    let image = image::DynamicImage::from(image.expect("pixels"));
                    assert_eq!(
                        scanned(&image, &code, &placement).as_deref(),
                        Some(text),
                        "svg"
                    );
                }
                _ => assert!(bytes.starts_with(b"PK"), "a package"),
            }
        }
        if std::env::var_os("GAFIRA_KEEP_EXPORTS").is_none() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    // S39-03: `1-3, 5` is pages 1, 2, 3 and 5; spaces do not count and a
    // page named twice goes out once, in document order.
    #[test]
    fn s39_03_a_range_names_its_pages_in_document_order() {
        assert_eq!(parse_range("1-3, 5", 5), Ok(vec![0, 1, 2, 4]));
        assert_eq!(parse_range(" 5 ,1- 2,2", 5), Ok(vec![0, 1, 4]));
        assert_eq!(parse_range("3-3", 3), Ok(vec![2]));
        assert_eq!(parse_range("1,", 1), Ok(vec![0]));
        assert_eq!(parse_range("1-5", 5), Ok(vec![0, 1, 2, 3, 4]));
    }

    // S81-12 to S81-14: a table goes out in every format from the engine:
    // Excel only with tables, the words of the PDF as text, not pixels.
    #[test]
    fn s81_14_a_table_exports_in_every_format() {
        let mut engine = document_engine(1);
        let dir = std::env::temp_dir().join(format!("gafira-s81-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let document = engine.edit().document().expect("a document");
        let dialog = dialog_on(&engine, "xlsx", None);
        assert_eq!(request(&dialog, &document).err(), Some(Refusal::NoTables));
        let page = &document.pages()[0];
        let size = page.size.to_px(document.dpi()).expect("px");
        let texts = Texts::new(gafira_ports::i18n::Locale::Es);
        let spec = crate::table_templates::spec(
            crate::table_templates::Template::Budget.table(&texts),
            (size.width(), size.height()),
            None,
            "Presupuesto".to_owned(),
        );
        engine
            .edit()
            .execute(Box::new(gafira_edit::InsertNodes::new(
                page.id,
                None,
                0,
                vec![spec],
            )))
            .expect("the table");
        for id in [
            "png", "jpeg", "webp", "avif", "tiff", "pdf", "svg", "pptx", "xlsx",
        ] {
            let dialog = dialog_on(&engine, id, None);
            let path = dir.join(format!("table.{id}"));
            export_to(&mut engine, &dialog, &path).expect(id);
            let bytes = std::fs::read(&path).expect("the file");
            match id {
                "svg" => {
                    let svg = String::from_utf8(bytes).expect("utf-8");
                    assert!(svg.contains("<text"), "the words are text");
                    assert!(!svg.contains("<image"), "nothing is pixels");
                }
                "pdf" => {
                    let has = |what: &[u8]| bytes.windows(what.len()).any(|w| w == what);
                    assert!(has(b"/ToUnicode"), "the words can be copied");
                    assert!(!has(b"/Subtype /Image") && !has(b"/Subtype/Image"));
                }
                _ => assert!(bytes.len() > 500, "{id}"),
            }
        }
        if std::env::var_os("GAFIRA_KEEP_EXPORTS").is_none() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    // S83-09: every kind of chart goes out in every format from the engine:
    // in the PDF and the SVG, paths and words, no pixels.
    #[test]
    fn s83_09_charts_export_in_every_format() {
        let mut engine = document_engine(1);
        let dir = std::env::temp_dir().join(format!("gafira-s83-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let document = engine.edit().document().expect("a document");
        let page = &document.pages()[0];
        let size = page.size.to_px(document.dpi()).expect("px");
        let texts = Texts::new(gafira_ports::i18n::Locale::Es);
        let (w, h) = (size.width() / 6.0, size.height() / 6.0);
        let specs = crate::chart_templates::TEMPLATES
            .iter()
            .enumerate()
            .map(|(i, template)| {
                let chart = template.chart(&texts);
                let name = template.key.to_owned();
                let room = (size.width(), size.height());
                let mut spec = crate::chart_templates::spec(chart, room, None, name);
                // A grid of six by six, the words in proportion.
                let (col, row) = (f64::from(i as u32 % 6), f64::from(i as u32 / 6));
                let k = w * 0.9 / spec.placement.w;
                spec.placement = gafira_doc::Placement::new(
                    (col + 0.05) * w,
                    (row + 0.05) * h,
                    w * 0.9,
                    h * 0.9,
                );
                if let gafira_doc::NodeKind::Chart(chart) = &mut spec.kind {
                    chart.text.size = (chart.text.size * k).max(1.0);
                    chart.weight *= k;
                }
                spec
            })
            .collect();
        let insert = gafira_edit::InsertNodes::new(page.id, None, 0, specs);
        engine.edit().execute(Box::new(insert)).expect("the charts");
        for id in ["png", "jpeg", "webp", "avif", "tiff", "pdf", "svg", "pptx"] {
            let dialog = dialog_on(&engine, id, None);
            let path = dir.join(format!("charts.{id}"));
            export_to(&mut engine, &dialog, &path).expect(id);
            let bytes = std::fs::read(&path).expect("the file");
            match id {
                "svg" => {
                    let svg = String::from_utf8(bytes).expect("utf-8");
                    assert!(svg.contains("<text"), "the words are text");
                    assert!(!svg.contains("<image"), "nothing is pixels");
                }
                "pdf" => {
                    let has = |what: &[u8]| bytes.windows(what.len()).any(|w| w == what);
                    assert!(has(b"/ToUnicode"), "the words can be copied");
                    assert!(!has(b"/Subtype /Image") && !has(b"/Subtype/Image"));
                }
                _ => assert!(bytes.len() > 500, "{id}"),
            }
        }
        if std::env::var_os("GAFIRA_KEEP_EXPORTS").is_none() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    // S172-05: what moves in «Animar grupo» is drawn apart, each piece where
    // it is on its page.
    #[test]
    fn s172_05_what_moves_between_two_pages_is_drawn_apart() {
        let mut engine = document_engine(2);
        let document = engine.edit().document().expect("a document");
        let ids = [document.pages()[0].id, document.pages()[1].id];
        for (page, x) in ids.into_iter().zip([100.0, 600.0]) {
            // The colour of the page is not part of a piece.
            let ground = gafira_doc::PageBackground::Solid(crate::colors::hex(0x00FF_FFFF));
            let ground = gafira_edit::Property::PageBackground(Some(ground));
            let command = gafira_edit::SetProperty::page(page, ground, None);
            engine.edit().execute(Box::new(command)).expect("set");
            let mut shape = gafira_doc::ShapeNode::new(gafira_doc::ShapeGeometry::Rect);
            shape.fill = Some(gafira_color::Color::Srgb(gafira_color::Rgba::new(
                1.0, 0.0, 0.0, 1.0,
            )));
            let placement = gafira_doc::Placement::new(x, 200.0, 200.0, 100.0);
            let spec = gafira_edit::NodeSpec::new(gafira_doc::NodeKind::Shape(shape), placement);
            let insert = gafira_edit::InsertNodes::new(page, None, 0, vec![spec]);
            engine.edit().execute(Box::new(insert)).expect("inserted");
        }
        let desk = engine.export().desk().expect("a desk");
        let places = crate::page_match::places(&desk, (ids[0], ids[1]), (400, 400));
        assert_eq!(places.len(), 1);
        let (from, to) = places[0];
        assert!((from.left() - 100.0 / 1080.0).abs() < 0.01, "{from:?}");
        assert!((to.left() - 600.0 / 1080.0).abs() < 0.01, "{to:?}");
    }

    // S172-10: the whole way from the design to the file: one slide a page,
    // each with its transition.
    #[test]
    fn s172_10_a_presentation_goes_to_powerpoint_with_its_transitions() {
        use gafira_doc::{PageTransition, TransitionKind};
        let kinds = TransitionKind::ALL;
        let mut engine = document_engine(kinds.len() + 1);
        let document = engine.edit().document().expect("a document");
        for (page, kind) in document.pages()[1..].iter().zip(kinds) {
            let change = gafira_edit::Property::PageTransition(Some(PageTransition::new(kind)));
            let command = gafira_edit::SetProperty::page(page.id, change, None);
            engine.edit().execute(Box::new(command)).expect("set");
        }
        let dir = std::env::temp_dir().join(format!("gafira-s172-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let path = dir.join("transitions.pptx");
        let dialog = dialog_on(&engine, "pptx", None);
        export_to(&mut engine, &dialog, &path).expect("the export");
        // What each slide holds is checked where it is written.
        let bytes = std::fs::read(&path).expect("the file");
        let last = format!("ppt/slides/slide{}.xml", kinds.len() + 1);
        assert!(bytes.windows(last.len()).any(|w| w == last.as_bytes()));
        if std::env::var_os("GAFIRA_KEEP_EXPORTS").is_none() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    // S39-03: an empty range, page 0, a page past the last one, a reversed
    // range or a word is refused, with why.
    #[test]
    fn s39_03_a_wrong_range_is_refused_with_its_reason() {
        assert_eq!(parse_range("", 3), Err(RangeError::Empty));
        assert_eq!(parse_range(" , ", 3), Err(RangeError::Empty));
        assert_eq!(parse_range("0", 3), Err(RangeError::OutOfRange));
        assert_eq!(parse_range("4", 3), Err(RangeError::OutOfRange));
        assert_eq!(parse_range("2-4", 3), Err(RangeError::OutOfRange));
        assert_eq!(parse_range("3-1", 3), Err(RangeError::OutOfRange));
        assert_eq!(
            parse_range("99999999999999999999999", 3),
            Err(RangeError::OutOfRange)
        );
        for syntax in ["a", "1-", "-2", "1-2-3", "+1", "1.5", "1 2"] {
            assert_eq!(parse_range(syntax, 3), Err(RangeError::Syntax), "{syntax}");
        }
    }

    // S39-04: the pages of the dialog reach the request: all of them, the
    // current one (or the first when it went away) or the range.
    #[test]
    fn s39_04_the_pages_of_the_dialog_reach_the_request() {
        let mut engine = document_engine(4);
        let document = engine.edit().document().expect("a snapshot");
        let ids: Vec<PageId> = document.pages().iter().map(|p| p.id).collect();
        let mut dialog = dialog_on(&engine, "png", Some(ids[2]));
        let pages = |dialog: &Dialog| match request(dialog, &document).map(|r| r.scope) {
            Ok(ExportScope::Pages(pages)) => Ok(pages),
            Ok(other) => panic!("{other:?}"),
            Err(refusal) => Err(refusal),
        };
        assert_eq!(pages(&dialog), Ok(vec![ids[2]]), "the current page");
        dialog.page = Some(PageId::new(999));
        assert_eq!(pages(&dialog), Ok(vec![ids[0]]), "the first when gone");
        dialog.choose_pages(Pages::All);
        assert_eq!(pages(&dialog), Ok(ids.clone()));
        dialog.choose_pages(Pages::Range);
        dialog.range = "4, 1-2".to_owned();
        assert_eq!(pages(&dialog), Ok(vec![ids[0], ids[1], ids[3]]));
        dialog.range = "5".to_owned();
        assert_eq!(
            pages(&dialog),
            Err(Refusal::Range(RangeError::OutOfRange)),
            "a page past the last one cannot export"
        );
    }

    // S56-04 (FD-02 b): a hidden page is left out of «Todas» and of a
    // range, which still counts it; hidden alone, nothing is exported.
    #[test]
    fn s56_04_hidden_pages_are_not_exported() {
        let mut engine = document_engine(4);
        let ids: Vec<PageId> = engine
            .edit()
            .document()
            .expect("a snapshot")
            .pages()
            .iter()
            .map(|p| p.id)
            .collect();
        engine
            .edit()
            .execute(Box::new(gafira_edit::SetProperty::page(
                ids[1],
                gafira_edit::Property::PageHidden(true),
                None,
            )))
            .expect("hidden");
        let document = engine.edit().document().expect("a snapshot");
        let mut dialog = dialog_on(&engine, "png", Some(ids[1]));
        dialog.choose_pages(Pages::All);
        assert_eq!(scope(&dialog, &document), Ok(vec![ids[0], ids[2], ids[3]]));
        dialog.choose_pages(Pages::Range);
        dialog.range = "1-3".to_owned();
        assert_eq!(scope(&dialog, &document), Ok(vec![ids[0], ids[2]]));
        dialog.choose_pages(Pages::Current);
        assert_eq!(scope(&dialog, &document), Err(Refusal::Nothing));
    }

    // S175-01: a TIFF goes out at 300 dots per inch unless another is chosen,
    // the design at its size on paper: the pixels change, the inches do not.
    #[test]
    fn s175_01_a_tiff_is_drawn_at_its_resolution() {
        use gafira_io_image as io;
        let mut engine = document_engine(1);
        let document = engine.edit().document().expect("a snapshot");
        let page = &document.pages()[0];
        let inches = pixels(page, &document, 1.0).expect("a size").0 as f64 / 96.0;
        let dir = std::env::temp_dir().join(format!("gafira-s175-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let mut dialog = dialog_on(&engine, "tiff", None);
        let set = |dialog: &mut Dialog, id: &'static str, choice: &str| {
            dialog.values.set(id, ParamValue::Choice(choice.to_owned()));
        };
        assert_eq!(dialog.values.choice(io::TIFF_DPI).unwrap_or("300"), "300");
        for dpi in [None, Some("72"), Some("120"), Some("240")] {
            if let Some(dpi) = dpi {
                set(&mut dialog, io::TIFF_DPI, dpi);
            }
            let path = dir.join("cartel.tif");
            export_to(&mut engine, &dialog, &path).expect("exported");
            let bytes = std::fs::read(&path).expect("the file");
            assert_eq!(&bytes[..4], b"II*\0");
            let dpi: f64 = dpi.unwrap_or("300").parse().expect("a number");
            let scale = io::drawn_scale(&dialog.values, document.dpi());
            let (width, _) = pixels(page, &document, scale).expect("a size");
            assert_eq!(width as f64, (inches * dpi).round(), "{dpi}");
        }
        let _ = std::fs::remove_dir_all(&dir);
        // What does not apply is not asked for.
        assert!(!applies(io::TIFF_DPI_CUSTOM, &dialog.values));
        assert!(applies(TRANSPARENT, &dialog.values));
        set(&mut dialog, io::TIFF_DPI, "custom");
        set(&mut dialog, io::COLOR_SPACE, "cmyk");
        assert!(applies(io::TIFF_DPI_CUSTOM, &dialog.values));
        assert!(!applies(TRANSPARENT, &dialog.values));
        // Both extensions are TIFF.
        let format = dialog.format().expect("TIFF").clone();
        let kept = with_extension(PathBuf::from("a.tiff"), &format);
        assert_eq!(kept, PathBuf::from("a.tiff"));
        let added = with_extension(PathBuf::from("a"), &format);
        assert_eq!(added, PathBuf::from("a.tif"));
    }

    // S39-04: the options of the schema reach the request, and those the
    // format lacks do not; the PDF keeps its resolution of 2×.
    #[test]
    fn s39_04_the_options_come_from_the_schema_of_the_format() {
        let mut engine = document_engine(2);
        let document = engine.edit().document().expect("a snapshot");
        let mut dialog = dialog_on(&engine, "png", None);
        assert_eq!(
            dialog.formats.iter().map(|f| f.id).collect::<Vec<_>>(),
            [
                "png", "jpeg", "webp", "avif", "tiff", "pdf", "svg", "pptx", "xlsx"
            ]
        );
        dialog.values.set(SCALE, ParamValue::Float(3.0));
        dialog.values.set(TRANSPARENT, ParamValue::Bool(true));
        let png = request(&dialog, &document).expect("a request");
        assert_eq!(png.format_id, "png");
        assert_eq!(png.options.float(SCALE), Some(3.0));
        assert_eq!(png.options.bool(TRANSPARENT), Some(true));

        let jpeg_index = dialog.formats.iter().position(|f| f.id == "jpeg").unwrap();
        dialog.pick(jpeg_index);
        let jpeg = request(&dialog, &document).expect("a request");
        assert_eq!(jpeg.format_id, "jpeg");
        assert_eq!(jpeg.options.choice("quality"), Some("high"));
        assert_eq!(jpeg.options.float(SCALE), Some(1.0), "back to the default");
        assert_eq!(jpeg.options.bool(TRANSPARENT), None, "JPEG has none");
        dialog.values.set(TRANSPARENT, ParamValue::Bool(true));
        assert_eq!(
            request(&dialog, &document)
                .unwrap()
                .options
                .bool(TRANSPARENT),
            None,
            "an option outside the schema is not sent"
        );

        let pdf = dialog_on(&engine, "pdf", None);
        let request = request(&pdf, &document).expect("a request");
        assert_eq!(request.options.float(SCALE), Some(2.0));
        let all: Vec<PageId> = document.pages().iter().map(|p| p.id).collect();
        assert_eq!(
            request.scope,
            ExportScope::Pages(all),
            "a PDF has every page"
        );
    }

    // S89-03: a text with effects is drawn in every format, and its words
    // stay text in SVG and PDF, also with no inside.
    #[test]
    fn s89_03_a_text_with_effects_exports_in_every_format() {
        use gafira_doc::{NodeKind, Placement, SpanStyle, TextEffect, TextEffectKind, TextNode};
        let dir = std::env::temp_dir().join(format!("gafira-ui-effects-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let style = SpanStyle {
            font: "Inter".to_owned(),
            size: 60.0,
            color: crate::colors::hex(0x18_24_3B),
            bold: true,
            italic: false,
            gradient: None,
        };
        for kind in TextEffectKind::ALL {
            let mut engine = document_engine(1);
            let document = engine.edit().document().expect("a snapshot");
            let page = document.pages()[0].id;
            let mut text = TextNode::plain("Hola", &style);
            text.effects = vec![TextEffect::new(kind)];
            let place = Placement::new(40.0, 40.0, 300.0, 120.0);
            let spec = gafira_edit::NodeSpec::new(NodeKind::Text(text), place);
            let insert = gafira_edit::InsertNodes::new(page, None, 0, vec![spec]);
            engine.edit().execute(Box::new(insert)).expect("the text");
            for id in ["png", "pdf", "svg", "pptx"] {
                let dialog = dialog_on(&engine, id, None);
                let path = dir.join(format!("text.{id}"));
                export_to(&mut engine, &dialog, &path).expect(id);
                let bytes = std::fs::read(&path).expect("the file");
                match id {
                    "svg" => {
                        let svg = String::from_utf8(bytes).expect("utf-8");
                        assert!(svg.contains("<text"), "{kind:?}");
                    }
                    "pdf" => {
                        let has = |what: &[u8]| bytes.windows(what.len()).any(|w| w == what);
                        assert!(has(b"/Font"), "{kind:?}");
                    }
                    _ => assert!(!bytes.is_empty()),
                }
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // S164-05: the advanced level shows what each quality means, also for
    // settings kept by a version without it; the exporters know them all.
    #[test]
    fn s164_05_the_level_follows_the_quality() {
        let engine = document_engine(1);
        let mut jpeg = dialog_on(&engine, "jpeg", None);
        assert_eq!(jpeg.values.int("jpeg_level"), Some(92));
        let low = ParamValue::Choice("low".to_owned());
        jpeg.values.set("quality", low);
        jpeg.follow_quality();
        assert_eq!(jpeg.values.int("jpeg_level"), Some(60));
        jpeg.values
            .set("quality", ParamValue::Choice("custom".to_owned()));
        jpeg.values.set("jpeg_level", ParamValue::Int(33));
        jpeg.follow_quality();
        assert_eq!(jpeg.values.int("jpeg_level"), Some(33), "its own");

        let kept = Kept::default();
        let old = vec![(
            "webp_quality".to_owned(),
            PresetValue::Choice("medium".to_owned()),
        )];
        kept.save("webp", Some(old));
        let mut webp = Dialog::new(formats(&engine), None).with_presets(&kept);
        assert!(applies("webp_level", &webp.values));
        let at = webp.formats.iter().position(|f| f.id == "webp").unwrap();
        webp.pick(at);
        assert_eq!(webp.values.bool("webp_lossless"), Some(false));
        assert_eq!(webp.values.int("webp_level"), Some(80));
        for format in formats(&engine) {
            for def in format.schema.params() {
                if let Some(over) = quality_over(def.id) {
                    assert!(format.schema.get(over).is_some(), "{over}");
                    assert!(advanced(def.id));
                }
            }
        }
    }

    // S164-11: the weight is that of the file the export writes.
    #[test]
    fn s164_11_the_weight_is_that_of_the_file() {
        let dir = std::env::temp_dir().join(format!("gafira-ui-weight-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let mut engine = document_engine(1);
        let document = engine.edit().document().expect("a snapshot");
        let desk = engine.export().desk().expect("a desk");
        for id in ["png", "jpeg", "webp", "pdf", "svg", "pptx"] {
            let dialog = dialog_on(&engine, id, None);
            let path = dir.join(format!("page.{id}"));
            export_to(&mut engine, &dialog, &path).expect(id);
            let file = std::fs::metadata(&path).expect("the file").len();
            let request = request(&dialog, &document).expect("a request");
            let weight = desk.weigh(&request, &CancelToken::new()).expect("weighed");
            // A PDF carries a date and an id of its own.
            assert!(
                weight.abs_diff(file) <= if id == "pdf" { 64 } else { 0 },
                "{id}"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // S39-04: the pages follow the format until the person chose them.
    #[test]
    fn s39_04_the_pages_follow_the_format_until_they_are_chosen() {
        let engine = document_engine(1);
        let mut dialog = dialog_on(&engine, "png", None);
        assert_eq!(dialog.pages, Pages::Current);
        let pdf = dialog.formats.iter().position(|f| f.id == "pdf").unwrap();
        dialog.pick(pdf);
        assert_eq!(dialog.pages, Pages::All, "PDF");
        dialog.choose_pages(Pages::Current);
        dialog.pick(0);
        dialog.pick(pdf);
        assert_eq!(dialog.pages, Pages::Current, "chosen");
    }

    // S39-06: the size in pixels is the page by the scale, rounded.
    #[test]
    fn s39_06_the_pixel_size_is_the_page_by_the_scale() {
        let mut engine = document_engine(1);
        let document = engine.edit().document().expect("a snapshot");
        let page = &document.pages()[0];
        let one = pixels(page, &document, 1.0).expect("a size");
        assert_eq!(pixels(page, &document, 2.0), Some((one.0 * 2, one.1 * 2)));
        assert_eq!(pixels(page, &document, 0.0), Some((1, 1)), "at least 1");
        assert_eq!(pixels(page, &document, f64::NAN), None);
    }

    #[test]
    fn s30_07_with_extension_adds_the_extension_of_the_format() {
        let engine = document_engine(1);
        let dialog = Dialog::new(formats(&engine), None);
        let format = |id: &str| {
            dialog
                .formats
                .iter()
                .find(|format| format.id == id)
                .expect("a format")
                .clone()
        };
        assert_eq!(
            with_extension("/w/cartel".into(), &format("pdf")),
            PathBuf::from("/w/cartel.pdf")
        );
        assert_eq!(
            with_extension("/w/cartel.PNG".into(), &format("png")),
            PathBuf::from("/w/cartel.PNG")
        );
        assert_eq!(
            with_extension("/w/cartel".into(), &format("jpeg")),
            PathBuf::from("/w/cartel.jpg")
        );
        assert_eq!(
            with_extension("/w/cartel.jpeg".into(), &format("jpeg")),
            PathBuf::from("/w/cartel.jpeg")
        );
    }

    // S30-07, S39-08: the app's engine writes PNG, JPEG, WebP and PDF of the
    // open document to the chosen paths; the temporary files go away.
    #[test]
    fn s39_08_the_engine_of_the_app_writes_every_format() {
        let mut engine = document_engine(1);
        let dir = std::env::temp_dir().join(format!("gafira-ui-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let outputs: Vec<(&str, PathBuf, &[u8])> = vec![
            ("png", dir.join("cartel.png"), b"\x89PNG"),
            ("jpeg", dir.join("cartel.jpg"), &[0xFF, 0xD8, 0xFF]),
            ("webp", dir.join("cartel.webp"), b"RIFF"),
            ("avif", dir.join("cartel.avif"), b"\0\0\0"),
            ("pdf", dir.join("cartel.pdf"), b"%PDF-"),
        ];
        let result: Result<(), EngineError> = outputs.iter().try_for_each(|(id, path, _)| {
            let dialog = dialog_on(&engine, id, None);
            export_to(&mut engine, &dialog, path)
        });
        let written: Vec<_> = outputs
            .iter()
            .map(|(_, path, _)| std::fs::read(path))
            .collect();
        let left: Vec<_> = std::fs::read_dir(&dir)
            .map(|entries| entries.filter_map(Result::ok).map(|e| e.path()).collect())
            .unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        result.expect("every export runs");
        for ((id, _, signature), bytes) in outputs.iter().zip(written) {
            assert!(bytes.expect(id).starts_with(signature), "{id}");
        }
        assert_eq!(left.len(), outputs.len(), "no temporary is left: {left:?}");
    }

    // S30-07: the notice of a finished export is the brand's.
    #[test]
    fn s30_07_the_notice_and_the_dialog_texts_exist() {
        let texts = Texts::new(gafira_ports::i18n::Locale::Es);
        assert_eq!(
            texts.t(&gafira_doc::msg!("export.done")),
            "Tu diseño está listo para compartir"
        );
        assert_eq!(
            texts.t(&gafira_doc::msg!("export.show_in_folder")),
            "Mostrar en carpeta"
        );
        assert_eq!(
            failure(&EngineError::ExportNotAllowed),
            gafira_doc::msg!("export.not_allowed")
        );
        assert_eq!(
            failure(&EngineError::UnknownFormat),
            gafira_doc::msg!("export.failed")
        );
    }

    /// Wait, without a window, for `running` to end.
    fn finish(running: &mut Running) -> Outcome {
        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(outcome) = running.poll() {
                return outcome;
            }
            assert!(std::time::Instant::now() < deadline, "the export ends");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    // S35-04: the export runs on its own thread: `spawn` returns at once,
    // the progress reaches 1 and the PDF appears; the window is woken. The
    // running export knows its file, for «Mostrar en carpeta» (S39-07).
    #[test]
    fn s35_04_the_export_runs_off_the_window_thread() {
        let mut engine = document_engine(1);
        let dir = std::env::temp_dir().join(format!("gafira-ui-bg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let pdf = dir.join("cartel.pdf");
        let dialog = dialog_on(&engine, "pdf", None);
        let job = prepare(&mut engine, &dialog, pdf.clone()).expect("prepares");
        let woken = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = Arc::clone(&woken);
        let window = std::thread::current().id();
        let mut running = spawn(
            job,
            Arc::new(move || {
                assert_ne!(std::thread::current().id(), window, "not the window thread");
                count.fetch_add(1, Ordering::Relaxed);
            }),
        );
        assert_eq!(running.path(), pdf.as_path());
        let outcome = finish(&mut running);
        let bytes = std::fs::read(&pdf);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(matches!(outcome, Outcome::Done));
        assert!(bytes.expect("the PDF").starts_with(b"%PDF-"));
        assert!((running.fraction() - 1.0).abs() < f32::EPSILON);
        assert!(
            woken.load(Ordering::Relaxed) >= 2,
            "progress and the end wake it"
        );
    }

    // S171-11: PowerPoint takes a text on a path as shapes, its words not
    // among the texts of the slide; the document stays as it is.
    #[test]
    fn s171_11_a_text_on_a_path_goes_to_powerpoint_as_shapes() {
        let mut engine = document_engine(1);
        let document = engine.edit().document().expect("a document");
        let page = document.pages()[0].id;
        let style = gafira_doc::SpanStyle {
            font: "Inter".to_owned(),
            size: 60.0,
            color: gafira_color::Color::Srgb(gafira_color::Rgba::new(0.0, 0.0, 1.0, 1.0)),
            bold: false,
            italic: false,
            gradient: None,
        };
        let mut text = gafira_doc::TextNode::plain("Sobre la curva", &style);
        text.path = Some(Box::new(gafira_doc::TextPath::new(
            gafira_doc::ShapePath::new(vec![
                gafira_doc::PathCommand::MoveTo([0.0, 1.0]),
                gafira_doc::PathCommand::QuadTo([0.5, -1.0], [1.0, 1.0]),
            ]),
        )));
        let spec = gafira_edit::NodeSpec::new(
            gafira_doc::NodeKind::Text(text),
            gafira_doc::Placement::new(10.0, 10.0, 400.0, 100.0),
        );
        let insert = gafira_edit::InsertNodes::new(page, None, 0, vec![spec]);
        engine.edit().execute(Box::new(insert)).expect("inserted");
        let before = engine.edit().document().expect("a document");
        let dir = std::env::temp_dir().join(format!("gafira-ui-path-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let file = dir.join("curva.pptx");
        let dialog = dialog_on(&engine, "pptx", None);
        let job = prepare(&mut engine, &dialog, file.clone()).expect("prepares");
        let mut running = spawn(job, Arc::new(|| {}));
        let outcome = finish(&mut running);
        let bytes = std::fs::read(&file);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(matches!(outcome, Outcome::Done));
        assert!(bytes.expect("the slides").starts_with(b"PK"));
        assert_eq!(engine.edit().document().expect("a document"), before);
    }

    // S35-05: «Cancelar» ends the export as cancelled and leaves no file.
    #[test]
    fn s35_05_a_cancelled_export_ends_cancelled_without_a_file() {
        let mut engine = document_engine(1);
        let dir = std::env::temp_dir().join(format!("gafira-ui-cancel-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let pdf = dir.join("cartel.pdf");
        let dialog = dialog_on(&engine, "pdf", None);
        let job = prepare(&mut engine, &dialog, pdf.clone()).expect("prepares");
        // Cancelled before the thread looks: deterministic.
        let gate = Arc::new(std::sync::Barrier::new(2));
        let wait = Arc::clone(&gate);
        let first = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let mut running = spawn(
            job,
            Arc::new(move || {
                if first.swap(false, Ordering::Relaxed) {
                    wait.wait();
                }
            }),
        );
        running.cancel();
        gate.wait();
        let outcome = finish(&mut running);
        let left: Vec<_> = std::fs::read_dir(&dir)
            .map(|entries| entries.filter_map(Result::ok).map(|e| e.path()).collect())
            .unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(matches!(outcome, Outcome::Cancelled), "cancelled");
        assert!(left.is_empty(), "no file: {left:?}");
    }

    // S35-06: a thread that dies without an answer is a failure the window
    // shows, never a crash of the window.
    #[test]
    fn s35_06_a_thread_that_panics_is_a_failure() {
        let (sender, receiver) = mpsc::channel::<Result<(), EngineError>>();
        let thread = std::thread::spawn(move || {
            let _keep = sender;
            panic!("a renderer bug");
        });
        let mut running = Running {
            receiver,
            progress: Arc::new(Fraction::new(Box::new(|| {}))),
            cancel: CancelToken::new(),
            thread: Some(thread),
            path: PathBuf::from("cartel.pdf"),
        };
        match finish(&mut running) {
            Outcome::Failed(message, _) => assert_eq!(message, gafira_doc::msg!("export.failed")),
            _ => panic!("a failure"),
        }
    }

    // S35-04: the progress is kept in [0, 1].
    #[test]
    fn s35_04_the_fraction_stays_in_range() {
        let fraction = Fraction::new(Box::new(|| {}));
        fraction.report(f32::NAN);
        assert_eq!(fraction.get(), 0.0);
        fraction.report(1.5);
        assert_eq!(fraction.get(), 1.0);
        fraction.report(0.25);
        assert_eq!(fraction.get(), 0.25);
    }

    /// The engine on one page of `w` × `h` px, and the page.
    fn on_page(w: f64, h: f64) -> (crate::editor::tests::TestEngine, PageId) {
        use gafira_geom::{Length, Unit};
        let mut engine = document_engine(1);
        let size = gafira_doc::PageSize {
            width: Length::new(w, Unit::Px),
            height: Length::new(h, Unit::Px),
        };
        let insert = gafira_edit::InsertPage::new(1, String::new(), size);
        engine.edit().execute(Box::new(insert)).expect("a page");
        let page = engine.edit().document().expect("a document").pages()[1].id;
        (engine, page)
    }

    /// `dialog` with what the window reads of the document each frame.
    fn synced(dialog: &mut Dialog, engine: &mut Gafira) -> Arc<Document> {
        let document = engine.edit().document().expect("a document");
        let sheet = sheet(dialog.page, &document).expect("a page");
        dialog.split.sync(&sheet, "Diseño", None);
        document
    }

    fn names(request: &ExportRequest) -> Vec<String> {
        match &request.scope {
            ExportScope::Pieces { pieces, .. } => pieces.iter().map(|p| p.name.clone()).collect(),
            other => panic!("not pieces: {other:?}"),
        }
    }

    // S177-15: a section grows and the page goes out as a carousel: the
    // pieces are the whole page once, and no element is in two.
    #[test]
    fn s177_15_a_carousel_of_sections_loses_and_repeats_nothing() {
        use gafira_doc::{Placement, ShapeGeometry, ShapeNode, flow};
        let (mut engine, page) = on_page(1080.0, 2700.0);
        let run = |engine: &mut Gafira, command: Box<dyn gafira_edit::Command>| {
            engine.edit().execute(command).expect("applies");
        };
        for (y, h) in [(100.0, 300.0), (700.0, 900.0), (2300.0, 300.0)] {
            let shape = ShapeNode::new(ShapeGeometry::Rect);
            let spec = gafira_edit::NodeSpec::new(
                gafira_doc::NodeKind::Shape(shape),
                Placement::new(100.0, y, 500.0, h),
            );
            run(
                &mut engine,
                Box::new(gafira_edit::InsertNodes::new(page, None, 0, vec![spec])),
            );
        }
        let document = engine.edit().document().expect("a document");
        let on = document.page(page).expect("the page");
        let cuts = [540.0, 2160.0];
        let sections = flow::divided(on, &cuts, &|_| String::new(), document.dpi());
        let edit = gafira_edit::SectionEdit::Set(Some(sections));
        run(
            &mut engine,
            Box::new(gafira_edit::EditSections::new(page, edit)),
        );
        // The first one grows 300 px.
        let id = *on.roots.last().expect("the first element");
        let taller = gafira_edit::Property::Placement(Placement::new(100.0, 100.0, 500.0, 740.0));
        run(
            &mut engine,
            Box::new(gafira_edit::SetProperty::new(page, vec![id], taller, None)),
        );
        let document = engine.edit().document().expect("a document");
        let before = sheet(Some(page), &document).expect("a page");
        assert_eq!(before.size.1, 3000.0);
        let sections = document.page(page).and_then(|p| p.flow.clone());
        let sections = sections.expect("sections");
        assert_eq!(sections.taller(1350.0), [1]);
        let cut = export_split::Cut::At(sections.cuts(1350.0));
        export_split::cut(&mut engine, &before, page, &cut);
        let document = engine.edit().document().expect("a document");
        let after = sheet(Some(page), &document).expect("a page");
        let mut split = Split::default();
        split.sync(&after, "Diseño", Some(&sections));
        let names: Vec<&str> = split.pieces.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Diseño_001", "Diseño_002", "Diseño_003"]);
        let mut end = 0.0;
        for piece in &split.pieces {
            assert_eq!((piece.area.x0, piece.area.x1), (0.0, 1080.0));
            assert_eq!(piece.area.y0, end, "no gap and no overlap");
            end = piece.area.y1;
        }
        assert_eq!(end, 3000.0);
        let on = document.page(page).expect("the page");
        for id in &on.roots {
            let (top, bottom) = flow::span(on, *id).expect("a box");
            let holds = |p: &&export_split::Piece| p.area.y0 <= top && bottom <= p.area.y1;
            assert_eq!(split.pieces.iter().filter(holds).count(), 1);
        }
    }

    // S156-09: the acceptance table of the spec: 6 files, 12 with a
    // horizontal guide, 11 without the first and numbered as they were.
    #[test]
    fn s156_09_the_guides_say_the_files() {
        use crate::guide_panel::{even, set_guides};
        let (mut engine, page) = on_page(6480.0, 1920.0);
        let mut dialog = dialog_on(&engine, "png", Some(page));
        let document = synced(&mut dialog, &mut engine);
        assert!(matches!(
            request(&dialog, &document).expect("a page").scope,
            ExportScope::Pages(_)
        ));
        dialog.split.on = true;
        let none = Err(Refusal::Split(Problem::NoGuides));
        assert_eq!(request(&dialog, &document).map(drop), none);

        set_guides(&mut engine, &even((6480.0, 1920.0), (6, 1)));
        let document = synced(&mut dialog, &mut engine);
        let six = request(&dialog, &document).expect("six pieces");
        assert_eq!(names(&six)[0], "Diseño_01");
        assert_eq!(names(&six).len(), 6);
        let area = dialog.split.pieces[5].area;
        assert_eq!((area.width(), area.height()), (1080.0, 1920.0));

        set_guides(&mut engine, &even((6480.0, 1920.0), (6, 2)));
        let document = synced(&mut dialog, &mut engine);
        assert_eq!(
            names(&request(&dialog, &document).expect("twelve")).len(),
            12
        );
        dialog.split.pieces[0].chosen = false;
        synced(&mut dialog, &mut engine);
        let eleven = names(&request(&dialog, &document).expect("eleven"));
        assert_eq!((eleven.len(), eleven[0].as_str()), (11, "Diseño_02"));
        assert_eq!(eleven[10], "Diseño_12");
        dialog.split.whole = true;
        let whole = names(&request(&dialog, &document).expect("the page too"));
        assert_eq!((whole.len(), whole[11].as_str()), (12, "Diseño"));

        // A format that writes no pieces keeps its pages.
        let pptx = dialog.formats.iter().position(|f| f.id == "pptx");
        dialog.pick(pptx.expect("registered"));
        assert!(!dialog.splits());
    }

    // S156-09: what cannot be written is refused with its reason.
    #[test]
    fn s156_09_wrong_pieces_are_refused() {
        use crate::guide_panel::{even, set_guides};
        let (mut engine, page) = on_page(6480.0, 1920.0);
        set_guides(&mut engine, &even((6480.0, 1920.0), (3, 1)));
        let mut dialog = dialog_on(&engine, "png", Some(page));
        dialog.split.on = true;
        let document = synced(&mut dialog, &mut engine);
        let refused = |dialog: &Dialog| match request(dialog, &document) {
            Err(Refusal::Split(problem)) => Some(problem),
            _ => None,
        };
        dialog.split.pieces[1].name = "DISEÑO_01".to_owned();
        assert_eq!(refused(&dialog), Some(Problem::Names), "without case");
        dialog.split.pieces[1].name = " . ".to_owned();
        assert_eq!(refused(&dialog), Some(Problem::Names), "empty");
        dialog.split.pieces[1].chosen = false;
        assert_eq!(refused(&dialog), None, "it does not go out");
        for piece in &mut dialog.split.pieces {
            piece.chosen = false;
        }
        assert_eq!(refused(&dialog), Some(Problem::NoneChosen));
        dialog.split.pieces[0].chosen = true;
        dialog.split.whole = true;
        dialog.values.set(SCALE, ParamValue::Float(4.0));
        assert_eq!(refused(&dialog), Some(Problem::Large), "the whole page");
        dialog.split.whole = false;
        assert_eq!(refused(&dialog), None, "the piece alone fits");
    }

    // S156-10: the files land in the folder with their names, and nothing
    // there is replaced before the person is told.
    #[test]
    fn s156_10_the_pieces_land_in_their_folder() {
        use crate::guide_panel::{even, set_guides};
        let (mut engine, page) = on_page(300.0, 100.0);
        set_guides(&mut engine, &even((300.0, 100.0), (3, 1)));
        let dir = std::env::temp_dir().join(format!("gafira-ui-pieces-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let mut dialog = dialog_on(&engine, "png", Some(page));
        dialog.split.on = true;
        dialog.split.whole = true;
        let document = synced(&mut dialog, &mut engine);
        assert_eq!(dialog.split_target(&document), None, "no folder yet");
        dialog.split.folder = Some(dir.clone());
        dialog.split.pieces[1].name = "centro v1.2".to_owned();
        let paths = dialog.piece_paths(&document).expect("the files");
        let first = dialog.split.may_write(paths.clone());
        let target = dialog.split_target(&document).expect("a file");
        let result = export_to(&mut engine, &dialog, &target);
        let sizes: Vec<_> = paths
            .iter()
            .map(|path| image::image_dimensions(path).ok())
            .collect();
        let mut left: Vec<String> = std::fs::read_dir(&dir)
            .expect("the folder")
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        let again = dialog.split.may_write(paths.clone());
        let told = dialog.split.may_write(paths);
        dialog.split.pieces[0].name = "Diseño_03".to_owned();
        dialog.split.pieces[2].name = "otra".to_owned();
        let other = dialog.piece_paths(&document).expect("the files");
        let changed = dialog.split.may_write(other);
        let _ = std::fs::remove_dir_all(&dir);
        result.expect("the export runs");
        left.sort();
        assert_eq!(
            left,
            [
                "Diseño.png",
                "Diseño_01.png",
                "Diseño_03.png",
                "centro v1.2.png"
            ]
        );
        let piece = Some((100, 100));
        assert_eq!(sizes, [piece, piece, piece, Some((300, 100))]);
        assert!(first, "nothing there");
        assert!(!again && told, "told once, then it goes on");
        assert!(!changed, "other files are told of again");
    }

    // S156-11: the dialog draws in both states, and «Dividir» with no guides
    // makes them in one undo step.
    // S156-04: the limit the dialog warns of is the one of the formats.
    #[test]
    fn s156_04_the_limit_is_the_one_of_the_formats() {
        assert_eq!(export_split::MOST, gafira_io_image::MAX_SIDE);
    }

    #[test]
    fn s156_11_the_dialog_draws_the_pieces() {
        let (mut engine, page) = on_page(6480.0, 1920.0);
        let theme = Theme::new(gafira_theme::ThemeTokens::embedded().expect("tokens"));
        let texts = Texts::new(gafira_ports::i18n::Locale::Es);
        let ctx = egui::Context::default();
        theme.apply(&ctx);
        let mut dialog = dialog_on(&engine, "png", Some(page));
        dialog.split.on = true;
        for _ in 0..3 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                let answer = show(ctx, &theme, &texts, &mut engine, &mut dialog);
                assert_eq!(answer, Answer::Open);
            });
        }
        assert_eq!(dialog.split.pieces.len(), 1);
        let document = engine.edit().document().expect("a document");
        let before = sheet(dialog.page, &document).expect("a page");
        export_split::cut(&mut engine, &before, page, &export_split::Cut::Even((6, 1)));
        for _ in 0..3 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                show(ctx, &theme, &texts, &mut engine, &mut dialog);
            });
        }
        assert_eq!(dialog.split.action(&texts, None), "Exportar 6 piezas");
        engine.edit().undo().expect("an undo");
        let document = engine.edit().document().expect("a document");
        let guides = document
            .pages()
            .iter()
            .map(|p| p.guides.0.len())
            .sum::<usize>();
        assert_eq!(guides, 0);
    }

    // S156-09: the dialog grows with its pieces and goes back to its size
    // without them (owner report).
    #[test]
    fn s156_09_the_dialog_shrinks_back_without_the_pieces() {
        use crate::guide_panel::{even, set_guides};
        let (mut engine, page) = on_page(1080.0, 1080.0);
        set_guides(&mut engine, &even((1080.0, 1080.0), (3, 3)));
        let theme = Theme::new(gafira_theme::ThemeTokens::embedded().expect("tokens"));
        let texts = Texts::new(gafira_ports::i18n::Locale::Es);
        let ctx = egui::Context::default();
        theme.apply(&ctx);
        let mut dialog = dialog_on(&engine, "png", Some(page));
        let mut height = |on: bool| {
            dialog.split.on = on;
            for _ in 0..6 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 900.0),
                    )),
                    ..egui::RawInput::default()
                };
                let _ = ctx.run(input, |ctx| {
                    show(ctx, &theme, &texts, &mut engine, &mut dialog);
                });
            }
            ctx.memory(|m| m.area_rect(egui::Id::new("export")))
                .expect("the dialog")
                .height()
        };
        let whole = height(false);
        let split = height(true);
        assert!(split > whole + 100.0, "{split} against {whole}");
        let back = height(false);
        assert!((back - whole).abs() < 1.0, "{back} against {whole}");
    }
}
