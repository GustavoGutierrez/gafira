//! GIF, APNG and animated WebP: the times of their frames, read from the
//! structure of the file, and the frames put together one after another.

use std::io::Cursor;
use std::num::NonZeroU32;
use std::sync::Arc;

use crate::{Kind, MAX_FRAMES, MAX_PIXELS, MotionError, Picture, corrupt, kind_of};

/// How long a frame with no delay stays (spec 173 §4), in microseconds.
const NO_DELAY: u64 = 10_000;

/// The frames of an image in time.
#[derive(Clone, Debug)]
pub(crate) struct Strip {
    kind: Kind,
    pub(crate) size: (u32, u32),
    /// When each frame starts; the end of the last one is the cycle.
    pub(crate) starts: Vec<u64>,
    end: u64,
    pub(crate) plays: Option<NonZeroU32>,
    /// Where and how each frame of an APNG goes.
    patches: Vec<Patch>,
    /// Whether an APNG starts with a cover that is not one of its frames.
    cover: bool,
}

impl Strip {
    pub(crate) fn cycle(&self) -> u64 {
        self.end
    }

    /// The frame shown at `at`: the last one started by then.
    fn index(&self, at: u64) -> usize {
        self.starts.partition_point(|start| *start <= at).max(1) - 1
    }
}

/// Adds up delays as the fractions they are, so rounding does not pile up.
#[derive(Default)]
struct Clock {
    starts: Vec<u64>,
    /// How much has gone by, by denominator.
    sums: std::collections::BTreeMap<u32, u64>,
    now: u64,
}

impl Clock {
    /// A frame that stays `num / den` seconds.
    fn frame(&mut self, num: u32, den: u32) -> Result<(), MotionError> {
        if self.starts.len() >= MAX_FRAMES {
            return Err(MotionError::TooLarge);
        }
        self.starts.push(self.now);
        let (num, den) = if num == 0 {
            (NO_DELAY as u32, 1_000_000)
        } else {
            (num, den.max(1))
        };
        *self.sums.entry(den).or_default() += u64::from(num);
        let total: f64 = self
            .sums
            .iter()
            .map(|(den, num)| *num as f64 * 1e6 / f64::from(*den))
            .sum();
        // At most 5000 delays of 65 535 s: within the exact range of an f64.
        self.now = (total.round() as u64).max(self.now + 1);
        Ok(())
    }
}

fn surface(w: u32, h: u32) -> Result<(u32, u32), MotionError> {
    if w == 0 || h == 0 {
        return Err(corrupt("it has no size"));
    }
    if u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(MotionError::TooLarge);
    }
    Ok((w, h))
}

/// The bytes read so far of a file.
struct Bytes<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let part = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(part)
    }

    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    /// The first sub-block of a GIF block, the rest passed over.
    fn blocks(&mut self) -> Option<&'a [u8]> {
        let mut first: Option<&[u8]> = None;
        let mut second: Option<&[u8]> = None;
        loop {
            match self.u8()? {
                0 => break,
                n => {
                    let part = self.take(usize::from(n))?;
                    if first.is_none() {
                        first = Some(part);
                    } else if second.is_none() {
                        second = Some(part);
                    }
                }
            }
        }
        // An application block: its name, then its data.
        Some(match (first, second) {
            (Some(name), Some(data)) if name == b"NETSCAPE2.0" || name == b"ANIMEXTS1.0" => data,
            (Some(first), _) => first,
            _ => &[],
        })
    }
}

/// The frames of `bytes`, an image; none when it is a still one.
pub(crate) fn strip_of(bytes: &[u8]) -> Result<Option<Strip>, MotionError> {
    let kind = kind_of(bytes).ok_or(MotionError::Unknown)?;
    let strip = match kind {
        Kind::Gif => gif_strip(bytes)?,
        Kind::Png => match png_strip(bytes)? {
            Some(strip) => strip,
            None => return Ok(None),
        },
        Kind::Webp => match webp_strip(bytes)? {
            Some(strip) => strip,
            None => return Ok(None),
        },
        _ => return Err(MotionError::Unknown),
    };
    Ok((strip.starts.len() > 1).then_some(strip))
}

