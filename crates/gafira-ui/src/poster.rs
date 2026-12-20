//! «Póster en varias hojas» (spec 145): a page, or the selection, printed
//! larger than the printer's paper. The dialog shows how the design is
//! split, the sheets it takes and the final size; the PDF is the poster
//! exporter's, run on its thread like any export.

use std::sync::Arc;

use egui::{Color32, Pos2, Rect, RichText, Stroke, Vec2};
use gafira_doc::contract::{ParamValue, ParamValues};
use gafira_doc::msg::Message;
use gafira_doc::{Document, NodeId, Page, PageId};
use gafira_engine::Gafira;
use gafira_geom::poster::{
    A4, LETTER, Margins, PosterError, PosterOptions, PosterPlan, SizeMode, plan,
};
use gafira_ports::export::{ExportRequest, ExportScope};

use crate::charts::plain;
use crate::style::Theme;
use crate::text::Texts;

/// The id of the poster format and of its options (`gafira_io_pdf::poster`).
pub(crate) const FORMAT: &str = "pdf_poster";
const PAPER: &str = "paper";
const ORIENTATION: &str = "orientation";
const SIZE_MODE: &str = "size_mode";
const COLUMNS: &str = "columns";
const SIZE_MM: &str = "size_mm";
const MARGIN_MM: &str = "margin_mm";
const OVERLAP_MM: &str = "overlap_mm";
const MARKS: &str = "marks";
const CROP: [&str; 4] = ["crop_x", "crop_y", "crop_w", "crop_h"];
/// The band of the marks, as the exporter keeps it.
const MARK_BAND_UM: i64 = 4000;

/// The part of a page as shares of its width and height: x, y, w, h.
type Crop = (f64, f64, f64, f64);

/// What sets the size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Columns,
    Width,
    Height,
}

/// The dialog «Póster en varias hojas».
pub(crate) struct Dialog {
    page: PageId,
    /// The selected elements, when there are some.
    selection: Vec<NodeId>,
    use_selection: bool,
    a4: bool,
    landscape: bool,
    mode: Mode,
    columns: u32,
    /// The final width or height, in cm, as typed (a comma or a point).
    size_cm: String,
    margin_mm: String,
    overlap_mm: String,
    marks: bool,
    /// The sheets one by one instead of the poster put together.
    sheets: bool,
    preview: Option<((PageId, bool), Option<egui::TextureHandle>)>,
}

/// What the dialog asks.
pub(crate) enum Answer {
    Open,
    Cancel,
    Export,
}

/// A number typed with a comma or a point.
fn number(text: &str) -> Option<f64> {
    let value: f64 = text.trim().replace(',', ".").parse().ok()?;
    value.is_finite().then_some(value)
}

fn um(mm: f64) -> i64 {
    (mm * 1000.0).round() as i64
}

/// A length in cm for a person: `60` or `45,5`.
fn cm(um: i64) -> String {
    let value = um as f64 / 10_000.0;
    let text = format!("{value:.1}");
    text.trim_end_matches(".0").replace('.', ",")
}

/// The box around `nodes` of `page`, in page px.
fn bounds(page: &Page, nodes: &[NodeId]) -> Option<kurbo::Rect> {
    let mut all: Option<kurbo::Rect> = None;
    for id in nodes {
        let node = page.node(*id)?;
        let p = node.base.placement;
        let rect = p
            .to_transform()
            .transform_rect_bbox(kurbo::Rect::new(0.0, 0.0, p.w, p.h));
        all = Some(all.map_or(rect, |a| a.union(rect)));
    }
    all.filter(|r| r.width() > 0.0 && r.height() > 0.0 && r.is_finite())
}

