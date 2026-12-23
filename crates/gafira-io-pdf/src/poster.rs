//! A page printed as a poster over several sheets (spec 145): one PDF page
//! per sheet, of the paper's size, each showing its window of the page
//! scaled once to the poster's size. Vectors and real text are kept; a page
//! with a step that has no vector form, or «Aplanar», is drawn as pixels,
//! sheet by sheet, at the resolution asked.

use std::io::{self, Write};

use gafira_doc::contract::{
    CancelToken, ParamChoice, ParamDef, ParamKind, ParamSchema, ParamValues, Progress,
};
use gafira_doc::msg;
use gafira_doc::msg::{Message, MessageKey, ToMessage};
use gafira_geom::IRect;
use gafira_geom::poster::{
    A4, LETTER, Margins, PosterError, PosterOptions, PosterPlan, SizeMode, plan, um_to_points,
};
use gafira_io_image::straight_srgb8;
use gafira_ports::common::LegalClass;
use gafira_ports::export::{
    ExportCaps, ExportError, ExportIssue, ExportJob, ExportReport, ExportRequest, ExportScope,
    ExportSink, ExportedFile, Exporter, IssueSeverity, PageRenderRequest,
};
use gafira_ports::format::{FormatDescriptor, FormatKind};
use gafira_time::Flicks;
use krilla::geom::{PathBuilder, Rect, Size, Transform};
use krilla::paint::FillRule;

use crate::{FLATTEN, vector};

/// The option ids of the poster.
pub const PAPER: &str = "paper";
pub const ORIENTATION: &str = "orientation";
pub const SIZE_MODE: &str = "size_mode";
pub const COLUMNS: &str = "columns";
pub const SIZE_MM: &str = "size_mm";
pub const MARGIN_MM: &str = "margin_mm";
pub const OVERLAP_MM: &str = "overlap_mm";
pub const MARKS: &str = "marks";
/// The part of the page printed, as shares of its width and height.
pub const CROP_X: &str = "crop_x";
pub const CROP_Y: &str = "crop_y";
pub const CROP_W: &str = "crop_w";
pub const CROP_H: &str = "crop_h";
/// The pixels per inch of a sheet drawn as pixels.
pub const PPI: &str = "ppi";

/// The band each side keeps for the cut marks when they are on (§4).
pub const MARK_BAND_UM: i64 = 4000;

/// The name of the one file the exporter writes.
pub const FILE_NAME: &str = "poster.pdf";

const PAPERS: &[ParamChoice] = &[
    ParamChoice {
        id: "letter",
        label: MessageKey("poster.paper_letter"),
    },
    ParamChoice {
        id: "a4",
        label: MessageKey("poster.paper_a4"),
    },
];

const ORIENTATIONS: &[ParamChoice] = &[
    ParamChoice {
        id: "portrait",
        label: MessageKey("poster.portrait"),
    },
    ParamChoice {
        id: "landscape",
        label: MessageKey("poster.landscape"),
    },
];

const SIZE_MODES: &[ParamChoice] = &[
    ParamChoice {
        id: "columns",
        label: MessageKey("poster.by_sheets"),
    },
    ParamChoice {
        id: "width",
        label: MessageKey("poster.by_width"),
    },
    ParamChoice {
        id: "height",
        label: MessageKey("poster.by_height"),
    },
];

/// The poster format: a PDF, kept apart from the plain one.
pub const POSTER_FORMAT: FormatDescriptor = FormatDescriptor {
    id: "pdf_poster",
    extensions: &["pdf"],
    mime: &["application/pdf"],
    signatures: &[],
    kind: FormatKind::Document,
    legal: LegalClass::RoyaltyFree,
};

/// The settings of a poster read from export options: its plan settings
/// and the share of the page it prints.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub options: PosterOptions,
    /// x, y, width and height as shares of the page.
    pub crop: (f64, f64, f64, f64),
    pub marks: bool,
    pub ppi: f64,
}

fn mm(value: f64) -> i64 {
    (value * 1000.0).round() as i64
}

