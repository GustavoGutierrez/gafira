//! The descriptor `gafira.mockup` of the photo profile v2 (spec 151,
//! S151-01): read, checked, and turned into a [`MockupNode`] once its files
//! are assets.

use gafira_doc::timeline::AssetRef;
use gafira_doc::{
    FrameContent, MOCKUP_RENDER_VERSION, MockupCategory, MockupDisplacement, MockupFit,
    MockupLightMode, MockupLighting, MockupNode, MockupProjection, MockupSettings, MockupSurface,
};
use serde::Deserialize;

/// The format name of a descriptor.
pub const DESCRIPTOR_FORMAT: &str = "gafira.mockup";

/// The descriptor version this reader knows (profile v2).
pub const DESCRIPTOR_VERSION: u32 = 2;

/// Why a descriptor is refused.
#[derive(Clone, Debug, PartialEq)]
pub enum DescriptorError {
    /// Not JSON, or a field of the wrong type.
    Malformed(String),
    /// Another format, or a version this reader does not know.
    Unsupported { format: String, version: u32 },
    /// A projection mapping other than `rowLinear`.
    Mapping(String),
    /// A light mode other than `base` or `maps`.
    LightMode(String),
    /// A category this reader does not know.
    Category(String),
    /// A file the descriptor names is not among the assets.
    Missing(String),
    /// A surface or the mockup outside its ranges.
    Invalid(String),
}

impl std::fmt::Display for DescriptorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Malformed(why) => write!(f, "the descriptor cannot be read: {why}"),
            Self::Unsupported { format, version } => {
                write!(
                    f,
                    "unsupported mockup descriptor {format} version {version}"
                )
            }
            Self::Mapping(m) => write!(f, "unsupported projection mapping {m}"),
            Self::LightMode(m) => write!(f, "unsupported light mode {m}"),
            Self::Category(c) => write!(f, "unknown mockup category {c}"),
            Self::Missing(path) => write!(f, "the file {path} is missing"),
            Self::Invalid(what) => write!(f, "{what} is out of range"),
        }
    }
}

impl std::error::Error for DescriptorError {}

#[derive(Clone, Debug, Deserialize)]
struct Head {
    format: String,
    version: u32,
}

/// A read descriptor, its files still named by their paths.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Descriptor {
    pub width: u32,
    pub height: u32,
    pub base: String,
    pub category: String,
    #[serde(default)]
    pub nominal_net_mass_g: Option<f64>,
    pub surfaces: Vec<SurfaceDescriptor>,
}

/// A surface of a descriptor.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceDescriptor {
    pub id: String,
    pub name: Names,
    pub quad_px: [[f64; 2]; 4],
    pub print_aspect: f64,
    pub projection: ProjectionDescriptor,
    pub mask: String,
    #[serde(default)]
    pub displacement: Option<DisplacementDescriptor>,
    pub lighting: LightingDescriptor,
    pub defaults: DefaultsDescriptor,
}