/// The first picture of a GIF, moving or not.
pub(crate) fn first_of(bytes: &Arc<[u8]>) -> Result<Picture, MotionError> {
    if kind_of(bytes) != Some(Kind::Gif) {
        return Err(MotionError::Unknown);
    }
    Reel::new(Arc::clone(bytes), gif_strip(bytes)?)?.at(0)
}

fn gif_strip(bytes: &[u8]) -> Result<Strip, MotionError> {
    let short = || corrupt("the GIF ends too soon");
    let mut b = Bytes { bytes, at: 6 };
    let head = b.take(7).ok_or_else(short)?;
    let size = surface(
        u32::from(u16::from_le_bytes([head[0], head[1]])),
        u32::from(u16::from_le_bytes([head[2], head[3]])),
    )?;
    let table = |flags: u8| {
        if flags & 0x80 == 0 {
            0
        } else {
            3 << ((flags & 7) + 1)
        }
    };
    b.take(table(head[4])).ok_or_else(short)?;
    let mut clock = Clock::default();
    let mut delay = 0;
    // With no word on it, it is played once.
    let mut plays = Some(NonZeroU32::MIN);
    loop {
        // Many files lack their last byte: what is whole is played.
        let read = (|| {
            Some(match b.u8()? {
                0x21 => {
                    let label = b.u8()?;
                    let at = b.at;
                    let data = b.blocks()?;
                    match (label, data) {
                        (0xf9, [_, low, high, ..]) => {
                            delay = u32::from(u16::from_le_bytes([*low, *high]));
                        }
                        (0xff, [1, low, high, ..])
                            if matches!(
                                bytes.get(at + 1..at + 12),
                                Some(b"NETSCAPE2.0" | b"ANIMEXTS1.0")
                            ) =>
                        {
                            // How many times more; zero is without end.
                            plays = match u16::from_le_bytes([*low, *high]) {
                                0 => None,
                                more => NonZeroU32::new(u32::from(more) + 1),
                            };
                        }
                        _ => {}
                    }
                    None
                }
                0x2c => {
                    let place = b.take(9)?;
                    b.take(table(place[8]) + 1)?;
                    b.blocks()?;
                    Some(delay)
                }
                0x3b => return None,
                _ => return None,
            })
        })();
        match read {
            None => break,
            Some(None) => {}
            Some(Some(cs)) => {
                clock.frame(cs, 100)?;
                delay = 0;
            }
        }
    }
    if clock.starts.is_empty() {
        return Err(short());
    }
    Ok(Strip {
        kind: Kind::Gif,
        size,
        starts: clock.starts,
        end: clock.now,
        plays,
        patches: Vec::new(),
        cover: false,
    })
}

/// What is done with the room of a frame once it is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum After {
    Keep,
    Clear,
    Restore,
}

/// Where a frame goes on the surface.
#[derive(Clone, Copy, Debug)]
struct Patch {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    after: After,
    /// Mixed with what is under it, or in its place.
    over: bool,
}

