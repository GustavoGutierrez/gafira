//! «Archivo → Imprimir…» (spec 124): the dialog that sets the print and the
//! job. What prints is the PDF of the export (S124-04): the same engine,
//! vectors kept, one sheet per page; the system prints it (CUPS on Linux
//! and macOS).

use egui::{Color32, RichText};
use gafira_doc::{Document, PageId};
use gafira_engine::Gafira;
use gafira_ports::print::{Duplex, Orientation, PrintOptions, Printer, Printing};

use crate::charts::plain;
use crate::export::{self, Pages, Refusal};
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// The papers offered: the printer's own, then the usual sizes by their
/// CUPS names.
const PAPERS: [(&str, Option<&str>); 6] = [
    ("print.paper_printer", None),
    ("print.paper_a4", Some("A4")),
    ("print.paper_letter", Some("Letter")),
    ("print.paper_legal", Some("Legal")),
    ("print.paper_a3", Some("A3")),
    ("print.paper_a5", Some("A5")),
];

/// The dialog «Imprimir».
pub(crate) struct Dialog {
    printers: Vec<Printer>,
    chosen: usize,
    copies: String,
    /// The export dialog set to PDF: its pages and range are the print's.
    pdf: export::Dialog,
    paper: usize,
    orientation: Orientation,
    fit: bool,
    gray: bool,
    duplex: Duplex,
    preview: Option<(PageId, Option<egui::TextureHandle>)>,
}

/// What the dialog asks.
pub(crate) enum Answer {
    Open,
    Cancel,
    Print,
    /// «Configurar impresoras…».
    Configure,
    /// The list of printers again.
    Refresh,
}

impl Dialog {
    /// The images that move, at these instants (spec 173).
    pub(crate) fn at_instants(
        mut self,
        instants: Option<std::collections::BTreeMap<gafira_doc::NodeId, u64>>,
    ) -> Self {
        self.pdf = self.pdf.at_instants(instants);
        self
    }

    /// The dialog for the page of the selection, if any, with the printers
    /// of the system, the default one first and chosen (S124-01).
    pub(crate) fn new(engine: &Gafira, printing: &dyn Printing, page: Option<PageId>) -> Self {
        let mut pdf = export::Dialog::new(export::formats(engine), page);
        if let Some(index) = pdf.formats.iter().position(|f| f.id == "pdf") {
            pdf.pick(index);
        }
        pdf.choose_pages(Pages::All);
        let mut dialog = Self {
            printers: Vec::new(),
            chosen: 0,
            copies: "1".into(),
            pdf,
            paper: 0,
            orientation: Orientation::Auto,
            fit: true,
            gray: false,
            duplex: Duplex::Off,
            preview: None,
        };
        dialog.refresh(printing);
        dialog
    }

    /// Reads the printers of the system again, keeping the chosen one.
    pub(crate) fn refresh(&mut self, printing: &dyn Printing) {
        let was = self.printers.get(self.chosen).map(|p| p.name.clone());
        self.printers = printing.printers().unwrap_or_else(|error| {
            eprintln!("printers: {error}");
            Vec::new()
        });
        self.chosen = was
            .and_then(|name| self.printers.iter().position(|p| p.name == name))
            .unwrap_or(0);
    }

    /// The export of the PDF that prints.
    pub(crate) fn export(&self) -> &export::Dialog {
        &self.pdf
    }

    /// The printer chosen, if there is one.
    pub(crate) fn printer(&self) -> Option<&Printer> {
        self.printers.get(self.chosen)
    }

    /// How the job prints, named `title` in the queue.
    pub(crate) fn options(&self, title: String) -> Option<PrintOptions> {
        Some(PrintOptions {
            printer: self.printer()?.name.clone(),
            title,
            copies: copies(&self.copies),
            media: PAPERS[self.paper].1.map(str::to_owned),
            orientation: self.orientation,
            fit: self.fit,
            gray: self.gray,
            duplex: self.duplex,
        })
    }
}

