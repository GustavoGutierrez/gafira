//! A whole mockup composed from the bytes of its assets (spec 151,
//! S151-07): the photo with every surface's design printed on it.

use gafira_doc::MockupNode;
use gafira_doc::timeline::AssetRef;

use crate::compose::{Art, SurfaceMaps, compose};
use crate::maps::surface_maps;

/// A composed mockup: straight 8-bit sRGB RGBA, `width` × `height`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composed {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// `node` composed, `bytes` giving the file of each asset; `None` when the
/// photo or a map cannot be read. A design that cannot be read leaves its
/// surface empty.
#[must_use]
pub fn render<B: AsRef<[u8]>>(
    node: &MockupNode,
    bytes: impl Fn(AssetRef) -> Option<B>,
) -> Option<Composed> {
    let photo = image::load_from_memory(bytes(node.photo.asset)?.as_ref())
        .ok()?
        .to_rgba8();
    let size = (photo.width(), photo.height());
    let photo = photo.into_raw();
    let mut layers: Vec<(usize, SurfaceMaps, Art)> = Vec::new();
    for (index, surface) in node.surfaces.iter().enumerate() {
        if surface.settings.opacity <= 0.0 || (surface.art.is_none() && surface.fill.is_none()) {
            continue;
        }
        // The design as «Editar imagen» left it; a colour alone without one.
        let design = match surface.art {
            Some(art) => match bytes(art.asset)
                .and_then(|b| image::load_from_memory(b.as_ref()).ok())
                .map(|d| d.to_rgba8())
            {
                Some(design) => Some(looked(surface, design, &bytes)),
                None if surface.fill.is_some() => None,
                None => continue,
            },
            None => None,
        };
        let art_asset = surface.art.map(|a| a.asset);
        let files: Vec<(AssetRef, B)> = surface
            .assets()
            .filter(|a| Some(*a) != art_asset)
            .filter_map(|a| bytes(a).map(|b| (a, b)))
            .collect();
        let maps = surface_maps(surface, size, |a| {
            files.iter().find(|(k, _)| *k == a).map(|(_, b)| b.as_ref())
        })
        .ok()?;
        let art = design.map_or_else(Art::empty, |d| {
            Art::from_rgba8(d.width(), d.height(), d.as_raw())
        });
        layers.push((index, maps, art));
    }
    let surfaces: Vec<_> = layers
        .iter()
        .map(|(i, maps, art)| (&node.surfaces[*i], maps, art))
        .collect();
    let rgba = if surfaces.is_empty() {
        photo
    } else {
        compose(&photo, size, &surfaces)
    };
    Some(Composed {
        width: size.0,
        height: size.1,
        rgba,
    })
}

/// `design` (straight 8-bit) with the look of `surface`'s design; as it
/// was when it has none or the look cannot be drawn.
fn looked<B: AsRef<[u8]>>(
    surface: &gafira_doc::MockupSurface,
    design: image::RgbaImage,
    bytes: &impl Fn(AssetRef) -> Option<B>,
) -> image::RgbaImage {
    use gafira_raster::look::{apply_look, mask_of};
    use gafira_raster::{ImageBuf, PixelBuf, premultiply_u8, straight_srgb8};
    let Some(look) = surface.art_look.as_deref().filter(|l| !l.is_plain()) else {
        return design;
    };
    let (w, h) = design.dimensions();
    let mut premultiplied = design.as_raw().clone();
    for px in premultiplied.chunks_exact_mut(4) {
        let a = px[3];
        for c in &mut px[..3] {
            *c = premultiply_u8(*c, a);
        }
    }
    let Ok(image) = ImageBuf::new(w, h, PixelBuf::Rgba8(premultiplied)) else {
        return design;
    };
    let masks: Vec<(AssetRef, gafira_raster::AlphaMask)> = look
        .zones
        .iter()
        .filter_map(|zone| {
            let picture = image::load_from_memory(bytes(zone.mask)?.as_ref())
                .ok()?
                .to_rgba8();
            let (mw, mh) = picture.dimensions();
            let buf = ImageBuf::new(mw, mh, PixelBuf::Rgba8(picture.into_raw())).ok()?;
            Some((zone.mask, mask_of(&buf)?))
        })
        .collect();
    let mask = |asset: AssetRef| {
        masks
            .iter()
            .find(|(a, _)| *a == asset)
            .map(|(_, m)| m.clone())
    };
    apply_look(look, &image, &mask, 1.0)
        .ok()
        .filter(|out| (out.width(), out.height()) == (w, h))
        .and_then(|out| straight_srgb8(&out))
        .and_then(|rgba| image::RgbaImage::from_raw(w, h, rgba))
        .unwrap_or(design)
}