/// `document` with `page` keeping only `nodes` and what is inside them, on
/// a white page: the selection alone (§3: only the objects chosen).
pub(crate) fn selection_only(
    document: &Document,
    page: PageId,
    nodes: &[NodeId],
) -> Option<Document> {
    let source = document.page(page)?;
    let mut keep = std::collections::BTreeSet::new();
    let mut stack: Vec<NodeId> = nodes.to_vec();
    while let Some(id) = stack.pop() {
        if keep.insert(id)
            && let Some(node) = source.node(id)
        {
            stack.extend(node.children.iter().copied());
        }
    }
    let mut out = Page::clone(source);
    out.nodes.retain(|id, _| keep.contains(id));
    // The chosen ones that are not inside another chosen one, in their
    // order on the page; a group does not move its children (absolute
    // placements), so a child stands alone.
    let mut order: Vec<NodeId> = Vec::new();
    let mut walk: Vec<NodeId> = source.roots.iter().rev().copied().collect();
    while let Some(id) = walk.pop() {
        if nodes.contains(&id) {
            order.push(id);
        }
        if let Some(node) = source.node(id) {
            walk.extend(node.children.iter().rev().copied());
        }
    }
    out.roots = order
        .iter()
        .copied()
        .filter(|id| {
            !order.iter().any(|other| {
                other != id && source.node(*other).is_some_and(|n| n.children.contains(id))
            })
        })
        .collect();
    out.background = None;
    Document::from_parts_with_assets(
        document.next_id(),
        document.dpi(),
        vec![Arc::new(out)],
        document.assets().clone(),
    )
    .ok()
}

impl Dialog {
    /// The dialog for `page` (the first page without one) and the selected
    /// `nodes` of it: three Letter sheets wide, portrait, 5 mm margins and
    /// overlap.
    pub(crate) fn new(document: &Document, page: Option<PageId>, nodes: &[NodeId]) -> Option<Self> {
        let page = page
            .filter(|p| document.page(*p).is_some())
            .or_else(|| document.pages().first().map(|p| p.id))?;
        let selection: Vec<NodeId> = nodes
            .iter()
            .copied()
            .filter(|n| document.page(page).is_some_and(|p| p.node(*n).is_some()))
            .collect();
        Some(Self {
            page,
            use_selection: !selection.is_empty(),
            selection,
            a4: false,
            landscape: false,
            mode: Mode::Columns,
            columns: 3,
            size_cm: "60".to_owned(),
            margin_mm: "5".to_owned(),
            overlap_mm: "5".to_owned(),
            marks: false,
            sheets: false,
            preview: None,
        })
    }

    /// The design that prints: the page, or the selection alone; its page,
    /// and the part of it as shares of its width and height.
    fn source(&self, document: &Document) -> Option<(Arc<Document>, Crop, (f64, f64))> {
        let page = document.page(self.page)?;
        let px = page.size.to_px(document.dpi()).ok()?;
        let (w, h) = (px.width(), px.height());
        if self.use_selection
            && let Some(rect) = bounds(page, &self.selection)
            && let Some(alone) = selection_only(document, self.page, &self.selection)
        {
            let rect = rect.intersect(kurbo::Rect::new(0.0, 0.0, w, h));
            if rect.width() > 0.0 && rect.height() > 0.0 {
                let crop = (
                    rect.x0 / w,
                    rect.y0 / h,
                    rect.width() / w,
                    rect.height() / h,
                );
                return Some((Arc::new(alone), crop, (rect.width(), rect.height())));
            }
        }
        Some((Arc::new(document.clone()), (0.0, 0.0, 1.0, 1.0), (w, h)))
    }

    /// The plan settings of the dialog, or the field that is wrong.
    fn options(&self) -> Result<PosterOptions, PosterError> {
        let paper = if self.a4 { A4 } else { LETTER };
        let paper = if self.landscape {
            paper.landscape()
        } else {
            paper
        };
        let margin = number(&self.margin_mm).ok_or(PosterError::Margins)?;
        let overlap = number(&self.overlap_mm).ok_or(PosterError::Overlap)?;
        let size = match self.mode {
            Mode::Columns => SizeMode::Columns(self.columns),
            Mode::Width | Mode::Height => {
                let cm = number(&self.size_cm).ok_or(PosterError::Size)?;
                let value = um(cm * 10.0);
                if self.mode == Mode::Width {
                    SizeMode::Width(value)
                } else {
                    SizeMode::Height(value)
                }
            }
        };
        Ok(PosterOptions {
            paper,
            margins: Margins::all(um(margin)),
            guides: if self.marks { MARK_BAND_UM } else { 0 },
            overlap: um(overlap),
            size,
        })
    }

