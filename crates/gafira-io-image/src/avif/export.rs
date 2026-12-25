//! The AVIF exporter (specs 087 and 164, FD-55).

use std::io;

use gafira_doc::contract::{ParamChoice, ParamDef, ParamKind, ParamSchema, ParamValues};
use gafira_doc::msg::MessageKey;
use gafira_ports::common::LegalClass;
use gafira_ports::export::ExportError;
use gafira_ports::format::{ByteSignature, FormatDescriptor, FormatKind};
use ravif::{Encoder, Img, RGBA8};

use crate::color::{self, Space, color_param};
use crate::raster::{
    Raster, delegate_exporter, level_of, level_param, quality_param, scale_param, transparent_param,
};

/// The option id of the AVIF quality: Baja, Media or Alta.
pub const AVIF_QUALITY: &str = "avif_quality";

/// The option id of the quality of «Personalizada», 1 to 100 (spec 164).
pub const AVIF_LEVEL: &str = "avif_level";

/// The option id of how hard it tries (spec 164).
pub const AVIF_EFFORT: &str = "avif_effort";

/// More effort, a smaller file and a longer wait.
const EFFORTS: &[ParamChoice] = &[
    ParamChoice {
        id: "fast",
        label: MessageKey("export.effort_fast"),
    },
    ParamChoice {
        id: "balanced",
        label: MessageKey("export.effort_balanced"),
    },
    ParamChoice {
        id: "best",
        label: MessageKey("export.effort_best"),
    },
];

/// The AVIF quality of a choice of the quality list.
#[must_use]
pub fn avif_quality(choice: &str) -> u8 {
    match choice {
        "low" => 50,
        "medium" => 70,
        _ => 88,
    }
}

/// The AVIF format.
pub const AVIF_FORMAT: FormatDescriptor = FormatDescriptor {
    id: "avif",
    extensions: &["avif"],
    mime: &["image/avif"],
    signatures: &[ByteSignature {
        offset: 4,
        bytes: b"ftypavif",
    }],
    kind: FormatKind::Raster,
    legal: LegalClass::RoyaltyFree,
};

/// The AVIF exporter: one lossy file per page of the scope, at a scale of
/// 0.5× to 4×, on the page background or transparent.
pub struct AvifExporter(Raster);

impl Default for AvifExporter {
    fn default() -> Self {
        Self::new()
    }
}

impl AvifExporter {
    #[must_use]
    pub fn new() -> Self {
        Self(Raster {
            format: &AVIF_FORMAT,
            schema: ParamSchema::new(vec![
                scale_param(),
                quality_param(AVIF_QUALITY),
                level_param(AVIF_LEVEL, avif_quality("high")),
                ParamDef {
                    id: AVIF_EFFORT,
                    label: MessageKey("export.effort"),
                    kind: ParamKind::Choice {
                        options: EFFORTS,
                        default: "balanced",
                    },
                    animatable: false,
                },
                color_param(color::FOR_AVIF),
                transparent_param(),
            ]),
            transparency: true,
            encode,
        })
    }
}

delegate_exporter!(AvifExporter);

/// The AVIF bytes of straight 8-bit sRGB RGBA pixels.
pub(super) fn encode(
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    options: &ParamValues,
) -> Result<Vec<u8>, ExportError> {
    let quality = f32::from(level_of(options, (AVIF_QUALITY, AVIF_LEVEL), avif_quality));
    // From 1 to 10: a page takes seconds, not minutes.
    let speed = match options.choice(AVIF_EFFORT) {
        Some("fast") => 10,
        Some("best") => 5,
        _ => 8,
    };
    let pixels = match Space::of(options) {
        Space::Gray => color::without_color(&pixels),
        _ => pixels,
    };
    let each: Vec<RGBA8> = pixels
        .chunks_exact(4)
        .map(|p| RGBA8::new(p[0], p[1], p[2], p[3]))
        .collect();
    if width == 0 || height == 0 || each.len() != width as usize * height as usize {
        return Err(crate::raster::invalid("no pixels"));
    }
    let image = Img::new(each.as_slice(), width as usize, height as usize);
    Encoder::new()
        .with_quality(quality)
        .with_alpha_quality(quality)
        .with_speed(speed)
        .encode_rgba(image)
        .map(|made| made.avif_file)
        .map_err(|error| ExportError::Io(io::Error::other(error.to_string())))
}