impl Settings {
    /// The settings of `options`, every default filled in.
    #[must_use]
    pub fn of(options: &ParamValues) -> Self {
        let paper = match options.choice(PAPER) {
            Some("a4") => A4,
            _ => LETTER,
        };
        let paper = match options.choice(ORIENTATION) {
            Some("landscape") => paper.landscape(),
            _ => paper,
        };
        let size = options.float(SIZE_MM).unwrap_or(600.0);
        let size = match options.choice(SIZE_MODE) {
            Some("width") => SizeMode::Width(mm(size)),
            Some("height") => SizeMode::Height(mm(size)),
            _ => SizeMode::Columns(options.int(COLUMNS).unwrap_or(3).clamp(1, 1000) as u32),
        };
        let marks = options.bool(MARKS).unwrap_or(false);
        let share = |id, default: f64| options.float(id).unwrap_or(default).clamp(0.0, 1.0);
        let (x, y) = (share(CROP_X, 0.0), share(CROP_Y, 0.0));
        let w = share(CROP_W, 1.0).min(1.0 - x);
        let h = share(CROP_H, 1.0).min(1.0 - y);
        Self {
            options: PosterOptions {
                paper,
                margins: Margins::all(mm(options.float(MARGIN_MM).unwrap_or(5.0))),
                guides: if marks { MARK_BAND_UM } else { 0 },
                overlap: mm(options.float(OVERLAP_MM).unwrap_or(5.0)),
                size,
            },
            crop: (x, y, w, h),
            marks,
            ppi: options.float(PPI).unwrap_or(300.0),
        }
    }
}

/// What a person reads for a wrong setting.
#[must_use]
pub fn problem_message(error: PosterError) -> Message {
    match error {
        PosterError::Source => msg!("poster.error_source"),
        PosterError::Margins => msg!("poster.error_margins"),
        PosterError::Guides | PosterError::NoRoom => msg!("poster.error_no_room"),
        PosterError::Overlap => msg!("poster.error_overlap"),
        PosterError::Size => msg!("poster.error_size"),
        PosterError::TooManySheets => msg!("poster.error_too_many"),
    }
}

fn invalid(detail: &str) -> ExportError {
    ExportError::Io(io::Error::new(io::ErrorKind::InvalidInput, detail))
}

/// The poster exporter.
pub struct PosterExporter {
    schema: ParamSchema,
}

impl Default for PosterExporter {
    fn default() -> Self {
        Self::new()
    }
}

impl PosterExporter {
    /// The exporter: three Letter sheets wide, portrait, 5 mm margins and
    /// overlap, no marks.
    #[must_use]
    pub fn new() -> Self {
        let def = |id, label, kind| ParamDef {
            id,
            label: MessageKey(label),
            kind,
            animatable: false,
        };
        let float = |min, max, default| ParamKind::Float { min, max, default };
        Self {
            schema: ParamSchema::new(vec![
                def(
                    PAPER,
                    "poster.paper",
                    ParamKind::Choice {
                        options: PAPERS,
                        default: "letter",
                    },
                ),
                def(
                    ORIENTATION,
                    "poster.orientation",
                    ParamKind::Choice {
                        options: ORIENTATIONS,
                        default: "portrait",
                    },
                ),
                def(
                    SIZE_MODE,
                    "poster.size_mode",
                    ParamKind::Choice {
                        options: SIZE_MODES,
                        default: "columns",
                    },
                ),
                def(
                    COLUMNS,
                    "poster.columns",
                    ParamKind::Int {
                        min: 1,
                        max: 40,
                        default: 3,
                    },
                ),
                def(SIZE_MM, "poster.size_mm", float(10.0, 20_000.0, 600.0)),
                def(MARGIN_MM, "poster.margin_mm", float(0.0, 50.0, 5.0)),
                def(OVERLAP_MM, "poster.overlap_mm", float(0.0, 50.0, 5.0)),
                def(MARKS, "poster.marks", ParamKind::Bool { default: false }),
                def(CROP_X, "poster.crop", float(0.0, 1.0, 0.0)),
                def(CROP_Y, "poster.crop", float(0.0, 1.0, 0.0)),
                def(CROP_W, "poster.crop", float(0.0, 1.0, 1.0)),
                def(CROP_H, "poster.crop", float(0.0, 1.0, 1.0)),
                def(PPI, "poster.ppi", float(150.0, 600.0, 300.0)),
                def(
                    FLATTEN,
                    "export.pdf_flatten",
                    ParamKind::Bool { default: false },
                ),
            ]),
        }
    }

    fn options(&self, request: &ExportRequest) -> Result<ParamValues, ExportError> {
        self.schema
            .resolve(&request.options)
            .map_err(|_| invalid("invalid poster options"))
    }
}

/// x, y, width and height in page px.
type Crop = (f64, f64, f64, f64);

