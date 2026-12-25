//! «Guardar en una marca…» (spec 174): the elements chosen on the canvas
//! kept in a brand kit, among its logos, graphics, icons or photos.
//!
//! What has a vector form is kept as an SVG, its letters as outlines, so it
//! looks the same anywhere; the rest, and every photo, as a PNG with its
//! transparency. It is drawn off the interface thread.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use gafira_doc::AssetRef;
use gafira_doc::contract::{CancelToken, ParamValue, ParamValues};
use gafira_engine::ExportDesk;
use gafira_ports::export::{ExportRequest, ExportScope};

use super::*;
use crate::brand::{BrandFiles, BrandKit};

/// Where an element can go in a kit, in the order of the dialog.
const PLACES: [(BrandFiles, &str); 4] = [
    (BrandFiles::Graphics, "brand.graphics"),
    (BrandFiles::Icons, "brand.icons"),
    (BrandFiles::Photos, "brand.photos"),
    (BrandFiles::Logos, "brand.logos"),
];

/// A picture has at least this many pixels per px of the page.
const SHARPNESS: f64 = 2.0;
/// The longest name of a file, in characters.
const LONGEST: usize = 80;

/// The bytes of a file and its extension.
type Made = Option<(Vec<u8>, &'static str)>;

/// The dialog while it is open.
pub(super) struct SaveDialog {
    page: PageId,
    nodes: Vec<NodeId>,
    /// The id of the kit; the name of the new one when there is none.
    kit: String,
    first_kit: String,
    place: BrandFiles,
    name: String,
    /// The file being drawn.
    making: Option<Receiver<Made>>,
}

fn place_key(place: BrandFiles) -> &'static str {
    let found = PLACES.iter().find(|(of, _)| *of == place);
    found.map_or("brand.graphics", |(_, key)| key)
}

/// `text` in one line, not longer than a name.
fn one_line(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ").chars().take(LONGEST).collect()
}

/// `name` as the name of a file on any system.
fn file_name(name: &str) -> String {
    let safe = |c: char| !c.is_control() && !r#"/\:*?"<>|"#.contains(c);
    let clean: String = name
        .chars()
        .map(|c| if safe(c) { c } else { ' ' })
        .collect();
    let clean = one_line(&clean);
    let clean = clean.trim_matches([' ', '.']);
    if clean.is_empty() {
        "Gafira".to_owned()
    } else {
        clean.to_owned()
    }
}

/// The images `node` and what is in it show.
fn images_in(page: &gafira_doc::Page, node: NodeId, out: &mut Vec<(NodeId, AssetRef)>) {
    let Some(found) = page.node(node) else { return };
    match &found.kind {
        gafira_doc::NodeKind::Image(image) => out.push((node, image.asset)),
        gafira_doc::NodeKind::Frame(frame) => {
            out.extend(frame.photo().map(|image| (node, image.asset)));
        }
        _ => {}
    }
    for child in &found.children {
        images_in(page, *child, out);
    }
}

/// How many pixels per px of the page keep what the images of `nodes` have.
fn sharpness(
    store: &dyn gafira_ports::store::ContentStore,
    page: &gafira_doc::Page,
    nodes: &[NodeId],
) -> f64 {
    let mut images = Vec::new();
    for node in nodes {
        images_in(page, *node, &mut images);
    }
    images
        .into_iter()
        .filter_map(|(node, asset)| {
            let file = std::io::BufReader::new(store.open(asset.as_hash()).ok()?);
            let reader = image::ImageReader::new(file).with_guessed_format().ok()?;
            let (w, h) = reader.into_dimensions().ok()?;
            let size = page.node(node)?.base.placement;
            Some((f64::from(w) / size.w).max(f64::from(h) / size.h))
        })
        .filter(|k| k.is_finite())
        .fold(SHARPNESS, f64::max)
}

/// The file of the page `page` of the design of `desk`, `size` px large
/// when it is a picture. A `photo` always is one.
fn made(desk: &ExportDesk, page: PageId, photo: bool, size: (u32, u32)) -> Made {
    if !photo {
        let mut options = ParamValues::new();
        options.set("transparent", ParamValue::Bool(true));
        options.set("text_as_paths", ParamValue::Bool(true));
        let request = ExportRequest {
            format_id: "svg".to_owned(),
            scope: ExportScope::Pages(vec![page]),
            options,
        };
        let svg = desk.files(&request, &CancelToken::new());
        let svg = svg
            .inspect_err(|error| eprintln!("brand: {error}"))
            .ok()
            .and_then(|files| files.into_iter().next())
            // One that only wraps pixels is better as the picture it is.
            .filter(|svg| !svg.windows(6).any(|w| w == b"<image"));
        if let Some(svg) = svg {
            return Some((svg, "svg"));
        }
    }
    let drawn = desk
        .picture_document(desk.document(), page, true, size)
        .inspect_err(|error| eprintln!("brand: {error}"))
        .ok()?;
    let picture = image::RgbaImage::from_raw(drawn.width, drawn.height, drawn.rgba)?;
    let mut png = std::io::Cursor::new(Vec::new());
    picture
        .write_to(&mut png, image::ImageFormat::Png)
        .inspect_err(|error| eprintln!("brand: {error}"))
        .ok()?;
    Some((png.into_inner(), "png"))
}

