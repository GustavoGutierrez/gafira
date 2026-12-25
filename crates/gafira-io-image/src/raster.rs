//! What the raster exporters share (FD-55, specs 030 and 039): the page size
//! in pixels, the scope, the options common to every image format and the
//! loop that draws and writes one file per page.

use std::io::{self, Write};

use gafira_doc::contract::{
    CancelToken, ParamChoice, ParamDef, ParamKind, ParamSchema, ParamValues, Progress,
};
use gafira_doc::msg;
use gafira_doc::msg::{MessageKey, ToMessage};
use gafira_doc::{Dpi, Page, PageId};
use gafira_geom::IRect;
use gafira_geom::cuts::PixelBounds;
use gafira_ports::export::{
    ExportCaps, ExportError, ExportIssue, ExportJob, ExportPiece, ExportReport, ExportRequest,
    ExportScope, ExportSink, ExportedFile, Exporter, IssueSeverity, PageRenderRequest,
};
use gafira_ports::format::FormatDescriptor;
use gafira_ports::render::RenderError;
use gafira_raster::{BufferError, rgba_part, straight_srgb8};
use gafira_time::Flicks;

/// The largest side of an exported image, in pixels (D-71, FD-55).
pub const MAX_SIDE: u32 = 16_384;

/// The option id of the scale (FD-55, «Escala»).
pub const SCALE: &str = "scale";

/// The option id of the transparent background (FD-55, «Fondo transparente»).
pub const TRANSPARENT: &str = "transparent";

/// The size in whole pixels of `page` drawn `scale` times its size.
///
/// Each side is rounded and at least one pixel.
///
/// # Errors
/// A size the unit math cannot give, or a side above [`MAX_SIDE`] (D-71).
pub fn page_pixels(page: &Page, dpi: Dpi, scale: f64) -> Result<(u32, u32), ExportError> {
    let size = page
        .size
        .to_px(dpi)
        .map_err(|_| invalid("the page size is not finite"))?;
    let side = |px: f64| -> Option<u32> {
        let scaled = (px * scale).round();
        (scaled.is_finite() && scaled <= f64::from(MAX_SIDE)).then(|| (scaled as u32).max(1))
    };
    match (side(size.width()), side(size.height())) {
        (Some(width), Some(height)) => Ok((width, height)),
        _ => Err(ExportError::Render(RenderError::Buffer(
            BufferError::SizeOverflow {
                width: (size.width() * scale).min(f64::from(u32::MAX)) as u32,
                height: (size.height() * scale).min(f64::from(u32::MAX)) as u32,
            },
        ))),
    }
}

/// The size in whole pixels of `page` drawn `scale` times its size, as
/// [`page_pixels`] but with no limit: a page cut into pieces may be larger
/// than one image (spec 156).
fn whole_pixels(page: &Page, dpi: Dpi, scale: f64) -> Result<(u32, u32), ExportError> {
    let size = page
        .size
        .to_px(dpi)
        .map_err(|_| invalid("the page size is not finite"))?;
    let side = |px: f64| {
        let scaled = (px * scale).round();
        (scaled.is_finite() && scaled <= f64::from(i32::MAX)).then(|| (scaled as u32).max(1))
    };
    side(size.width())
        .zip(side(size.height()))
        .ok_or_else(|| invalid("the page is too large"))
}

/// How many times its size a page is drawn with `options`: the scale chosen,
/// or what gives a page of `dpi` the resolution chosen at the same size on
/// paper (spec 175).
#[must_use]
pub fn drawn_scale(options: &ParamValues, dpi: Dpi) -> f64 {
    match crate::tiff_export::chosen_dpi(options) {
        Some(chosen) => f64::from(chosen) / f64::from(dpi.get().max(1)),
        None => options.float(SCALE).unwrap_or(1.0),
    }
}

/// An export the request or the document makes impossible.
pub(crate) fn invalid(detail: &str) -> ExportError {
    ExportError::Io(io::Error::new(io::ErrorKind::InvalidInput, detail))
}