/// The plan of the page `page` of `job` with `settings`, and the crop in
/// page px.
fn page_plan(
    job: &ExportJob<'_>,
    page: gafira_doc::PageId,
    settings: &Settings,
) -> Result<(PosterPlan, Crop), ExportError> {
    let page = job
        .document
        .page(page)
        .ok_or_else(|| invalid("the page is not in the document"))?;
    let px = page
        .size
        .to_px(job.document.dpi())
        .map_err(|_| invalid("the page size is not finite"))?;
    let (x, y, w, h) = settings.crop;
    let crop = (
        x * px.width(),
        y * px.height(),
        w * px.width(),
        h * px.height(),
    );
    let plan = plan((crop.2, crop.3), &settings.options).map_err(|e| {
        ExportError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("poster: {e:?}"),
        ))
    })?;
    Ok((plan, crop))
}

impl Exporter for PosterExporter {
    fn descriptor(&self) -> &FormatDescriptor {
        &POSTER_FORMAT
    }

    fn capabilities(&self) -> ExportCaps {
        ExportCaps {
            multipage: true,
            ..ExportCaps::default()
        }
    }

    fn options_schema(&self) -> &ParamSchema {
        &self.schema
    }

    fn validate(&self, request: &ExportRequest) -> Vec<ExportIssue> {
        let blocking = |message| ExportIssue {
            severity: IssueSeverity::Error,
            message,
        };
        let mut issues = Vec::new();
        if let Err(error) = self.schema.check_values(&request.options) {
            issues.push(blocking(error.to_message()));
            return issues;
        }
        match &request.scope {
            ExportScope::Pages(pages) if pages.len() == 1 => {}
            ExportScope::Pages(_) => issues.push(blocking(msg!("poster.one_page"))),
            ExportScope::Nodes { .. } => {
                issues.push(blocking(msg!("export.selection_unsupported")));
            }
            ExportScope::Pieces { .. } => {
                issues.push(blocking(msg!("export.pieces_unsupported")));
            }
        }
        // The settings alone, on a square design: the export checks the
        // page's own proportions again.
        if let Ok(options) = self.schema.resolve(&request.options) {
            let settings = Settings::of(&options);
            let (_, _, w, h) = settings.crop;
            if let Err(error) = plan((w.max(1e-6), h.max(1e-6)), &settings.options) {
                issues.push(blocking(problem_message(error)));
            }
        }
        issues
    }