/// Copies `bytes` into `place` of the kit `id` as `name`.
fn keep(
    store: &dyn crate::BrandStore,
    (id, place): (&str, BrandFiles),
    (name, bytes): (&str, &[u8]),
) -> Option<PathBuf> {
    // The store copies files: one of ours for a moment, alone in a folder
    // so it can have its name.
    let dir = std::env::temp_dir().join(format!("gafira-brand-save-{}", std::process::id()));
    let file = dir.join(name);
    let written = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&file, bytes));
    let copied = match written {
        Ok(()) => store.add_file(id, place, &file),
        Err(error) => {
            eprintln!("brand: {error}");
            None
        }
    };
    let _ = std::fs::remove_file(&file);
    let _ = std::fs::remove_dir(&dir);
    // Read again: it may have changed while the file was drawn.
    let mut kit = store.kits().into_iter().find(|kit| kit.id == id)?;
    let copied = copied?;
    kit.files_mut(place).push(copied.clone());
    store.save(&kit);
    Some(copied)
}

impl Editor {
    /// «Guardar en una marca…», for the menu and its keys: the selection.
    pub(super) fn brand_save_ask(&self) -> Option<(PageId, Vec<NodeId>)> {
        self.brand.as_ref()?;
        let nodes = self.selected.nodes();
        let page = self.selected.page()?;
        (!nodes.is_empty()).then(|| (page, nodes.to_vec()))
    }

    /// Opens the dialog for `nodes` of `page`.
    pub(super) fn open_brand_save(
        &mut self,
        document: &Document,
        (page, nodes): (PageId, Vec<NodeId>),
    ) {
        let Some(on) = document.page(page) else {
            return;
        };
        let mut images = Vec::new();
        for node in &nodes {
            images_in(on, *node, &mut images);
        }
        let photos = nodes.iter().filter_map(|id| on.node(*id)).all(|node| {
            matches!(node.kind, gafira_doc::NodeKind::Image(_))
                || images.iter().any(|(of, _)| *of == node.base.id)
        });
        // Its own name, or the one of the file it shows.
        let named = nodes.iter().find_map(|id| on.node(*id)?.base.name.clone());
        let of_file = || {
            let entry = document.asset(&images.first()?.1)?;
            let stem = Path::new(&entry.name).file_stem()?;
            Some(stem.to_string_lossy().into_owned())
        };
        let kit = self.brand_panel.borrow().kit().map(|kit| kit.id.clone());
        self.brand_save = Some(SaveDialog {
            page,
            nodes,
            kit: kit.unwrap_or_default(),
            first_kit: String::new(),
            place: if photos {
                BrandFiles::Photos
            } else {
                BrandFiles::Graphics
            },
            // A text is named by its words, in one line.
            name: one_line(&named.or_else(of_file).unwrap_or_default()),
            making: None,
        });
    }

    /// Starts drawing the file of the dialog.
    fn make_brand_file(&mut self, engine: &mut Gafira) -> Option<()> {
        let dialog = self.brand_save.as_mut()?;
        let document = engine.edit().document()?;
        let on = document.page(dialog.page)?;
        let alone = crate::picture::selection_document(&document, dialog.page, &dialog.nodes)?;
        let target = alone.pages().first()?;
        let (page, px) = (target.id, target.size.to_px(alone.dpi()).ok()?);
        let store = Arc::clone(&engine.ports().store);
        let k = sharpness(&*store, on, &dialog.nodes);
        let side = |v: f64| (v * k).round().clamp(1.0, f64::from(u32::MAX)) as u32;
        let size = (side(px.width()), side(px.height()));
        let photo = dialog.place == BrandFiles::Photos;
        let desk = engine.export().desk_over((Arc::new(alone), store));
        let (tx, answer) = channel();
        let work = move || {
            let _ = tx.send(made(&desk, page, photo, size));
        };
        let thread = std::thread::Builder::new().name("gafira-brand-save".to_owned());
        thread
            .spawn(work)
            .inspect_err(|error| eprintln!("brand: {error}"))
            .ok()?;
        dialog.making = Some(answer);
        Some(())
    }