/// The copies typed, 1 to 999.
fn copies(text: &str) -> u32 {
    text.trim().parse::<u32>().unwrap_or(1).clamp(1, 999)
}

/// The dialog over the screen: the preview on the left, the printer and
/// the settings on the right, «Imprimir» at the bottom right.
pub(crate) fn show(
    ctx: &egui::Context,
    theme: &Theme,
    texts: &Texts,
    engine: &mut Gafira,
    dialog: &mut Dialog,
) -> Answer {
    let mut answer = Answer::Open;
    let document = engine.edit().document();
    let pages = document
        .as_deref()
        .map_or(Err(Refusal::Nothing), |d| export::scope(&dialog.pdf, d));
    refresh_preview(
        ctx,
        engine,
        dialog,
        pages.as_ref().ok().and_then(|p| p.first().copied()),
    );
    let t = |key: &'static str| plain(texts, key);
    let frame = egui::Frame::popup(&ctx.style())
        .inner_margin(egui::Margin::same(24))
        .corner_radius(theme.radius_md());
    egui::Modal::new(egui::Id::new("print"))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(660.0);
            ui.label(RichText::new(t("print.title")).font(theme.font("h3")));
            ui.add_space(16.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(220.0);
                    preview(ui, theme, dialog, document.as_deref());
                    if let Ok(pages) = &pages {
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(texts.t(&gafira_doc::msg!(
                                "print.sheets",
                                count =
                                    Count(pages.len() as u64 * u64::from(copies(&dialog.copies)))
                            )))
                            .color(theme.c("text.muted")),
                        );
                    }
                });
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    if settings(ui, theme, texts, dialog, document.as_deref(), &pages) {
                        answer = Answer::Configure;
                    }
                });
            });
            ui.add_space(20.0);
            ui.separator();
            ui.add_space(12.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let ready = pages.is_ok() && dialog.printer().is_some();
                let print = ui.add_enabled_ui(ready, |ui| {
                    ui.add(
                        egui::Button::new(
                            RichText::new(t("print.action"))
                                .font(theme.font("ui-label"))
                                .color(theme.c("primary.fg")),
                        )
                        .fill(theme.c("primary.bg"))
                        .corner_radius(theme.radius_md())
                        .min_size(egui::vec2(140.0, 40.0)),
                    )
                });
                if print.inner.clicked() {
                    answer = Answer::Print;
                }
                ui.add_space(8.0);
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(t("leave.cancel")).font(theme.font("ui-label")),
                        )
                        .corner_radius(theme.radius_md())
                        .min_size(egui::vec2(110.0, 40.0)),
                    )
                    .clicked()
                {
                    answer = Answer::Cancel;
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    if ui.link(t("print.refresh")).clicked() {
                        answer = Answer::Refresh;
                    }
                });
            });
        });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        answer = Answer::Cancel;
    }
    answer
}

