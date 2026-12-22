//! Saving a diagram and making a package of the saved ones (spec 154): the
//! two dialogs, and the files of the package.

use std::sync::Arc;

use egui::{Id, Ui};
use gafira_doc::{NodeId, PageId};
use gafira_ports::i18n::Locale;

use super::{Entry, Group, Item, picture, write};
use crate::charts::plain;
use crate::packs::{
    Localized, PACK_DIAGRAMS_VERSION, PACK_FORMAT, PACK_THUMBNAIL, PackAsset, PackAuthor,
    PackManifest, PackSection, PackType,
};
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// The licences offered: the code and, for the one without a text everybody
/// knows, the file that says it.
const LICENSES: [(&str, &str); 4] = [
    ("CC-BY-4.0", "CC BY 4.0"),
    ("CC-BY-SA-4.0", "CC BY-SA 4.0"),
    ("CC0-1.0", "CC0 1.0"),
    (RESERVED, "diagram.license_reserved"),
];
const RESERVED: &str = "LicenseRef-AllRightsReserved";
const LICENSE_FILE: &str = "LICENSE.txt";

/// «Guardar como diagrama…»: the name and the group of a selection.
pub(crate) struct SaveDialog {
    pub at: (PageId, Vec<NodeId>),
    pub name: String,
    pub group: Group,
}

/// What a dialog says after a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Open,
    Cancel,
    Done,
}

/// The heading, the fields of `body` and the two buttons of a dialog;
/// `body` says whether there is all it needs.
fn dialog(
    ctx: &egui::Context,
    (theme, texts): (&Theme, &Texts),
    (id, title, done): (&str, &'static str, &'static str),
    body: impl FnOnce(&mut Ui) -> bool,
) -> Answer {
    let mut answer = Answer::Open;
    let frame = egui::Frame::popup(&ctx.style())
        .inner_margin(egui::Margin::same(24))
        .corner_radius(theme.radius_md());
    let modal = egui::Modal::new(Id::new(id)).frame(frame);
    let shown = modal.show(ctx, |ui| {
        ui.set_width(460.0);
        ui.label(egui::RichText::new(plain(texts, title)).font(theme.font("h3")));
        ui.add_space(12.0);
        let ready = body(ui);
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            let go = ui.add_enabled_ui(ready, |ui| widgets::primary(ui, theme, plain(texts, done)));
            if go.inner.clicked() {
                answer = Answer::Done;
            }
            if widgets::secondary(ui, theme, plain(texts, "diagram.cancel")).clicked() {
                answer = Answer::Cancel;
            }
        });
    });
    if answer == Answer::Open && shown.should_close() {
        answer = Answer::Cancel;
    }
    answer
}

fn line(ui: &mut Ui, label: String, text: &mut String) {
    let label = ui.label(label);
    ui.add(egui::TextEdit::singleline(text).desired_width(f32::INFINITY))
        .labelled_by(label.id);
    ui.add_space(8.0);
}

impl SaveDialog {
    pub(crate) fn show(&mut self, ctx: &egui::Context, theme: &Theme, texts: &Texts) -> Answer {
        let what = ("diagram.save", "diagram.save_as", "diagram.save");
        dialog(ctx, (theme, texts), what, |ui| {
            line(ui, plain(texts, "diagram.name"), &mut self.name);
            ui.label(plain(texts, "diagram.group"));
            egui::ComboBox::from_id_salt("diagram.group")
                .width(ui.available_width())
                .selected_text(plain(texts, self.group.key()))
                .show_ui(ui, |ui| {
                    for group in Group::ALL {
                        ui.selectable_value(&mut self.group, group, plain(texts, group.key()));
                    }
                });
            !self.name.trim().is_empty()
        })
    }
}

/// «Eliminar» of a saved diagram, which has no undo.
pub(crate) fn confirm_remove(
    ctx: &egui::Context,
    theme: &Theme,
    texts: &Texts,
    entry: &Entry,
) -> Answer {
    let what = ("diagram.remove", "diagram.delete_title", "diagram.delete");
    dialog(ctx, (theme, texts), what, |ui| {
        let name = entry.saved.name.get(texts.locale == Locale::Es);
        ui.label(egui::RichText::new(name).strong());
        ui.label(plain(texts, "diagram.delete_hint"));
        true
    })
}

