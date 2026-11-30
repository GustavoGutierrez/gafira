//! The materials of Gafira (spec 119, D-134): seamless WebP images that
//! come with the app, and the heights of their relief. The composition root
//! puts them in the content store when the app starts, so the canvas and the
//! exports read them like any image; the `.gaf` keeps only their names.

use gafira_doc::{MaterialTexture, StrokeMaterial};
use gafira_ports::store::{ContentStore, StoreError};

/// A material, the bytes of its colour image and of its height image.
pub type MaterialImages = (MaterialTexture, &'static [u8], Option<&'static [u8]>);

/// Each material, the bytes of its colour image and of its height image.
pub const MATERIALS: [MaterialImages; 11] = [
    (
        MaterialTexture::WatercolorPaper,
        include_bytes!("../../../assets/textures/watercolor_paper.webp"),
        Some(include_bytes!(
            "../../../assets/textures/watercolor_paper-height.webp"
        )),
    ),
    (
        MaterialTexture::RusticLinen,
        include_bytes!("../../../assets/textures/rustic_linen.webp"),
        Some(include_bytes!(
            "../../../assets/textures/rustic_linen-height.webp"
        )),
    ),
    (
        MaterialTexture::AgedOak,
        include_bytes!("../../../assets/textures/aged_oak.webp"),
        Some(include_bytes!(
            "../../../assets/textures/aged_oak-height.webp"
        )),
    ),
    (
        MaterialTexture::BrushedAluminium,
        include_bytes!("../../../assets/textures/brushed_aluminium.webp"),
        None,
    ),
    (
        MaterialTexture::CrackedConcrete,
        include_bytes!("../../../assets/textures/cracked_concrete.webp"),
        Some(include_bytes!(
            "../../../assets/textures/cracked_concrete-height.webp"
        )),
    ),
    (
        MaterialTexture::Gold,
        include_bytes!("../../../assets/textures/gold.webp"),
        Some(include_bytes!("../../../assets/textures/gold-height.webp")),
    ),
    (
        MaterialTexture::Silver,
        include_bytes!("../../../assets/textures/silver.webp"),
        Some(include_bytes!(
            "../../../assets/textures/silver-height.webp"
        )),
    ),
    (
        MaterialTexture::Bronze,
        include_bytes!("../../../assets/textures/bronze.webp"),
        Some(include_bytes!(
            "../../../assets/textures/bronze-height.webp"
        )),
    ),
    (
        MaterialTexture::Copper,
        include_bytes!("../../../assets/textures/copper.webp"),
        Some(include_bytes!(
            "../../../assets/textures/copper-height.webp"
        )),
    ),
    (
        MaterialTexture::Brass,
        include_bytes!("../../../assets/textures/brass.webp"),
        Some(include_bytes!("../../../assets/textures/brass-height.webp")),
    ),
    (
        MaterialTexture::StainlessSteel,
        include_bytes!("../../../assets/textures/stainless_steel.webp"),
        Some(include_bytes!(
            "../../../assets/textures/stainless_steel-height.webp"
        )),
    ),
];

/// The stroke textures of «Contorno de personas» (spec 125): grey, seamless
/// WebP images where white is pigment.
pub const STROKES: [(StrokeMaterial, &[u8]); 8] = [
    (
        StrokeMaterial::Chalk,
        include_bytes!("../../../assets/textures/stroke_chalk.webp"),
    ),
    (
        StrokeMaterial::Crayon,
        include_bytes!("../../../assets/textures/stroke_crayon.webp"),
    ),
    (
        StrokeMaterial::Wool,
        include_bytes!("../../../assets/textures/stroke_wool.webp"),
    ),
    (
        StrokeMaterial::Cotton,
        include_bytes!("../../../assets/textures/stroke_cotton.webp"),
    ),
    (
        StrokeMaterial::DryBrush,
        include_bytes!("../../../assets/textures/stroke_dry_brush.webp"),
    ),
    (
        StrokeMaterial::SpeckledInk,
        include_bytes!("../../../assets/textures/stroke_speckled_ink.webp"),
    ),
    (
        StrokeMaterial::FineChalk,
        include_bytes!("../../../assets/textures/stroke_fine_chalk.webp"),
    ),
    (
        StrokeMaterial::BrokenChalk,
        include_bytes!("../../../assets/textures/stroke_broken_chalk.webp"),
    ),
];

/// The photo of a yarn the yarn strokes are drawn with (spec 125): a grey,
/// seamless strip, white where the fibres are lit.
pub const YARN: &[u8] = include_bytes!("../../../assets/textures/stroke_yarn.webp");

/// Puts the images of the materials in `store`. The store is content
/// addressed, so a second call writes nothing new.
///
/// # Errors
/// The first error of the store.
pub fn seed_materials(store: &dyn ContentStore) -> Result<(), StoreError> {
    for (_, color, height) in MATERIALS {
        store.put(&mut &color[..])?;
        if let Some(height) = height {
            store.put(&mut &height[..])?;
        }
    }
    for (_, bytes) in STROKES {
        store.put(&mut &bytes[..])?;
    }
    store.put(&mut &YARN[..])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        blake3::hash(bytes).to_hex().to_string()
    }

    // D-134: the hashes the document names are those of the files, and
    // every material is here once.
    #[test]
    fn s119_materials_match_their_hashes() {
        let mut wrong = Vec::new();
        for (material, color, height) in MATERIALS {
            if material.color().hex() != hex(color) {
                wrong.push(format!("{} color {}", material.stem(), hex(color)));
            }
            match (material.height(), height) {
                (Some(asset), Some(bytes)) if asset.hex() == hex(bytes) => {}
                (None, None) => {}
                (_, bytes) => {
                    wrong.push(format!("{} height {:?}", material.stem(), bytes.map(hex)))
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        let named: Vec<MaterialTexture> = MATERIALS.iter().map(|m| m.0).collect();
        assert_eq!(named, MaterialTexture::ALL.to_vec());
    }

    // S125-06: the stroke textures are the files the document names.
    #[test]
    fn s125_06_stroke_textures_match_their_hashes() {
        let wrong: Vec<String> = STROKES
            .iter()
            .filter(|(m, bytes)| m.image().hex() != hex(bytes))
            .map(|(m, bytes)| format!("{:?} {}", m, hex(bytes)))
            .collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        let named: Vec<StrokeMaterial> = STROKES.iter().map(|s| s.0).collect();
        assert_eq!(named, StrokeMaterial::ALL.to_vec());
        let yarn = gafira_doc::StrokeLook::Yarn.image().expect("an image");
        assert_eq!(yarn.hex(), hex(YARN), "the yarn");
    }
}
