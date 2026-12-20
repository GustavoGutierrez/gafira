//! «Mockups» in Elementos (spec 151): the built-in collection and the
//! mockups of the installed packages, their previews, the composed picture
//! of each mockup on the canvas, and the inspector of a mockup.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui;
use gafira_doc::timeline::AssetRef;
use gafira_doc::{MockupCategory, MockupFit, MockupNode, MockupSettings};
use gafira_mockup::Descriptor;
use gafira_ports::i18n::Locale;

use crate::bundled_mockups::BUNDLED;
use crate::style::Theme;
use crate::text::Texts;

fn plain(texts: &Texts, key: &'static str) -> String {
    texts.t(&gafira_doc::msg::Message {
        key: gafira_doc::msg::MessageKey(key),
        args: Vec::new(),
    })
}

/// Where a mockup comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    /// One of [`BUNDLED`], by its index.
    Bundled(usize),
    /// A mockup of an installed package: its folder, and the descriptor
    /// and preview paths relative to it.
    Pack {
        dir: PathBuf,
        definition: String,
        preview: Option<String>,
    },
}

/// A mockup of the grid.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) source: Source,
    pub(crate) name_es: String,
    pub(crate) name_en: String,
    /// Words that find it, Spanish and English, lower case.
    pub(crate) words: String,
    pub(crate) category: Option<MockupCategory>,
}

impl Entry {
    /// The name in the language of `texts`.
    pub(crate) fn name(&self, texts: &Texts) -> &str {
        if texts.locale == Locale::En {
            &self.name_en
        } else {
            &self.name_es
        }
    }

    /// Whether `query` (lower case words) finds it and it is of `filter`.
    pub(crate) fn matches(&self, query: &str, filter: Option<MockupCategory>) -> bool {
        filter.is_none_or(|f| self.category == Some(f))
            && query
                .split_whitespace()
                .all(|word| self.words.contains(word))
    }

    /// A key for its preview texture.
    fn key(&self) -> String {
        match &self.source {
            Source::Bundled(i) => format!("bundled {}", BUNDLED.get(*i).map_or("", |b| b.id)),
            Source::Pack {
                dir, definition, ..
            } => format!("{} {definition}", dir.display()),
        }
    }

    /// The bytes of its preview.
    fn preview(&self) -> Option<Vec<u8>> {
        match &self.source {
            Source::Bundled(i) => BUNDLED.get(*i).map(|b| b.preview.to_vec()),
            Source::Pack { dir, preview, .. } => {
                std::fs::read(crate::packs::root_file(dir, preview.as_deref()?)?).ok()
            }
        }
    }
}

/// The category words a search finds, Spanish and English.
fn category_words(category: MockupCategory) -> &'static str {
    match category {
        MockupCategory::Apparel => "apparel indumentaria ropa clothing",
        MockupCategory::Home => "home hogar estilo vida lifestyle",
        MockupCategory::Containers => "containers envases envase container",
        MockupCategory::Packaging => "packaging embalaje empaque",
        MockupCategory::Print => "print impresion impresión",
        MockupCategory::Computers => "computers computadores computadoras",
        MockupCategory::Outdoor => "outdoor exteriores exterior",
    }
}

/// The catalogue key of a category's name.
pub(crate) fn category_key(category: MockupCategory) -> &'static str {
    match category {
        MockupCategory::Apparel => "mockups.apparel",
        MockupCategory::Home => "mockups.home",
        MockupCategory::Containers => "mockups.containers",
        MockupCategory::Packaging => "mockups.packaging",
        MockupCategory::Print => "mockups.print",
        MockupCategory::Computers => "mockups.computers",
        MockupCategory::Outdoor => "mockups.outdoor",
    }
}

/// The built-in mockups as entries.
pub(crate) fn bundled() -> Vec<Entry> {
    BUNDLED
        .iter()
        .enumerate()
        .map(|(index, b)| {
            let category = gafira_mockup::parse(b.descriptor)
                .ok()
                .and_then(|d| d.category().ok());
            let words = format!(
                "{} {} {} {}",
                b.name_es,
                b.name_en,
                b.tags,
                category.map_or("", category_words)
            )
            .to_lowercase();
            Entry {
                source: Source::Bundled(index),
                name_es: b.name_es.to_owned(),
                name_en: b.name_en.to_owned(),
                words,
                category,
            }
        })
        .collect()
}