/// The scale option of every image format: 0.5× to 4×, 1× by default.
pub(crate) fn scale_param() -> ParamDef {
    ParamDef {
        id: SCALE,
        label: MessageKey("export.scale"),
        kind: ParamKind::Float {
            min: 0.5,
            max: 4.0,
            default: 1.0,
        },
        animatable: false,
    }
}

/// The transparent background option, off by default.
pub(crate) fn transparent_param() -> ParamDef {
    ParamDef {
        id: TRANSPARENT,
        label: MessageKey("export.transparent"),
        kind: ParamKind::Bool { default: false },
        animatable: false,
    }
}

/// The «Personalizada» of a quality list: the level is the advanced one
/// (spec 164).
pub const CUSTOM: &str = "custom";

/// Baja, Media, Alta and «Personalizada».
pub(crate) const QUALITIES: &[ParamChoice] = &[
    ParamChoice {
        id: "low",
        label: MessageKey("export.quality_low"),
    },
    ParamChoice {
        id: "medium",
        label: MessageKey("export.quality_medium"),
    },
    ParamChoice {
        id: "high",
        label: MessageKey("export.quality_high"),
    },
    ParamChoice {
        id: CUSTOM,
        label: MessageKey("export.quality_custom"),
    },
];

/// The quality list of a format, Alta by default.
pub(crate) fn quality_param(id: &'static str) -> ParamDef {
    ParamDef {
        id,
        label: MessageKey("export.quality"),
        kind: ParamKind::Choice {
            options: QUALITIES,
            default: "high",
        },
        animatable: false,
    }
}

/// The level of «Personalizada», from 1 to 100.
pub(crate) fn level_param(id: &'static str, default: u8) -> ParamDef {
    ParamDef {
        id,
        label: MessageKey("export.level"),
        kind: ParamKind::Int {
            min: 1,
            max: 100,
            default: i64::from(default),
        },
        animatable: false,
    }
}

/// The level of `options`: that of the quality `choice` names in `preset`,
/// or the one of the option `level`.
pub(crate) fn level_of(
    options: &ParamValues,
    (choice, level): (&str, &str),
    preset: fn(&str) -> u8,
) -> u8 {
    match options.choice(choice) {
        // In range: the schema keeps it from 1 to 100.
        Some(CUSTOM) => options.int(level).unwrap_or(80).clamp(1, 100) as u8,
        other => preset(other.unwrap_or("high")),
    }
}

/// Straight 8-bit RGBA pixels composed over white, as RGB: each channel is
/// `c·a + 255·(1 − a)`, rounded.
pub(crate) fn over_white(rgba: &[u8]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(rgba.len() / 4 * 3);
    for pixel in rgba.chunks_exact(4) {
        let alpha = u32::from(pixel[3]);
        for channel in &pixel[..3] {
            let mixed = u32::from(*channel) * alpha + 255 * (255 - alpha);
            // In range: `mixed` is at most 255 · 255, so the quotient is at
            // most 255.
            rgb.push(((mixed + 127) / 255) as u8);
        }
    }
    rgb
}

/// A picture of many colours and soft transparency, for the tests.
#[cfg(test)]
pub(crate) fn busy(width: usize, height: usize) -> Vec<u8> {
    let wave = |v: usize, k: f64| (128.0 + 127.0 * (v as f64 * k).sin()) as u8;
    let pixel = |x: usize, y: usize| {
        let clear = if x < 16 { 255 - (x * 9) as u8 } else { 255 };
        [
            wave(x * 3 + y, 0.05),
            wave(y * 2 + x * y / 9, 0.07),
            wave(x + 40, 0.11),
            clear,
        ]
    };
    (0..width * height)
        .flat_map(|at| pixel(at % width, at / width))
        .collect()
}

