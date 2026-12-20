//! The photo mockup of spec 151: a product photo, its calibrated print
//! surfaces and, on each, the user's design with how it sits. The surfaces
//! are copied from the mockup's descriptor when it is inserted, so a
//! document opens the same without the collection or the package; the
//! pixels on the page are composed from these (`gafira-mockup`).

use serde::{Deserialize, Serialize};

use crate::timeline::AssetRef;
use crate::{ContentHash, FrameContent, ImageEdit, ImageLook, ImageNode};

/// The most surfaces a mockup has (spec 151, S151-01).
pub const MAX_MOCKUP_SURFACES: usize = 8;

/// The render version of the photo profile v2 (spec 151).
pub const MOCKUP_RENDER_VERSION: u32 = 2;

/// The render version of the photo profile v3: the 360° sleeves read from a
/// UV map (spec 151, S151-11).
pub const MOCKUP_SLEEVE_RENDER_VERSION: u32 = 3;

/// What a mockup shows, for the filters of «Mockups».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MockupCategory {
    Apparel,
    Home,
    Containers,
    Packaging,
    Print,
    Computers,
    Outdoor,
}

impl MockupCategory {
    /// Every category, in the order of the filters.
    pub const ALL: [Self; 7] = [
        Self::Apparel,
        Self::Home,
        Self::Containers,
        Self::Packaging,
        Self::Print,
        Self::Computers,
        Self::Outdoor,
    ];

    /// The name of the category in a descriptor.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Apparel => "apparel",
            Self::Home => "home",
            Self::Containers => "containers",
            Self::Packaging => "packaging",
            Self::Print => "print",
            Self::Computers => "computers",
            Self::Outdoor => "outdoor",
        }
    }
}

/// How the surface is unrolled: flat, or the front of a vertical cylinder
/// seen over `half_angle_deg` on each side (profile v2, `rowLinear`); or a
/// sleeve all round the product, each photo px reading the U and V of the
/// design from the 16-bit map `uv` (profile v3, `sleeve360`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MockupProjection {
    Plane,
    Cylinder { half_angle_deg: f64 },
    Sleeve { uv: AssetRef },
}

/// Where the light of the print comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MockupLightMode {
    /// The photo's own shading.
    #[default]
    Base,
    /// The diffuse and texture maps (fabrics and bags).
    Maps,
    /// The 8-bit shadow, texture and highlight maps of a sleeve (profile
    /// v3): shadows / 255 × texture / 128, plus highlights / 255.
    Sleeve,
}

/// The light maps of a surface, 16-bit grey, the same size as the photo.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MockupLighting {
    pub mode: MockupLightMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diffuse: Option<AssetRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<AssetRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub specular: Option<AssetRef>,
    /// The gain of the highlights the descriptor calibrated, 0 to 2.
    pub specular_gain: f64,
}

/// The displacement map of a surface: RGB 16-bit, R moves U and G moves V
/// around 32768.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MockupDisplacement {
    pub asset: AssetRef,
    /// The largest move of each axis, in UV, 0 to 0.25.
    pub amplitude_uv: [f64; 2],
    /// The strength the descriptor calibrated, 0 to 2: the top of
    /// «Pliegues».
    pub strength: f64,
}

/// How the design fills the surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MockupFit {
    /// All of the design shows («Ajustar»).
    #[default]
    Contain,
    /// The design covers the surface («Rellenar»).
    Cover,
}

/// How a design sits on its surface and how it is lit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MockupSettings {
    pub fit: MockupFit,
    /// The centre of the design in the UV of the surface, -2 to 3.
    pub center: [f64; 2],
    /// 0.05 to 20.
    pub zoom: f64,
    /// -180 to 180.
    pub rotation_deg: f64,
    /// 0 to 1.
    pub opacity: f64,
    /// «Pliegues»: 0 to the calibrated strength.
    pub strength: f64,
    /// «Reflejos»: 0 to 2.
    pub specular_gain: f64,
    /// «Textura», in the maps mode: 0 to 1.
    pub texture_gain: f64,
    /// «Voltear»: the design mirrored left to right. Additive.
    #[serde(default, skip_serializing_if = "is_false")]
    pub flip_x: bool,
    /// «Voltear»: the design mirrored top to bottom. Additive.
    #[serde(default, skip_serializing_if = "is_false")]
    pub flip_y: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(value: &bool) -> bool {
    !*value
}