    fn export(
        &self,
        job: &ExportJob<'_>,
        sink: &mut dyn ExportSink,
        progress: &dyn Progress,
        cancel: &CancelToken,
    ) -> Result<ExportReport, ExportError> {
        let options = self.options(job.request)?;
        let settings = Settings::of(&options);
        let ExportScope::Pages(pages) = &job.request.scope else {
            return Err(invalid("a poster prints one page"));
        };
        let [page] = pages.as_slice() else {
            return Err(invalid("a poster prints one page"));
        };
        let (plan, crop) = page_plan(job, *page, &settings)?;
        let flatten = options.bool(FLATTEN).unwrap_or(false);
        let ops = if flatten {
            None
        } else {
            job.pages.vectors(*page, cancel)?
        };
        // Page px to PDF points on the poster: the design scaled once.
        let k = um_to_points(plan.poster.w) / crop.2;
        let vector_settings = vector::Settings {
            profile: vector::Profile::Rgb,
            compress: false,
            image_quality: crate::IMAGE_QUALITY_USUAL,
            image_density: 2.0,
            points: k,
        };
        let (paper_w, paper_h) = (
            um_to_points(plan.paper.w) as f32,
            um_to_points(plan.paper.h) as f32,
        );
        let mut pdf = krilla::Document::new();
        let mut fonts = vector::Fonts::default();
        let mut drawn_as_pixels = false;
        for tile in &plan.tiles {
            cancel.check()?;
            let sheet = krilla::page::PageSettings::from_wh(paper_w, paper_h)
                .ok_or_else(|| invalid("the paper has no area"))?;
            let mut pdf_page = pdf.start_page_with(sheet);
            let mut surface = pdf_page.surface();
            let window = Rect::from_xywh(
                um_to_points(tile.paper.x) as f32,
                um_to_points(tile.paper.y) as f32,
                um_to_points(tile.paper.w) as f32,
                um_to_points(tile.paper.h) as f32,
            )
            .ok_or_else(|| invalid("a sheet has no window"))?;
            let mut clip = PathBuilder::new();
            clip.push_rect(window);
            let clip = clip
                .finish()
                .ok_or_else(|| invalid("a sheet has no window"))?;
            surface.push_clip_path(&clip, &FillRule::NonZero);
            // The poster's point (tile.poster.x, y) at the window's corner.
            let dx = um_to_points(tile.paper.x - tile.poster.x) - crop.0 * k;
            let dy = um_to_points(tile.paper.y - tile.poster.y) - crop.1 * k;
            surface.push_transform(&Transform::from_translate(dx as f32, dy as f32));
            let drawn = ops
                .as_ref()
                .is_some_and(|ops| vector::draw(&mut surface, ops, &vector_settings, &mut fonts));
            surface.pop();
            if !drawn {
                drawn_as_pixels = true;
                // Only the window, at the resolution asked: page px of the
                // window × the scale that gives `ppi` on paper.
                let scale = (settings.ppi / 72.0 * k).clamp(0.05, 16.0);
                let x0 = (crop.0 + um_to_points(tile.poster.x) / k) * scale;
                let y0 = (crop.1 + um_to_points(tile.poster.y) / k) * scale;
                let x1 = (crop.0 + um_to_points(tile.poster.x + tile.poster.w) / k) * scale;
                let y1 = (crop.1 + um_to_points(tile.poster.y + tile.poster.h) / k) * scale;
                let region = IRect::new(
                    x0.floor() as i32,
                    y0.floor() as i32,
                    (x1.ceil() as i32).max(x0.floor() as i32 + 1),
                    (y1.ceil() as i32).max(y0.floor() as i32 + 1),
                );
                let image = job.pages.render(
                    &PageRenderRequest {
                        page: *page,
                        time: Flicks::default(),
                        scale: scale as f32,
                        region,
                        transparent: false,
                    },
                    cancel,
                )?;
                let pixels =
                    straight_srgb8(&image).ok_or_else(|| invalid("the render is a mask"))?;
                // The region drawn from its own top left, which may sit a
                // fraction of a pixel before the window.
                let points = 1.0 / scale * k;
                let left = (f64::from(region.x0) / scale - crop.0) * k
                    + um_to_points(tile.paper.x - tile.poster.x);
                let top = (f64::from(region.y0) / scale - crop.1) * k
                    + um_to_points(tile.paper.y - tile.poster.y);
                let size = Size::from_wh(
                    (f64::from(image.width()) * points) as f32,
                    (f64::from(image.height()) * points) as f32,
                )
                .ok_or_else(|| invalid("a sheet has no window"))?;
                surface.push_transform(&Transform::from_translate(left as f32, top as f32));
                let bitmap =
                    krilla::image::Image::from_rgba8(pixels, image.width(), image.height());
                surface.draw_image(bitmap, size);
                surface.pop();
            }
            surface.pop();
            if settings.marks {
                corner_marks(&mut surface, window);
            }
            surface.finish();
            pdf_page.finish();
            progress.report(tile.page as f32 / (plan.tiles.len() + 1) as f32);
        }
        let bytes = pdf
            .finish()
            .map_err(|error| ExportError::Io(io::Error::other(format!("{error:?}"))))?;
        cancel.check()?;
        let mut out = sink.create(FILE_NAME)?;
        out.write_all(&bytes)?;
        out.flush()?;
        progress.report(1.0);
        Ok(ExportReport {
            files: vec![ExportedFile {
                name: FILE_NAME.to_owned(),
                bytes: bytes.len() as u64,
            }],
            warnings: if drawn_as_pixels && !flatten {
                vec![msg!("export.pdf_some_flattened")]
            } else {
                Vec::new()
            },
        })
    }
}

/// Short lines at the four corners of the window, in the band outside it:
/// where to cut, never over the art.
fn corner_marks(surface: &mut krilla::surface::Surface<'_>, window: Rect) {
    use krilla::color::rgb;
    use krilla::paint::Stroke;
    let length = um_to_points(MARK_BAND_UM - 500) as f32;
    let gap = um_to_points(500) as f32;
    let mut marks = PathBuilder::new();
    let (l, t, r, b) = (window.left(), window.top(), window.right(), window.bottom());
    for (x, y, sx, sy) in [
        (l, t, -1.0, -1.0),
        (r, t, 1.0, -1.0),
        (l, b, -1.0, 1.0),
        (r, b, 1.0, 1.0),
    ] {
        // Along the edge's line, outside the window.
        marks.move_to(x + sx * gap, y);
        marks.line_to(x + sx * (gap + length), y);
        marks.move_to(x, y + sy * gap);
        marks.line_to(x, y + sy * (gap + length));
    }
    let Some(path) = marks.finish() else {
        return;
    };
    surface.set_fill(None);
    surface.set_stroke(Some(Stroke {
        paint: rgb::Color::new(0, 0, 0).into(),
        width: 0.3,
        ..Stroke::default()
    }));
    surface.draw_path(&path);
    surface.set_stroke(None);
}
