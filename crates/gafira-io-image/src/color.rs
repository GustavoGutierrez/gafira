//! The colours an image goes out in (spec 175). A design is made in sRGB:
//! another space holds the same colours written another way, with the ICC
//! profile that says how to read them, for who asks for it.

use std::io;

use gafira_doc::contract::{ParamChoice, ParamDef, ParamKind, ParamValues};
use gafira_doc::msg::MessageKey;
use gafira_ports::export::ExportError;
use moxcms::{ColorProfile, Layout, LocalizableString, ProfileText, TransformOptions};

/// The option id of the colours of an image.
pub const COLOR_SPACE: &str = "color_space";

/// The colours an image is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Space {
    Srgb,
    DisplayP3,
    AdobeRgb,
    /// One channel, of gamma 2.2.
    Gray,
    /// These two are so wide that 8 bits would show bands: only in 16.
    Rec2020,
    ProPhoto,
    /// The four inks, by the simple rule of the PDF.
    Cmyk,
}

const SRGB: ParamChoice = ParamChoice {
    id: "srgb",
    label: MessageKey("export.space_srgb"),
};
const P3: ParamChoice = ParamChoice {
    id: "p3",
    label: MessageKey("export.space_p3"),
};
const ADOBE: ParamChoice = ParamChoice {
    id: "adobe",
    label: MessageKey("export.space_adobe"),
};
const GRAY: ParamChoice = ParamChoice {
    id: "gray",
    label: MessageKey("export.space_gray"),
};

/// Those of the images for a screen, of 8 bits.
pub(crate) const FOR_SCREEN: &[ParamChoice] = &[SRGB, P3, ADOBE, GRAY];

/// Those of a TIFF, which also goes to a print shop or to an archive.
pub(crate) const FOR_PRINT: &[ParamChoice] = &[
    SRGB,
    ParamChoice {
        id: "cmyk",
        label: MessageKey("export.space_cmyk"),
    },
    ADOBE,
    P3,
    GRAY,
    ParamChoice {
        id: "rec2020",
        label: MessageKey("export.space_rec2020"),
    },
    ParamChoice {
        id: "prophoto",
        label: MessageKey("export.space_prophoto"),
    },
];

/// Those of an AVIF: its writer only names the colours of sRGB.
pub(crate) const FOR_AVIF: &[ParamChoice] = &[SRGB, GRAY];

/// The option of the colours among `options`, sRGB by default.
pub(crate) fn color_param(options: &'static [ParamChoice]) -> ParamDef {
    ParamDef {
        id: COLOR_SPACE,
        label: MessageKey("export.pdf_color_profile"),
        kind: ParamKind::Choice {
            options,
            default: "srgb",
        },
        animatable: false,
    }
}

impl Space {
    /// The one `options` choose.
    pub(crate) fn of(options: &ParamValues) -> Self {
        match options.choice(COLOR_SPACE) {
            Some("p3") => Self::DisplayP3,
            Some("adobe") => Self::AdobeRgb,
            Some("gray") => Self::Gray,
            Some("rec2020") => Self::Rec2020,
            Some("prophoto") => Self::ProPhoto,
            Some("cmyk") => Self::Cmyk,
            _ => Self::Srgb,
        }
    }

    fn color(self) -> Option<ColorProfile> {
        let mut profile = match self {
            Self::Srgb => ColorProfile::new_srgb(),
            Self::DisplayP3 => ColorProfile::new_display_p3(),
            Self::AdobeRgb => ColorProfile::new_adobe_rgb(),
            Self::Rec2020 => ColorProfile::new_bt2020(),
            Self::ProPhoto => ColorProfile::new_pro_photo_rgb(),
            Self::Gray => {
                let mut gray = ColorProfile::new_gray_with_gamma(2.2);
                let name = LocalizableString::new(
                    "en".to_owned(),
                    "US".to_owned(),
                    "Gray Gamma 2.2".to_owned(),
                );
                gray.description = Some(ProfileText::Localizable(vec![name]));
                gray
            }
            Self::Cmyk => return None,
        };
        // The primaries and curves of the profile say it all; its short code
        // is optional, and the library gives Display P3 that of the cinema.
        profile.cicp = None;
        Some(profile)
    }