    /// The plan of the poster of `document`.
    fn plan(&self, document: &Document) -> Result<PosterPlan, PosterError> {
        let (_, _, size) = self.source(document).ok_or(PosterError::Source)?;
        plan(size, &self.options()?)
    }

    /// The export of the poster: its document (the page, or the selection
    /// alone) and its request.
    pub(crate) fn request(&self, document: &Document) -> Option<(Arc<Document>, ExportRequest)> {
        let (doc, crop, _) = self.source(document)?;
        let poster = self.plan(document).ok()?;
        let options = self.options().ok()?;
        let mut values = ParamValues::new();
        let choice = |v: &str| ParamValue::Choice(v.to_owned());
        values.set(PAPER, choice(if self.a4 { "a4" } else { "letter" }));
        values.set(
            ORIENTATION,
            choice(if self.landscape {
                "landscape"
            } else {
                "portrait"
            }),
        );
        // The size the plan gave, so the PDF has the sheets shown.
        match self.mode {
            Mode::Columns => {
                values.set(SIZE_MODE, choice("columns"));
                values.set(COLUMNS, ParamValue::Int(i64::from(self.columns)));
            }
            Mode::Width | Mode::Height => {
                values.set(SIZE_MODE, choice("width"));
                values.set(SIZE_MM, ParamValue::Float(poster.poster.w as f64 / 1000.0));
            }
        }
        values.set(
            MARGIN_MM,
            ParamValue::Float(options.margins.left as f64 / 1000.0),
        );
        values.set(
            OVERLAP_MM,
            ParamValue::Float(options.overlap as f64 / 1000.0),
        );
        values.set(MARKS, ParamValue::Bool(self.marks));
        for (id, value) in CROP.iter().zip([crop.0, crop.1, crop.2, crop.3]) {
            values.set(*id, ParamValue::Float(value));
        }
        let page = doc.pages().first().map(|p| p.id)?;
        Some((
            doc,
            ExportRequest {
                format_id: FORMAT.to_owned(),
                scope: ExportScope::Pages(vec![page]),
                options: values,
            },
        ))
    }
}

/// What a person reads for a wrong setting.
fn problem(error: PosterError) -> Message {
    match error {
        PosterError::Source => gafira_doc::msg!("poster.error_source"),
        PosterError::Margins => gafira_doc::msg!("poster.error_margins"),
        PosterError::Guides | PosterError::NoRoom => gafira_doc::msg!("poster.error_no_room"),
        PosterError::Overlap => gafira_doc::msg!("poster.error_overlap"),
        PosterError::Size => gafira_doc::msg!("poster.error_size"),
        PosterError::TooManySheets => gafira_doc::msg!("poster.error_too_many"),
    }
}

fn refresh_preview(ctx: &egui::Context, engine: &Gafira, dialog: &mut Dialog, document: &Document) {
    let key = (dialog.page, dialog.use_selection);
    if dialog.preview.as_ref().is_some_and(|(k, _)| *k == key) {
        return;
    }
    let texture = dialog.source(document).and_then(|(doc, _, _)| {
        let page = doc.pages().first()?.id;
        match engine.export().preview_document(&doc, page, (1200, 1200)) {
            Ok(p) => Some(ctx.load_texture(
                "poster-preview",
                egui::ColorImage::from_rgba_unmultiplied(
                    [p.width as usize, p.height as usize],
                    &p.rgba,
                ),
                egui::TextureOptions::LINEAR,
            )),
            Err(error) => {
                eprintln!("poster preview: {error}");
                None
            }
        }
    });
    dialog.preview = Some((key, texture));
}