impl MockupSettings {
    /// Whether every value is finite and within its range; `strength` at
    /// most `calibrated`.
    #[must_use]
    pub fn is_valid(&self, calibrated: f64) -> bool {
        let within = |v: f64, lo: f64, hi: f64| v.is_finite() && (lo..=hi).contains(&v);
        self.center.iter().all(|c| within(*c, -2.0, 3.0))
            && within(self.zoom, 0.05, 20.0)
            && within(self.rotation_deg, -180.0, 180.0)
            && within(self.opacity, 0.0, 1.0)
            && within(self.strength, 0.0, calibrated.max(0.0))
            && within(self.specular_gain, 0.0, 2.0)
            && within(self.texture_gain, 0.0, 1.0)
    }
}

/// A surface of a mockup: its calibration and the design on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MockupSurface {
    pub id: String,
    pub name_es: String,
    pub name_en: String,
    /// The corners in photo px: top left, top right, bottom right, bottom
    /// left; the top and bottom edges are level.
    pub quad_px: [[f64; 2]; 4],
    /// The width of the unrolled print over its height.
    pub print_aspect: f64,
    pub projection: MockupProjection,
    /// The coverage of the print, 8-bit grey.
    pub mask: AssetRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub displacement: Option<MockupDisplacement>,
    pub lighting: MockupLighting,
    /// What «Restablecer» brings back.
    pub defaults: MockupSettings,
    /// The design on the surface; `None` leaves it empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub art: Option<FrameContent>,
    pub settings: MockupSettings,
    /// «Color»: an opaque sRGB colour printed under the design, over the
    /// whole surface. Additive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<[u8; 3]>,
    /// What the design can go back to («Editar imagen»). Additive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub art_edit: Option<ImageEdit>,
    /// How the design is made to look («Editar imagen»), never with a
    /// shadow. Additive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub art_look: Option<Box<ImageLook>>,
}

impl MockupSurface {
    /// The calibrated strength of the folds, 0 without a displacement map.
    #[must_use]
    pub fn calibrated_strength(&self) -> f64 {
        self.displacement.map_or(0.0, |d| d.strength)
    }

    /// Whether the calibration and the settings are within their ranges:
    /// a level top and bottom of positive widths, a positive aspect, an
    /// angle of 1 to 89 degrees, amplitudes of 0 to 0.25 and gains of 0
    /// to 2.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let finite = self.quad_px.iter().flatten().all(|v| v.is_finite());
        let [[l, t], [r, t2], [b, bot], [a, bot2]] = self.quad_px;
        let level = t == t2 && bot == bot2 && bot > t && r > l && b > a;
        let projection = match self.projection {
            MockupProjection::Plane | MockupProjection::Sleeve { .. } => true,
            MockupProjection::Cylinder { half_angle_deg } => {
                half_angle_deg.is_finite() && (1.0..=89.0).contains(&half_angle_deg)
            }
        };
        let displacement = self.displacement.is_none_or(|d| {
            d.amplitude_uv
                .iter()
                .all(|v| v.is_finite() && (0.0..=0.25).contains(v))
                && d.strength.is_finite()
                && (0.0..=2.0).contains(&d.strength)
        });
        let light = &self.lighting;
        let lighting = light.specular_gain.is_finite()
            && (0.0..=2.0).contains(&light.specular_gain)
            && (light.mode == MockupLightMode::Base || light.diffuse.is_some())
            && ((light.mode == MockupLightMode::Sleeve) == self.is_sleeve());
        let calibrated = self.calibrated_strength();
        let art = self
            .art
            .is_none_or(|art| art.natural.0 > 0 && art.natural.1 > 0);
        !self.id.is_empty()
            && finite
            && level
            && self.print_aspect.is_finite()
            && self.print_aspect > 0.0
            && projection
            && displacement
            && lighting
            && art
            && self.defaults.is_valid(calibrated)
            && self.settings.is_valid(calibrated)
    }

    /// Whether the surface is a sleeve all round the product (profile v3):
    /// the design wraps and turns instead of being placed.
    #[must_use]
    pub fn is_sleeve(&self) -> bool {
        matches!(self.projection, MockupProjection::Sleeve { .. })
    }

    /// The design as an image, with its edit and look: what «Editar imagen»
    /// edits; `None` for an empty surface.
    #[must_use]
    pub fn design(&self) -> Option<ImageNode> {
        let art = self.art?;
        let mut image = ImageNode::new(art.asset);
        image.edit = self.art_edit;
        if let Some(look) = self.art_look.as_deref() {
            image = image.looking(ImageLook {
                shadow: None,
                ..look.clone()
            });
        }
        Some(image)
    }

    /// The surface showing `image` as its design: its asset, edit and look,
    /// without a crop or a shadow; the size and settings stay. An empty
    /// surface stays empty.
    #[must_use]
    pub fn with_design(&self, image: &ImageNode) -> Self {
        let mut surface = self.clone();
        let Some(art) = &mut surface.art else {
            return surface;
        };
        art.asset = image.asset;
        surface.art_edit = image.edit;
        surface.art_look = image
            .look
            .as_deref()
            .map(|look| ImageLook {
                shadow: None,
                ..look.clone()
            })
            .filter(|look| !look.is_plain())
            .map(Box::new);
        surface
    }

    /// Every asset the surface names: the mask, the maps and the design.
    pub fn assets(&self) -> impl Iterator<Item = AssetRef> + '_ {
        let uv = match self.projection {
            MockupProjection::Sleeve { uv } => Some(uv),
            _ => None,
        };
        std::iter::once(self.mask)
            .chain(uv)
            .chain(self.displacement.map(|d| d.asset))
            .chain(self.lighting.diffuse)
            .chain(self.lighting.texture)
            .chain(self.lighting.specular)
            .chain(self.art.map(|art| art.asset))
            .chain(self.art_edit.into_iter().flat_map(|e| [e.original, e.base]))
            .chain(
                self.art_look
                    .iter()
                    .flat_map(|look| look.zones.iter().map(|zone| zone.mask)),
            )
    }
}