fn png_strip(bytes: &[u8]) -> Result<Option<Strip>, MotionError> {
    let short = || corrupt("the PNG ends too soon");
    let mut b = Bytes { bytes, at: 8 };
    let mut size = (0, 0);
    let mut control: Option<(u32, u32)> = None;
    let mut patches: Vec<Patch> = Vec::new();
    let mut clock = Clock::default();
    let mut cover = false;
    let mut pixels = false;
    let long = |b: &[u8]| u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
    let pair = |b: &[u8]| u32::from(u16::from_be_bytes([b[0], b[1]]));
    loop {
        let head = b.take(8).ok_or_else(short)?;
        let length = usize::try_from(long(head)).map_err(|_| short())?;
        let data = b.take(length).ok_or_else(short)?;
        b.take(4).ok_or_else(short)?;
        match &head[4..] {
            b"IHDR" if length >= 8 => size = (long(data), long(&data[4..])),
            b"acTL" if length >= 8 && !pixels => control = Some((long(data), long(&data[4..]))),
            b"IDAT" => {
                // A still image needs no more looking into.
                if control.is_none() {
                    return Ok(None);
                }
                if !pixels {
                    cover = patches.is_empty();
                }
                pixels = true;
            }
            b"fcTL" if length >= 26 => {
                let patch = Patch {
                    w: long(&data[4..]),
                    h: long(&data[8..]),
                    x: long(&data[12..]),
                    y: long(&data[16..]),
                    after: match data[24] {
                        0 => After::Keep,
                        1 => After::Clear,
                        2 => After::Restore,
                        _ => return Err(corrupt("the PNG clears a frame in an unknown way")),
                    },
                    over: match data[25] {
                        0 => false,
                        1 => true,
                        _ => return Err(corrupt("the PNG mixes a frame in an unknown way")),
                    },
                };
                let inside = |at: u32, side: u32, whole: u32| {
                    side > 0 && at.checked_add(side).is_some_and(|end| end <= whole)
                };
                if !inside(patch.x, patch.w, size.0) || !inside(patch.y, patch.h, size.1) {
                    return Err(corrupt("a frame of the PNG is out of it"));
                }
                patches.push(patch);
                // With no denominator, hundredths.
                let den = pair(&data[22..]);
                clock.frame(pair(&data[20..]), if den == 0 { 100 } else { den })?;
            }
            b"IEND" => break,
            _ => {}
        }
    }
    let Some((frames, plays)) = control else {
        return Ok(None);
    };
    let size = surface(size.0, size.1)?;
    if usize::try_from(frames).ok() != Some(patches.len()) {
        return Err(corrupt("the PNG does not have the frames it says"));
    }
    Ok(Some(Strip {
        kind: Kind::Png,
        size,
        starts: clock.starts,
        end: clock.now,
        plays: NonZeroU32::new(plays),
        patches,
        cover,
    }))
}

fn webp_strip(bytes: &[u8]) -> Result<Option<Strip>, MotionError> {
    let short = || corrupt("the WebP ends too soon");
    let mut b = Bytes { bytes, at: 12 };
    let mut size = None;
    let mut plays = None;
    let mut clock = Clock::default();
    let three = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], 0]);
    while b.at < bytes.len() {
        let head = b.take(8).ok_or_else(short)?;
        let length = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
        let length = usize::try_from(length).map_err(|_| short())?;
        let data = b.take(length).ok_or_else(short)?;
        // A chunk of odd length has a byte more, but at the very end.
        if length % 2 == 1 {
            let _ = b.u8();
        }
        match &head[..4] {
            b"VP8X" if length >= 10 => {
                if data[0] & 0x02 == 0 {
                    return Ok(None);
                }
                size = Some((three(&data[4..]) + 1, three(&data[7..]) + 1));
            }
            // A simple file is a still image.
            b"VP8 " | b"VP8L" if size.is_none() => return Ok(None),
            b"ANIM" if length >= 6 => {
                plays = NonZeroU32::new(u32::from(u16::from_le_bytes([data[4], data[5]])));
            }
            b"ANMF" if length >= 16 => clock.frame(three(&data[12..]), 1000)?,
            _ => {}
        }
    }
    let (w, h) = size.ok_or_else(short)?;
    if clock.starts.is_empty() {
        return Err(corrupt("the WebP says it moves and has no frames"));
    }
    Ok(Some(Strip {
        kind: Kind::Webp,
        size: surface(w, h)?,
        starts: clock.starts,
        end: clock.now,
        plays,
        patches: Vec::new(),
        cover: false,
    }))
}

type File = Cursor<Arc<[u8]>>;