/// The dialog, once a frame.
pub(crate) fn show(
    ctx: &egui::Context,
    theme: &Theme,
    texts: &Texts,
    engine: &mut Gafira,
    dialog: &mut Dialog,
) -> Answer {
    let mut answer = Answer::Open;
    let Some(document) = engine.edit().document() else {
        return Answer::Cancel;
    };
    refresh_preview(ctx, engine, dialog, &document);
    let planned = dialog.plan(&document);
    let crop = dialog
        .source(&document)
        .map_or((0.0, 0.0, 1.0, 1.0), |(_, crop, _)| crop);
    let t = |key: &'static str| plain(texts, key);
    let frame = egui::Frame::popup(&ctx.style())
        .inner_margin(egui::Margin::same(24))
        .corner_radius(theme.radius_md());
    egui::Modal::new(egui::Id::new("poster"))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(860.0);
            ui.label(RichText::new(t("poster.title")).font(theme.font("h3")));
            ui.label(
                RichText::new(t("poster.subtitle"))
                    .font(theme.font("body-sm"))
                    .color(theme.c("text.secondary")),
            );
            ui.add_space(16.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(480.0);
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut dialog.sheets, false, t("poster.view_assembled"));
                        ui.selectable_value(&mut dialog.sheets, true, t("poster.view_sheets"));
                    });
                    ui.add_space(6.0);
                    let texture = dialog.preview.as_ref().and_then(|(_, t)| t.as_ref());
                    preview(
                        ui,
                        theme,
                        texture,
                        crop,
                        planned.as_ref().ok(),
                        dialog.sheets,
                    );
                });
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    ui.set_width(330.0);
                    settings(ui, theme, texts, dialog);
                    ui.add_space(12.0);
                    summary(ui, theme, texts, &planned);
                });
            });
            ui.add_space(12.0);
            egui::Frame::NONE
                .fill(theme.c("surface.sunken"))
                .corner_radius(theme.radius_md())
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(t("poster.how_to_print"))
                            .font(theme.font("body-sm"))
                            .color(theme.c("text.secondary")),
                    );
                });
            ui.add_space(16.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let ready = planned.is_ok();
                let export = ui.add_enabled(
                    ready,
                    egui::Button::new(
                        RichText::new(t("poster.export"))
                            .font(theme.font("ui-label"))
                            .color(theme.c("primary.fg")),
                    )
                    .fill(theme.c("primary.bg"))
                    .corner_radius(theme.radius_md())
                    .min_size(egui::vec2(150.0, 40.0)),
                );
                if export.clicked() {
                    answer = Answer::Export;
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
            });
        });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        answer = Answer::Cancel;
    }
    answer
}

/// The settings, top to bottom: what prints, the paper, the size, the
/// margins and overlap, the marks.
fn settings(ui: &mut egui::Ui, theme: &Theme, texts: &Texts, dialog: &mut Dialog) {
    let t = |key: &'static str| plain(texts, key);
    let label = |ui: &mut egui::Ui, key: &'static str| {
        ui.label(
            RichText::new(t(key))
                .font(theme.font("body-sm"))
                .color(theme.c("text.secondary")),
        );
    };
    let width = ui.available_width();
    if !dialog.selection.is_empty() {
        label(ui, "poster.source");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut dialog.use_selection, false, t("poster.source_page"));
            ui.selectable_value(
                &mut dialog.use_selection,
                true,
                t("poster.source_selection"),
            );
        });
        ui.add_space(6.0);
    }
    label(ui, "poster.paper");
    ui.horizontal(|ui| {
        ui.selectable_value(&mut dialog.a4, false, t("poster.paper_letter"));
        ui.selectable_value(&mut dialog.a4, true, t("poster.paper_a4"));
    });
    ui.add_space(6.0);
    label(ui, "poster.orientation");
    ui.horizontal(|ui| {
        ui.selectable_value(&mut dialog.landscape, false, t("poster.portrait"));
        ui.selectable_value(&mut dialog.landscape, true, t("poster.landscape"));
    });
    ui.add_space(6.0);
    label(ui, "poster.size_mode");
    ui.horizontal(|ui| {
        ui.selectable_value(&mut dialog.mode, Mode::Columns, t("poster.by_sheets"));
        ui.selectable_value(&mut dialog.mode, Mode::Width, t("poster.by_width"));
        ui.selectable_value(&mut dialog.mode, Mode::Height, t("poster.by_height"));
    });
    ui.horizontal(|ui| match dialog.mode {
        Mode::Columns => {
            ui.add(egui::DragValue::new(&mut dialog.columns).range(1..=40));
            ui.label(t("poster.sheets_wide"));
        }
        Mode::Width | Mode::Height => {
            ui.add(egui::TextEdit::singleline(&mut dialog.size_cm).desired_width(80.0));
            ui.label("cm");
        }
    });
    ui.add_space(6.0);
    egui::Grid::new("poster.lengths")
        .num_columns(3)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            ui.label(t("poster.margin_mm"));
            ui.add(egui::TextEdit::singleline(&mut dialog.margin_mm).desired_width(60.0));
            ui.label("mm");
            ui.end_row();
            ui.label(t("poster.overlap_mm"));
            ui.add(egui::TextEdit::singleline(&mut dialog.overlap_mm).desired_width(60.0));
            ui.label("mm");
            ui.end_row();
        });
    ui.label(
        RichText::new(t("poster.overlap_hint"))
            .font(theme.font("caption"))
            .color(theme.c("text.secondary")),
    );
    ui.add_space(6.0);
    ui.checkbox(&mut dialog.marks, t("poster.marks"));
    let _ = width;
}

