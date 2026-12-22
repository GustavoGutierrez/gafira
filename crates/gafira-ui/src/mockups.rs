//! «Mockups» in Elementos (spec 151): the built-in collection and the
//! mockups of the installed packages, their previews, the composed picture
//! of each mockup on the canvas, and the inspector of a mockup.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui;
use eframe::egui::{Color32, Pos2, Rect, Stroke, Vec2};
use gafira_doc::timeline::AssetRef;
use gafira_doc::{MockupCategory, MockupFit, MockupNode, MockupSettings, MockupSurface};
use gafira_mockup::Descriptor;
use gafira_ports::i18n::Locale;

use crate::bundled_mockups::BUNDLED;
use crate::icons::Icon;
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
    /// The designs, small, for the preview of the inspector.
    designs: HashMap<AssetRef, Option<egui::TextureHandle>>,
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
            designs: HashMap::new(),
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

/// Where a picture of `size` goes to be seen whole and in its own
/// proportions in `within`: as large as fits, centred.
pub(crate) fn whole(size: egui::Vec2, within: egui::Rect) -> egui::Rect {
    let by = (within.width() / size.x).min(within.height() / size.y);
    if !by.is_finite() {
        return within;
    }
    egui::Rect::from_center_size(within.center(), size * by)
}

impl Studio {
    /// The texture of the preview of `entry` and its size, decoded the
    /// first time.
    pub(crate) fn preview(
        &mut self,
        ctx: &egui::Context,
        entry: &Entry,
    ) -> Option<(egui::TextureId, egui::Vec2)> {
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
        handle.as_ref().map(|h| (h.id(), h.size_vec2()))
    }

