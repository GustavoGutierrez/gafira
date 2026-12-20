//! The maps of a surface read as numbers (spec 151, S151-02): no gamma, no
//! colour profile, no reduction of the 16-bit ones to 8 bits.

use gafira_doc::MockupSurface;
use image::DynamicImage;

use crate::compose::SurfaceMaps;

/// Why a map cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapError {
    /// The bytes are not a picture.
    Unreadable(String),
    /// The picture has another size than the photo.
    Size {
        map: &'static str,
        found: (u32, u32),
        expected: (u32, u32),
    },
    /// The map the surface names is not among the bytes given.
    Missing(&'static str),
}

impl std::fmt::Display for MapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreadable(why) => write!(f, "a map cannot be read: {why}"),
            Self::Size {
                map,
                found,
                expected,
            } => write!(
                f,
                "the map {map} is {} x {}, {} x {} was expected",
                found.0, found.1, expected.0, expected.1
            ),
            Self::Missing(map) => write!(f, "the map {map} is missing"),
        }
    }
}

impl std::error::Error for MapError {}

fn decode(bytes: &[u8], map: &'static str, size: (u32, u32)) -> Result<DynamicImage, MapError> {
    let picture =
        image::load_from_memory(bytes).map_err(|e| MapError::Unreadable(e.to_string()))?;
    let found = (picture.width(), picture.height());
    if found != size {
        return Err(MapError::Size {
            map,
            found,
            expected: size,
        });
    }
    Ok(picture)
}

/// An 8-bit grey map; a 16-bit one is taken by its top byte.
fn gray8(picture: DynamicImage) -> Vec<u8> {
    match picture {
        DynamicImage::ImageLuma8(p) => p.into_raw(),
        other => other.to_luma8().into_raw(),
    }
}

/// A 16-bit grey map; an 8-bit one spans the same range.
fn gray16(picture: DynamicImage) -> Vec<u16> {
    match picture {
        DynamicImage::ImageLuma16(p) => p.into_raw(),
        other => other.to_luma16().into_raw(),
    }
}

/// R and G of a 16-bit RGB map.
fn rg16(picture: DynamicImage) -> Vec<[u16; 2]> {
    let rgb = match picture {
        DynamicImage::ImageRgb16(p) => p.into_raw(),
        other => other.to_rgb16().into_raw(),
    };
    rgb.chunks_exact(3).map(|c| [c[0], c[1]]).collect()
}

/// The maps of `surface`, `bytes` giving the file of each asset it names,
/// every map `size` px.
///
/// # Errors
///
/// A [`MapError`] for a map that is missing, unreadable or of another size.
pub fn surface_maps<'a>(
    surface: &MockupSurface,
    size: (u32, u32),
    bytes: impl Fn(gafira_doc::timeline::AssetRef) -> Option<&'a [u8]>,
) -> Result<SurfaceMaps, MapError> {
    let read = |asset, map: &'static str| -> Result<DynamicImage, MapError> {
        decode(bytes(asset).ok_or(MapError::Missing(map))?, map, size)
    };
    let optional = |asset: Option<_>, map| asset.map(|a| read(a, map).map(gray16)).transpose();
    Ok(SurfaceMaps {
        mask: gray8(read(surface.mask, "mask")?),
        xy: surface
            .displacement
            .map(|d| read(d.asset, "displacement").map(rg16))
            .transpose()?,
        uv: match surface.projection {
            gafira_doc::MockupProjection::Sleeve { uv } => Some(read(uv, "uv").map(rg16)?),
            _ => None,
        },
        diffuse: optional(surface.lighting.diffuse, "shadows")?,
        texture: optional(surface.lighting.texture, "texture")?,
        specular: optional(surface.lighting.specular, "highlights")?,
    })
}