/// Turns the straight 8-bit sRGB RGBA pixels of one page into the bytes of
/// one file, with the resolved options of the request.
pub(crate) type Encode = fn(u32, u32, Vec<u8>, &ParamValues) -> Result<Vec<u8>, ExportError>;

/// One raster format: one file per page of the scope, drawn at the scale of
/// the request and encoded by `encode`.
pub(crate) struct Raster {
    pub(crate) format: &'static FormatDescriptor,
    pub(crate) schema: ParamSchema,
    /// Whether the format keeps an alpha channel; without it the page is
    /// drawn on its background whatever the request says.
    pub(crate) transparency: bool,
    pub(crate) encode: Encode,
}

impl Raster {
    /// The options of `request` with every default filled in.
    fn options(&self, request: &ExportRequest) -> Result<ParamValues, ExportError> {
        self.schema
            .resolve(&request.options)
            .map_err(|_| invalid("invalid export options"))
    }

    /// The name of file `at` of `count`: `page.<ext>`, or `page-<n>.<ext>`
    /// when there are several.
    fn name(&self, at: usize, count: usize) -> String {
        let ext = self.format.extensions.first().copied().unwrap_or("img");
        if count == 1 {
            format!("page.{ext}")
        } else {
            format!("page-{}.{ext}", at + 1)
        }
    }
}

impl Exporter for Raster {
    fn descriptor(&self) -> &FormatDescriptor {
        self.format
    }

    fn capabilities(&self) -> ExportCaps {
        ExportCaps {
            transparency: self.transparency,
            pieces: true,
            ..ExportCaps::default()
        }
    }

    fn options_schema(&self) -> &ParamSchema {
        &self.schema
    }

    fn validate(&self, request: &ExportRequest) -> Vec<ExportIssue> {
        let mut issues = Vec::new();
        if let Err(error) = self.schema.check_values(&request.options) {
            issues.push(ExportIssue {
                severity: IssueSeverity::Error,
                message: error.to_message(),
            });
        }
        issues.extend(scope_problem(request));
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
        let scale = drawn_scale(&options, job.document.dpi());
        let transparent = self.transparency && options.bool(TRANSPARENT).unwrap_or(false);
        if scope_problem(job.request).is_some() {
            return Err(invalid("no page to export"));
        }
        let pages = match &job.request.scope {
            ExportScope::Pieces { page, pieces } => {
                let drawn = (scale, transparent, &options);
                return self.export_pieces(job, (*page, pieces), drawn, sink, (progress, cancel));
            }
            ExportScope::Pages(pages) => pages.as_slice(),
            ExportScope::Nodes { .. } => &[],
        };
        let mut report = ExportReport::default();
        for (at, id) in pages.iter().enumerate() {
            cancel.check()?;
            let page = job
                .document
                .page(*id)
                .ok_or_else(|| invalid("the page is not in the document"))?;
            let (width, height) = page_pixels(page, job.document.dpi(), scale)?;
            let pixels = if width <= RENDER_SIDE && height <= RENDER_SIDE {
                let image = job.pages.render(
                    &PageRenderRequest {
                        page: *id,
                        time: Flicks::default(),
                        scale: scale as f32,
                        region: IRect::new(0, 0, width as i32, height as i32),
                        transparent,
                    },
                    cancel,
                )?;
                straight_srgb8(&image).ok_or_else(|| invalid("the render is a mask"))?
            } else {
                // Spec 175: a page at a high resolution, in blocks.
                let whole = PixelBounds {
                    x0: 0,
                    y0: 0,
                    x1: width,
                    y1: height,
                };
                let full = (width, height);
                part_pixels(job, *id, (whole, full), (scale, transparent), cancel)?
            };
            let encoded = (self.encode)(width, height, pixels, &options)?;
            let name = self.name(at, pages.len());
            let mut out = sink.create(&name)?;
            out.write_all(&encoded)?;
            out.flush()?;
            report.files.push(ExportedFile {
                name,
                bytes: encoded.len() as u64,
            });
            progress.report((at + 1) as f32 / pages.len() as f32);
        }
        Ok(report)
    }
}

