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
        let Some(art) = surface.art.filter(|_| surface.settings.opacity > 0.0) else {
            continue;
        };
        let Some(design) = bytes(art.asset)
            .and_then(|b| image::load_from_memory(b.as_ref()).ok())
            .map(|d| d.to_rgba8())
        else {
            continue;
        };
        let files: Vec<(AssetRef, B)> = surface
            .assets()
            .filter(|a| *a != art.asset)
            .filter_map(|a| bytes(a).map(|b| (a, b)))
            .collect();
        let maps = surface_maps(surface, size, |a| {
            files.iter().find(|(k, _)| *k == a).map(|(_, b)| b.as_ref())
        })
        .ok()?;
        let art = Art::from_rgba8(design.width(), design.height(), design.as_raw());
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
