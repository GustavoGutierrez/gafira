//! «Contorno de personas» in the graph (spec 125): the people of a photo,
//! read from the mask the document keeps, are outlined with the lines of
//! «Contorno» (spec 123), flat or with a stroke texture, and the strokes are
//! cut to the box of the photo, so a person cut by its edge gets no line
//! along it. Everything is laid through the transform and the crop of the
//! photo: it moves, turns, flips and crops with it.

use std::sync::Arc;

use gafira_color::Color;
use gafira_doc::{BlendMode, ImageCrop, PeopleOutline, PeopleStroke};
use gafira_geom::Affine;
use gafira_ports::export::ImagePixels;
use gafira_ports::render::RenderOp;
use gafira_raster::outline::{Pt, distance, pieces, reach};
use gafira_raster::{ImageBuf, PixelBuf};
use kurbo::{Point, Rect, Shape};

use crate::outline::{painted, path_of};

/// The longest side of the grid of one silhouette, in grid px.
const MOST: f64 = 2048.0;

/// What the people outline is drawn on: the photo's box, crop and
/// transform.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Photo {
    /// The box of the photo, document units.
    pub size: (f64, f64),
    /// The part of the image it shows, shares of its sides.
    pub crop: [f64; 4],
    /// From the box to the device page.
    pub transform: Affine,
    /// Device px per document unit.
    pub scale: f64,
}

impl Photo {
    #[must_use]
    pub fn crop_of(crop: Option<&ImageCrop>) -> [f64; 4] {
        crop.map_or([0.0, 0.0, 1.0, 1.0], |c| [c.x, c.y, c.w, c.h])
    }
}

/// The person each pixel of a mask belongs to.
struct Labels<'a> {
    width: usize,
    height: usize,
    image: &'a ImageBuf,
}

impl Labels<'_> {
    fn at(&self, x: usize, y: usize) -> u8 {
        let i = y * self.width + x;
        match self.image.data() {
            // A grey PNG comes as opaque grey: the red channel is the value.
            PixelBuf::Rgba8(b) => b[i * 4],
            PixelBuf::Alpha8(a) => a[i],
            // Labels are whole numbers: the cast keeps them.
            PixelBuf::RgbaF32(f) => (f[i * 4] * 255.0).round().clamp(0.0, 255.0) as u8,
        }
    }

    /// How much of `group` is at the mask point `(x, y)` (px units, their
    /// centres at halves): the bilinear share of its four neighbours.
    fn share(&self, x: f64, y: f64, group: &[bool; 256]) -> f32 {
        let (fx, fy) = (x - 0.5, y - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = ((fx - x0) as f32, (fy - y0) as f32);
        let in_group = |x: f64, y: f64| -> f32 {
            if x < 0.0 || y < 0.0 || x >= self.width as f64 || y >= self.height as f64 {
                return 0.0;
            }
            if group[usize::from(self.at(x as usize, y as usize))] {
                1.0
            } else {
                0.0
            }
        };
        let top = in_group(x0, y0) * (1.0 - tx) + in_group(x0 + 1.0, y0) * tx;
        let bottom = in_group(x0, y0 + 1.0) * (1.0 - tx) + in_group(x0 + 1.0, y0 + 1.0) * tx;
        top * (1.0 - ty) + bottom * ty
    }
}