impl Raster {
    /// One file per piece of `page` (spec 156). The page is drawn once and
    /// cut, so the pieces put together are the image of the whole page; a
    /// page larger than one image is drawn piece by piece.
    fn export_pieces(
        &self,
        job: &ExportJob<'_>,
        (page, pieces): (PageId, &[ExportPiece]),
        (scale, transparent, options): (f64, bool, &ParamValues),
        sink: &mut dyn ExportSink,
        (progress, cancel): (&dyn Progress, &CancelToken),
    ) -> Result<ExportReport, ExportError> {
        let target = job
            .document
            .page(page)
            .ok_or_else(|| invalid("the page is not in the document"))?;
        let full = whole_pixels(target, job.document.dpi(), scale)?;
        // Every piece is checked before the first file.
        let parts: Vec<PixelBounds> = pieces
            .iter()
            .map(|piece| {
                let part = piece
                    .pixels(scale, full)
                    .ok_or_else(|| invalid("a piece is thinner than a pixel"))?;
                if part.width() > MAX_SIDE || part.height() > MAX_SIDE {
                    return Err(ExportError::Render(RenderError::Buffer(
                        BufferError::SizeOverflow {
                            width: part.width(),
                            height: part.height(),
                        },
                    )));
                }
                Ok(part)
            })
            .collect::<Result<_, _>>()?;
        let whole = if full.0 <= RENDER_SIDE && full.1 <= RENDER_SIDE {
            let image = job.pages.render(
                &PageRenderRequest {
                    page,
                    time: Flicks::default(),
                    scale: scale as f32,
                    region: IRect::new(0, 0, full.0 as i32, full.1 as i32),
                    transparent,
                },
                cancel,
            )?;
            Some(straight_srgb8(&image).ok_or_else(|| invalid("the render is a mask"))?)
        } else {
            None
        };
        let ext = self.format.extensions.first().copied().unwrap_or("img");
        let mut report = ExportReport::default();
        for (at, (piece, part)) in pieces.iter().zip(&parts).enumerate() {
            cancel.check()?;
            let pixels = match &whole {
                Some(whole) => rgba_part(whole, full.0, (part.x0, part.y0), (part.x1, part.y1))
                    .ok_or_else(|| invalid("the piece is not in the page"))?,
                None => part_pixels(job, page, (*part, full), (scale, transparent), cancel)?,
            };
            let encoded = (self.encode)(part.width(), part.height(), pixels, options)?;
            let name = format!("{}.{ext}", piece.name);
            let mut out = sink.create(&name)?;
            out.write_all(&encoded)?;
            out.flush()?;
            report.files.push(ExportedFile {
                name,
                bytes: encoded.len() as u64,
            });
            progress.report((at + 1) as f32 / pieces.len() as f32);
        }
        Ok(report)
    }
}

/// The largest side the renderer draws at once, in pixels.
const RENDER_SIDE: u32 = 8192;

/// The side of a block of [`part_pixels`] and what is drawn around it: both on
/// the grid of the renderer's tiles, together one [`RENDER_SIDE`].
const BLOCK: u32 = 4096;
const AROUND: u32 = 2048;