enum Source {
    Gif(Box<gif::Decoder<File>>),
    Png(Box<png::Reader<File>>),
    Webp(Box<image_webp::WebPDecoder<File>>),
}

/// The frames of an image being put together, one after another.
pub(crate) struct Reel {
    bytes: Arc<[u8]>,
    pub(crate) strip: Strip,
    source: Source,
    /// The surface with frame `done - 1` on it.
    canvas: Vec<u8>,
    done: usize,
    /// What to do to the surface before the next frame.
    after: Option<(Patch, Vec<u8>)>,
    /// The first frame that could not be read: the ones from it on show the
    /// last good one.
    broken: Option<usize>,
}

impl Reel {
    pub(crate) fn new(bytes: Arc<[u8]>, strip: Strip) -> Result<Self, MotionError> {
        let source = open(&bytes, &strip)?;
        let side = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
        let mut reel = Self {
            canvas: vec![0; side(strip.size.0) * side(strip.size.1) * 4],
            bytes,
            strip,
            source,
            done: 0,
            after: None,
            broken: None,
        };
        // A file whose first frame cannot be read is not an animation.
        reel.next()?;
        Ok(reel)
    }

    /// The whole picture at the instant `at`.
    pub(crate) fn at(&mut self, at: u64) -> Result<Picture, MotionError> {
        let last = self.broken.map_or(usize::MAX, |b| b.saturating_sub(1));
        let index = self.strip.index(at).min(last);
        if index + 1 < self.done {
            self.source = open(&self.bytes, &self.strip)?;
            self.canvas.fill(0);
            self.done = 0;
            self.after = None;
        }
        while self.done <= index {
            if let Err(error) = self.next() {
                if self.done == 0 {
                    return Err(error);
                }
                self.broken = Some(self.done);
                break;
            }
        }
        Ok(Picture {
            width: self.strip.size.0,
            height: self.strip.size.1,
            rgba: self.canvas.clone(),
        })
    }

    /// Puts the next frame on the surface.
    fn next(&mut self) -> Result<(), MotionError> {
        let (width, height) = self.strip.size;
        let index = self.done;
        let (patch, pixels) = match &mut self.source {
            Source::Gif(gif) => {
                let frame = gif
                    .read_next_frame()
                    .map_err(corrupt)?
                    .ok_or_else(|| corrupt("a frame is missing"))?;
                let patch = Patch {
                    x: u32::from(frame.left),
                    y: u32::from(frame.top),
                    w: u32::from(frame.width),
                    h: u32::from(frame.height),
                    after: match frame.dispose {
                        gif::DisposalMethod::Background => After::Clear,
                        gif::DisposalMethod::Previous => After::Restore,
                        _ => After::Keep,
                    },
                    over: true,
                };
                (patch, frame.buffer.to_vec())
            }
            Source::Png(png) => {
                if index == 0 && self.strip.cover {
                    read_png(png)?;
                }
                let patch = *self
                    .strip
                    .patches
                    .get(index)
                    .ok_or_else(|| corrupt("a frame is missing"))?;
                (patch, read_png(png)?)
            }
            Source::Webp(webp) => {
                let size = webp.output_buffer_size().ok_or(MotionError::TooLarge)?;
                let mut pixels = vec![0; size];
                webp.read_frame(&mut pixels).map_err(corrupt)?;
                if !webp.has_alpha() {
                    pixels = with_alpha(&pixels, 3);
                }
                // It comes put together already.
                let patch = Patch {
                    x: 0,
                    y: 0,
                    w: width,
                    h: height,
                    after: After::Keep,
                    over: false,
                };
                (patch, pixels)
            }
        };
        let row = |patch: &Patch, y: u32| {
            // Clipped to the surface: a GIF may go past it.
            let from = (u64::from(patch.y + y) * u64::from(width) + u64::from(patch.x)) as usize;
            let wide = patch.w.min(width.saturating_sub(patch.x)) as usize;
            (patch.y + y < height && wide > 0).then_some((from * 4, wide * 4))
        };
        if let Some((old, saved)) = self.after.take() {
            match old.after {
                After::Keep => {}
                After::Clear => {
                    for (from, wide) in (0..old.h).filter_map(|y| row(&old, y)) {
                        self.canvas[from..from + wide].fill(0);
                    }
                }
                After::Restore => self.canvas = saved,
            }
        }
        let stride = patch.w as usize * 4;
        if pixels.len() < stride * patch.h as usize {
            return Err(corrupt("a frame has fewer pixels than it says"));
        }
        let saved = if patch.after == After::Restore {
            self.canvas.clone()
        } else {
            Vec::new()
        };
        for y in 0..patch.h {
            let Some((from, wide)) = row(&patch, y) else {
                continue;
            };
            let source = &pixels[y as usize * stride..][..wide];
            let target = &mut self.canvas[from..from + wide];
            for (to, px) in target.chunks_exact_mut(4).zip(source.chunks_exact(4)) {
                let a = u32::from(px[3]);
                let left = if patch.over { 255 - a } else { 0 };
                for (i, to) in to.iter_mut().enumerate() {
                    let own = if i == 3 {
                        a
                    } else {
                        (u32::from(px[i]) * a + 127) / 255
                    };
                    // At most 255: the two shares add up to one.
                    *to = (own + (u32::from(*to) * left + 127) / 255).min(255) as u8;
                }
            }
        }
        self.after = Some((patch, saved));
        self.done += 1;
        Ok(())
    }
}

