//! The TIFF exporter (spec 175): for print and for programs that ask for an
//! exact image. It is drawn at a resolution in dots per inch, 300 unless
//! another is chosen, written in the file with its size on paper.

use std::io;

use gafira_doc::contract::{ParamChoice, ParamDef, ParamKind, ParamSchema, ParamValues};
use gafira_doc::msg::MessageKey;
use gafira_ports::common::LegalClass;
use gafira_ports::export::ExportError;
use gafira_ports::format::{ByteSignature, FormatDescriptor, FormatKind};
use tiff::encoder::colortype::{CMYK8, ColorType, Gray8, RGB8, RGB16, RGBA8, RGBA16};
use tiff::encoder::{Compression, DeflateLevel, Predictor, Rational, TiffEncoder, TiffValue};
use tiff::tags::{ExtraSamples, PhotometricInterpretation, ResolutionUnit, SampleFormat, Tag};

use crate::color::{self, Space, color_param};
use crate::raster::{
    CUSTOM, Raster, TRANSPARENT, delegate_exporter, over_white, transparent_param,
};

/// The TIFF format.
pub const TIFF_FORMAT: FormatDescriptor = FormatDescriptor {
    id: "tiff",
    extensions: &["tif", "tiff"],
    mime: &["image/tiff"],
    signatures: &[
        ByteSignature {
            offset: 0,
            bytes: b"II*\0",
        },
        ByteSignature {
            offset: 0,
            bytes: b"MM\0*",
        },
    ],
    kind: FormatKind::Raster,
    legal: LegalClass::RoyaltyFree,
};

/// The option id of the resolution, in dots per inch.
pub const TIFF_DPI: &str = "tiff_dpi";

/// The option id of the resolution of «Personalizada».
pub const TIFF_DPI_CUSTOM: &str = "tiff_dpi_custom";

/// The option id of the compression; every one keeps each pixel.
pub const TIFF_COMPRESSION: &str = "tiff_compression";

/// The resolution of a TIFF nobody changed.
const DEFAULT_DPI: u32 = 300;

const RESOLUTIONS: &[ParamChoice] = &[
    ParamChoice {
        id: "600",
        label: MessageKey("export.dpi_600"),
    },
    ParamChoice {
        id: "300",
        label: MessageKey("export.dpi_300"),
    },
    ParamChoice {
        id: "240",
        label: MessageKey("export.dpi_240"),
    },
    ParamChoice {
        id: "150",
        label: MessageKey("export.dpi_150"),
    },
    ParamChoice {
        id: "120",
        label: MessageKey("export.dpi_120"),
    },
    ParamChoice {
        id: "96",
        label: MessageKey("export.dpi_96"),
    },
    ParamChoice {
        id: "90",
        label: MessageKey("export.dpi_90"),
    },
    ParamChoice {
        id: "72",
        label: MessageKey("export.dpi_72"),
    },
    ParamChoice {
        id: CUSTOM,
        label: MessageKey("export.quality_custom"),
    },
];

const COMPRESSIONS: &[ParamChoice] = &[
    ParamChoice {
        id: "lzw",
        label: MessageKey("export.tiff_lzw"),
    },
    ParamChoice {
        id: "zip",
        label: MessageKey("export.tiff_zip"),
    },
    ParamChoice {
        id: "none",
        label: MessageKey("export.tiff_none"),
    },
];

/// The dots per inch `options` ask for, when they are those of a format
/// exported at a resolution and not at a scale.
#[must_use]
pub fn chosen_dpi(options: &ParamValues) -> Option<u32> {
    match options.choice(TIFF_DPI)? {
        CUSTOM => {
            let typed = options.int(TIFF_DPI_CUSTOM);
            typed
                .and_then(|dpi| u32::try_from(dpi).ok())
                .filter(|dpi| *dpi > 0)
        }
        listed => listed.parse().ok(),
    }
    .or(Some(DEFAULT_DPI))
}

/// The TIFF exporter: one file per page of the scope, or per piece, in the
/// colours chosen: 8 bits, or 16 in the widest spaces.
pub struct TiffExporter(Raster);

