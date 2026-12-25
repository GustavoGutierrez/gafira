//! The PNG exporter (FD-55, specs 030 and 164).

use std::io;

use gafira_doc::contract::{ParamChoice, ParamDef, ParamKind, ParamSchema, ParamValues};
use gafira_doc::msg::MessageKey;
use gafira_ports::common::LegalClass;
use gafira_ports::export::ExportError;
use gafira_ports::format::{ByteSignature, FormatDescriptor, FormatKind};

use crate::color::{self, Space, color_param};
use crate::palette;
use crate::raster::{Raster, delegate_exporter, scale_param, transparent_param};

/// The PNG format (FD-55).
pub const PNG_FORMAT: FormatDescriptor = FormatDescriptor {
    id: "png",
    extensions: &["png"],
    mime: &["image/png"],
    signatures: &[ByteSignature {
        offset: 0,
        bytes: b"\x89PNG\r\n\x1a\n",
    }],
    kind: FormatKind::Raster,
    legal: LegalClass::RoyaltyFree,
};

/// The PNG exporter: one 8-bit file per page of the scope, at a
/// scale of 0.5× to 4×, on the page background or transparent (FD-55).
pub struct PngExporter(Raster);

impl Default for PngExporter {
    fn default() -> Self {
        Self::new()
    }
}

impl PngExporter {
    /// The exporter with the options of FD-55 this cut has.
    #[must_use]
    pub fn new() -> Self {
        Self(Raster {
            format: &PNG_FORMAT,
            schema: ParamSchema::new(vec![
                scale_param(),
                ParamDef {
                    id: PNG_QUALITY,
                    label: MessageKey("export.quality"),
                    kind: ParamKind::Choice {
                        options: PNG_QUALITIES,
                        default: "high",
                    },
                    animatable: false,
                },
                ParamDef {
                    id: PNG_COLORS,
                    label: MessageKey("export.png_colors"),
                    kind: ParamKind::Choice {
                        options: PNG_COLOR_COUNTS,
                        default: "all",
                    },
                    animatable: false,
                },
                ParamDef {
                    id: PNG_DITHER,
                    label: MessageKey("export.png_dither"),
                    kind: ParamKind::Bool { default: true },
                    animatable: false,
                },
                color_param(color::FOR_SCREEN),
                transparent_param(),
            ]),
            transparency: true,
            encode,
        })
    }
}

/// The option id of the PNG quality (spec 074): «Alta» or «Comprimir».
pub const PNG_QUALITY: &str = "png_quality";

/// The PNG qualities: both lossless; «Comprimir» spends more time for a
/// smaller file.
const PNG_QUALITIES: &[ParamChoice] = &[
    ParamChoice {
        id: "high",
        label: MessageKey("export.quality_high"),
    },
    ParamChoice {
        id: "compress",
        label: MessageKey("export.quality_compress"),
    },
];

/// The option id of the colours «Comprimir» keeps (spec 164).
pub const PNG_COLORS: &str = "png_colors";

/// The option id of the mixed dots that keep a gradient smooth with few
/// colours (spec 164).
pub const PNG_DITHER: &str = "png_dither";

const PNG_COLOR_COUNTS: &[ParamChoice] = &[
    ParamChoice {
        id: "all",
        label: MessageKey("export.colors_all"),
    },
    ParamChoice {
        id: "256",
        label: MessageKey("export.colors_256"),
    },
    ParamChoice {
        id: "128",
        label: MessageKey("export.colors_128"),
    },
    ParamChoice {
        id: "64",
        label: MessageKey("export.colors_64"),
    },
    ParamChoice {
        id: "32",
        label: MessageKey("export.colors_32"),
    },
    ParamChoice {
        id: "16",
        label: MessageKey("export.colors_16"),
    },
];

delegate_exporter!(PngExporter);