fn open(bytes: &Arc<[u8]>, strip: &Strip) -> Result<Source, MotionError> {
    let file = Cursor::new(Arc::clone(bytes));
    // The surface four times over, and room to read.
    let memory = u64::from(strip.size.0) * u64::from(strip.size.1) * 16 + (16 << 20);
    let memory = usize::try_from(memory).unwrap_or(usize::MAX);
    Ok(match strip.kind {
        Kind::Gif => {
            let mut options = gif::DecodeOptions::new();
            options.set_color_output(gif::ColorOutput::RGBA);
            if let Some(limit) = std::num::NonZeroU64::new(memory as u64) {
                options.set_memory_limit(gif::MemoryLimit::Bytes(limit));
            }
            Source::Gif(Box::new(options.read_info(file).map_err(corrupt)?))
        }
        Kind::Png => {
            let mut decoder = png::Decoder::new_with_limits(file, png::Limits { bytes: memory });
            decoder
                .set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
            Source::Png(Box::new(decoder.read_info().map_err(corrupt)?))
        }
        Kind::Webp => {
            let mut decoder = image_webp::WebPDecoder::new(file).map_err(corrupt)?;
            decoder.set_memory_limit(memory);
            Source::Webp(Box::new(decoder))
        }
        _ => return Err(MotionError::Unknown),
    })
}

/// The next frame of `reader`, straight RGBA.
fn read_png(reader: &mut png::Reader<File>) -> Result<Vec<u8>, MotionError> {
    let size = reader.output_buffer_size().ok_or(MotionError::TooLarge)?;
    let mut pixels = vec![0; size];
    let info = reader.next_frame(&mut pixels).map_err(corrupt)?;
    pixels.truncate(info.buffer_size());
    Ok(match info.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::Rgb => with_alpha(&pixels, 3),
        png::ColorType::GrayscaleAlpha => pixels
            .chunks_exact(2)
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => with_alpha(&pixels, 1),
        png::ColorType::Indexed => return Err(corrupt("the PNG keeps its palette")),
    })
}

/// Opaque pixels of `samples` channels as RGBA.
fn with_alpha(pixels: &[u8], samples: usize) -> Vec<u8> {
    pixels
        .chunks_exact(samples)
        .flat_map(|p| [p[0], p[samples / 2], p[samples - 1], 255])
        .collect()
}