    /// The bytes of its ICC profile; none for the inks.
    pub(crate) fn profile(self) -> Option<Vec<u8>> {
        self.color()?.encode().ok()
    }
}

/// Straight 8-bit RGBA pixels over white, opaque.
pub(crate) fn flat(pixels: &[u8]) -> Vec<u8> {
    let rgb = crate::raster::over_white(pixels);
    rgb.chunks_exact(3)
        .flat_map(|p| [p[0], p[1], p[2], 255])
        .collect()
}

/// RGBA samples without the fourth channel.
pub(crate) fn rgb<T: Copy>(pixels: &[T]) -> Vec<T> {
    pixels
        .chunks_exact(4)
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect()
}

fn failed(error: &moxcms::CmsError) -> ExportError {
    ExportError::Io(io::Error::other(error.to_string()))
}

/// Straight 8-bit sRGB RGBA pixels, in `space`.
pub(crate) fn converted(pixels: Vec<u8>, space: Space) -> Result<Vec<u8>, ExportError> {
    let Some(to) = space.color().filter(|_| space != Space::Srgb) else {
        return Ok(pixels);
    };
    let from = ColorProfile::new_srgb();
    let options = TransformOptions::default();
    let change = from
        .create_transform_8bit(Layout::Rgba, &to, Layout::Rgba, options)
        .map_err(|error| failed(&error))?;
    let mut out = vec![0; pixels.len()];
    change
        .transform(&pixels, &mut out)
        .map_err(|error| failed(&error))?;
    Ok(out)
}

/// Straight 8-bit sRGB RGBA pixels, in 16 bits of `space`.
pub(crate) fn converted_16(pixels: &[u8], space: Space) -> Result<Vec<u16>, ExportError> {
    let wide: Vec<u16> = pixels.iter().map(|v| u16::from(*v) * 257).collect();
    let Some(to) = space.color() else {
        return Ok(wide);
    };
    let from = ColorProfile::new_srgb();
    let options = TransformOptions::default();
    let change = from
        .create_transform_16bit(Layout::Rgba, &to, Layout::Rgba, options)
        .map_err(|error| failed(&error))?;
    let mut out = vec![0; wide.len()];
    change
        .transform(&wide, &mut out)
        .map_err(|error| failed(&error))?;
    Ok(out)
}

/// The light of straight sRGB RGBA pixels, one value each from 0 to 1, given
/// to `write` with the transparency.
fn lights<T>(pixels: &[u8], write: impl Fn(f64, u8) -> T) -> Vec<T> {
    let linear: Vec<f64> = (0..=255_u8)
        .map(|v| {
            let v = f64::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        })
        .collect();
    let of = |v: u8| linear[usize::from(v)];
    pixels
        .chunks_exact(4)
        .map(|p| {
            write(
                0.2126 * of(p[0]) + 0.7152 * of(p[1]) + 0.0722 * of(p[2]),
                p[3],
            )
        })
        .collect()
}

