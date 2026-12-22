//! Photos drawn as graphite, coloured pencil, watercolour and charcoal
//! (spec 137), as technical line art and stippling (spec 138), and as
//! engraving, scratchboard, woodcut, halftone and noir ink (spec 139). The
//! work is done in straight linear RGB and Oklab, in `f32`;
//! lengths are reference pixels of a photo 1600 pixels on its longer side,
//! and paper and strokes are anchored to the photo, so a preview, an export
//! and a crop of it agree.

mod field;
mod lines;
mod media;
mod print;
mod technical;

use gafira_color::Oklab;
use gafira_doc::{ImageArt, ImageCrop};

use crate::transfer::Transfer;
use crate::{EffectError, ImageBuf, PixelBuf, premultiply_u8, unpremultiply_u8};

use field::{Anchor, Lab, Plane, gauss_by, mix};
use media::Photo;

/// The longer side of the photo lengths are measured on (§3.1, item 4).
const REFERENCE: f64 = 1600.0;

/// Where a picture is on its photo: what keeps the paper in place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArtFrame {
    /// Its pixel `(0, 0)` in pixels of the photo at the same size.
    origin: (f64, f64),
    /// The longer side of the whole photo at the same size.
    long: f64,
}

impl ArtFrame {
    /// A picture of `w` × `h` that is the whole photo.
    #[must_use]
    pub fn whole(w: u32, h: u32) -> Self {
        Self {
            origin: (0.0, 0.0),
            long: f64::from(w.max(h).max(1)),
        }
    }

    /// Its pixel `(0, 0)` in pixels of the photo at the same size.
    pub(super) fn origin(&self) -> (f64, f64) {
        self.origin
    }

    /// The longer side of the whole photo at the same size.
    pub(super) fn long(&self) -> f64 {
        self.long
    }

    /// A picture of `w` × `h` that is the part `part` of its photo.
    #[must_use]
    pub fn of_part(w: u32, h: u32, part: &ImageCrop) -> Self {
        if !(part.w > 0.0 && part.h > 0.0) || part.is_whole() {
            return Self::whole(w, h);
        }
        let (full_w, full_h) = (f64::from(w) / part.w, f64::from(h) / part.h);
        Self {
            origin: (part.x * full_w, part.y * full_h),
            long: full_w.max(full_h).max(1.0),
        }
    }
}

/// `image` (8-bit, premultiplied) drawn as `art` says, over the photo as
/// far as its intensity says. Its opacity is kept.
///
/// # Errors
///
/// [`EffectError`] for another pixel format.
pub fn draw_art(
    art: &ImageArt,
    image: &ImageBuf,
    frame: ArtFrame,
) -> Result<ImageBuf, EffectError> {
    let PixelBuf::Rgba8(bytes) = image.data() else {
        return Err(super::unsupported(image));
    };
    let t = (art.intensity / 100.0).clamp(0.0, 1.0) as f32;
    let (w, h) = (image.width() as usize, image.height() as usize);
    if t <= 0.0 || w == 0 || h == 0 {
        return Ok(image.clone());
    }
    let transfer = Transfer::new();
    let decode: Vec<f32> = transfer.decode.iter().map(|v| *v as f32).collect();
    let n = w * h;
    let mut rgb = [vec![0.0_f32; n], vec![0.0; n], vec![0.0; n]];
    let mut alpha = vec![0.0_f32; n];
    for (i, px) in bytes.chunks_exact(4).enumerate() {
        alpha[i] = f32::from(px[3]) / 255.0;
        for (c, plane) in rgb.iter_mut().enumerate() {
            plane[i] = decode[usize::from(unpremultiply_u8(px[c], px[3]))];
        }
    }
    let alpha = Plane { w, h, v: alpha };
    let anchor = Anchor {
        unit: (frame.long / REFERENCE) as f32,
        origin: frame.origin,
    };
    let photo = Photo {
        lab: filled(&rgb, &alpha),
        alpha,
        anchor,
    };
    let drawn = media::draw(&photo, art);
    let encode = encoder(&transfer);
    let mut out = bytes.clone();
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        let a = px[3];
        for c in 0..3 {
            let v = mix(rgb[c][i], drawn[c].v[i], t);
            px[c] = premultiply_u8(encode(v), a);
        }
    }
    Ok(ImageBuf::new(
        image.width(),
        image.height(),
        PixelBuf::Rgba8(out),
    )?)
}

/// Oklab of `rgb`, the see-through pixels taking the colour of their
/// neighbours, so that edges are not found where only the opacity changes.
fn filled(rgb: &[Vec<f32>; 3], alpha: &Plane) -> Lab {
    let (w, h) = (alpha.w, alpha.h);
    let ok: Vec<Oklab> = rgb[0]
        .iter()
        .zip(&rgb[1])
        .zip(&rgb[2])
        .map(|((r, g), b)| Oklab::from_linear_srgb([*r, *g, *b]))
        .collect();
    let plane = |f: fn(&Oklab) -> f32| Plane {
        w,
        h,
        v: ok.iter().map(f).collect(),
    };
    let mut lab = Lab {
        l: plane(|c| c.l),
        a: plane(|c| c.a),
        b: plane(|c| c.b),
    };
    if alpha.v.iter().all(|a| *a >= 1.0) {
        return lab;
    }
    let fill = |p: &mut Plane| {
        let near = gauss_by(p, alpha, 3.0);
        for ((v, n), a) in p.v.iter_mut().zip(&near.v).zip(&alpha.v) {
            *v = mix(*n, *v, *a);
        }
    };
    fill(&mut lab.l);
    fill(&mut lab.a);
    fill(&mut lab.b);
    lab
}

/// Linear light to an 8-bit sRGB value, through a table.
pub(super) fn encoder(transfer: &Transfer) -> impl Fn(f32) -> u8 {
    const STEPS: usize = 4096;
    let table: Vec<u8> = (0..=STEPS)
        .map(|i| transfer.encode([i as f64 / STEPS as f64; 3])[0])
        .collect();
    move |v: f32| table[(v.clamp(0.0, 1.0) * STEPS as f32).round() as usize]
}