/// A photo mockup (spec 151, FD of S151-05).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MockupNode {
    /// The product photo and its size in px; every map has that size.
    pub photo: FrameContent,
    pub category: MockupCategory,
    pub render_version: u32,
    /// From the back to the front.
    pub surfaces: Vec<MockupSurface>,
}

impl MockupNode {
    /// Whether the photo has a size, there are 1 to 8 surfaces with
    /// distinct ids, each valid and inside the photo, and the render
    /// version is known.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let (w, h) = self.photo.natural;
        let inside = |s: &MockupSurface| {
            s.quad_px
                .iter()
                .all(|[x, y]| (0.0..=f64::from(w)).contains(x) && (0.0..=f64::from(h)).contains(y))
        };
        let mut ids: Vec<&str> = self.surfaces.iter().map(|s| s.id.as_str()).collect();
        ids.sort_unstable();
        let distinct = ids.windows(2).all(|pair| pair[0] != pair[1]);
        // Sleeves came with the render version 3.
        let version = match self.render_version {
            MOCKUP_RENDER_VERSION => !self.surfaces.iter().any(MockupSurface::is_sleeve),
            MOCKUP_SLEEVE_RENDER_VERSION => true,
            _ => false,
        };
        w > 0
            && h > 0
            && version
            && (1..=MAX_MOCKUP_SURFACES).contains(&self.surfaces.len())
            && distinct
            && self.surfaces.iter().all(|s| s.is_valid() && inside(s))
    }

    /// Every asset the mockup names: the photo, the maps and the designs.
    pub fn assets(&self) -> impl Iterator<Item = AssetRef> + '_ {
        std::iter::once(self.photo.asset)
            .chain(self.surfaces.iter().flat_map(MockupSurface::assets))
    }

    /// Whether no surface holds a design: the photo is drawn as it is.
    #[must_use]
    pub fn is_bare(&self) -> bool {
        self.surfaces
            .iter()
            .all(|s| (s.art.is_none() && s.fill.is_none()) || s.settings.opacity == 0.0)
    }

    /// The name of the composed picture: the photo itself when there is no
    /// design, otherwise a name made from everything that changes it.
    #[must_use]
    pub fn shown(&self) -> AssetRef {
        if self.is_bare() {
            return self.photo.asset;
        }
        // Four runs of FNV-1a from as many starts: a name for what is kept
        // in memory, not a proof of content.
        const PRIME: u64 = 0x0000_0100_0000_01b3;
        let written = serde_json::to_vec(self).unwrap_or_default();
        let mut out = [0; 32];
        for (lane, bytes) in out.chunks_exact_mut(8).enumerate() {
            // Four lanes: the cast is exact.
            let mut hash = 0x6d6f_636b_7570_0151 ^ (lane as u64 + 1).wrapping_mul(PRIME);
            for byte in &written {
                hash = (hash ^ u64::from(*byte)).wrapping_mul(PRIME).rotate_left(5);
            }
            bytes.copy_from_slice(&hash.to_le_bytes());
        }
        AssetRef::new(ContentHash(out))
    }
}