/// «Crear paquete…»: which diagrams, and what the package says of itself.
pub(crate) struct PackDialog {
    pub diagrams: Vec<(Arc<Entry>, bool)>,
    pub about: About,
}

/// What the manifest of a package needs from the person.
#[derive(Clone, Debug, Default)]
pub(crate) struct About {
    pub name: Localized,
    pub description: Localized,
    pub author: String,
    /// The place in [`LICENSES`].
    pub license: usize,
}

impl About {
    /// Whether a package may be made with it (§4.1.2 of spec 097).
    fn whole(&self) -> bool {
        let long =
            |text: &str, from: usize, to: usize| (from..=to).contains(&text.trim().chars().count());
        [&self.name.es, &self.name.en]
            .into_iter()
            .all(|t| long(t, 1, 100))
            && [&self.description.es, &self.description.en]
                .into_iter()
                .all(|t| long(t, 10, 1000))
            && !self.author.trim().is_empty()
    }
}

impl PackDialog {
    pub(crate) fn show(&mut self, ctx: &egui::Context, theme: &Theme, texts: &Texts) -> Answer {
        let what = ("diagram.pack", "diagram.pack_title", "diagram.pack_make");
        dialog(ctx, (theme, texts), what, |ui| {
            let spanish = texts.locale == Locale::Es;
            egui::ScrollArea::vertical()
                .id_salt("diagram.pack.list")
                .max_height(140.0)
                .show(ui, |ui| {
                    for (entry, on) in &mut self.diagrams {
                        ui.checkbox(on, entry.saved.name.get(spanish));
                    }
                });
            ui.add_space(12.0);
            let about = &mut self.about;
            line(ui, plain(texts, "diagram.pack_name_es"), &mut about.name.es);
            line(ui, plain(texts, "diagram.pack_name_en"), &mut about.name.en);
            line(
                ui,
                plain(texts, "diagram.pack_about_es"),
                &mut about.description.es,
            );
            line(
                ui,
                plain(texts, "diagram.pack_about_en"),
                &mut about.description.en,
            );
            line(ui, plain(texts, "diagram.pack_author"), &mut about.author);
            ui.label(plain(texts, "diagram.pack_license"));
            let said = |at: usize| match LICENSES[at] {
                (RESERVED, key) => plain(texts, key),
                (_, name) => name.to_owned(),
            };
            egui::ComboBox::from_id_salt("diagram.license")
                .width(ui.available_width())
                .selected_text(said(about.license))
                .show_ui(ui, |ui| {
                    for at in 0..LICENSES.len() {
                        ui.selectable_value(&mut about.license, at, said(at));
                    }
                });
            about.whole() && self.diagrams.iter().any(|(_, on)| *on)
        })
    }

    /// The files of the package, by their path in it, for a Gafira of the
    /// version `app`.
    pub(crate) fn files(&self, app: &str) -> Option<Vec<(String, Vec<u8>)>> {
        let chosen: Vec<&Arc<Entry>> = self
            .diagrams
            .iter()
            .filter_map(|(entry, on)| on.then_some(entry))
            .collect();
        files(&chosen, &self.about, app)
    }
}

/// `text` in small letters and digits joined by hyphens: a part of an id.
pub(crate) fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.trim().to_lowercase().chars() {
        let plain = match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c => c,
        };
        if plain.is_ascii_alphanumeric() {
            out.push(plain);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.truncate(48);
    let out = out.trim_end_matches('-');
    if out.is_empty() { "x" } else { out }.to_owned()
}