impl Default for TiffExporter {
    fn default() -> Self {
        Self::new()
    }
}

impl TiffExporter {
    /// The exporter with its options.
    #[must_use]
    pub fn new() -> Self {
        let list = |id, label, options, default| ParamDef {
            id,
            label: MessageKey(label),
            kind: ParamKind::Choice { options, default },
            animatable: false,
        };
        Self(Raster {
            format: &TIFF_FORMAT,
            schema: ParamSchema::new(vec![
                list(TIFF_DPI, "export.resolution", RESOLUTIONS, "300"),
                ParamDef {
                    id: TIFF_DPI_CUSTOM,
                    label: MessageKey("export.dpi_custom"),
                    kind: ParamKind::Int {
                        min: 36,
                        max: 1200,
                        default: i64::from(DEFAULT_DPI),
                    },
                    animatable: false,
                },
                color_param(color::FOR_PRINT),
                list(
                    TIFF_COMPRESSION,
                    "export.tiff_compression",
                    COMPRESSIONS,
                    "lzw",
                ),
                transparent_param(),
            ]),
            transparency: true,
            encode,
        })
    }
}

delegate_exporter!(TiffExporter);

/// sRGB to CMYK by the simple rule the PDF uses: K is what no channel
/// lights, and C, M and Y what is missing of the rest.
fn to_cmyk(rgb: &[u8]) -> [u8; 4] {
    let light = u32::from(rgb[0].max(rgb[1]).max(rgb[2]));
    if light == 0 {
        return [0, 0, 0, 255];
    }
    // At most 255: no channel is over `light`.
    let ink = |c: u8| (((light - u32::from(c)) * 255 + light / 2) / light) as u8;
    [ink(rgb[0]), ink(rgb[1]), ink(rgb[2]), 255 - light as u8]
}

/// One channel of grey and its transparency, which the library lacks.
struct GrayAlpha8;

impl ColorType for GrayAlpha8 {
    type Inner = u8;
    const TIFF_VALUE: PhotometricInterpretation = PhotometricInterpretation::BlackIsZero;
    const BITS_PER_SAMPLE: &'static [u16] = &[8, 8];
    const SAMPLE_FORMAT: &'static [SampleFormat] = &[SampleFormat::Uint; 2];

    fn horizontal_predict(row: &[u8], result: &mut Vec<u8>) {
        result.extend(row.iter().take(2));
        let next = row.iter().skip(2);
        result.extend(row.iter().zip(next).map(|(a, b)| b.wrapping_sub(*a)));
    }
}

/// What a file says of its image besides the pixels.
struct Ways {
    size: (u32, u32),
    compression: Compression,
    dpi: u32,
    /// The colour profile; none for the inks.
    profile: Option<Vec<u8>>,
    /// Whether the last channel is the transparency.
    alpha: bool,
}

/// The bytes of one image of `samples`.
fn write<C: ColorType>(samples: &[C::Inner], ways: &Ways) -> Result<Vec<u8>, ExportError>
where
    [C::Inner]: TiffValue,
{
    let made = || {
        let mut out = io::Cursor::new(Vec::new());
        // The difference with the pixel before compresses much better.
        let predictor = match ways.compression {
            Compression::Uncompressed => Predictor::None,
            _ => Predictor::Horizontal,
        };
        let mut file = TiffEncoder::new(&mut out)?
            .with_compression(ways.compression)
            .with_predictor(predictor);
        let mut image = file.new_image::<C>(ways.size.0, ways.size.1)?;
        image.resolution(ResolutionUnit::Inch, Rational { n: ways.dpi, d: 1 });
        let about = image.encoder();
        if ways.alpha {
            // By hand: `extra_samples` would count one channel too few in the
            // difference between pixels, and spoil a compressed image.
            let alpha = [ExtraSamples::UnassociatedAlpha.to_u16()];
            about.write_tag(Tag::ExtraSamples, &alpha[..])?;
        }
        about.write_tag(Tag::Software, "Gafira")?;
        if let Some(profile) = &ways.profile {
            about.write_tag(Tag::IccProfile, profile.as_slice())?;
        }
        image.write_data(samples)?;
        Ok(out.into_inner())
    };
    made().map_err(|error: tiff::TiffError| ExportError::Io(io::Error::other(error.to_string())))
}

