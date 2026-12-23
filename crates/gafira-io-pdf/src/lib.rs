//! Layer-4 adapter `gafira-io-pdf` (02 §2.1): the PDF exporter (FD-56).
//!
//! One PDF page per page of the scope, of the page's size in points. By
//! default each page is written as vectors with real text, its fonts
//! embedded (spec 073), from the drawing operations the `PageRenderer`
//! gives; «Aplanar» draws each page as one image (spec 030), as does a page
//! with a step that has no vector form. Options: compress the images, a
//! password (AES-256), and an RGB or CMYK colour profile. The exporter never
//! sees `gafira-render` (ARQ-06).

#![forbid(unsafe_code)]

pub mod poster;
mod vector;

use std::io::{self, Write};

use gafira_doc::contract::{
    CancelToken, ParamChoice, ParamDef, ParamKind, ParamSchema, ParamValues, Progress,
};
use gafira_doc::msg;
use gafira_doc::msg::{MessageKey, ToMessage};
use gafira_doc::{Dpi, Page, PageId};
use gafira_geom::Rect;
use gafira_io_image::{page_pixels, part_pixels};
use gafira_ports::common::LegalClass;
use gafira_ports::export::{
    ExportCaps, ExportError, ExportIssue, ExportJob, ExportPiece, ExportReport, ExportRequest,
    ExportScope, ExportSink, ExportedFile, Exporter, IssueSeverity,
};
use gafira_ports::format::{ByteSignature, FormatDescriptor, FormatKind};
use gafira_ports::render::ops_in;

/// The option id of the resolution the pages are drawn at, as a multiple of
/// their size in px.
pub const SCALE: &str = "scale";

/// The option ids of spec 073.
pub const COLOR_PROFILE: &str = "color_profile";
pub const COMPRESS: &str = "compress";

/// The option id of the quality of compressed images, 1 to 100 (spec 164).
pub const IMAGE_QUALITY: &str = "image_quality";

/// The quality of compressed images unless another is asked.
pub(crate) const IMAGE_QUALITY_USUAL: u8 = 78;

/// The option id of the resolution of compressed images (spec 164).
pub const IMAGE_RESOLUTION: &str = "image_resolution";

/// How fine compressed images are where they are shown.
const RESOLUTIONS: &[ParamChoice] = &[
    ParamChoice {
        id: "screen",
        label: MessageKey("export.resolution_screen"),
    },
    ParamChoice {
        id: "balanced",
        label: MessageKey("export.resolution_balanced"),
    },
    ParamChoice {
        id: "print",
        label: MessageKey("export.resolution_print"),
    },
];
pub const FLATTEN: &str = "flatten";
pub const PASSWORD: &str = "password";

/// The colour profiles: RGB for screens, CMYK for print.
const PROFILES: &[gafira_doc::contract::ParamChoice] = &[
    gafira_doc::contract::ParamChoice {
        id: "rgb",
        label: MessageKey("export.pdf_rgb"),
    },
    gafira_doc::contract::ParamChoice {
        id: "cmyk",
        label: MessageKey("export.pdf_cmyk"),
    },
];

/// The name of the one file the exporter writes.
pub const FILE_NAME: &str = "document.pdf";

/// The PDF format (FD-56).
pub const PDF_FORMAT: FormatDescriptor = FormatDescriptor {
    id: "pdf",
    extensions: &["pdf"],
    mime: &["application/pdf"],
    signatures: &[ByteSignature {
        offset: 0,
        bytes: b"%PDF-",
    }],
    kind: FormatKind::Document,
    legal: LegalClass::RoyaltyFree,
};

/// The size of `page` in PDF points (1/72 in): its size in px at the
/// document's `dpi`.
///
/// # Errors
/// A size the unit math cannot give.
pub fn page_points(page: &Page, dpi: Dpi) -> Result<(f32, f32), ExportError> {
    let px = page
        .size
        .to_px(dpi)
        .map_err(|_| invalid("the page size is not finite"))?;
    let per_px = 72.0 / f64::from(dpi.get());
    Ok(((px.width() * per_px) as f32, (px.height() * per_px) as f32))
}

/// An export the request or the document makes impossible.
fn invalid(detail: &str) -> ExportError {
    ExportError::Io(io::Error::new(io::ErrorKind::InvalidInput, detail))
}

/// A page of a PDF: the page of the document and the part of it shown.
type Sheet = (PageId, Option<Rect>);