/// «6 hojas (3 × 2) · 60 × 45 cm», or what is wrong.
fn summary(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    planned: &Result<PosterPlan, PosterError>,
) {
    match planned {
        Ok(p) => {
            ui.label(
                RichText::new(texts.t(&gafira_doc::msg!(
                    "poster.summary_sheets",
                    count = Count(p.tiles.len() as u64),
                    columns = Count(u64::from(p.columns)),
                    rows = Count(u64::from(p.rows))
                )))
                .font(theme.font("h4")),
            );
            ui.label(texts.t(&gafira_doc::msg!(
                "poster.summary_size",
                width = Text(cm(p.poster.w)),
                height = Text(cm(p.poster.h))
            )));
        }
        Err(error) => {
            ui.label(RichText::new(texts.t(&problem(*error))).color(theme.c("error.fg")));
        }
    }
}

/// The poster put together, its joins and overlaps over it and the code of
/// each sheet; or the sheets one by one, each with its window.
fn preview(
    ui: &mut egui::Ui,
    theme: &Theme,
    texture: Option<&egui::TextureHandle>,
    crop: Crop,
    planned: Option<&PosterPlan>,
    sheets: bool,
) {
    let room = Vec2::new(480.0, 380.0);
    let (frame, _) = ui.allocate_exact_size(room, egui::Sense::hover());
    let painter = ui.painter_at(frame);
    painter.rect_filled(frame, theme.radius_md(), theme.c("surface.sunken"));
    let Some(p) = planned else {
        return;
    };
    let uv_of = |x0: f64, y0: f64, x1: f64, y1: f64| {
        Rect::from_min_max(
            Pos2::new((crop.0 + x0 * crop.2) as f32, (crop.1 + y0 * crop.3) as f32),
            Pos2::new((crop.0 + x1 * crop.2) as f32, (crop.1 + y1 * crop.3) as f32),
        )
    };
    let accent = theme.c("accent");
    let font = theme.font("caption");
    if sheets {
        // The sheets, a row after another, each at the paper's proportions.
        let gap = 8.0;
        let (cols, rows) = (p.columns as f32, p.rows as f32);
        let paper = Vec2::new(p.paper.w as f32, p.paper.h as f32);
        let k = ((room.x - 24.0 - gap * (cols - 1.0)) / (paper.x * cols))
            .min((room.y - 24.0 - gap * (rows - 1.0)) / (paper.y * rows));
        let total = Vec2::new(
            paper.x * k * cols + gap * (cols - 1.0),
            paper.y * k * rows + gap * (rows - 1.0),
        );
        let origin = frame.center() - total / 2.0;
        for tile in &p.tiles {
            let at = origin
                + Vec2::new(
                    tile.col as f32 * (paper.x * k + gap),
                    tile.row as f32 * (paper.y * k + gap),
                );
            let sheet = Rect::from_min_size(at, paper * k);
            painter.rect_filled(sheet, 0.0, Color32::WHITE);
            painter.rect_stroke(
                sheet,
                0.0,
                Stroke::new(1.0, theme.c("border")),
                egui::StrokeKind::Outside,
            );
            let window = Rect::from_min_size(
                at + Vec2::new(tile.paper.x as f32, tile.paper.y as f32) * k,
                Vec2::new(tile.paper.w as f32, tile.paper.h as f32) * k,
            );
            if let Some(texture) = texture {
                let (pw, ph) = (p.poster.w as f64, p.poster.h as f64);
                let uv = uv_of(
                    tile.poster.x as f64 / pw,
                    tile.poster.y as f64 / ph,
                    (tile.poster.x + tile.poster.w) as f64 / pw,
                    (tile.poster.y + tile.poster.h) as f64 / ph,
                );
                painter.image(texture.id(), window, uv, Color32::WHITE);
            }
            painter.text(
                sheet.left_top() + Vec2::new(3.0, 2.0),
                egui::Align2::LEFT_TOP,
                format!("F{}-C{}", tile.row + 1, tile.col + 1),
                font.clone(),
                theme.c("text.secondary"),
            );
        }
        return;
    }
    let size = Vec2::new(p.poster.w as f32, p.poster.h as f32);
    let k = ((room.x - 24.0) / size.x).min((room.y - 24.0) / size.y);
    let poster = Rect::from_center_size(frame.center(), size * k);
    painter.rect_filled(poster, 0.0, Color32::WHITE);
    if let Some(texture) = texture {
        painter.image(
            texture.id(),
            poster,
            uv_of(0.0, 0.0, 1.0, 1.0),
            Color32::WHITE,
        );
    }
    let overlap = accent.gamma_multiply(0.25);
    for tile in &p.tiles {
        let window = Rect::from_min_size(
            poster.min + Vec2::new(tile.poster.x as f32, tile.poster.y as f32) * k,
            Vec2::new(tile.poster.w as f32, tile.poster.h as f32) * k,
        );
        // The strip a sheet shares with the one at its right and below.
        if tile.col + 1 < p.columns
            && let Some(right) = p.tiles.get((tile.row * p.columns + tile.col + 1) as usize)
        {
            let x0 = poster.min.x + right.poster.x as f32 * k;
            painter.rect_filled(
                Rect::from_x_y_ranges(x0..=window.right(), window.top()..=window.bottom()),
                0.0,
                overlap,
            );
        }
        if tile.row + 1 < p.rows
            && let Some(below) = p
                .tiles
                .get(((tile.row + 1) * p.columns + tile.col) as usize)
        {
            let y0 = poster.min.y + below.poster.y as f32 * k;
            painter.rect_filled(
                Rect::from_x_y_ranges(window.left()..=window.right(), y0..=window.bottom()),
                0.0,
                overlap,
            );
        }
        painter.rect_stroke(
            window,
            0.0,
            Stroke::new(1.0, accent),
            egui::StrokeKind::Inside,
        );
        let code = format!("F{}-C{}", tile.row + 1, tile.col + 1);
        let galley = painter.layout_no_wrap(code, font.clone(), Color32::WHITE);
        let chip = Rect::from_center_size(window.center(), galley.size() + Vec2::new(8.0, 4.0));
        painter.rect_filled(chip, 3.0, accent.gamma_multiply(0.85));
        painter.galley(chip.min + Vec2::new(4.0, 2.0), galley, Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // S145: the option ids are the exporter's.
    #[test]
    fn s145_option_ids_are_the_exporters() {
        use gafira_io_pdf::poster as pdf;
        assert_eq!(FORMAT, pdf::POSTER_FORMAT.id);
        assert_eq!(
            [
                PAPER,
                ORIENTATION,
                SIZE_MODE,
                COLUMNS,
                SIZE_MM,
                MARGIN_MM,
                OVERLAP_MM,
                MARKS
            ],
            [
                pdf::PAPER,
                pdf::ORIENTATION,
                pdf::SIZE_MODE,
                pdf::COLUMNS,
                pdf::SIZE_MM,
                pdf::MARGIN_MM,
                pdf::OVERLAP_MM,
                pdf::MARKS
            ]
        );
        assert_eq!(CROP, [pdf::CROP_X, pdf::CROP_Y, pdf::CROP_W, pdf::CROP_H]);
        assert_eq!(MARK_BAND_UM, pdf::MARK_BAND_UM);
    }

    // S145: numbers with a comma or a point, lengths in cm for a person.
    #[test]
    fn s145_numbers_and_lengths() {
        assert_eq!(number("45,5"), Some(45.5));
        assert_eq!(number(" 60 "), Some(60.0));
        assert_eq!(number("x"), None);
        assert_eq!(cm(600_000), "60");
        assert_eq!(cm(455_775), "45,6");
    }
}