    /// The dialog, and the file kept once it is drawn.
    pub(super) fn brand_save_dialog(
        &mut self,
        ctx: &egui::Context,
        engine: &mut Gafira,
        (theme, texts): (&Theme, &Texts),
    ) {
        if self.brand_save.is_none() {
            return;
        }
        let answer = self.brand_save.as_ref().and_then(|dialog| {
            let making = dialog.making.as_ref()?;
            match making.try_recv() {
                Err(TryRecvError::Empty) => None,
                Ok(made) => Some(made),
                Err(TryRecvError::Disconnected) => Some(None),
            }
        });
        if let Some(made) = answer {
            self.keep_brand_file(made, texts);
            return;
        }
        let kits: Vec<(String, String)> = self
            .brand_panel
            .borrow()
            .kits()
            .iter()
            .map(|kit| (kit.id.clone(), kit.name.clone()))
            .collect();
        let Some(dialog) = &mut self.brand_save else {
            return;
        };
        let busy = dialog.making.is_some();
        if busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
        match dialog.show(ctx, theme, texts, &kits) {
            Some(false) => self.brand_save = None,
            Some(true) if self.make_brand_file(engine).is_none() => {
                self.brand_save = None;
                self.brand_note = Some((gafira_doc::msg!("brand.save_failed"), self.brand_clock));
            }
            _ => {}
        }
    }

    /// Puts the file drawn in the kit of the dialog, and says so.
    fn keep_brand_file(&mut self, made: Made, texts: &Texts) {
        let (Some(dialog), Some(store)) = (self.brand_save.take(), self.brand.clone()) else {
            return;
        };
        let kept = made.and_then(|(bytes, extension)| {
            let mut kits = store.kits();
            if kits.is_empty() {
                let kit = BrandKit::with_styles(
                    crate::brand::new_id(&kits),
                    dialog.first_kit.trim().to_owned(),
                    [
                        &plain(texts, "brand.style_title"),
                        &plain(texts, "brand.style_subtitle"),
                        &plain(texts, "brand.style_heading"),
                        &plain(texts, "brand.style_body"),
                    ],
                );
                store.save(&kit);
                store.set_active(&kit.id);
                kits.push(kit);
            }
            let kit = kits.iter().find(|kit| kit.id == dialog.kit);
            let kit = kit.or_else(|| kits.first())?;
            let name = format!("{}.{extension}", file_name(&dialog.name));
            keep(&*store, (&kit.id, dialog.place), (&name, &bytes))?;
            Some(kit.name.clone())
        });
        // The panel Marca shows it at once.
        self.brand_panel.get_mut().stale();
        let said = match kept {
            Some(kit) => gafira_doc::msg!(
                "brand.saved_in",
                place = Text(plain(texts, place_key(dialog.place))),
                kit = Text(kit)
            ),
            None => gafira_doc::msg!("brand.save_failed"),
        };
        self.brand_note = Some((said, self.brand_clock));
    }
}

impl SaveDialog {
    /// Asks for the kit, the place and the name: whether to save, or `None`
    /// while it is not said.
    fn show(
        &mut self,
        ctx: &egui::Context,
        theme: &Theme,
        texts: &Texts,
        kits: &[(String, String)],
    ) -> Option<bool> {
        let busy = self.making.is_some();
        let mut said = None;
        let modal = widgets::dialog(ctx, theme, "brand.save_element").show(ctx, |ui| {
            ui.set_width(420.0);
            ui.label(widgets::section_text(
                ui,
                theme,
                plain(texts, "brand.save_element_title"),
            ));
            ui.add_space(12.0);
            ui.add_enabled_ui(!busy, |ui| self.fields(ui, theme, texts, kits));
            ui.add_space(20.0);
            let kit = !kits.is_empty() || !self.first_kit.trim().is_empty();
            let ready = !busy && kit && !self.name.trim().is_empty();
            ui.horizontal(|ui| {
                let save = |ui: &mut egui::Ui| {
                    widgets::primary(ui, theme, plain(texts, "brand.save")).clicked()
                };
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                let saved = ui.add_enabled_ui(ready, save).inner;
                if ready && (saved || enter) {
                    said = Some(true);
                }
                if widgets::secondary(ui, theme, plain(texts, "brand.cancel")).clicked() {
                    said = Some(false);
                }
                if busy {
                    ui.spinner();
                }
            });
        });
        if modal.should_close() {
            said = Some(false);
        }
        said
    }