/// The mockups of the installed packages (S151-10).
pub(crate) fn installed(packs: &[crate::packs::InstalledPack]) -> Vec<Entry> {
    let mut out = Vec::new();
    for pack in packs {
        for asset in &pack.manifest.assets {
            if crate::packs::AssetKind::parse(&asset.kind) != Some(crate::packs::AssetKind::Mockup)
            {
                continue;
            }
            let Some(definition) = asset.definition.clone() else {
                continue;
            };
            let category = crate::packs::root_file(&pack.dir, &definition)
                .and_then(|path| std::fs::read(path).ok())
                .and_then(|bytes| gafira_mockup::parse(&bytes).ok())
                .and_then(|d| d.category().ok());
            let name = asset.name.clone();
            let words = format!(
                "{} {} {} {}",
                name,
                asset.keywords.join(" "),
                asset.tags.join(" "),
                category.map_or("", category_words)
            )
            .to_lowercase();
            out.push(Entry {
                source: Source::Pack {
                    dir: pack.dir.clone(),
                    definition,
                    preview: asset.preview.clone(),
                },
                name_es: name.clone(),
                name_en: name,
                words,
                category,
            });
        }
    }
    out
}

/// The descriptor of `source` and the files it names, by those names.
///
/// # Errors
///
/// What is wrong, for the log: a descriptor that cannot be read or a file
/// that is missing.
/// A descriptor and its files, by path from the root.
pub(crate) type Loaded = (Descriptor, Vec<(String, Vec<u8>)>);

pub(crate) fn load(source: &Source) -> Result<Loaded, String> {
    match source {
        Source::Bundled(index) => {
            let bundled = BUNDLED.get(*index).ok_or("no such mockup")?;
            let descriptor = gafira_mockup::parse(bundled.descriptor).map_err(|e| e.to_string())?;
            let files = bundled
                .files
                .iter()
                .map(|(path, bytes)| ((*path).to_owned(), bytes.to_vec()))
                .collect();
            Ok((descriptor, files))
        }
        Source::Pack {
            dir, definition, ..
        } => {
            let path = crate::packs::root_file(dir, definition).ok_or("an unsafe path")?;
            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
            let descriptor = gafira_mockup::parse(&bytes).map_err(|e| e.to_string())?;
            let mut files = Vec::new();
            for name in descriptor.files() {
                // Paths are relative to the root of the package.
                let path = crate::packs::root_file(dir, name).ok_or("an unsafe path")?;
                let bytes = std::fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
                files.push((name.to_owned(), bytes));
            }
            Ok((descriptor, files))
        }
    }
}

/// A composed picture coming back from its thread.
struct Done {
    key: AssetRef,
    image: Option<egui::ColorImage>,
}

/// The previews of the grid and the composed pictures of the mockups on
/// the canvas, made on threads of their own.
pub(crate) struct Studio {
    previews: HashMap<String, Option<egui::TextureHandle>>,
    pictures: HashMap<AssetRef, egui::TextureHandle>,
    /// The last picture each mockup showed, kept while the next is made.
    last: HashMap<gafira_doc::NodeId, AssetRef>,
    pending: HashSet<AssetRef>,
    failed: HashSet<AssetRef>,
    sender: Sender<Done>,
    receiver: Receiver<Done>,
}

impl Default for Studio {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self {
            previews: HashMap::new(),
            pictures: HashMap::new(),
            last: HashMap::new(),
            pending: HashSet::new(),
            failed: HashSet::new(),
            sender,
            receiver,
        }
    }
}

/// `rgba` (straight 8-bit) as an image for egui.
fn color_image(width: u32, height: u32, rgba: &[u8]) -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], rgba)
}

impl Studio {
    /// The texture of the preview of `entry`, decoded the first time.
    pub(crate) fn preview(
        &mut self,
        ctx: &egui::Context,
        entry: &Entry,
    ) -> Option<egui::TextureId> {
        let key = entry.key();
        let handle = self.previews.entry(key.clone()).or_insert_with(|| {
            let bytes = entry.preview()?;
            let picture = image::load_from_memory(&bytes).ok()?.to_rgba8();
            let image = color_image(picture.width(), picture.height(), picture.as_raw());
            Some(ctx.load_texture(
                format!("mockup preview {key}"),
                image,
                egui::TextureOptions::LINEAR,
            ))
        });
        handle.as_ref().map(egui::TextureHandle::id)
    }

