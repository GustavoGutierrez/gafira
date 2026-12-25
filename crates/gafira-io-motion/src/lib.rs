//! Layer-4 adapter `gafira-io-motion` (spec 173): the images and drawings
//! that move. It reads GIF, APNG, animated WebP, Lottie, dotLottie and a
//! declarative part of animated SVG, and draws any instant of them.
//!
//! The files are untrusted: every size is checked before memory is taken,
//! nothing is fetched from the network or from the disk, and no script nor
//! expression runs. What cannot be played faithfully is named before
//! anything is drawn.

#![forbid(unsafe_code)]

mod bundle;
mod lottie;
mod raster;
mod svg;

use std::fmt;
use std::num::NonZeroU32;
use std::sync::Arc;

/// The largest file read, in bytes.
pub const MAX_FILE: usize = 64 * 1024 * 1024;
/// The largest surface, in pixels.
pub const MAX_PIXELS: u64 = 16_000_000;
/// The most frames of an image.
pub const MAX_FRAMES: usize = 5000;
/// The most bytes a package unpacks to.
pub const MAX_UNPACKED: u64 = 256 * 1024 * 1024;
/// The longest side a drawing is drawn at.
pub const MAX_SIDE: u32 = 4096;

/// The extensions of the files that may move and are not still images too.
pub const EXTENSIONS: [&str; 5] = ["gif", "apng", "json", "lot", "lottie"];

/// What a file asks for that is not played here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocker {
    Text,
    Effects,
    Expressions,
    ThreeD,
    /// A picture that is not inside the file.
    External,
    /// A kind of shape or modifier not drawn yet.
    Shape,
    /// Script, events or animation in style sheets.
    Active,
    /// A way of timing not followed yet.
    Timing,
}

/// Why a file cannot be played.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MotionError {
    /// Past one of the limits.
    TooLarge,
    /// It is not one of these formats.
    Unknown,
    /// It is, but it is broken.
    Corrupt(String),
    /// It moves in a way not played here.
    Unsupported(Blocker),
}

impl fmt::Display for MotionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => write!(f, "the animation is past the limits"),
            Self::Unknown => write!(f, "it is not an animation"),
            Self::Corrupt(detail) => write!(f, "the animation is broken: {detail}"),
            Self::Unsupported(what) => write!(f, "the animation uses {what:?}"),
        }
    }
}

impl std::error::Error for MotionError {}

pub(crate) fn corrupt(detail: impl fmt::Display) -> MotionError {
    MotionError::Corrupt(detail.to_string())
}

/// A premultiplied 8-bit sRGB picture, row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// What there is to know of an animation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    /// Its own size, in pixels.
    pub size: (u32, u32),
    /// How long one lap lasts, in microseconds.
    pub cycle_us: u64,
    /// The laps the file asks for; none is without end.
    pub plays: Option<NonZeroU32>,
    /// Whether it is drawn sharp at any size.
    pub scalable: bool,
    /// The names of the animations inside, when the file is a package.
    pub animations: Vec<String>,
    /// The one of them this is.
    pub animation: Option<String>,
}

/// The formats of the files that move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Gif,
    Apng,
    WebP,
    Lottie,
    DotLottie,
    Svg,
}

impl Format {
    /// How it is called everywhere, in any language.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Gif => "GIF",
            Self::Apng => "APNG",
            Self::WebP => "WebP",
            Self::Lottie => "Lottie",
            Self::DotLottie => ".lottie",
            Self::Svg => "SVG",
        }
    }
}

/// The format of `bytes`, by their content, when they move.
#[must_use]
pub fn format_of(bytes: &[u8]) -> Option<Format> {
    if moves(bytes) != Ok(true) {
        return None;
    }
    Some(match kind_of(bytes)? {
        Kind::Gif => Format::Gif,
        Kind::Png => Format::Apng,
        Kind::Webp => Format::WebP,
        Kind::Json => Format::Lottie,
        Kind::Zip => Format::DotLottie,
        Kind::Svg => Format::Svg,
    })
}

/// What the bytes of a file are, by their content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Gif,
    Png,
    Webp,
    Zip,
    Json,
    Svg,
}

fn kind_of(bytes: &[u8]) -> Option<Kind> {
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some(Kind::Gif);
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(Kind::Png);
    }
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        return Some(Kind::Webp);
    }
    if bytes.starts_with(b"PK\x03\x04") {
        return Some(Kind::Zip);
    }
    let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    match text.iter().find(|b| !b.is_ascii_whitespace()) {
        Some(b'{') => Some(Kind::Json),
        Some(b'<') => Some(Kind::Svg),
        _ => None,
    }
}

/// Whether `bytes` move, from their structure and without drawing them. A
/// still image, and a drawing with no animation, answer no; what claims to
/// move and cannot be played is an error.
///
/// # Errors
/// [`MotionError`], when they are not a file of these formats, are broken,
/// are past the limits or move in a way not played here.
pub fn moves(bytes: &[u8]) -> Result<bool, MotionError> {
    if bytes.len() > MAX_FILE {
        return Err(MotionError::TooLarge);
    }
    Ok(match kind_of(bytes).ok_or(MotionError::Unknown)? {
        Kind::Gif | Kind::Png | Kind::Webp => raster::strip_of(bytes)?.is_some(),
        Kind::Svg => svg::moves(bytes)?,
        Kind::Json | Kind::Zip => true,
    })
}