/// The PNG bytes of straight 8-bit sRGB RGBA pixels, with the `sRGB` chunk
/// (FD-55, «Perfil sRGB incrustado») or the ICC profile of other colours.
pub(crate) fn encode(
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    options: &ParamValues,
) -> Result<Vec<u8>, ExportError> {
    // «Comprimir»: the strongest lossless compression (spec 074).
    let compress = options.choice(PNG_QUALITY) == Some("compress");
    let space = Space::of(options);
    if space == Space::Gray {
        return gray(width, height, &pixels, compress);
    }
    let pixels = color::converted(pixels, space)?;
    let count = options.choice(PNG_COLORS).filter(|_| compress);
    let few = match count.and_then(|count| count.parse::<usize>().ok()) {
        Some(most) => {
            let dither = options.bool(PNG_DITHER).unwrap_or(true);
            Some(palette::indexed(&pixels, width as usize, most, dither))
        }
        // As many as a palette holds: exact and smaller, or left alone.
        None if compress => palette::exact(&pixels, 256),
        None => None,
    };
    let mut out = Vec::new();
    let mut encoder = started(&mut out, (width, height), space, compress)?;
    let data = match few {
        Some(few) => {
            let bits = few.bits();
            encoder.set_color(png::ColorType::Indexed);
            encoder.set_depth(match bits {
                1 => png::BitDepth::One,
                2 => png::BitDepth::Two,
                4 => png::BitDepth::Four,
                _ => png::BitDepth::Eight,
            });
            // Numbers of colours are not amounts: filters only add noise.
            encoder.set_filter(png::Filter::NoFilter);
            encoder.set_palette(few.rgb());
            if let Some(alpha) = few.alpha() {
                encoder.set_trns(alpha);
            }
            few.packed(width as usize, bits)
        }
        None if compress && pixels.chunks_exact(4).all(|p| p[3] == 255) => {
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            color::rgb(&pixels)
        }
        None => {
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            pixels
        }
    };
    let mut writer = encoder.write_header().map_err(png_error)?;
    writer.write_image_data(&data).map_err(png_error)?;
    writer.finish().map_err(png_error)?;
    Ok(out)
}

/// A PNG of `size` that says its colours: the `sRGB` chunk, or a profile.
fn started(
    out: &mut Vec<u8>,
    (width, height): (u32, u32),
    space: Space,
    compress: bool,
) -> Result<png::Encoder<'static, &mut Vec<u8>>, ExportError> {
    let mut info = png::Info::with_size(width, height);
    if space != Space::Srgb {
        info.icc_profile = space.profile().map(Into::into);
    }
    let mut encoder = png::Encoder::with_info(out, info).map_err(png_error)?;
    if space == Space::Srgb {
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    }
    encoder.set_compression(if compress {
        png::Compression::High
    } else {
        png::Compression::Fast
    });
    Ok(encoder)
}

/// A PNG of one channel of grey, and the transparency when there is any.
fn gray(width: u32, height: u32, pixels: &[u8], compress: bool) -> Result<Vec<u8>, ExportError> {
    let grays = color::grays(pixels);
    let opaque = grays.iter().all(|[_, alpha]| *alpha == 255);
    let mut out = Vec::new();
    let mut encoder = started(&mut out, (width, height), Space::Gray, compress)?;
    encoder.set_depth(png::BitDepth::Eight);
    let data: Vec<u8> = if opaque {
        encoder.set_color(png::ColorType::Grayscale);
        grays.into_iter().map(|[grey, _]| grey).collect()
    } else {
        encoder.set_color(png::ColorType::GrayscaleAlpha);
        grays.into_iter().flatten().collect()
    };
    let mut writer = encoder.write_header().map_err(png_error)?;
    writer.write_image_data(&data).map_err(png_error)?;
    writer.finish().map_err(png_error)?;
    Ok(out)
}

/// An encoder error as the I/O error of the export.
fn png_error(error: png::EncodingError) -> ExportError {
    match error {
        png::EncodingError::IoError(error) => ExportError::Io(error),
        other => ExportError::Io(io::Error::other(other.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_doc::contract::ParamValue;

    // S164-09: «Comprimir» with every colour is exact and no larger; fewer
    // colours are a smaller file and never count in «Alta».
    #[test]
    fn s164_09_fewer_colours_are_a_smaller_png() {
        let pixels = crate::raster::busy(96, 64);
        let made = |quality: &str, colors: &str, pixels: &[u8]| {
            let mut options = ParamValues::new();
            options.set(PNG_QUALITY, ParamValue::Choice(quality.to_owned()));
            options.set(PNG_COLORS, ParamValue::Choice(colors.to_owned()));
            encode(96, 64, pixels.to_vec(), &options).expect("encoded")
        };
        let read = |bytes: &[u8]| {
            let image = image::load_from_memory(bytes).expect("a PNG");
            image.to_rgba8().into_raw()
        };
        let all = made("compress", "all", &pixels);
        assert_eq!(read(&all), pixels);
        assert!(all.len() <= made("high", "all", &pixels).len());
        assert!(made("compress", "64", &pixels).len() * 2 < all.len());
        assert_eq!(read(&made("high", "16", &pixels)), pixels);
        // An opaque page of many colours, and one of few.
        let mut opaque = pixels;
        opaque.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        assert_eq!(read(&made("compress", "all", &opaque)), opaque);
        opaque.chunks_exact_mut(4).for_each(|p| {
            let grey = p[0] & 0xC0;
            p[..3].fill(grey);
        });
        let few = made("compress", "all", &opaque);
        assert_eq!(read(&few), opaque);
        assert_eq!(few[25], 3, "in a palette");
    }
}