/// The steps that draw `people` on `photo`, after the photo itself.
#[must_use]
pub(crate) fn people_ops(
    people: &PeopleOutline,
    photo: Photo,
    images: &ImagePixels,
) -> Vec<RenderOp> {
    let Some(mask) = images.get(&people.mask) else {
        return Vec::new();
    };
    let labels = Labels {
        width: mask.width() as usize,
        height: mask.height() as usize,
        image: mask,
    };
    if labels.width == 0 || labels.height == 0 || people.chosen.is_empty() {
        return Vec::new();
    }
    let (bw, bh) = photo.size;
    let [cx, cy, cw, ch] = photo.crop;
    if !(bw > 0.0 && bh > 0.0 && cw > 0.0 && ch > 0.0) {
        return Vec::new();
    }
    let (mw, mh) = (labels.width as f64, labels.height as f64);
    // From the mask's px to the box, then to the page.
    let mask_to_box = Affine::scale_non_uniform(bw / (cw * mw), bh / (ch * mh))
        * Affine::translate((-cx * mw, -cy * mh));
    let to_page = photo.transform * mask_to_box;
    let from_page = to_page.inverse();
    let groups: Vec<Vec<u8>> = if people.together {
        vec![people.chosen.clone()]
    } else {
        people.chosen.iter().map(|&n| vec![n]).collect()
    };
    // Torn paper and yarn reach past their band.
    let margin = people
        .strokes
        .iter()
        .map(|s| {
            reach(&s.line)
                + if s.look.is_flat() {
                    0.0
                } else {
                    1.5 * s.line.width
                }
        })
        .fold(0.0_f64, f64::max)
        * photo.scale
        + 2.0;
    let mut strokes: Vec<RenderOp> = Vec::new();
    for group in groups {
        let mut member = [false; 256];
        for n in &group {
            member[usize::from(*n)] = true;
        }
        let Some(bounds) = bounds_of(&labels, &member) else {
            continue;
        };
        let page_bounds = (to_page * bounds.to_path(0.1)).bounding_box();
        // A whole-px origin, so where the photo is changes no bit of its
        // outline (as in spec 123).
        let origin = (page_bounds.x0.floor(), page_bounds.y0.floor());
        let local = page_bounds.with_origin((page_bounds.x0 - origin.0, page_bounds.y0 - origin.1));
        let area = local.inflate(margin, margin);
        let k = (MOST / area.width().max(area.height())).min(1.0);
        let (w, h) = (
            (area.width() * k).ceil().max(1.0) as usize,
            (area.height() * k).ceil().max(1.0) as usize,
        );
        let grid_to_page =
            |(x, y): Pt| Point::new(origin.0 + area.x0 + x / k, origin.1 + area.y0 + y / k);
        let mut cover = vec![0.0f32; w * h];
        for gy in 0..h {
            for gx in 0..w {
                let p = from_page * grid_to_page((gx as f64 + 0.5, gy as f64 + 0.5));
                cover[gy * w + gx] = labels.share(p.x, p.y, &member);
            }
        }
        let d = distance(&cover, w, h);
        for stroke in &people.strokes {
            if !stroke.look.is_flat() {
                let canvas = (&d[..], (w, h), k);
                let yarn = gafira_doc::StrokeLook::Yarn
                    .image()
                    .and_then(|a| images.get(&a));
                let seeds = (people.mask, yarn.map(|y| &**y));
                strokes.extend(made(canvas, stroke, photo, &grid_to_page, seeds));
                continue;
            }
            let found = pieces(&d, (w, h), &stroke.line, photo.scale * k);
            let texture = stroke.material.and_then(|m| images.get(&m.image()));
            match texture {
                Some(texture) => {
                    strokes.extend(textured(&found, stroke, texture, photo, grid_to_page, k));
                }
                // Without its pixels a texture is drawn flat.
                None => strokes.extend(painted(found, &stroke.line, grid_to_page)),
            }
        }
    }
    if strokes.is_empty() {
        return strokes;
    }
    // Cut to the box of the photo.
    let frame = Rect::new(0.0, 0.0, bw, bh).to_path(0.1);
    let mut out = Vec::with_capacity(strokes.len() + 3);
    out.push(RenderOp::PushLayer);
    out.extend(strokes);
    out.push(RenderOp::ClipPath {
        path: Arc::new(frame),
        transform: photo.transform,
    });
    out.push(RenderOp::PopLayer {
        blend: BlendMode::Normal,
        opacity: 1.0,
    });
    out
}

/// The straight sRGB colour of `color`.
fn srgb(color: Color) -> gafira_color::Rgba {
    match color {
        Color::Srgb(c) => c,
        other => other.to_linear_srgb().to_srgb(),
    }
}