/// The names of a surface.
#[derive(Clone, Debug, Deserialize)]
pub struct Names {
    pub es: String,
    pub en: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectionDescriptor {
    pub kind: String,
    #[serde(default)]
    pub mapping: Option<String>,
    #[serde(default)]
    pub half_angle_deg: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplacementDescriptor {
    pub file: String,
    #[serde(rename = "amplitudeUV")]
    pub amplitude_uv: [f64; 2],
    #[serde(default = "one")]
    pub strength: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightingDescriptor {
    pub mode: String,
    #[serde(default)]
    pub diffuse: Option<String>,
    #[serde(default)]
    pub texture: Option<String>,
    #[serde(default)]
    pub specular: Option<String>,
    #[serde(default = "one")]
    pub specular_gain: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefaultsDescriptor {
    pub fit: String,
    pub center: [f64; 2],
    pub zoom: f64,
    pub rotation_deg: f64,
    pub opacity: f64,
}

fn one() -> f64 {
    1.0
}

/// Reads `json` as a descriptor: the format and version first, then the
/// rest, never a v2 descriptor as another version.
///
/// # Errors
///
/// A [`DescriptorError`] when it is not JSON, another format or version, or
/// a field has the wrong type.
pub fn parse(json: &[u8]) -> Result<Descriptor, DescriptorError> {
    let head: Head =
        serde_json::from_slice(json).map_err(|e| DescriptorError::Malformed(e.to_string()))?;
    if head.format != DESCRIPTOR_FORMAT || head.version != DESCRIPTOR_VERSION {
        return Err(DescriptorError::Unsupported {
            format: head.format,
            version: head.version,
        });
    }
    serde_json::from_slice(json).map_err(|e| DescriptorError::Malformed(e.to_string()))
}

impl Descriptor {
    /// Every file the descriptor names, the photo first, each once.
    #[must_use]
    pub fn files(&self) -> Vec<&str> {
        let mut out: Vec<&str> = vec![self.base.as_str()];
        for s in &self.surfaces {
            let named = std::iter::once(s.mask.as_str())
                .chain(s.displacement.as_ref().map(|d| d.file.as_str()))
                .chain(s.lighting.diffuse.as_deref())
                .chain(s.lighting.texture.as_deref())
                .chain(s.lighting.specular.as_deref());
            for path in named {
                if !out.contains(&path) {
                    out.push(path);
                }
            }
        }
        out
    }

    /// The category of the descriptor.
    ///
    /// # Errors
    ///
    /// [`DescriptorError::Category`] for a name this reader does not know.
    pub fn category(&self) -> Result<MockupCategory, DescriptorError> {
        MockupCategory::ALL
            .into_iter()
            .find(|c| c.key() == self.category)
            .ok_or_else(|| DescriptorError::Category(self.category.clone()))
    }

    /// The mockup with its files as the assets `asset` names, every surface
    /// empty at its defaults.
    ///
    /// # Errors
    ///
    /// A [`DescriptorError`] for a file `asset` does not know, a mapping or
    /// light mode this reader does not know, or values out of range.
    pub fn node(
        &self,
        asset: impl Fn(&str) -> Option<AssetRef>,
    ) -> Result<MockupNode, DescriptorError> {
        let find = |path: &str| asset(path).ok_or_else(|| DescriptorError::Missing(path.into()));
        let mut surfaces = Vec::with_capacity(self.surfaces.len());
        for s in &self.surfaces {
            let projection = match s.projection.mapping.as_deref() {
                Some("rowLinear") | None => match s.projection.kind.as_str() {
                    "plane" => MockupProjection::Plane,
                    "cylinder" => MockupProjection::Cylinder {
                        half_angle_deg: s.projection.half_angle_deg.unwrap_or(f64::NAN),
                    },
                    other => return Err(DescriptorError::Mapping(other.to_owned())),
                },
                Some(other) => return Err(DescriptorError::Mapping(other.to_owned())),
            };
            let mode = match s.lighting.mode.as_str() {
                "base" => MockupLightMode::Base,
                "maps" => MockupLightMode::Maps,
                other => return Err(DescriptorError::LightMode(other.to_owned())),
            };
            let optional = |path: &Option<String>| path.as_deref().map(find).transpose();
            let displacement = match &s.displacement {
                Some(d) => Some(MockupDisplacement {
                    asset: find(&d.file)?,
                    amplitude_uv: d.amplitude_uv,
                    strength: d.strength,
                }),
                None => None,
            };
            let lighting = MockupLighting {
                mode,
                diffuse: optional(&s.lighting.diffuse)?,
                texture: optional(&s.lighting.texture)?,
                specular: optional(&s.lighting.specular)?,
                specular_gain: s.lighting.specular_gain,
            };
            let fit = match s.defaults.fit.as_str() {
                "contain" => MockupFit::Contain,
                "cover" => MockupFit::Cover,
                _ => return Err(DescriptorError::Invalid(format!("the fit of {}", s.id))),
            };
            let defaults = MockupSettings {
                fit,
                center: s.defaults.center,
                zoom: s.defaults.zoom,
                rotation_deg: s.defaults.rotation_deg,
                opacity: s.defaults.opacity,
                strength: displacement.map_or(0.0, |d| d.strength),
                specular_gain: s.lighting.specular_gain,
                texture_gain: 1.0,
            };
            surfaces.push(MockupSurface {
                id: s.id.clone(),
                name_es: s.name.es.clone(),
                name_en: s.name.en.clone(),
                quad_px: s.quad_px,
                print_aspect: s.print_aspect,
                projection,
                mask: find(&s.mask)?,
                displacement,
                lighting,
                defaults,
                art: None,
                settings: defaults,
            });
        }
        let node = MockupNode {
            photo: FrameContent {
                asset: find(&self.base)?,
                natural: (self.width, self.height),
            },
            category: self.category()?,
            render_version: MOCKUP_RENDER_VERSION,
            surfaces,
        };
        if let Some(bad) = node.surfaces.iter().find(|s| !s.is_valid()) {
            return Err(DescriptorError::Invalid(format!("the surface {}", bad.id)));
        }
        if !node.is_valid() {
            return Err(DescriptorError::Invalid("the mockup".to_owned()));
        }
        Ok(node)
    }
}