    /// Takes the pictures that are ready.
    pub(crate) fn pump(&mut self, ctx: &egui::Context) {
        while let Ok(done) = self.receiver.try_recv() {
            self.pending.remove(&done.key);
            match done.image {
                Some(image) => {
                    let handle = ctx.load_texture(
                        format!("mockup {:?}", done.key),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    self.pictures.insert(done.key, handle);
                }
                None => {
                    self.failed.insert(done.key);
                }
            }
        }
        // Keep the pictures the mockups show now and the last ones.
        if self.pictures.len() > 64 {
            let kept: HashSet<AssetRef> = self.last.values().copied().collect();
            self.pictures.retain(|key, _| kept.contains(key));
        }
    }

    /// The composed picture of the mockup `node` (S151-07): ready, or
    /// asked for on a thread while its last picture shows. `read` gives the
    /// bytes of an asset.
    pub(crate) fn picture(
        &mut self,
        ctx: &egui::Context,
        node: gafira_doc::NodeId,
        mockup: &MockupNode,
        read: &dyn Fn(AssetRef) -> Option<Vec<u8>>,
    ) -> Option<egui::TextureId> {
        let key = mockup.shown();
        if let Some(handle) = self.pictures.get(&key) {
            self.last.insert(node, key);
            return Some(handle.id());
        }
        if !self.pending.contains(&key) && !self.failed.contains(&key) {
            let mut files: Vec<(AssetRef, Vec<u8>)> = Vec::new();
            for asset in mockup.assets() {
                if !files.iter().any(|(a, _)| *a == asset)
                    && let Some(bytes) = read(asset)
                {
                    files.push((asset, bytes));
                }
            }
            let mockup = mockup.clone();
            let sender = self.sender.clone();
            let ctx = ctx.clone();
            self.pending.insert(key);
            std::thread::spawn(move || {
                let composed = gafira_mockup::render(&mockup, |asset| {
                    files
                        .iter()
                        .find(|(a, _)| *a == asset)
                        .map(|(_, bytes)| bytes.as_slice())
                });
                let image = composed.map(|c| color_image(c.width, c.height, &c.rgba));
                let _ = sender.send(Done { key, image });
                ctx.request_repaint();
            });
        }
        self.last
            .get(&node)
            .and_then(|last| self.pictures.get(last))
            .map(egui::TextureHandle::id)
    }
}

/// What the inspector of a mockup asks for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ask {
    /// The mockup with new settings.
    Set(Box<MockupNode>),
    /// Choose a picture for the surface at this index.
    PickArt(usize),
}