    /// The texture of the design `asset`, no longer than 512 px, decoded
    /// the first time from the bytes `read` gives.
    pub(crate) fn design(
        &mut self,
        ctx: &egui::Context,
        asset: AssetRef,
        read: &dyn Fn(AssetRef) -> Option<Vec<u8>>,
    ) -> Option<egui::TextureId> {
        if self.designs.len() > 32 {
            self.designs.clear();
        }
        let handle = self.designs.entry(asset).or_insert_with(|| {
            let picture = image::load_from_memory(&read(asset)?).ok()?;
            let picture = picture.thumbnail(512, 512).to_rgba8();
            let image = color_image(picture.width(), picture.height(), picture.as_raw());
            Some(ctx.load_texture(
                format!("mockup design {asset:?}"),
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
    /// «Editar imagen» of the design of the surface at this index.
    EditImage(usize),
    /// «Desadjuntar imagen»: the design of this surface goes on the page.
    Detach(usize),
}

/// A button of the panel: an icon and its text, as wide as `width`.
fn tool(ui: &mut egui::Ui, theme: &Theme, (icon, text): (Icon, String), width: f32) -> bool {
    let image = crate::icons::image(
        ui.ctx(),
        icon,
        crate::icons::Weight::Regular,
        16.0,
        theme.c("text"),
    );
    ui.add(egui::Button::image_and_text(image, text).min_size(Vec2::new(width, 30.0)))
        .clicked()
}

/// Two buttons a row, each half of the width.
fn pairs(ui: &mut egui::Ui, theme: &Theme, items: &[(Icon, String)]) -> Option<usize> {
    let mut chosen = None;
    let gap = 8.0;
    let half = ((ui.available_width() - gap) / 2.0).max(60.0);
    for (row, pair) in items.chunks(2).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (i, item) in pair.iter().enumerate() {
                if tool(ui, theme, item.clone(), half) {
                    chosen = Some(row * 2 + i);
                }
            }
        });
    }
    chosen
}

/// The scale of design px to surface UV height (profile v2 §5.4).
fn art_scale(surface: &MockupSurface, settings: &MockupSettings, (w, h): (f64, f64)) -> f64 {
    let aspect = surface.print_aspect;
    let (ka, kb) = (aspect / w, 1.0 / h);
    settings.zoom
        * match settings.fit {
            MockupFit::Contain => ka.min(kb),
            MockupFit::Cover => ka.max(kb),
        }
}

/// The corners of the design in the UV of `surface`: top left, top right,
/// bottom right, bottom left.
fn design_corners(
    surface: &MockupSurface,
    settings: &MockupSettings,
    (w, h): (f64, f64),
) -> [(f64, f64); 4] {
    let k = art_scale(surface, settings, (w, h));
    let (s, c) = settings.rotation_deg.to_radians().sin_cos();
    let aspect = surface.print_aspect;
    [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(fx, fy)| {
        let (x0, y0) = (fx * w * k, fy * h * k);
        let x = x0 * c - y0 * s;
        let y = x0 * s + y0 * c;
        (x / aspect + settings.center[0], y + settings.center[1])
    })
}

/// The texture of a design and its size in px.
type Shown = (egui::TextureId, (u32, u32));

/// The preview of the design on its surface: the print area, the design
/// dimmed outside it, its box and four handles. Dragging the design moves
/// it, a handle scales it; a sleeve turns as it is dragged across. The
/// settings while dragging, and whether the drag ended.
fn preview(
    ui: &mut egui::Ui,
    theme: &Theme,
    (surface, design): (&MockupSurface, Option<Shown>),
    settings: MockupSettings,
    index: usize,
) -> (MockupSettings, bool) {
    let id = ui.id().with(("mockup.preview", index));
    let mut live: MockupSettings = ui.data(|d| d.get_temp(id)).unwrap_or(settings);
    let width = ui.available_width();
    let aspect = surface.print_aspect.clamp(0.2, 5.0) as f32;
    let (frame_w, frame_h) = (width, (width / aspect).min(width * 0.9));
    let (outer, response) =
        ui.allocate_exact_size(Vec2::new(width, frame_h + 40.0), egui::Sense::drag());
    let area_w = (frame_h * aspect).min(frame_w - 40.0);
    let area_h = area_w / aspect;
    let area = Rect::from_center_size(outer.center(), Vec2::new(area_w, area_h));
    let painter = ui.painter_at(outer);
    painter.rect_filled(outer, theme.radius_md(), theme.c("secondary.bg"));
    painter.rect_filled(area, 0.0, Color32::WHITE);
    if let Some(fill) = surface.fill {
        painter.rect_filled(area, 0.0, Color32::from_rgb(fill[0], fill[1], fill[2]));
    }
    let to_screen = |(u, v): (f64, f64)| {
        Pos2::new(
            area.left() + u as f32 * area.width(),
            area.top() + v as f32 * area.height(),
        )
    };
    let mut ended = false;
    if let Some((texture, natural)) = design {
        let size = (f64::from(natural.0.max(1)), f64::from(natural.1.max(1)));
        // The uv of the corners, mirrored as the design is.
        let (l, r) = if live.flip_x { (1.0, 0.0) } else { (0.0, 1.0) };
        let (t, b) = if live.flip_y { (1.0, 0.0) } else { (0.0, 1.0) };
        let uvs = [
            Pos2::new(l, t),
            Pos2::new(r, t),
            Pos2::new(r, b),
            Pos2::new(l, b),
        ];
        let corners: Vec<Pos2> = if surface.is_sleeve() {
            // The whole label across the area, turned by the rotation.
            let shift = (live.rotation_deg / 360.0) as f32 * area.width();
            vec![
                area.left_top() - Vec2::new(shift, 0.0),
                area.right_top() - Vec2::new(shift, 0.0),
                area.right_bottom() - Vec2::new(shift, 0.0),
                area.left_bottom() - Vec2::new(shift, 0.0),
            ]
        } else {
            design_corners(surface, &live, size)
                .into_iter()
                .map(to_screen)
                .collect()
        };
        let quad = |tint: Color32, offset: f32| {
            let mut mesh = egui::Mesh::with_texture(texture);
            for (p, uv) in corners.iter().zip(uvs) {
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: *p + Vec2::new(offset, 0.0),
                    uv,
                    color: tint,
                });
            }
            mesh.indices.extend([0, 1, 2, 0, 2, 3]);
            egui::Shape::mesh(mesh)
        };
        if surface.is_sleeve() {
            // A sleeve repeats round the product.
            for offset in [-area.width(), 0.0, area.width()] {
                ui.painter_at(area).add(quad(Color32::WHITE, offset));
            }
        } else {
            painter.add(quad(Color32::from_white_alpha(90), 0.0));
            ui.painter_at(area).add(quad(Color32::WHITE, 0.0));
            let stroke = Stroke::new(1.5, theme.c("primary.bg"));
            painter.add(egui::Shape::closed_line(corners.clone(), stroke));
            for corner in &corners {
                painter.circle(*corner, 5.0, Color32::WHITE, stroke);
            }
        }
        // The drag: a handle scales about the centre, elsewhere it moves.
        let handle_id = id.with("handle");
        if response.drag_started()
            && let Some(at) = response.interact_pointer_pos()
        {
            let near = !surface.is_sleeve() && corners.iter().any(|c| c.distance(at) < 12.0);
            ui.data_mut(|d| d.insert_temp(handle_id, near));
        }
        if response.dragged() {
            let delta = response.drag_delta();
            let handle: bool = ui.data(|d| d.get_temp(handle_id)).unwrap_or(false);
            if surface.is_sleeve() {
                live.rotation_deg -= f64::from(delta.x / area.width()) * 360.0;
                if live.rotation_deg > 180.0 {
                    live.rotation_deg -= 360.0;
                } else if live.rotation_deg < -180.0 {
                    live.rotation_deg += 360.0;
                }
            } else if handle {
                let centre = to_screen((live.center[0], live.center[1]));
                if let Some(at) = response.interact_pointer_pos() {
                    let before = (at - delta).distance(centre).max(1.0);
                    let after = at.distance(centre).max(1.0);
                    live.zoom = (live.zoom * f64::from(after / before)).clamp(0.05, 20.0);
                }
            } else {
                live.center[0] += f64::from(delta.x / area.width());
                live.center[1] += f64::from(delta.y / area.height());
            }
            ui.data_mut(|d| d.insert_temp(id, live));
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        if response.drag_stopped() {
            ui.data_mut(|d| d.remove::<MockupSettings>(id));
            ended = true;
        }
    }
    painter.rect_stroke(
        area,
        0.0,
        Stroke::new(1.0, theme.c("border")),
        egui::StrokeKind::Outside,
    );
    (live, ended)
}

/// The inspector of `mockup` (S151-09): for each surface the design with
/// its preview, «Aumentar» and «Ajustar», the alignment, «Voltear», the
/// colour under it, the numbers, the folds, highlights and texture when
/// their maps exist, «Restablecer» and «Desadjuntar imagen». `design`
/// gives the texture and size of a design.
pub(crate) fn fields(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    mockup: &MockupNode,
    design: &mut dyn FnMut(AssetRef) -> Option<egui::TextureId>,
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
        let mut fill = surface.fill;
        let mut cleared = false;
        if art.is_some()
            && crate::image_panel::main_button(ui, theme, plain(texts, "image.title"), true)
        {
            ask = Some(Ask::EditImage(index));
        }
        ui.add_space(8.0);
        let shown = art.and_then(|a| design(a.asset).map(|t| (t, a.natural)));
        let (live, ended) = preview(ui, theme, (surface, shown), next, index);
        if ended {
            next = live;
        }
        ui.add_space(8.0);
        let choose = if art.is_some() {
            "mockups.replace"
        } else {
            "mockups.choose"
        };
        if crate::widgets::secondary(ui, theme, plain(texts, choose)).clicked() {
            ask = Some(Ask::PickArt(index));
        }
        if surface.art.is_none() {
            ui.label(
                egui::RichText::new(plain(texts, "mockups.hint"))
                    .font(theme.font("body-sm"))
                    .color(theme.c("text.secondary")),
            );
        }
        let sleeve = surface.is_sleeve();
        let natural = art.map(|a| (f64::from(a.natural.0.max(1)), f64::from(a.natural.1.max(1))));
        if !sleeve {
            ui.add_space(6.0);
            let items = [
                (Icon::ScaleOut, plain(texts, "mockups.cover")),
                (Icon::CornersIn, plain(texts, "mockups.contain")),
            ];
            match pairs(ui, theme, &items) {
                Some(0) => {
                    next.fit = MockupFit::Cover;
                    next.zoom = 1.0;
                    next.center = [0.5, 0.5];
                    next.rotation_deg = 0.0;
                }
                Some(1) => {
                    next.fit = MockupFit::Contain;
                    next.zoom = 1.0;
                    next.center = [0.5, 0.5];
                    next.rotation_deg = 0.0;
                }
                _ => {}
            }
            if let Some(size) = natural {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(plain(texts, "mockups.align")).strong());
                let items = [
                    (Icon::AlignTop, plain(texts, "mockups.top")),
                    (Icon::AlignLeft, plain(texts, "mockups.left")),
                    (Icon::AlignMiddle, plain(texts, "mockups.middle")),
                    (Icon::AlignCenter, plain(texts, "mockups.centre")),
                    (Icon::AlignBottom, plain(texts, "mockups.bottom")),
                    (Icon::AlignRight, plain(texts, "mockups.right")),
                ];
                if let Some(chosen) = pairs(ui, theme, &items) {
                    // Half of the design's box in UV, as it is turned.
                    let corners = design_corners(surface, &next, size);
                    let half_u = corners
                        .iter()
                        .map(|c| (c.0 - next.center[0]).abs())
                        .fold(0.0, f64::max);
                    let half_v = corners
                        .iter()
                        .map(|c| (c.1 - next.center[1]).abs())
                        .fold(0.0, f64::max);
                    match chosen {
                        0 => next.center[1] = half_v,
                        1 => next.center[0] = half_u,
                        2 => next.center[1] = 0.5,
                        3 => next.center[0] = 0.5,
                        4 => next.center[1] = 1.0 - half_v,
                        _ => next.center[0] = 1.0 - half_u,
                    }
                }
            }
        }
        if art.is_some() {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(plain(texts, "mockups.flip")).strong());
            let items = [
                (Icon::FlipHorizontal, plain(texts, "mockups.horizontal")),
                (Icon::FlipVertical, plain(texts, "mockups.vertical")),
            ];
            match pairs(ui, theme, &items) {
                Some(0) => next.flip_x = !next.flip_x,
                Some(1) => next.flip_y = !next.flip_y,
                _ => {}
            }
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let mut on = fill.is_some();
            if ui
                .checkbox(&mut on, plain(texts, "mockups.color"))
                .changed()
            {
                fill = on.then_some(fill.unwrap_or([255, 255, 255]));
            }
            if let Some(mut rgb) = fill {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        fill = Some(rgb);
                    }
                });
            }
        });
        ui.add_space(6.0);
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
        if !sleeve {
            let mut x = next.center[0] * 100.0;
            let mut y = next.center[1] * 100.0;
            row(ui, "mockups.x", &mut x, -200.0..=300.0, 0.5, " %");
            row(ui, "mockups.y", &mut y, -200.0..=300.0, 0.5, " %");
            next.center = [x / 100.0, y / 100.0];
            let mut zoom = next.zoom * 100.0;
            row(ui, "mockups.scale", &mut zoom, 5.0..=2000.0, 1.0, " %");
            next.zoom = zoom / 100.0;
        }
        row(
            ui,
            if sleeve {
                "mockups.turn"
            } else {
                "mockups.rotation"
            },
            &mut next.rotation_deg,
            -180.0..=180.0,
            0.5,
            "°",
        );
        let mut opacity = next.opacity * 100.0;
        row(ui, "mockups.opacity", &mut opacity, 0.0..=100.0, 1.0, " %");
        next.opacity = opacity / 100.0;
        let calibrated = surface.calibrated_strength();
        let highlights = surface.lighting.specular.is_some() && !sleeve;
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
        ui.add_space(8.0);
        if ui.button(plain(texts, "mockups.reset")).clicked() {
            next = surface.defaults;
        }
        if art.is_some() {
            ui.add_space(8.0);
            let width = ui.available_width();
            if ui
                .add(
                    egui::Button::new(plain(texts, "mockups.detach"))
                        .min_size(Vec2::new(width, 32.0)),
                )
                .clicked()
            {
                ask = Some(Ask::Detach(index));
            }
            if ui
                .add(
                    egui::Button::new(plain(texts, "mockups.remove"))
                        .min_size(Vec2::new(width, 28.0)),
                )
                .clicked()
            {
                art = None;
                cleared = true;
            }
        }
        let next = clamped(next, calibrated);
        if next != surface.settings || art != surface.art || fill != surface.fill {
            let mut changed = mockup.clone();
            let slot = &mut changed.surfaces[index];
            slot.settings = next;
            slot.art = art;
            slot.fill = fill;
            if cleared {
                slot.art_edit = None;
                slot.art_look = None;
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    // S151: the preview of a sleeve is a tall picture; its card shows it
    // whole, not stretched to the square of the card.
    #[test]
    fn s151_a_tall_preview_keeps_its_proportions() {
        let card = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(100.0, 100.0));
        for (w, h) in [(212.0, 520.0), (520.0, 212.0), (420.0, 420.0), (40.0, 20.0)] {
            let at = whole(egui::vec2(w, h), card);
            assert!((at.width() / at.height() - w / h).abs() < 1e-3, "{w} x {h}");
            assert!((at.width().max(at.height()) - 100.0).abs() < 1e-3);
            assert!((at.center() - card.center()).length() < 1e-3);
        }
        assert_eq!(whole(egui::Vec2::ZERO, card), card);
    }
}