    fn fields(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        kits: &[(String, String)],
    ) {
        ui.label(plain(texts, "brand.kit"));
        ui.add_space(4.0);
        if kits.is_empty() {
            // No need to leave the design to have the first one.
            let hint = plain(texts, "brand.name_hint");
            ui.add(widgets::field(&mut self.first_kit, hint));
        } else {
            if !kits.iter().any(|(id, _)| *id == self.kit) {
                self.kit.clone_from(&kits[0].0);
            }
            let chosen = kits.iter().find(|(id, _)| *id == self.kit);
            let chosen = chosen.map(|(_, name)| name.clone()).unwrap_or_default();
            egui::ComboBox::from_id_salt("brand.save.kit")
                .selected_text(chosen)
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for (id, name) in kits {
                        ui.selectable_value(&mut self.kit, id.clone(), name);
                    }
                });
        }
        ui.add_space(12.0);
        ui.label(plain(texts, "brand.save_place"));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (place, key) in PLACES {
                let on = self.place == place;
                if crate::image_panel::chip(ui, theme, plain(texts, key), on).clicked() {
                    self.place = place;
                }
            }
        });
        ui.add_space(12.0);
        ui.label(plain(texts, "brand.name"));
        ui.add_space(4.0);
        let hint = plain(texts, "brand.element_hint");
        ui.add(widgets::field(&mut self.name, hint));
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Nothing, RemovedOnDrop, TestEngine, engine_with, theme};
    use super::*;
    use crate::brand::KitError;
    use crate::recent::RecentThumbnail;
    use crate::templates::TemplateListing;

    /// Kits in memory; their files in a folder of the test.
    struct Kits {
        dir: PathBuf,
        kits: std::cell::RefCell<Vec<BrandKit>>,
    }

    impl crate::BrandStore for Kits {
        fn kits(&self) -> Vec<BrandKit> {
            self.kits.borrow().clone()
        }
        fn save(&self, kit: &BrandKit) {
            let mut kits = self.kits.borrow_mut();
            kits.retain(|k| k.id != kit.id);
            kits.push(kit.clone());
        }
        fn delete(&self, _: &str) {}
        fn add_file(&self, id: &str, kind: BrandFiles, source: &Path) -> Option<PathBuf> {
            let dir = self.dir.join(id).join(kind.folder());
            std::fs::create_dir_all(&dir).ok()?;
            let to = dir.join(source.file_name()?);
            std::fs::copy(source, &to).ok()?;
            Some(to)
        }
        fn remove_file(&self, _: &Path) {}
        fn active(&self) -> Option<String> {
            None
        }
        fn set_active(&self, _: &str) {}
        fn templates(&self, _: &str) -> Vec<TemplateListing> {
            Vec::new()
        }
        fn add_template(
            &self,
            _: &str,
            _: &Path,
            _: &gafira_ports::repository::TemplateMeta,
        ) -> Result<PathBuf, String> {
            Err(String::new())
        }
        fn remove_template(&self, _: &Path) {}
        fn thumbnail(&self, _: &Path) -> Option<RecentThumbnail> {
            None
        }
        fn export_kit(&self, _: &str, _: &Path) -> Result<(), KitError> {
            Err(KitError::NotAKit)
        }
        fn peek_kit(&self, _: &Path) -> Result<String, KitError> {
            Err(KitError::NotAKit)
        }
        fn import_kit(&self, _: &Path, _: Option<&str>) -> Result<String, KitError> {
            Err(KitError::NotAKit)
        }
    }

    struct Bench {
        engine: TestEngine,
        editor: Editor,
        kits: std::rc::Rc<Kits>,
        dir: RemovedOnDrop,
    }

    fn bench(name: &str, kits: &[&str]) -> Bench {
        let dir = format!("gafira-ui-brand-save-{name}-{}", std::process::id());
        let dir = RemovedOnDrop(std::env::temp_dir().join(dir));
        std::fs::create_dir_all(&dir.0).expect("a folder");
        let contents = Arc::new(crate::vision::tests::Contents::default());
        let mut engine = engine_with(Arc::new(Nothing), contents);
        let format = crate::format::StartFormat::Social;
        crate::shell::start(&mut engine, format).expect("a design");
        let made = kits
            .iter()
            .map(|id| BrandKit::new((*id).to_owned(), format!("Kit {id}")));
        let kits = std::rc::Rc::new(Kits {
            dir: dir.0.join("kits"),
            kits: std::cell::RefCell::new(made.collect()),
        });
        let editor = Editor {
            brand: Some(kits.clone()),
            ..Editor::default()
        };
        Bench {
            engine,
            editor,
            kits,
            dir,
        }
    }

    impl Bench {
        fn apply(&mut self, asked: &Asked) {
            let document = self.engine.edit().document();
            self.editor
                .apply(&mut self.engine, &document, asked, &theme(), None);
        }

        /// Opens the dialog, answers it with `change` and waits for the file.
        fn save(&mut self, change: impl FnOnce(&mut SaveDialog)) {
            let asked = Asked {
                brand_save: self.editor.brand_save_ask(),
                ..Asked::default()
            };
            self.apply(&asked);
            change(self.editor.brand_save.as_mut().expect("the dialog"));
            self.editor
                .make_brand_file(&mut self.engine)
                .expect("it starts");
            let dialog = self.editor.brand_save.as_mut().expect("the dialog");
            let made = dialog.making.take().expect("on its way").recv();
            let texts = Texts::new(gafira_ports::i18n::Locale::Es);
            self.editor.keep_brand_file(made.expect("drawn"), &texts);
        }

        fn kit(&self, id: &str) -> BrandKit {
            let kits = crate::BrandStore::kits(&*self.kits);
            kits.into_iter().find(|kit| kit.id == id).expect("the kit")
        }
    }

    // S174-01, S174-03: a shape goes to the graphics of the kit chosen as a
    // vector alone, with nothing of the page; the design does not change.
    #[test]
    fn s174_01_a_shape_is_kept_as_a_vector() {
        let mut bench = bench("shape", &["a", "b"]);
        bench.apply(&Asked {
            insert: Some(canvas::Piece::Circle),
            ..Asked::default()
        });
        let before = bench.engine.edit().document();
        bench.save(|dialog| {
            assert_eq!(dialog.place, BrandFiles::Graphics);
            dialog.kit = "b".to_owned();
            dialog.name = "Sello / oferta".to_owned();
        });
        assert_eq!(bench.engine.edit().document(), before);
        assert!(bench.kit("a").graphics.is_empty());
        let kept = bench.kit("b").graphics;
        assert_eq!(kept.len(), 1);
        assert!(kept[0].ends_with("Sello oferta.svg"), "{kept:?}");
        let svg = std::fs::read(&kept[0]).expect("the file");
        let tree = resvg::usvg::Tree::from_data(&svg, &resvg::usvg::Options::default());
        let tree = tree.expect("an SVG");
        assert_eq!(tree.root().children().len(), 1, "the shape and no page");
    }

    // S174-02: a photo keeps the pixels it has, not the ones on the page,
    // and is offered among the photos.
    #[test]
    fn s174_02_a_photo_keeps_its_pixels() {
        let mut bench = bench("photo", &["a"]);
        let png = bench.dir.0.join("Playa.png");
        image::RgbaImage::from_pixel(3000, 1500, image::Rgba([200, 90, 20, 255]))
            .save(&png)
            .expect("a png");
        bench
            .editor
            .place_images(&mut bench.engine, std::slice::from_ref(&png), None);
        bench.save(|dialog| {
            assert_eq!(dialog.place, BrandFiles::Photos);
            assert_eq!(dialog.name, "Playa");
        });
        let kept = bench.kit("a").photos;
        let kept = image::open(&kept[0]).expect("a picture");
        assert!(kept.width().abs_diff(3000) <= 2, "{}", kept.width());
    }

    // S174-04: with no kit yet, the first one is made there.
    #[test]
    fn s174_04_the_first_kit_is_made_on_the_way() {
        let mut bench = bench("first", &[]);
        bench.apply(&Asked {
            insert: Some(canvas::Piece::Square),
            ..Asked::default()
        });
        bench.save(|dialog| {
            dialog.first_kit = " Café ".to_owned();
            dialog.name = "Marco".to_owned();
            dialog.place = BrandFiles::Icons;
        });
        let kits = crate::BrandStore::kits(&*bench.kits);
        assert_eq!(kits.len(), 1);
        assert_eq!(kits[0].name, "Café");
        assert_eq!(kits[0].icons.len(), 1);
    }

    // S174-05: any name is a file on any system.
    #[test]
    fn s174_05_names_of_files() {
        assert_eq!(file_name("Logo: 1/2"), "Logo 1 2");
        assert_eq!(file_name(" ../.. "), "Gafira");
        assert_eq!(file_name(&"a".repeat(300)).len(), LONGEST);
        assert_eq!(file_name("Año\nnuevo"), "Año nuevo");
    }
}
