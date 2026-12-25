//! The WebP exporter (FD-55, specs 039 and 164): lossless, or lossy with the
//! transparency kept exact.

use std::io;

use gafira_doc::contract::{ParamDef, ParamKind, ParamSchema, ParamValues};
use gafira_doc::msg::MessageKey;
use gafira_ports::common::LegalClass;
use gafira_ports::export::ExportError;
use gafira_ports::format::{ByteSignature, FormatDescriptor, FormatKind};
use image_webp::{ColorType, EncoderParams, WebPEncoder};

use crate::color::{self, Space, color_param};
use crate::raster::{
    CUSTOM, Raster, delegate_exporter, level_of, level_param, quality_param, scale_param,
    transparent_param,
};

/// The WebP format (FD-55).
pub const WEBP_FORMAT: FormatDescriptor = FormatDescriptor {
    id: "webp",
    extensions: &["webp"],
    mime: &["image/webp"],
    signatures: &[ByteSignature {
        offset: 8,
        bytes: b"WEBP",
    }],
    kind: FormatKind::Raster,
    legal: LegalClass::RoyaltyFree,
};

/// The WebP exporter: one 8-bit RGBA file per page of the scope,
/// at a scale of 0.5× to 4×, on the page background or transparent
/// (FD-55).
pub struct WebpExporter(Raster);

impl Default for WebpExporter {
    fn default() -> Self {
        Self::new()
    }
}

impl WebpExporter {
    /// The exporter with the options of FD-55 this cut has.
    #[must_use]
    pub fn new() -> Self {
        Self(Raster {
            format: &WEBP_FORMAT,
            schema: ParamSchema::new(vec![
                scale_param(),
                quality_param(WEBP_QUALITY),
                ParamDef {
                    id: WEBP_LOSSLESS,
                    label: MessageKey("export.lossless"),
                    kind: ParamKind::Bool { default: true },
                    animatable: false,
                },
                level_param(WEBP_LEVEL, webp_quality("medium")),
                color_param(color::FOR_SCREEN),
                transparent_param(),
            ]),
            transparency: true,
            encode,
        })
    }
}

/// The option id of the WebP quality (spec 074).
pub const WEBP_QUALITY: &str = "webp_quality";

/// The option id of the lossless coding of «Personalizada» (spec 164).
pub const WEBP_LOSSLESS: &str = "webp_lossless";

/// The option id of the lossy quality of «Personalizada» (spec 164).
pub const WEBP_LEVEL: &str = "webp_level";

/// The lossy quality of Baja and Media; Alta is lossless.
#[must_use]
pub fn webp_quality(choice: &str) -> u8 {
    match choice {
        "low" => 60,
        _ => 80,
    }
}

/// The quality of the encoder that quantises as people expect of `level`:
/// the usual WebP scale is not linear and the encoder's is.
fn encoder_quality(level: u8) -> u8 {
    let c = f64::from(level.min(100)) / 100.0;
    let linear = if c < 0.75 {
        c * 2.0 / 3.0
    } else {
        2.0 * c - 1.0
    };
    // At most 100.
    (linear.cbrt() * 100.0).round() as u8
}

delegate_exporter!(WebpExporter);

/// The WebP bytes of straight 8-bit sRGB RGBA pixels.
pub(crate) fn encode(
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    options: &ParamValues,
) -> Result<Vec<u8>, ExportError> {
    let lossless = match options.choice(WEBP_QUALITY) {
        Some(CUSTOM) => options.bool(WEBP_LOSSLESS).unwrap_or(true),
        choice => choice.is_none_or(|choice| choice == "high"),
    };
    let mut params = EncoderParams::default();
    params.use_lossy = !lossless;
    let level = level_of(options, (WEBP_QUALITY, WEBP_LEVEL), webp_quality);
    params.lossy_quality = encoder_quality(level);
    // WebP has no channel of grey: its greys are those of sRGB.
    let (pixels, space) = match Space::of(options) {
        Space::Gray => (color::without_color(&pixels), Space::Srgb),
        space => (color::converted(pixels, space)?, space),
    };
    // An opaque page carries no transparency when it is lossy.
    let opaque = !lossless && pixels.chunks_exact(4).all(|p| p[3] == 255);
    let (pixels, color) = if opaque {
        (color::rgb(&pixels), ColorType::Rgb8)
    } else {
        (pixels, ColorType::Rgba8)
    };
    let mut out = Vec::new();
    let mut encoder = WebPEncoder::new(&mut out);
    encoder.set_params(params);
    encoder.set_icc_profile(space.profile().unwrap_or_default());
    encoder
        .encode(&pixels, width, height, color)
        .map_err(|error| ExportError::Io(io::Error::other(error.to_string())))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use gafira_doc::contract::{ParamValue, ParamValues};

    // S164-07: Media is lossy and smaller than Alta, which stays exact; the
    // transparency is kept in both.
    #[test]
    fn s164_07_medium_is_smaller_and_keeps_the_transparency() {
        let pixels = crate::raster::busy(96, 64);
        let made = |choice: &str| {
            let mut options = ParamValues::new();
            options.set(super::WEBP_QUALITY, ParamValue::Choice(choice.to_owned()));
            super::encode(96, 64, pixels.clone(), &options).expect("encoded")
        };
        let read = |bytes: &[u8]| {
            let image = image::load_from_memory(bytes).expect("a WebP");
            image.to_rgba8().into_raw()
        };
        let (high, medium) = (made("high"), made("medium"));
        assert_eq!(read(&high), pixels);
        assert!(medium.len() * 2 < high.len());
        let alpha = |rgba: Vec<u8>| rgba.chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>();
        assert_eq!(alpha(read(&medium)), alpha(pixels.clone()));
        assert!(made("low").len() < medium.len());
    }

    // S164-07: the ends of the scale are those of the encoder, and it grows.
    #[test]
    fn s164_07_the_quality_follows_the_usual_scale() {
        assert_eq!(super::encoder_quality(0), 0);
        assert_eq!(super::encoder_quality(75), 79);
        assert_eq!(super::encoder_quality(100), 100);
        let all: Vec<u8> = (0..=100).map(super::encoder_quality).collect();
        assert!(all.is_sorted());
    }
}