/// The inspector of `mockup` (S151-09): for each surface its design and
/// how it sits, «Restablecer», and the folds, highlights and texture
/// when their maps exist.
pub(crate) fn fields(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    mockup: &MockupNode,
) -> Option<Ask> {
    let mut ask = None;
    let english = texts.locale == Locale::En;
    for (index, surface) in mockup.surfaces.iter().enumerate() {
        if mockup.surfaces.len() > 1 {
            let name = if english {
                &surface.name_en
            } else {
                &surface.name_es
            };
            ui.label(egui::RichText::new(name).strong());
        }
        let mut next = surface.settings;
        let mut art = surface.art;
        ui.horizontal(|ui| {
            let choose = if art.is_some() {
                "mockups.replace"
            } else {
                "mockups.choose"
            };
            if crate::widgets::secondary(ui, theme, plain(texts, choose)).clicked() {
                ask = Some(Ask::PickArt(index));
            }
            if art.is_some() && ui.button(plain(texts, "mockups.remove")).clicked() {
                art = None;
            }
        });
        if surface.art.is_none() {
            ui.label(
                egui::RichText::new(plain(texts, "mockups.hint"))
                    .font(theme.font("body-sm"))
                    .color(theme.c("text.secondary")),
            );
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (fit, key) in [
                (MockupFit::Contain, "mockups.contain"),
                (MockupFit::Cover, "mockups.cover"),
            ] {
                if ui
                    .selectable_label(next.fit == fit, plain(texts, key))
                    .clicked()
                {
                    next.fit = fit;
                }
            }
        });
        let row = |ui: &mut egui::Ui,
                   key: &'static str,
                   value: &mut f64,
                   range: std::ops::RangeInclusive<f64>,
                   speed: f64,
                   suffix: &str| {
            ui.horizontal(|ui| {
                ui.label(plain(texts, key));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(
                        egui::DragValue::new(value)
                            .range(range)
                            .speed(speed)
                            .max_decimals(2)
                            .suffix(suffix),
                    );
                });
            });
        };
        let mut x = next.center[0] * 100.0;
        let mut y = next.center[1] * 100.0;
        row(ui, "mockups.x", &mut x, -200.0..=300.0, 0.5, " %");
        row(ui, "mockups.y", &mut y, -200.0..=300.0, 0.5, " %");
        next.center = [x / 100.0, y / 100.0];
        let mut zoom = next.zoom * 100.0;
        row(ui, "mockups.scale", &mut zoom, 5.0..=2000.0, 1.0, " %");
        next.zoom = zoom / 100.0;
        row(
            ui,
            "mockups.rotation",
            &mut next.rotation_deg,
            -180.0..=180.0,
            0.5,
            "°",
        );
        let mut opacity = next.opacity * 100.0;
        row(ui, "mockups.opacity", &mut opacity, 0.0..=100.0, 1.0, " %");
        next.opacity = opacity / 100.0;
        let calibrated = surface.calibrated_strength();
        let highlights = surface.lighting.specular.is_some();
        let maps = surface.lighting.mode == gafira_doc::MockupLightMode::Maps
            && surface.lighting.texture.is_some();
        if calibrated > 0.0 || highlights || maps {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(plain(texts, "mockups.advanced")).strong());
            if calibrated > 0.0 {
                let mut folds = next.strength / calibrated * 100.0;
                row(ui, "mockups.folds", &mut folds, 0.0..=100.0, 1.0, " %");
                next.strength = (folds / 100.0 * calibrated).clamp(0.0, calibrated);
            }
            if highlights {
                let mut gain = next.specular_gain * 100.0;
                row(ui, "mockups.highlights", &mut gain, 0.0..=200.0, 1.0, " %");
                next.specular_gain = gain / 100.0;
            }
            if maps {
                let mut gain = next.texture_gain * 100.0;
                row(ui, "mockups.texture", &mut gain, 0.0..=100.0, 1.0, " %");
                next.texture_gain = gain / 100.0;
            }
        }
        ui.add_space(6.0);
        if ui.button(plain(texts, "mockups.reset")).clicked() {
            next = surface.defaults;
        }
        let next = clamped(next, calibrated);
        if next != surface.settings || art != surface.art {
            let mut changed = mockup.clone();
            changed.surfaces[index].settings = next;
            changed.surfaces[index].art = art;
            ask = ask.or(Some(Ask::Set(Box::new(changed))));
        }
        ui.add_space(10.0);
    }
    ask
}

/// `settings` within the ranges of the document.
fn clamped(mut settings: MockupSettings, calibrated: f64) -> MockupSettings {
    let fix = |v: f64, lo: f64, hi: f64| if v.is_finite() { v.clamp(lo, hi) } else { lo };
    settings.center = settings.center.map(|c| fix(c, -2.0, 3.0));
    settings.zoom = fix(settings.zoom, 0.05, 20.0);
    settings.rotation_deg = fix(settings.rotation_deg, -180.0, 180.0);
    settings.opacity = fix(settings.opacity, 0.0, 1.0);
    settings.strength = fix(settings.strength, 0.0, calibrated.max(0.0));
    settings.specular_gain = fix(settings.specular_gain, 0.0, 2.0);
    settings.texture_gain = fix(settings.texture_gain, 0.0, 1.0);
    settings
}

/// The surface of `mockup` under the point `local` of its box (`w` × `h`),
/// the top one first; `None` outside every surface.
pub(crate) fn surface_at(
    mockup: &MockupNode,
    (w, h): (f64, f64),
    local: (f64, f64),
) -> Option<usize> {
    if !(w > 0.0 && h > 0.0) {
        return None;
    }
    let (pw, ph) = mockup.photo.natural;
    let x = local.0 / w * f64::from(pw);
    let y = local.1 / h * f64::from(ph);
    mockup
        .surfaces
        .iter()
        .enumerate()
        .rev()
        .find(|(_, s)| gafira_mockup::surface_uv(s, x, y).is_some())
        .map(|(i, _)| i)
}

/// The outline of surface `index` of `mockup` in its box (`w` × `h`).
pub(crate) fn surface_outline(
    mockup: &MockupNode,
    index: usize,
    (w, h): (f64, f64),
) -> Vec<(f64, f64)> {
    let (pw, ph) = mockup.photo.natural;
    mockup.surfaces.get(index).map_or_else(Vec::new, |s| {
        s.quad_px
            .iter()
            .map(|[x, y]| (x / f64::from(pw) * w, y / f64::from(ph) * h))
            .collect()
    })
}