/// The settings, rows of a two-column grid; whether «Configurar
/// impresoras…» was pressed.
fn settings(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    dialog: &mut Dialog,
    document: Option<&Document>,
    pages: &Result<Vec<PageId>, Refusal>,
) -> bool {
    const WIDE: f32 = 260.0;
    let t = |key: &'static str| plain(texts, key);
    let mut configure = false;
    let name = |ui: &mut egui::Ui, text: String| {
        ui.label(RichText::new(text).font(theme.font("ui-label")));
    };
    egui::Grid::new("print.settings")
        .num_columns(2)
        .spacing([16.0, 10.0])
        .show(ui, |ui| {
            name(ui, t("print.printer"));
            ui.vertical(|ui| {
                if dialog.printers.is_empty() {
                    ui.label(RichText::new(t("print.no_printers")).color(theme.c("error.fg")));
                } else {
                    let label = |p: &Printer| {
                        let shown = p.name.replace('_', " ");
                        if p.default {
                            format!("{shown} {}", t("print.default"))
                        } else {
                            shown
                        }
                    };
                    let selected = dialog.printer().map(label).unwrap_or_default();
                    egui::ComboBox::from_id_salt("print.printer")
                        .width(WIDE)
                        .selected_text(selected)
                        .show_ui(ui, |ui| {
                            for (i, p) in dialog.printers.iter().enumerate() {
                                if ui.selectable_label(i == dialog.chosen, label(p)).clicked() {
                                    dialog.chosen = i;
                                }
                            }
                        });
                }
                if ui.link(t("print.configure")).clicked() {
                    configure = true;
                }
            });
            ui.end_row();

            name(ui, t("print.copies"));
            ui.add(widgets::field(&mut dialog.copies, "1".into()).desired_width(80.0));
            ui.end_row();

            name(ui, t("export.pages"));
            let choices = [
                (Pages::All, "export.pages_all"),
                (Pages::Current, "export.pages_current"),
                (Pages::Range, "export.pages_range"),
            ];
            let shown = choices
                .iter()
                .find(|(p, _)| *p == dialog.pdf.pages)
                .map(|(_, key)| t(key))
                .unwrap_or_default();
            egui::ComboBox::from_id_salt("print.pages")
                .width(WIDE)
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (choice, key) in choices {
                        if ui
                            .selectable_label(dialog.pdf.pages == choice, t(key))
                            .clicked()
                        {
                            dialog.pdf.choose_pages(choice);
                        }
                    }
                });
            ui.end_row();
            if dialog.pdf.pages == Pages::Range {
                ui.label("");
                ui.vertical(|ui| {
                    ui.add(
                        widgets::field(&mut dialog.pdf.range, t("export.range_hint"))
                            .desired_width(WIDE),
                    );
                    if let Err(Refusal::Range(_)) = pages {
                        let count = document.map_or(0, |d| d.pages().len());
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

            name(ui, t("print.paper"));
            egui::ComboBox::from_id_salt("print.paper")
                .width(WIDE)
                .selected_text(t(PAPERS[dialog.paper].0))
                .show_ui(ui, |ui| {
                    for (i, (key, _)) in PAPERS.iter().enumerate() {
                        if ui.selectable_label(dialog.paper == i, t(key)).clicked() {
                            dialog.paper = i;
                        }
                    }
                });
            ui.end_row();

            name(ui, t("print.orientation"));
            ui.horizontal(|ui| {
                for (value, key) in [
                    (Orientation::Auto, "print.auto"),
                    (Orientation::Portrait, "print.portrait"),
                    (Orientation::Landscape, "print.landscape"),
                ] {
                    ui.radio_value(&mut dialog.orientation, value, t(key));
                }
            });
            ui.end_row();

            name(ui, t("print.scale"));
            ui.horizontal(|ui| {
                ui.radio_value(&mut dialog.fit, true, t("print.fit"));
                ui.radio_value(&mut dialog.fit, false, t("print.actual"));
            });
            ui.end_row();

            name(ui, t("print.color"));
            ui.horizontal(|ui| {
                ui.radio_value(&mut dialog.gray, false, t("print.in_color"));
                ui.radio_value(&mut dialog.gray, true, t("print.gray"));
            });
            ui.end_row();

            name(ui, t("print.duplex"));
            ui.horizontal(|ui| {
                for (value, key) in [
                    (Duplex::Off, "print.one_side"),
                    (Duplex::LongEdge, "print.long_edge"),
                    (Duplex::ShortEdge, "print.short_edge"),
                ] {
                    ui.radio_value(&mut dialog.duplex, value, t(key));
                }
            });
            ui.end_row();
        });
    configure
}

/// Draws the first page that prints again when it changed.
fn refresh_preview(
    ctx: &egui::Context,
    engine: &Gafira,
    dialog: &mut Dialog,
    page: Option<PageId>,
) {
    let Some(page) = page else {
        dialog.preview = None;
        return;
    };
    if dialog
        .preview
        .as_ref()
        .is_some_and(|(shown, _)| *shown == page)
    {
        return;
    }
    let texture = match engine.export().preview(page, false) {
        Ok(p) => Some(ctx.load_texture(
            "print-preview",
            egui::ColorImage::from_rgba_unmultiplied(
                [p.width as usize, p.height as usize],
                &p.rgba,
            ),
            egui::TextureOptions::LINEAR,
        )),
        Err(error) => {
            eprintln!("print preview: {error}");
            None
        }
    };
    dialog.preview = Some((page, texture));
}

/// The first page that prints, on its sheet: the paper chosen (its
/// proportions, turned as the orientation says) with the page fitted or at
/// its size; the printer's paper shows the page alone.
fn preview(ui: &mut egui::Ui, theme: &Theme, dialog: &Dialog, document: Option<&Document>) {
    let side = 220.0;
    let (frame, _) = ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::hover());
    let painter = ui.painter_at(frame);
    painter.rect_filled(frame, theme.radius_md(), theme.c("surface.sunken"));
    let Some((page, Some(texture))) = &dialog.preview else {
        return;
    };
    let image = texture.size_vec2();
    let page_mm = document
        .and_then(|d| {
            let p = d.page(*page)?;
            let dpi = f64::from(d.dpi().get());
            let w = p.size.width.to_px(dpi).ok()? / dpi * 25.4;
            let h = p.size.height.to_px(dpi).ok()? / dpi * 25.4;
            Some(egui::vec2(w as f32, h as f32))
        })
        .unwrap_or(image);
    let paper = match PAPERS[dialog.paper].1 {
        Some("A4") => egui::vec2(210.0, 297.0),
        Some("Letter") => egui::vec2(215.9, 279.4),
        Some("Legal") => egui::vec2(215.9, 355.6),
        Some("A3") => egui::vec2(297.0, 420.0),
        Some("A5") => egui::vec2(148.0, 210.0),
        _ => page_mm,
    };
    let landscape = match dialog.orientation {
        Orientation::Auto => page_mm.x > page_mm.y,
        Orientation::Portrait => false,
        Orientation::Landscape => true,
    };
    let paper = if landscape == (paper.x > paper.y) {
        paper
    } else {
        egui::vec2(paper.y, paper.x)
    };
    let k = (side - 24.0) / paper.x.max(paper.y);
    let sheet = egui::Rect::from_center_size(frame.center(), paper * k);
    painter.rect_filled(sheet, 0.0, Color32::WHITE);
    painter.rect_stroke(
        sheet,
        0.0,
        egui::Stroke::new(1.0, theme.c("border")),
        egui::StrokeKind::Outside,
    );
    let size = if dialog.fit {
        let fit = (sheet.width() / page_mm.x).min(sheet.height() / page_mm.y);
        page_mm * fit
    } else {
        page_mm * k
    };
    let at = egui::Rect::from_center_size(sheet.center(), size);
    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    let tint = Color32::WHITE;
    ui.painter_at(sheet).image(texture.id(), at, uv, tint);
    if dialog.gray {
        // A hint of grey over the colours: the printer does the real thing.
        ui.painter_at(sheet).rect_filled(
            at,
            0.0,
            Color32::from_rgba_unmultiplied(128, 128, 128, 90),
        );
    }
}

/// The notice when the job reached the printer.
pub(crate) fn sent(texts: &Texts, printer: &str) -> String {
    texts.t(&gafira_doc::msg!(
        "print.sent",
        printer = Text(printer.replace('_', " "))
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Copies are 1 to 999 whatever is typed.
    #[test]
    fn copies_are_kept_in_range() {
        assert_eq!(copies("3"), 3);
        assert_eq!(copies(""), 1);
        assert_eq!(copies("0"), 1);
        assert_eq!(copies("5000"), 999);
        assert_eq!(copies("x"), 1);
    }
}