/// A picture on white, `side` px, of up to four of `items`.
fn cover(items: &[Item], side: (u32, u32)) -> Option<Vec<u8>> {
    let mut paper = tiny_skia::Pixmap::new(side.0, side.1)?;
    paper.fill(tiny_skia::Color::WHITE);
    let across = if items.len() > 1 { 2 } else { 1 };
    let cell = (side.0 / across, side.1 / across);
    let pad = 12;
    let room = (
        f64::from(cell.0 - 2 * pad),
        f64::from((cell.1 - 2 * pad).min(cell.0 * 3 / 4)),
    );
    for (at, item) in (0u32..4).zip(items) {
        let drawn = picture(item, Locale::Es, room)?;
        let x = at % across * cell.0 + pad;
        let y = at / across * cell.1 + (cell.1 - drawn.height()) / 2;
        paper.draw_pixmap(
            i32::try_from(x).ok()?,
            i32::try_from(y).ok()?,
            drawn.as_ref(),
            &tiny_skia::PixmapPaint::default(),
            tiny_skia::Transform::identity(),
            None,
        );
    }
    // All of it is opaque, so nothing is premultiplied.
    let image = image::RgbaImage::from_raw(side.0, side.1, paper.take())?;
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::DynamicImage::ImageRgba8(image).to_rgb8())
        .write_to(&mut out, image::ImageFormat::WebP)
        .ok()?;
    Some(out.into_inner())
}

fn files(chosen: &[&Arc<Entry>], about: &About, app: &str) -> Option<Vec<(String, Vec<u8>)>> {
    let clean = |text: &Localized| Localized {
        es: text.es.trim().to_owned(),
        en: text.en.trim().to_owned(),
    };
    let (license, _) = LICENSES[about.license.min(LICENSES.len() - 1)];
    let author = about.author.trim().to_owned();
    let mut files = Vec::new();
    let mut assets = Vec::new();
    for (n, entry) in chosen.iter().enumerate() {
        let id = format!("{:02}-{}", n + 1, slug(&entry.saved.name.es));
        let definition = format!("assets/{id}/diagram.json");
        let preview = format!("assets/{id}/preview.webp");
        files.push((definition.clone(), write(&entry.saved)?));
        let item = Item::Saved(Arc::clone(entry));
        files.push((preview.clone(), cover(&[item], (480, 360))?));
        assets.push(PackAsset {
            id,
            kind: "diagram".to_owned(),
            placement: Some(PackSection::Diagrams.code().to_owned()),
            name: entry.saved.name.es.clone(),
            definition: Some(definition),
            preview: Some(preview),
            ..PackAsset::default()
        });
    }
    let items: Vec<Item> = chosen.iter().map(|e| Item::Saved(Arc::clone(e))).collect();
    files.push((PACK_THUMBNAIL.to_owned(), cover(&items, (512, 512))?));
    let reserved = license == RESERVED;
    if reserved {
        let text = format!("Copyright (c) {author}. All rights reserved.\n");
        files.push((LICENSE_FILE.to_owned(), text.into_bytes()));
    }
    let manifest = PackManifest {
        format: PACK_FORMAT.to_owned(),
        format_version: PACK_DIAGRAMS_VERSION.to_owned(),
        id: format!("user.{}.{}", slug(&author), slug(&about.name.es)),
        version: "1.0.0".to_owned(),
        package_type: PackType::Diagrams.code().to_owned(),
        categories: vec![PackSection::Diagrams.code().to_owned()],
        name: clean(&about.name),
        description: clean(&about.description),
        author: PackAuthor {
            name: author,
            ..PackAuthor::default()
        },
        thumbnail: PACK_THUMBNAIL.to_owned(),
        license: license.to_owned(),
        license_file: reserved.then(|| LICENSE_FILE.to_owned()),
        min_gafira_version: app.to_owned(),
        assets,
        ..PackManifest::default()
    };
    let text = serde_json::to_vec_pretty(&manifest).ok()?;
    files.insert(0, ("manifest.json".to_owned(), text));
    Some(files)
}

#[cfg(test)]
pub(super) fn test_files(
    chosen: &[&Arc<Entry>],
    about: &About,
    app: &str,
) -> Option<Vec<(String, Vec<u8>)>> {
    files(chosen, about, app)
}
