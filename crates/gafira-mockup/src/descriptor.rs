//! The descriptor `gafira.mockup` of the photo profile v2 (spec 151,
//! S151-01): read, checked, and turned into a [`MockupNode`] once its files
//! are assets.

use gafira_doc::timeline::AssetRef;
use gafira_doc::{
    FrameContent, MOCKUP_RENDER_VERSION, MOCKUP_SLEEVE_RENDER_VERSION, MockupCategory,
    MockupDisplacement, MockupFit, MockupLightMode, MockupLighting, MockupNode, MockupProjection,
    MockupSettings, MockupSurface,
};
use serde::Deserialize;

/// The format name of a descriptor.
pub const DESCRIPTOR_FORMAT: &str = "gafira.mockup";

/// The descriptor version of the photo profile v2.
pub const DESCRIPTOR_VERSION: u32 = 2;

/// The descriptor version of the photo profile v3: the 360° sleeves.
pub const DESCRIPTOR_SLEEVE_VERSION: u32 = 3;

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
    /// 2 or 3: read before the rest.
    pub version: u32,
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
    /// Profile v2: the corners of the print.
    #[serde(default)]
    pub quad_px: Option<[[f64; 2]; 4]>,
    /// Profile v2: the width of the unrolled print over its height.
    #[serde(default)]
    pub print_aspect: Option<f64>,
    /// Profile v3: the box of the sleeve in photo px, x, y, width, height.
    #[serde(default)]
    pub bounds_px: Option<[f64; 4]>,
    /// Profile v3: the size of the design the sleeve is drawn for.
    #[serde(default)]
    pub art_px: Option<[f64; 2]>,
    pub projection: ProjectionDescriptor,
    pub mask: String,
    #[serde(default)]
    pub displacement: Option<DisplacementDescriptor>,
    pub lighting: LightingDescriptor,
    #[serde(default)]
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
    /// Profile v3: the 16-bit UV map of a sleeve.
    #[serde(default)]
    pub uv: Option<String>,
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
#[serde(rename_all = "camelCase", default)]
pub struct DefaultsDescriptor {
    pub fit: String,
    pub center: [f64; 2],
    pub zoom: f64,
    pub rotation_deg: f64,
    pub opacity: f64,
}

impl Default for DefaultsDescriptor {
    fn default() -> Self {
        Self {
            fit: "contain".to_owned(),
            center: [0.5, 0.5],
            zoom: 1.0,
            rotation_deg: 0.0,
            opacity: 1.0,
        }
    }
}

fn one() -> f64 {
    1.0
}

/// Reads `json` as a descriptor: the format and version first (2 or 3),
/// then the rest, never a descriptor as another version.
///
/// # Errors
///
/// A [`DescriptorError`] when it is not JSON, another format or version, or
/// a field has the wrong type.
pub fn parse(json: &[u8]) -> Result<Descriptor, DescriptorError> {
    let head: Head =
        serde_json::from_slice(json).map_err(|e| DescriptorError::Malformed(e.to_string()))?;
    let known = [DESCRIPTOR_VERSION, DESCRIPTOR_SLEEVE_VERSION].contains(&head.version);
    if head.format != DESCRIPTOR_FORMAT || !known {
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
                .chain(s.projection.uv.as_deref())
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
        let sleeves = self.version == DESCRIPTOR_SLEEVE_VERSION;
        let invalid =
            |what: &str, id: &str| DescriptorError::Invalid(format!("the {what} of {id}"));
        for s in &self.surfaces {
            let (projection, quad_px, print_aspect) = if s.projection.kind == "sleeve360" {
                // Profile v3: a sleeve, its box and the size of its design.
                if !sleeves {
                    return Err(DescriptorError::Mapping(s.projection.kind.clone()));
                }
                let uv = s
                    .projection
                    .uv
                    .as_deref()
                    .ok_or_else(|| invalid("UV map", &s.id))?;
                let [x, y, w, h] = s.bounds_px.ok_or_else(|| invalid("box", &s.id))?;
                let [aw, ah] = s.art_px.ok_or_else(|| invalid("design size", &s.id))?;
                let quad = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
                (MockupProjection::Sleeve { uv: find(uv)? }, quad, aw / ah)
            } else {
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
                let quad = s.quad_px.ok_or_else(|| invalid("corners", &s.id))?;
                let aspect = s.print_aspect.ok_or_else(|| invalid("aspect", &s.id))?;
                (projection, quad, aspect)
            };
            let mode = match s.lighting.mode.as_str() {
                "base" => MockupLightMode::Base,
                "maps" => MockupLightMode::Maps,
                "sleeve" if sleeves => MockupLightMode::Sleeve,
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
                flip_x: false,
                flip_y: false,
            };
            surfaces.push(MockupSurface {
                id: s.id.clone(),
                name_es: s.name.es.clone(),
                name_en: s.name.en.clone(),
                quad_px,
                print_aspect,
                projection,
                mask: find(&s.mask)?,
                displacement,
                lighting,
                defaults,
                art: None,
                settings: defaults,
                fill: None,
                art_edit: None,
                art_look: None,
            });
        }
        let node = MockupNode {
            photo: FrameContent {
                asset: find(&self.base)?,
                natural: (self.width, self.height),
            },
            category: self.category()?,
            render_version: if surfaces.iter().any(MockupSurface::is_sleeve) {
                MOCKUP_SLEEVE_RENDER_VERSION
            } else {
                MOCKUP_RENDER_VERSION
            },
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