/// The files of a request with their pages: one with every page, or one per
/// piece (spec 156); or why it has none to write.
fn files_of(request: &ExportRequest) -> Result<Vec<(String, Vec<Sheet>)>, ExportIssue> {
    let blocking = |message| ExportIssue {
        severity: IssueSeverity::Error,
        message,
    };
    match &request.scope {
        ExportScope::Pages(pages) if pages.is_empty() => Err(blocking(msg!("export.no_pages"))),
        ExportScope::Pages(pages) => Ok(vec![(
            FILE_NAME.to_owned(),
            pages.iter().map(|page| (*page, None)).collect(),
        )]),
        ExportScope::Pieces { pieces, .. } if pieces.is_empty() => {
            Err(blocking(msg!("export.no_pages")))
        }
        ExportScope::Pieces { page, pieces } => Ok(pieces
            .iter()
            .map(|piece| (format!("{}.pdf", piece.name), vec![(*page, piece.area)]))
            .collect()),
        ExportScope::Nodes { .. } => Err(blocking(msg!("export.selection_unsupported"))),
    }
}

/// The PDF exporter: every page of the scope, in order, in one file.
pub struct PdfExporter {
    schema: ParamSchema,
}

impl Default for PdfExporter {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfExporter {
    /// The exporter: vectors and real text in RGB by default; a flattened
    /// page drawn at 2×.
    #[must_use]
    pub fn new() -> Self {
        let def = |id, label, kind| ParamDef {
            id,
            label: MessageKey(label),
            kind,
            animatable: false,
        };
        Self {
            schema: ParamSchema::new(vec![
                def(
                    COLOR_PROFILE,
                    "export.pdf_color_profile",
                    ParamKind::Choice {
                        options: PROFILES,
                        default: "rgb",
                    },
                ),
                def(
                    COMPRESS,
                    "export.pdf_compress",
                    ParamKind::Bool { default: false },
                ),
                def(
                    IMAGE_QUALITY,
                    "export.image_quality",
                    ParamKind::Int {
                        min: 1,
                        max: 100,
                        default: i64::from(IMAGE_QUALITY_USUAL),
                    },
                ),
                def(
                    IMAGE_RESOLUTION,
                    "export.image_resolution",
                    ParamKind::Choice {
                        options: RESOLUTIONS,
                        default: "balanced",
                    },
                ),
                def(
                    FLATTEN,
                    "export.pdf_flatten",
                    ParamKind::Bool { default: false },
                ),
                def(
                    SCALE,
                    "export.resolution",
                    ParamKind::Float {
                        min: 1.0,
                        max: 4.0,
                        default: 2.0,
                    },
                ),
                def(
                    PASSWORD,
                    "export.pdf_password",
                    ParamKind::Text {
                        max_len: 64,
                        secret: true,
                    },
                ),
            ]),
        }
    }

    /// The options of `request` with every default filled in.
    fn options(&self, request: &ExportRequest) -> Result<ParamValues, ExportError> {
        self.schema
            .resolve(&request.options)
            .map_err(|_| invalid("invalid PDF options"))
    }
}

impl Exporter for PdfExporter {
    fn descriptor(&self) -> &FormatDescriptor {
        &PDF_FORMAT
    }