/// The first picture of `bytes`, a GIF: all there is in one that is still.
///
/// # Errors
/// [`MotionError`], when it is not a GIF, is broken or past the limits.
pub fn still_gif(bytes: &Arc<[u8]>) -> Result<Picture, MotionError> {
    if bytes.len() > MAX_FILE {
        return Err(MotionError::TooLarge);
    }
    raster::first_of(bytes)
}

enum Engine {
    Strip(raster::Reel),
    Lottie(Box<lottie::Animation>),
    Svg(svg::Moving),
}

/// An animation open to be drawn at any instant. Going forward is cheap; an
/// image starts over to go back.
pub struct Player {
    info: Info,
    engine: Engine,
}

impl fmt::Debug for Player {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Player")
            .field("info", &self.info)
            .finish_non_exhaustive()
    }
}

impl Player {
    /// Opens `bytes`, and in a package the animation `name`, or the one it
    /// starts with.
    ///
    /// # Errors
    /// [`MotionError`]; a still image is [`MotionError::Unknown`].
    pub fn open(bytes: &Arc<[u8]>, name: Option<&str>) -> Result<Self, MotionError> {
        if bytes.len() > MAX_FILE {
            return Err(MotionError::TooLarge);
        }
        let mut names = (Vec::new(), None);
        let engine = match kind_of(bytes).ok_or(MotionError::Unknown)? {
            Kind::Gif | Kind::Png | Kind::Webp => {
                let strip = raster::strip_of(bytes)?.ok_or(MotionError::Unknown)?;
                Engine::Strip(raster::Reel::new(Arc::clone(bytes), strip)?)
            }
            Kind::Json => Engine::Lottie(Box::new(lottie::Animation::read(bytes, &|_| None)?)),
            Kind::Zip => {
                let opened = bundle::open(bytes, name)?;
                names = (opened.names, Some(opened.name));
                Engine::Lottie(Box::new(opened.animation))
            }
            Kind::Svg => Engine::Svg(svg::Moving::read(bytes)?.ok_or(MotionError::Unknown)?),
        };
        let (size, cycle_us, plays) = match &engine {
            Engine::Strip(reel) => (reel.strip.size, reel.strip.cycle(), reel.strip.plays),
            Engine::Lottie(animation) => (animation.size(), animation.cycle_us(), None),
            Engine::Svg(moving) => (moving.size, moving.cycle_us, moving.plays),
        };
        Ok(Self {
            info: Info {
                size,
                cycle_us,
                plays,
                scalable: !matches!(engine, Engine::Strip(_)),
                animations: names.0,
                animation: names.1,
            },
            engine,
        })
    }

    #[must_use]
    pub fn info(&self) -> &Info {
        &self.info
    }

    /// The instants the picture changes at, the first one zero, for an image;
    /// none for a drawing, which changes all the time.
    #[must_use]
    pub fn starts(&self) -> Option<&[u64]> {
        match &self.engine {
            Engine::Strip(reel) => Some(&reel.strip.starts),
            _ => None,
        }
    }

    /// How many pictures a second a drawing is played at.
    #[must_use]
    pub fn rate(&self) -> f64 {
        match &self.engine {
            Engine::Strip(_) => 0.0,
            Engine::Lottie(animation) => animation.rate().clamp(24.0, 60.0),
            Engine::Svg(_) => 60.0,
        }
    }

    /// The picture at `at_us`, its longest side `side` pixels: a drawing is
    /// drawn at that size, an image only made smaller. Without it, at its own
    /// size.
    ///
    /// # Errors
    /// [`MotionError::Corrupt`] when that instant cannot be read.
    pub fn draw(&mut self, at_us: u64, side: Option<u32>) -> Result<Picture, MotionError> {
        let at = at_us.min(self.info.cycle_us.saturating_sub(1));
        let (w, h) = self.info.size;
        let longest = w.max(h).max(1);
        let side = side.unwrap_or(longest).clamp(1, MAX_SIDE);
        let scale = f64::from(side) / f64::from(longest);
        // Within [1, MAX_SIDE]: the casts lose nothing.
        let px = |v: u32| (f64::from(v) * scale).round().max(1.0) as u32;
        match &mut self.engine {
            Engine::Strip(reel) => {
                let picture = reel.at(at)?;
                if side >= longest {
                    return Ok(picture);
                }
                let (width, height) = (px(w), px(h));
                let whole = image::RgbaImage::from_raw(picture.width, picture.height, picture.rgba)
                    .ok_or_else(|| corrupt("its pixels"))?;
                Ok(Picture {
                    width,
                    height,
                    rgba: image::imageops::thumbnail(&whole, width, height).into_raw(),
                })
            }
            Engine::Lottie(animation) => animation.draw(at, (px(w), px(h))),
            Engine::Svg(moving) => moving.draw(at, (px(w), px(h))),
        }
    }
}
