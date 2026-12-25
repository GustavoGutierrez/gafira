//! The JPEG exporter (FD-55, specs 039 and 164).

use std::io;

use gafira_doc::contract::{ParamChoice, ParamDef, ParamKind, ParamSchema, ParamValues};
use gafira_doc::msg::MessageKey;
use gafira_ports::common::LegalClass;
use gafira_ports::export::ExportError;
use gafira_ports::format::{ByteSignature, FormatDescriptor, FormatKind};
use jpeg_encoder::{ChromaSubsamplingMethod, ColorType, Encoder, SamplingFactor};

use crate::color::{self, Space, color_param};
use crate::raster::{
    Raster, delegate_exporter, invalid, level_of, level_param, quality_param, scale_param,
};

/// The option id of the JPEG quality (FD-55, «Calidad»; spec 074: Baja,
/// Media or Alta).
pub const QUALITY: &str = "quality";

/// The option id of the quality of «Personalizada», 1 to 100 (spec 164).
pub const JPEG_LEVEL: &str = "jpeg_level";

/// The option id of the detail kept of the colour (spec 164).
pub const JPEG_COLOR: &str = "jpeg_color";

/// The option id of the progressive loading (spec 164).
pub const JPEG_PROGRESSIVE: &str = "jpeg_progressive";

/// The detail of the colour: all of it, or one sample for every four pixels.
const COLORS: &[ParamChoice] = &[
    ParamChoice {
        id: "auto",
        label: MessageKey("export.color_auto"),
    },
    ParamChoice {
        id: "full",
        label: MessageKey("export.color_full"),
    },
    ParamChoice {
        id: "reduced",
        label: MessageKey("export.color_reduced"),
    },
];

/// The JPEG quality of a choice of the quality list.
#[must_use]
pub fn jpeg_quality(choice: &str) -> u8 {
    match choice {
        "low" => 60,
        "medium" => 80,
        _ => 92,
    }
}

/// The JPEG format (FD-55).
pub const JPEG_FORMAT: FormatDescriptor = FormatDescriptor {
    id: "jpeg",
    extensions: &["jpg", "jpeg"],
    mime: &["image/jpeg"],
    signatures: &[ByteSignature {
        offset: 0,
        bytes: &[0xFF, 0xD8, 0xFF],
    }],
    kind: FormatKind::Raster,
    legal: LegalClass::RoyaltyFree,
};

/// The JPEG exporter: one 8-bit file per page of the scope, at a
/// scale of 0.5× to 4× and a quality of 1 to 100. JPEG has no alpha: the
/// page is drawn on its background and what is left translucent is
/// composed over white (FD-55).
pub struct JpegExporter(Raster);

impl Default for JpegExporter {
    fn default() -> Self {
        Self::new()
    }
}

impl JpegExporter {
    /// The exporter with the options of FD-55 this cut has.
    #[must_use]
    pub fn new() -> Self {
        Self(Raster {
            format: &JPEG_FORMAT,
            schema: ParamSchema::new(vec![
                scale_param(),
                quality_param(QUALITY),
                level_param(JPEG_LEVEL, jpeg_quality("high")),
                ParamDef {
                    id: JPEG_COLOR,
                    label: MessageKey("export.jpeg_color"),
                    kind: ParamKind::Choice {
                        options: COLORS,
                        default: "auto",
                    },
                    animatable: false,
                },
                ParamDef {
                    id: JPEG_PROGRESSIVE,
                    label: MessageKey("export.jpeg_progressive"),
                    kind: ParamKind::Bool { default: true },
                    animatable: false,
                },
                color_param(color::FOR_SCREEN),
            ]),
            transparency: false,
            encode,
        })
    }
}

delegate_exporter!(JpegExporter);