    fn capabilities(&self) -> ExportCaps {
        ExportCaps {
            multipage: true,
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
        if let Err(issue) = files_of(request) {
            issues.push(issue);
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
        let scale = options.float(SCALE).unwrap_or(2.0);
        let flatten = options.bool(FLATTEN).unwrap_or(false);
        let profile = match options.choice(COLOR_PROFILE) {
            Some("cmyk") => vector::Profile::Cmyk,
            _ => vector::Profile::Rgb,
        };
        let settings = vector::Settings {
            profile,
            compress: options.bool(COMPRESS).unwrap_or(false),
            // In range: the schema keeps it from 1 to 100.
            image_quality: options
                .int(IMAGE_QUALITY)
                .map_or(IMAGE_QUALITY_USUAL, |v| v.clamp(1, 100) as u8),
            // 96, 144 and 300 pixels an inch; a point is 1/72 of one.
            image_density: match options.choice(IMAGE_RESOLUTION) {
                Some("screen") => 96.0 / 72.0,
                Some("print") => 300.0 / 72.0,
                _ => 2.0,
            },
            points: 72.0 / f64::from(job.document.dpi().get()),
        };
        let files = files_of(job.request).map_err(|_| invalid("no page to export"))?;
        // Each page as it is done, and one step to finish each file.
        let steps: usize = files.iter().map(|(_, sheets)| sheets.len() + 1).sum();
        let mut done = 0_usize;
        let mut step = || {
            done += 1;
            progress.report(done as f32 / steps as f32);
        };
        let mut report = ExportReport::default();
        let mut flattened = 0_usize;
        for (name, sheets) in files {
            let mut pdf = krilla::Document::new();
            let mut fonts = vector::Fonts::default();
            for sheet in sheets {
                cancel.check()?;
                let as_vectors = draw_sheet(
                    job,
                    (&mut pdf, &mut fonts),
                    sheet,
                    (&settings, flatten, scale),
                    cancel,
                )?;
                if !as_vectors && !flatten {
                    flattened += 1;
                }
                step();
            }
            let bytes = pdf
                .finish()
                .map_err(|error| ExportError::Io(io::Error::other(format!("{error:?}"))))?;
            cancel.check()?;
            let bytes = match options.text(PASSWORD).filter(|p| !p.is_empty()) {
                Some(password) => encrypt(&bytes, password)?,
                None => bytes,
            };
            let mut out = sink.create(&name)?;
            out.write_all(&bytes)?;
            out.flush()?;
            report.files.push(ExportedFile {
                name,
                bytes: bytes.len() as u64,
            });
            step();
        }
        if flattened > 0 {
            report.warnings.push(msg!("export.pdf_some_flattened"));
        }
        Ok(report)
    }
}

/// Draw one page of a PDF; whether it stayed vectors and real text: not when
/// `flatten` asks for pixels or the page has a step with no vector form.
fn draw_sheet(
    job: &ExportJob<'_>,
    (pdf, fonts): (&mut krilla::Document, &mut vector::Fonts),
    (id, area): Sheet,
    (settings, flatten, scale): (&vector::Settings, bool, f64),
    cancel: &CancelToken,
) -> Result<bool, ExportError> {
    let dpi = job.document.dpi();
    let page = job
        .document
        .page(id)
        .ok_or_else(|| invalid("the page is not in the document"))?;
    let (points_w, points_h) = match area {
        None => page_points(page, dpi)?,
        Some(area) => (
            (area.width() * settings.points) as f32,
            (area.height() * settings.points) as f32,
        ),
    };
    let settings_page = krilla::page::PageSettings::from_wh(points_w, points_h)
        .ok_or_else(|| invalid("the page has no area"))?;
    let ops = if flatten {
        None
    } else {
        job.pages.vectors(id, cancel)?
    };
    let ops = match area {
        Some(area) => ops.map(|ops| ops_in(ops, area)),
        None => ops,
    };
    let mut pdf_page = pdf.start_page_with(settings_page);
    let mut surface = pdf_page.surface();
    let drawn = ops.is_some_and(|ops| vector::draw(&mut surface, &ops, settings, fonts));
    if !drawn {
        let full = page_pixels(page, dpi, scale)?;
        let piece = ExportPiece {
            name: String::new(),
            area,
        };
        let part = piece
            .pixels(scale, full)
            .ok_or_else(|| invalid("a piece is thinner than a pixel"))?;
        let pixels = part_pixels(job, id, (part, full), (scale, false), cancel)?;
        let size = krilla::geom::Size::from_wh(points_w, points_h)
            .ok_or_else(|| invalid("the page has no area"))?;
        let bitmap = krilla::image::Image::from_rgba8(pixels, part.width(), part.height());
        surface.draw_image(bitmap, size);
    }
    surface.finish();
    pdf_page.finish();
    Ok(drawn)
}

/// `pdf` protected by `password` (AES-256, spec 073): it opens only with it.
fn encrypt(pdf: &[u8], password: &str) -> Result<Vec<u8>, ExportError> {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use lopdf::encryption::crypt_filters::{Aes256CryptFilter, CryptFilter};
    use lopdf::{EncryptionState, EncryptionVersion, Permissions};

    let failed = |what: &str| ExportError::Io(io::Error::other(format!("PDF password: {what}")));
    let mut document = lopdf::Document::load_mem(pdf).map_err(|e| failed(&e.to_string()))?;
    let mut key = [0_u8; 32];
    getrandom::fill(&mut key).map_err(|e| failed(&e.to_string()))?;
    let aes: Arc<dyn CryptFilter> = Arc::new(Aes256CryptFilter);
    let state = EncryptionState::try_from(EncryptionVersion::V5 {
        encrypt_metadata: true,
        crypt_filters: BTreeMap::from([(b"StdCF".to_vec(), aes)]),
        file_encryption_key: &key,
        stream_filter: b"StdCF".to_vec(),
        string_filter: b"StdCF".to_vec(),
        owner_password: password,
        user_password: password,
        permissions: Permissions::all(),
    })
    .map_err(|e| failed(&e.to_string()))?;
    document
        .encrypt(&state)
        .map_err(|e| failed(&e.to_string()))?;
    let mut out = Vec::new();
    document
        .save_to(&mut out)
        .map_err(|e| failed(&e.to_string()))?;
    Ok(out)
}