/// A share as 8 bits. In range: the cast loses nothing.
fn byte(share: f64) -> u8 {
    (share.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Straight 8-bit sRGB RGBA pixels as their grey of gamma 2.2 and their
/// transparency.
pub(crate) fn grays(pixels: &[u8]) -> Vec<[u8; 2]> {
    lights(pixels, |light, alpha| [byte(light.powf(1.0 / 2.2)), alpha])
}

/// Straight 8-bit sRGB RGBA pixels without their colour, still in sRGB: for
/// a format with no channel of grey.
pub(crate) fn without_color(pixels: &[u8]) -> Vec<u8> {
    let each = lights(pixels, |light, alpha| {
        let v = byte(if light <= 0.003_130_8 {
            light * 12.92
        } else {
            1.055 * light.powf(1.0 / 2.4) - 0.055
        });
        [v, v, v, alpha]
    });
    each.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Space; 5] = [
        Space::DisplayP3,
        Space::AdobeRgb,
        Space::Rec2020,
        Space::ProPhoto,
        Space::Srgb,
    ];

    // S175-06: the same colours written another way: read back with the
    // profile of the file they are those of the design, and a grey stays one.
    #[test]
    fn s175_06_a_wider_space_keeps_the_colours_and_the_greys() {
        let pixels = crate::raster::busy(48, 32);
        for space in ALL {
            let wide = converted_16(&pixels, space).expect("converted");
            let icc = space.profile().expect("a profile");
            let read = ColorProfile::new_from_slice(&icc).expect("an ICC profile");
            let back = read
                .create_transform_16bit(
                    Layout::Rgba,
                    &ColorProfile::new_srgb(),
                    Layout::Rgba,
                    TransformOptions::default(),
                )
                .expect("a way back");
            let mut out = vec![0_u16; wide.len()];
            back.transform(&wide, &mut out).expect("converted");
            for (was, is) in pixels.iter().zip(&out) {
                let is = f64::from(*is) / 257.0;
                assert!((f64::from(*was) - is).abs() < 1.5, "{space:?} {was} {is}");
            }
            let grey = converted(vec![128, 128, 128, 77], space).expect("converted");
            assert!(grey[0].abs_diff(grey[1]) <= 1 && grey[1].abs_diff(grey[2]) <= 1);
            assert_eq!(grey[3], 77, "the transparency is not a colour");
        }
    }

    // S175-06: the values every program gives for pure red and green.
    #[test]
    fn s175_06_known_values() {
        let near = |space, rgb: [u8; 3], want: [u8; 3]| {
            let [r, g, b] = rgb;
            let made = converted(vec![r, g, b, 255], space).expect("converted");
            let close = made.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 2);
            assert!(close, "{space:?} {made:?} {want:?}");
        };
        near(Space::DisplayP3, [255, 0, 0], [234, 51, 35]);
        near(Space::AdobeRgb, [255, 0, 0], [219, 0, 0]);
        near(Space::AdobeRgb, [0, 255, 0], [144, 255, 60]);
        assert_eq!(
            grays(&[255, 255, 255, 9, 0, 0, 0, 255]),
            [[255, 9], [0, 255]]
        );
        assert_eq!(without_color(&[128, 128, 128, 5]), [128, 128, 128, 5]);
    }

    // S175-08: PNG, JPEG and WebP carry the profile of the space chosen, and
    // the greys have no colour; sRGB is what nobody has to choose.
    #[test]
    fn s175_08_the_images_for_a_screen_say_their_colours() {
        use gafira_doc::contract::ParamValue;
        use image::{ColorType, ImageDecoder, ImageReader};
        let pixels = crate::raster::busy(48, 32);
        for encode in [
            crate::png_export::encode,
            crate::jpeg_export::encode,
            crate::webp_export::encode,
        ] {
            let read = |choice: Option<&str>, compress: bool| {
                let mut options = ParamValues::new();
                if let Some(choice) = choice {
                    options.set(COLOR_SPACE, ParamValue::Choice(choice.to_owned()));
                }
                if compress {
                    let id = crate::png_export::PNG_QUALITY;
                    options.set(id, ParamValue::Choice("compress".to_owned()));
                }
                let bytes = encode(48, 32, pixels.clone(), &options).expect("encoded");
                let reader = ImageReader::new(io::Cursor::new(bytes));
                let guessed = reader.with_guessed_format().expect("a format");
                let mut file = guessed.into_decoder().expect("an image");
                let icc = file.icc_profile().expect("read");
                let kind = file.color_type();
                let mut out = vec![0; file.total_bytes() as usize];
                file.read_image(&mut out).expect("its pixels");
                (icc, kind, out)
            };
            let plain = read(None, false);
            assert_eq!(read(Some("srgb"), false), plain);
            for (id, space) in [("p3", Space::DisplayP3), ("adobe", Space::AdobeRgb)] {
                for compress in [false, true] {
                    let (icc, _, out) = read(Some(id), compress);
                    assert_eq!(icc, space.profile(), "{id}");
                    assert_ne!(out, plain.2, "{id}");
                }
            }
            let (icc, kind, out) = read(Some("gray"), true);
            match kind {
                ColorType::L8 | ColorType::La8 => assert_eq!(icc, Space::Gray.profile()),
                _ => assert!(out.chunks_exact(4).all(|p| p[0] == p[1] && p[1] == p[2])),
            }
        }
    }
}