/// The TIFF bytes of straight 8-bit sRGB RGBA pixels, as `options` say.
fn encode(
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    options: &ParamValues,
) -> Result<Vec<u8>, ExportError> {
    let space = Space::of(options);
    let alpha = space != Space::Cmyk && options.bool(TRANSPARENT).unwrap_or(false);
    let ways = Ways {
        size: (width, height),
        compression: match options.choice(TIFF_COMPRESSION) {
            Some("none") => Compression::Uncompressed,
            Some("zip") => Compression::Deflate(DeflateLevel::Balanced),
            _ => Compression::Lzw,
        },
        dpi: chosen_dpi(options).unwrap_or(DEFAULT_DPI),
        profile: space.profile(),
        alpha,
    };
    if space == Space::Cmyk {
        let rgb = over_white(&pixels);
        let inks: Vec<u8> = rgb.chunks_exact(3).flat_map(to_cmyk).collect();
        return write::<CMYK8>(&inks, &ways);
    }
    let pixels = if alpha { pixels } else { color::flat(&pixels) };
    match space {
        Space::Gray => {
            let grays = color::grays(&pixels).into_iter();
            if alpha {
                write::<GrayAlpha8>(&grays.flatten().collect::<Vec<_>>(), &ways)
            } else {
                write::<Gray8>(&grays.map(|[grey, _]| grey).collect::<Vec<_>>(), &ways)
            }
        }
        // So wide that 256 steps would show.
        Space::Rec2020 | Space::ProPhoto => {
            let wide = color::converted_16(&pixels, space)?;
            if alpha {
                write::<RGBA16>(&wide, &ways)
            } else {
                write::<RGB16>(&color::rgb(&wide), &ways)
            }
        }
        _ => {
            let pixels = color::converted(pixels, space)?;
            if alpha {
                write::<RGBA8>(&pixels, &ways)
            } else {
                write::<RGB8>(&color::rgb(&pixels), &ways)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gafira_doc::contract::{ParamValue, ParamValues};
    use tiff::decoder::{Decoder, DecodingResult};

    use super::*;

    fn options(set: &[(&'static str, &str)]) -> ParamValues {
        let mut options = ParamValues::new();
        for (id, choice) in set {
            options.set(*id, ParamValue::Choice((*choice).to_owned()));
        }
        options
    }

    fn samples(bytes: &[u8]) -> Vec<u8> {
        let mut file = Decoder::new(io::Cursor::new(bytes)).expect("a TIFF");
        match file.read_image().expect("its pixels") {
            DecodingResult::U8(samples) => samples,
            _ => panic!("8 bits"),
        }
    }

    // S175-03: no compression loses a pixel, and both make it smaller.
    #[test]
    fn s175_03_every_compression_keeps_every_pixel() {
        let pixels = crate::raster::busy(96, 64);
        let made = |choice| {
            let mut options = options(&[(TIFF_COMPRESSION, choice)]);
            options.set(TRANSPARENT, ParamValue::Bool(true));
            encode(96, 64, pixels.clone(), &options).expect("encoded")
        };
        let whole = made("none");
        for choice in ["lzw", "zip", "none"] {
            assert_eq!(samples(&made(choice)), pixels, "{choice}");
        }
        assert!(made("lzw").len() < whole.len());
        assert!(made("zip").len() < made("lzw").len());
    }

    // S175-02 and S175-05: the file says its resolution, 300 by default,
    // that its fourth channel is transparency, and its colour profile.
    #[test]
    fn s175_02_the_file_says_its_resolution_and_colour() {
        let pixels = crate::raster::busy(20, 10);
        let dpi = |options: &ParamValues| {
            let bytes = encode(20, 10, pixels.clone(), options).expect("encoded");
            let mut file = Decoder::new(io::Cursor::new(bytes)).expect("a TIFF");
            let unit = file.get_tag_u32(Tag::ResolutionUnit).expect("a unit");
            assert_eq!(unit, 2, "inches");
            let icc = file.get_tag_u8_vec(Tag::IccProfile).expect("a profile");
            assert_eq!(&icc[36..40], b"acsp");
            assert!(file.find_tag(Tag::ExtraSamples).expect("tags").is_none());
            let x = file.get_tag(Tag::XResolution).expect("a resolution");
            let y = file.get_tag(Tag::YResolution).expect("a resolution");
            assert_eq!(x, y);
            format!("{x:?}")
        };
        assert!(dpi(&ParamValues::new()).contains("300, 1"));
        assert!(dpi(&options(&[(TIFF_DPI, "72")])).contains("72, 1"));
        let mut custom = options(&[(TIFF_DPI, CUSTOM)]);
        custom.set(TIFF_DPI_CUSTOM, ParamValue::Int(110));
        assert!(dpi(&custom).contains("110, 1"));
    }

    // S175-04: CMYK by the rule of the PDF, with no transparency.
    #[test]
    fn s175_04_cmyk() {
        let pixels = vec![255, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 0, 0, 128, 255, 255];
        let mut options = options(&[(color::COLOR_SPACE, "cmyk")]);
        options.set(TRANSPARENT, ParamValue::Bool(true));
        let bytes = encode(4, 1, pixels, &options).expect("encoded");
        let mut file = Decoder::new(io::Cursor::new(&bytes)).expect("a TIFF");
        assert_eq!(
            file.colortype().expect("a colour"),
            tiff::ColorType::CMYK(8)
        );
        assert_eq!(
            samples(&bytes),
            [
                0, 255, 255, 0, // red
                0, 0, 0, 255, // black is only K
                0, 0, 0, 0, // nothing is paper
                255, 127, 0, 0
            ]
        );
    }

    // S175-07: each space writes its channels, its bits and its profile, and
    // no compression loses a pixel of any.
    #[test]
    fn s175_07_every_space_is_written_whole() {
        use tiff::ColorType as Kind;
        let pixels = crate::raster::busy(48, 32);
        for (space, clear, solid) in [
            ("p3", Kind::RGBA(8), Kind::RGB(8)),
            ("adobe", Kind::RGBA(8), Kind::RGB(8)),
            // How the reader calls a grey with its transparency.
            (
                "gray",
                Kind::Multiband {
                    bit_depth: 8,
                    num_samples: 2,
                },
                Kind::Gray(8),
            ),
            ("rec2020", Kind::RGBA(16), Kind::RGB(16)),
            ("prophoto", Kind::RGBA(16), Kind::RGB(16)),
        ] {
            for (transparent, kind) in [(true, clear), (false, solid)] {
                let made = |compression| {
                    let mut options =
                        options(&[(color::COLOR_SPACE, space), (TIFF_COMPRESSION, compression)]);
                    options.set(TRANSPARENT, ParamValue::Bool(transparent));
                    let bytes = encode(48, 32, pixels.clone(), &options).expect("encoded");
                    let mut file = Decoder::new(io::Cursor::new(bytes)).expect("a TIFF");
                    assert_eq!(file.colortype().expect("a colour"), kind, "{space}");
                    let icc = file.get_tag_u8_vec(Tag::IccProfile).expect("a profile");
                    let of = if space == "gray" { b"GRAY" } else { b"RGB " };
                    assert_eq!(&icc[16..20], of);
                    match file.read_image().expect("its pixels") {
                        DecodingResult::U8(v) => v.into_iter().map(u16::from).collect(),
                        DecodingResult::U16(v) => v,
                        _ => panic!("8 or 16 bits"),
                    }
                };
                let plain: Vec<u16> = made("none");
                assert_eq!(made("lzw"), plain, "{space}");
                assert_eq!(made("zip"), plain, "{space}");
            }
        }
    }
}