/// The straight sRGB RGBA pixels of `part` of `page`, `full` pixels large.
/// They are cut out of blocks on the grid of the renderer's tiles, drawn with
/// what is [`AROUND`] them: an effect depends on the tile it is worked out in
/// and reads past it, so a bare region would not have the pixels of the page.
///
/// # Errors
/// What the render of a block fails with, or a `part` out of `full`.
pub fn part_pixels(
    job: &ExportJob<'_>,
    page: PageId,
    (part, full): (PixelBounds, (u32, u32)),
    (scale, transparent): (f64, bool),
    cancel: &CancelToken,
) -> Result<Vec<u8>, ExportError> {
    let row = part.width() as usize * 4;
    let mut out = vec![0_u8; row * part.height() as usize];
    for by in part.y0 / BLOCK..part.y1.div_ceil(BLOCK) {
        for bx in part.x0 / BLOCK..part.x1.div_ceil(BLOCK) {
            cancel.check()?;
            let (x0, y0) = (bx * BLOCK, by * BLOCK);
            let (x, y) = (x0.saturating_sub(AROUND), y0.saturating_sub(AROUND));
            let right = full.0.min(x0 + BLOCK + AROUND);
            let bottom = full.1.min(y0 + BLOCK + AROUND);
            let image = job.pages.render(
                &PageRenderRequest {
                    page,
                    time: Flicks::default(),
                    scale: scale as f32,
                    // No side is past `i32::MAX`: `whole_pixels` refuses it.
                    region: IRect::new(x as i32, y as i32, right as i32, bottom as i32),
                    transparent,
                },
                cancel,
            )?;
            let block = straight_srgb8(&image).ok_or_else(|| invalid("the render is a mask"))?;
            let from = (part.x0.max(x0), part.y0.max(y0));
            let to = (part.x1.min(x0 + BLOCK), part.y1.min(y0 + BLOCK));
            let cut = rgba_part(
                &block,
                right - x,
                (from.0 - x, from.1 - y),
                (to.0 - x, to.1 - y),
            )
            .ok_or_else(|| invalid("the piece is not in the page"))?;
            let wide = (to.0 - from.0) as usize * 4;
            let left = (from.0 - part.x0) as usize * 4;
            for (line, pixels) in cut.chunks_exact(wide).enumerate() {
                let at = ((from.1 - part.y0) as usize + line) * row + left;
                out[at..at + wide].copy_from_slice(pixels);
            }
        }
    }
    Ok(out)
}

/// Why the scope of `request` has nothing to write, if so.
fn scope_problem(request: &ExportRequest) -> Option<ExportIssue> {
    let message = match &request.scope {
        ExportScope::Pages(pages) if pages.is_empty() => msg!("export.no_pages"),
        ExportScope::Pieces { pieces, .. } if pieces.is_empty() => msg!("export.no_pages"),
        ExportScope::Pages(_) | ExportScope::Pieces { .. } => return None,
        // FD-57 «Selección» is not in this cut (spec 030).
        ExportScope::Nodes { .. } => msg!("export.selection_unsupported"),
    };
    Some(ExportIssue {
        severity: IssueSeverity::Error,
        message,
    })
}

/// Implements [`Exporter`] for a newtype over [`Raster`] by delegation.
macro_rules! delegate_exporter {
    ($name:ident) => {
        impl gafira_ports::export::Exporter for $name {
            fn descriptor(&self) -> &gafira_ports::format::FormatDescriptor {
                gafira_ports::export::Exporter::descriptor(&self.0)
            }

            fn capabilities(&self) -> gafira_ports::export::ExportCaps {
                gafira_ports::export::Exporter::capabilities(&self.0)
            }

            fn options_schema(&self) -> &gafira_doc::contract::ParamSchema {
                gafira_ports::export::Exporter::options_schema(&self.0)
            }

            fn validate(
                &self,
                request: &gafira_ports::export::ExportRequest,
            ) -> Vec<gafira_ports::export::ExportIssue> {
                gafira_ports::export::Exporter::validate(&self.0, request)
            }

            fn export(
                &self,
                job: &gafira_ports::export::ExportJob<'_>,
                sink: &mut dyn gafira_ports::export::ExportSink,
                progress: &dyn gafira_doc::contract::Progress,
                cancel: &gafira_doc::contract::CancelToken,
            ) -> Result<gafira_ports::export::ExportReport, gafira_ports::export::ExportError> {
                gafira_ports::export::Exporter::export(&self.0, job, sink, progress, cancel)
            }
        }
    };
}

pub(crate) use delegate_exporter;