/// A stroke Gafira draws itself (torn paper, yarn) on the grid of `d`,
/// `k` grid px per device px, as an image laid on the page.
fn made(
    (d, size, k): (&[f32], (usize, usize), f64),
    stroke: &PeopleStroke,
    photo: Photo,
    grid_to_page: &impl Fn(Pt) -> Point,
    (mask, yarn_photo): (gafira_doc::AssetRef, Option<&ImageBuf>),
) -> Option<RenderOp> {
    use gafira_raster::people::{Band, Canvas, Strip, torn_paper, yarn, yarn_strip};
    let px = photo.scale * k;
    let line = &stroke.line;
    let c = srgb(line.color);
    let to_box = photo.transform.inverse();
    let doc_at = |x: f64, y: f64| {
        let p = to_box * grid_to_page((x, y));
        (p.x, p.y)
    };
    // The seed of the mask: another photo, other tears.
    let seed = mask
        .as_hash()
        .0
        .iter()
        .take(8)
        .fold(0u64, |s, b| (s << 8) | u64::from(*b));
    let canvas = Canvas {
        d,
        size,
        doc_at: &doc_at,
        color: [c.r, c.g, c.b, c.a * line.opacity as f32],
        seed,
    };
    let band = Band {
        inner: (line.distance * px) as f32,
        width: (line.width * px) as f32,
    };
    let patch = match stroke.look {
        gafira_doc::StrokeLook::TornPaper => torn_paper(&canvas, band, px as f32),
        gafira_doc::StrokeLook::Yarn => match yarn_photo.map(|i| (i.width(), i.height(), i.data()))
        {
            // The photo of a yarn that comes with the app.
            Some((sw, sh, PixelBuf::Rgba8(bytes))) => {
                let strip = Strip {
                    size: (sw as usize, sh as usize),
                    rgba: bytes,
                    // The yarn is this share of the photo's height; the rest
                    // is its fuzz.
                    core: 0.71,
                };
                yarn_strip(&canvas, band, &strip)
            }
            _ => yarn(&canvas, band, px as f32),
        },
        gafira_doc::StrokeLook::Flat => None,
    }?;
    // Patches are smaller than the grid: the casts are exact.
    let image = ImageBuf::new(patch.w as u32, patch.h as u32, PixelBuf::Rgba8(patch.rgba)).ok()?;
    let at = grid_to_page((patch.x as f64, patch.y as f64));
    Some(RenderOp::DrawImage {
        image: Arc::new(image),
        transform: Affine::translate((at.x, at.y)) * Affine::scale(1.0 / k),
    })
}