/// The JPEG bytes of straight 8-bit sRGB RGBA pixels, as `options` say,
/// with the coding tables made for this image.
pub(crate) fn encode(
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    options: &ParamValues,
) -> Result<Vec<u8>, ExportError> {
    let side = |px: u32| u16::try_from(px).map_err(|_| invalid("the page is too large"));
    let (width, height) = (side(width)?, side(height)?);
    let quality = level_of(options, (QUALITY, JPEG_LEVEL), jpeg_quality);
    let full = match options.choice(JPEG_COLOR) {
        Some("full") => true,
        Some("reduced") => false,
        // What most programs do: the finest qualities keep every colour.
        _ => quality >= 90,
    };
    let mut out = Vec::new();
    let mut encoder = Encoder::new(&mut out, quality);
    encoder.set_sampling_factor(if full {
        SamplingFactor::F_1_1
    } else {
        SamplingFactor::F_2_2
    });
    encoder.set_chroma_subsampling_method(ChromaSubsamplingMethod::Average);
    encoder.set_progressive(options.bool(JPEG_PROGRESSIVE).unwrap_or(true));
    encoder.set_optimized_huffman_tables(true);
    let space = Space::of(options);
    let failed =
        |error: jpeg_encoder::EncodingError| ExportError::Io(io::Error::other(error.to_string()));
    if let Some(profile) = space.profile() {
        encoder.add_icc_profile(&profile).map_err(failed)?;
    }
    let flat = color::flat(&pixels);
    let (samples, kind) = if space == Space::Gray {
        let grays = color::grays(&flat).into_iter().map(|[grey, _]| grey);
        (grays.collect(), ColorType::Luma)
    } else {
        (color::rgb(&color::converted(flat, space)?), ColorType::Rgb)
    };
    encoder
        .encode(&samples, width, height, kind)
        .map_err(failed)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::over_white;
    use gafira_doc::contract::ParamValue;

    // S164-06: the level of «Personalizada» counts, less colour is a smaller
    // file, and every way reads back at its size.
    #[test]
    fn s164_06_the_advanced_options_are_used() {
        let pixels = crate::raster::busy(96, 64);
        let made = |level: i64, color: &str, progressive: bool| {
            let mut options = ParamValues::new();
            options.set(QUALITY, ParamValue::Choice("custom".to_owned()));
            options.set(JPEG_LEVEL, ParamValue::Int(level));
            options.set(JPEG_COLOR, ParamValue::Choice(color.to_owned()));
            options.set(JPEG_PROGRESSIVE, ParamValue::Bool(progressive));
            let bytes = encode(96, 64, pixels.clone(), &options).expect("encoded");
            let image = image::load_from_memory(&bytes).expect("a JPEG");
            assert_eq!((image.width(), image.height()), (96, 64));
            // SOF2 is progressive, SOF0 is not.
            assert_eq!(bytes.windows(2).any(|w| w == [0xFF, 0xC2]), progressive);
            bytes.len()
        };
        assert!(made(80, "reduced", true) < made(80, "full", true));
        assert!(made(40, "full", false) < made(90, "full", false));
        assert_eq!(made(95, "auto", true), made(95, "full", true));
        assert_eq!(made(70, "auto", true), made(70, "reduced", true));
    }

    // S39-01: opaque pixels keep their colour, clear ones are white and a
    // half transparent black is the grey between.
    #[test]
    fn s39_01_pixels_are_composed_over_white() {
        let rgba = [
            200, 100, 50, 255, // opaque
            10, 20, 30, 0, // clear
            0, 0, 0, 128, // half black
            255, 0, 0, 64, // a quarter red
        ];
        assert_eq!(
            over_white(&rgba),
            [200, 100, 50, 255, 255, 255, 127, 127, 127, 255, 191, 191]
        );
    }

    // S39-01: a partial pixel at the end is not read.
    #[test]
    fn s39_01_only_whole_pixels_are_composed() {
        assert_eq!(over_white(&[1, 2, 3, 255, 9, 9]), [1, 2, 3]);
        assert!(over_white(&[]).is_empty());
    }
}