/// The box, in mask px, of the pixels of `group`; none when it has none.
fn bounds_of(labels: &Labels<'_>, group: &[bool; 256]) -> Option<Rect> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for y in 0..labels.height {
        for x in 0..labels.width {
            if group[usize::from(labels.at(x, y))] {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    (x0 < x1).then(|| Rect::new(x0 as f64, y0 as f64, x1 as f64, y1 as f64))
}

/// `color` as premultiplied sRGB bytes at coverage `a`.
fn tinted(color: [f32; 3], a: f32) -> [u8; 4] {
    let byte = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    [
        byte(color[0] * a),
        byte(color[1] * a),
        byte(color[2] * a),
        byte(a),
    ]
}

/// The steps of one textured stroke: its texture, tinted, over the box of
/// its pieces and cut to them. The texture is laid in the photo's own
/// units, so its grain moves with the photo and is the same in every
/// export.
fn textured(
    found: &[gafira_raster::outline::Piece],
    stroke: &PeopleStroke,
    texture: &ImageBuf,
    photo: Photo,
    grid_to_page: impl Fn(Pt) -> Point,
    k: f64,
) -> Vec<RenderOp> {
    let polygons: Vec<Vec<Pt>> = found.iter().flat_map(|p| p.polygons.clone()).collect();
    if polygons.is_empty() {
        return Vec::new();
    }
    let alpha = found.iter().map(|p| p.alpha).fold(0.0f32, f32::max);
    let path = path_of(&polygons, &grid_to_page);
    let b = path.bounding_box();
    // The image at the grid's resolution: k grid px per device px.
    let (iw, ih) = (
        (b.width() * k).ceil().max(1.0) as u32,
        (b.height() * k).ceil().max(1.0) as u32,
    );
    let (tw, th) = (texture.width() as usize, texture.height() as usize);
    if tw == 0 || th == 0 {
        return Vec::new();
    }
    let lum = |x: usize, y: usize| -> f32 {
        let i = y * tw + x;
        match texture.data() {
            PixelBuf::Rgba8(px) => f32::from(px[i * 4]) / 255.0,
            PixelBuf::RgbaF32(px) => px[i * 4],
            PixelBuf::Alpha8(px) => f32::from(px[i]) / 255.0,
        }
    };
    let srgb = match stroke.line.color {
        Color::Srgb(c) => c,
        other => other.to_linear_srgb().to_srgb(),
    };
    let rgb = [srgb.r, srgb.g, srgb.b];
    let strength = (srgb.a * alpha * stroke.line.opacity as f32).clamp(0.0, 1.0);
    // From the page to the photo's box, in document units.
    let to_box = photo.transform.inverse();
    let per_texel = stroke.grain / tw as f64;
    let mut px = vec![0u8; (iw * ih * 4) as usize];
    for y in 0..ih {
        for x in 0..iw {
            let page = Point::new(
                b.x0 + (f64::from(x) + 0.5) / k,
                b.y0 + (f64::from(y) + 0.5) / k,
            );
            let p = to_box * page;
            let tx = (p.x / per_texel).rem_euclid(tw as f64) as usize % tw;
            let ty = (p.y / per_texel).rem_euclid(th as f64) as usize % th;
            let a = lum(tx, ty) * strength;
            let at = ((y * iw + x) * 4) as usize;
            px[at..at + 4].copy_from_slice(&tinted(rgb, a));
        }
    }
    let Ok(image) = ImageBuf::new(iw, ih, PixelBuf::Rgba8(px)) else {
        return Vec::new();
    };
    vec![
        RenderOp::PushLayer,
        RenderOp::DrawImage {
            image: Arc::new(image),
            transform: Affine::translate((b.x0, b.y0)) * Affine::scale(1.0 / k),
        },
        RenderOp::ClipPath {
            path: Arc::new(path),
            transform: Affine::IDENTITY,
        },
        RenderOp::PopLayer {
            blend: BlendMode::Normal,
            opacity: 1.0,
        },
    ]
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use gafira_doc::{AssetRef, ContentHash, PeopleStyle};

    use super::*;

    fn mask_of(w: u32, h: u32, label: impl Fn(u32, u32) -> u8) -> Arc<ImageBuf> {
        let px: Vec<u8> = (0..w * h).map(|i| label(i % w, i / w)).collect();
        Arc::new(ImageBuf::new(w, h, PixelBuf::Alpha8(px)).expect("mask"))
    }

    fn photo(transform: Affine) -> Photo {
        Photo {
            size: (100.0, 100.0),
            crop: [0.0, 0.0, 1.0, 1.0],
            transform,
            scale: 1.0,
        }
    }

    /// Two discs of radius 12: person 1 at (30, 50), person 2 at (70, 50),
    /// on a 100 px mask.
    fn two() -> (PeopleOutline, ImagePixels) {
        let asset = AssetRef::new(ContentHash([9; 32]));
        let mask = mask_of(100, 100, |x, y| {
            let d = |cx: f64| (f64::from(x) + 0.5 - cx).hypot(f64::from(y) + 0.5 - 50.0);
            if d(30.0) <= 12.0 {
                1
            } else if d(70.0) <= 12.0 {
                2
            } else {
                0
            }
        });
        let mut people = PeopleOutline::new(asset, 2);
        people.strokes = PeopleStyle::Solid.strokes();
        people.strokes[0].line.distance = 4.0;
        people.strokes[0].line.width = 3.0;
        (people, BTreeMap::from([(asset, mask)]))
    }

    fn paths(ops: &[RenderOp]) -> Vec<Rect> {
        ops.iter()
            .filter_map(|op| match op {
                RenderOp::FillPath {
                    path, transform, ..
                } => Some((*transform * (**path).clone()).bounding_box()),
                _ => None,
            })
            .collect()
    }

    // S125-07: «Individual» draws a ring around each person; the ring is
    // at «Separación» from the edge and as wide as «Grosor».
    #[test]
    fn s125_07_one_ring_each() {
        let (people, images) = two();
        let ops = people_ops(&people, photo(Affine::IDENTITY), &images);
        let rings = paths(&ops);
        assert_eq!(rings.len(), 2, "{rings:?}");
        // Radius 12 + 4 + 3 = 19 around x = 30.
        let first = rings.iter().find(|r| r.center().x < 50.0).expect("left");
        assert!(
            (first.x0 - 11.0).abs() < 1.5 && (first.x1 - 49.0).abs() < 1.5,
            "{first:?}"
        );
        // Cut to the box of the photo.
        assert!(matches!(ops.first(), Some(RenderOp::PushLayer)));
        assert!(matches!(ops[ops.len() - 2], RenderOp::ClipPath { .. }));
    }

    // S125-08: «Grupo» joins the people that touch: two discs whose rings
    // meet give one outline around both.
    #[test]
    fn s125_08_together() {
        let (mut people, images) = two();
        people.together = true;
        people.strokes[0].line.distance = 10.0;
        let rings = paths(&people_ops(&people, photo(Affine::IDENTITY), &images));
        assert_eq!(rings.len(), 1, "{rings:?}");
        assert!(rings[0].x0 < 20.0 && rings[0].x1 > 80.0, "{rings:?}");
    }

    // S125-09: only the people chosen; none chosen draws nothing.
    #[test]
    fn s125_09_the_people_chosen() {
        let (mut people, images) = two();
        people.chosen = vec![2];
        let rings = paths(&people_ops(&people, photo(Affine::IDENTITY), &images));
        assert_eq!(rings.len(), 1);
        assert!(rings[0].center().x > 50.0);
        people.chosen.clear();
        assert!(people_ops(&people, photo(Affine::IDENTITY), &images).is_empty());
    }

    // S125-10: the outline moves, scales and crops with the photo.
    #[test]
    fn s125_10_it_follows_the_photo() {
        let (people, images) = two();
        let moved = Affine::translate((500.0, 200.0)) * Affine::scale(2.0);
        let rings = paths(&people_ops(&people, photo(moved), &images));
        let first = rings.iter().find(|r| r.center().x < 600.0).expect("left");
        // (30, 50) → (560, 300); the person is twice as large, the line is
        // not: «Grosor» and «Separación» are document units. 24 + 4 + 3.
        assert!((first.center().x - 560.0).abs() < 2.0, "{first:?}");
        assert!((first.width() - 62.0).abs() < 3.0, "{first:?}");
        // The right half of the image shown: person 2 fills the box.
        let mut cropped = photo(Affine::IDENTITY);
        cropped.crop = [0.5, 0.0, 0.5, 1.0];
        let rings = paths(&people_ops(&people, cropped, &images));
        let right = rings
            .iter()
            .find(|r| r.center().x > 30.0)
            .expect("person 2");
        // (70, 50) in the image → (40, 50) in a box twice as wide.
        assert!((right.center().x - 40.0).abs() < 2.0, "{right:?}");
    }

    // S125-22: torn paper and yarn are drawn as images, inside the cut to
    // the photo, around each person.
    #[test]
    fn s125_22_paper_and_yarn() {
        for style in [PeopleStyle::TornPaper, PeopleStyle::Yarn] {
            let (mut people, images) = two();
            people.strokes = style.strokes();
            people.strokes[0].line.width = 6.0;
            let ops = people_ops(&people, photo(Affine::IDENTITY), &images);
            let drawn = ops
                .iter()
                .filter(|op| matches!(op, RenderOp::DrawImage { .. }))
                .count();
            assert_eq!(drawn, 2, "{style:?}");
            assert!(matches!(ops[ops.len() - 2], RenderOp::ClipPath { .. }));
        }
    }

    // S125-11: a textured stroke is its texture cut to the stroke, with the
    // texture's grey as its coverage; without the texture's pixels it is
    // drawn flat.
    #[test]
    fn s125_11_a_textured_stroke() {
        let (mut people, mut images) = two();
        people.chosen = vec![1];
        people.strokes = PeopleStyle::Chalk.strokes();
        let flat = people_ops(&people, photo(Affine::IDENTITY), &images);
        assert_eq!(paths(&flat).len(), 1);
        // A texture half white, half black.
        let texture = mask_of(4, 4, |x, _| if x < 2 { 255 } else { 0 });
        images.insert(gafira_doc::StrokeMaterial::Chalk.image(), texture);
        let ops = people_ops(&people, photo(Affine::IDENTITY), &images);
        let image = ops
            .iter()
            .find_map(|op| match op {
                RenderOp::DrawImage { image, .. } => Some(Arc::clone(image)),
                _ => None,
            })
            .expect("the texture");
        let PixelBuf::Rgba8(px) = image.data() else {
            panic!("rgba");
        };
        let alphas: std::collections::BTreeSet<u8> = px.chunks(4).map(|p| p[3]).collect();
        assert!(alphas.contains(&0) && alphas.contains(&255), "{alphas:?}");
        assert!(
            ops.iter()
                .filter(|op| matches!(op, RenderOp::ClipPath { .. }))
                .count()
                == 2
        );
    }
}
