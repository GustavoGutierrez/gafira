//! Finishes of an element (spec 117, D-132): relief, texture, artistic
//! finish and shadow, one stack for shapes, texts, images and lines.
//!
//! The stack is additive to schema 1: an element without finishes writes no
//! `finish` key, so a document from before spec 117 keeps its bytes. The
//! pipeline order is fixed: texture, relief, artistic finish, shadow. The
//! algorithms of each finish belong to specs 118 to 121; this module fixes
//! the model, its ranges and its validation.

use gafira_color::{Color, Rgba};
use serde::{Deserialize, Serialize};

use crate::{AssetRef, BlendMode, ContentHash, NodeKind};

/// The finishes of an element. Empty by default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FinishStack {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relief: Option<ReliefFinish>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texture: Option<TextureFinish>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artistic: Option<ArtisticFinish>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<ShadowFinish>,
    /// «Contorno» (spec 123).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline: Option<OutlineFinish>,
    /// «Contorno de personas» (spec 125), on photos only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub people: Option<crate::PeopleOutline>,
    /// «Desenfoque» (spec 129).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blur: Option<BlurFinish>,
    /// «Vidrio líquido» (spec 129): the element shows what is under it,
    /// bent at its edge, softened and tinted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub glass: Option<GlassFinish>,
    /// «Reflejo» (spec 158).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reflection: Option<crate::ReflectionFinish>,
    /// «Fusión» (spec 160).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fusion: Option<crate::FusionFinish>,
}

/// How a blur spreads over the element (spec 129).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlurKind {
    /// The same everywhere.
    #[default]
    Uniform,
    /// Sharp at `from`, soft at `to`, along the line between them.
    Linear,
    /// Sharp inside the ellipse of `center`, `radii` and `angle_deg`, soft
    /// at its edge and beyond.
    Radial,
    /// Smeared along `angle_deg`, `amount` px long.
    Motion,
    /// Turned around `center`, `amount` degrees.
    Spin,
    /// Pulled toward or out of `center`, `amount` percent.
    Zoom,
}

/// Where a blur may reach (spec 129).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlurEdge {
    /// Past the silhouette, over what is around it.
    #[default]
    Extend,
    /// Cut to the silhouette.
    Clip,
}

/// «Desenfoque» (spec 129). Points are in the element's unit box (0,0 its
/// top left, 1,1 its bottom right); radii are shares of its width and
/// height.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlurFinish {
    pub kind: BlurKind,
    /// The strength: a radius in px for the gaussian kinds and «Movimiento»
    /// (0–200), degrees for «Giro» (0–90), percent for «Zoom» (0–100).
    pub amount: f64,
    /// Where «Progresivo lineal» is sharp, and where it is soft.
    pub from: [f64; 2],
    pub to: [f64; 2],
    /// The centre of «Progresivo radial», «Giro» and «Zoom».
    pub center: [f64; 2],
    /// The radii of «Progresivo radial»; shares of the box, 0–4.
    pub radii: [f64; 2],
    /// The turn of the ellipse, or the direction of «Movimiento», degrees.
    pub angle_deg: f64,
    /// Soft where it was sharp, and sharp where it was soft.
    pub invert: bool,
    pub edge: BlurEdge,
    /// How much of the ellipse of «Progresivo radial» stays sharp, from its
    /// centre: 0–0.95 of its radius.
    pub inner: f64,
    /// The blur the sharp zone of a progressive blur keeps, a radius in px,
    /// 0–200; never more than `amount`.
    pub base: f64,
    /// How much the element fades where a progressive blur is strongest:
    /// 0 not at all, 1 to nothing.
    pub fade: f64,
}

impl Default for BlurFinish {
    fn default() -> Self {
        Self {
            kind: BlurKind::Uniform,
            amount: 12.0,
            from: [0.5, 0.2],
            to: [0.5, 0.8],
            center: [0.5, 0.5],
            radii: [0.35, 0.35],
            angle_deg: 0.0,
            invert: false,
            edge: BlurEdge::Extend,
            inner: 0.5,
            base: 0.0,
            fade: 0.0,
        }
    }
}

impl BlurFinish {
    /// The largest strength of each kind.
    #[must_use]
    pub fn max_amount(kind: BlurKind) -> f64 {
        match kind {
            BlurKind::Spin => 90.0,
            BlurKind::Zoom => 100.0,
            _ => 200.0,
        }
    }

    fn problem(&self) -> Option<FinishProblem> {
        let point = (-1.0, 2.0);
        checked(
            &[
                (self.amount, (0.0, Self::max_amount(self.kind))),
                (self.from[0], point),
                (self.from[1], point),
                (self.to[0], point),
                (self.to[1], point),
                (self.center[0], point),
                (self.center[1], point),
                (self.radii[0], (0.0, 4.0)),
                (self.radii[1], (0.0, 4.0)),
                (self.angle_deg, SIGNED_TURN),
                (self.inner, (0.0, 0.95)),
                (self.base, (0.0, 200.0)),
                (self.fade, UNIT),
            ],
            &[],
        )
    }
}

/// «Vidrio líquido» (spec 129): the element becomes a pane that bends what
/// is under it at its edge, softens it, tints it and catches a light.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GlassFinish {
    /// How far the edge bends what is under it, in px. 0–100.
    pub distortion: f64,
    /// How much what is under it is softened, a blur radius in px. 0–60.
    pub frost: f64,
    /// How wide the bent edge is, in px. 1–200.
    pub edge_width: f64,
    /// How bright the edge catches the light. 0–1.
    pub edge_light: f64,
    /// The direction of the light, degrees clockwise from the right.
    pub light_angle_deg: f64,
    /// A colour over what is seen through it; its alpha is how much.
    pub tint: Color,
}

impl Default for GlassFinish {
    fn default() -> Self {
        Self {
            distortion: 44.0,
            frost: 3.0,
            edge_width: 40.0,
            edge_light: 0.8,
            light_angle_deg: 225.0,
            tint: Color::Srgb(Rgba::new(1.0, 1.0, 1.0, 0.12)),
        }
    }
}

impl GlassFinish {
    fn problem(&self) -> Option<FinishProblem> {
        checked(
            &[
                (self.distortion, (0.0, 100.0)),
                (self.frost, (0.0, 60.0)),
                (self.edge_width, (1.0, 200.0)),
                (self.edge_light, UNIT),
                (self.light_angle_deg, SIGNED_TURN),
                (f64::from(self.tint.alpha()), UNIT),
            ],
            &[Some(self.tint)],
        )
    }
}

/// «Contorno»: a line, or its ornaments, along the silhouette of the
/// element (spec 123, D-136).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutlineFinish {
    pub kind: OutlineKind,
    pub color: Color,
    /// The second colour of a gradient; none for a solid colour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gradient: Option<Color>,
    /// The direction of the gradient. −360–360.
    pub gradient_angle_deg: f64,
    /// The second colour of «Pegatina» and «Bandas».
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second: Option<Color>,
    /// The width of the line, document units. 0.5–100.
    pub width: f64,
    pub position: OutlinePosition,
    /// From the edge, outwards (+) or inwards (−). −200–200.
    pub distance: f64,
    /// Between the lines of «Doble» and «Bandas». 0–100.
    pub gap: f64,
    /// The lines of «Bandas». 2–6.
    pub count: u32,
    /// The length of a dash, or the step of dots and shapes. 1–200.
    pub dash: f64,
    /// The height of a wave or a tooth. 0–100.
    pub amplitude: f64,
    /// The length of a wave or a tooth. 2–400.
    pub wavelength: f64,
    pub shape: OutlineShape,
    /// The size of the shapes. 1–200.
    pub size: f64,
    /// 0–1.
    pub opacity: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutlineKind {
    #[default]
    Solid,
    Double,
    Inner,
    Offset,
    Dashed,
    Dotted,
    Stitched,
    Wavy,
    Zigzag,
    Shapes,
    Sticker,
    Bands,
    Neon,
}

/// Where the line sits on the edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutlinePosition {
    #[default]
    Outside,
    Center,
    Inside,
}

/// The shapes of «Con formas».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutlineShape {
    #[default]
    Star,
    Square,
    Triangle,
    Circle,
    Heart,
}

impl Default for OutlineFinish {
    /// «Línea»: 4 units of ink outside the edge.
    fn default() -> Self {
        Self {
            kind: OutlineKind::Solid,
            color: Color::Srgb(Rgba::new(0.094, 0.141, 0.231, 1.0)),
            gradient: None,
            gradient_angle_deg: 0.0,
            second: None,
            width: 4.0,
            position: OutlinePosition::Outside,
            distance: 0.0,
            gap: 4.0,
            count: 3,
            dash: 12.0,
            amplitude: 4.0,
            wavelength: 24.0,
            shape: OutlineShape::Star,
            size: 10.0,
            opacity: 1.0,
        }
    }
}

impl OutlineFinish {
    /// The kinds, in the order of the panel (spec 123).
    pub const KINDS: [OutlineKind; 13] = [
        OutlineKind::Solid,
        OutlineKind::Double,
        OutlineKind::Inner,
        OutlineKind::Offset,
        OutlineKind::Dashed,
        OutlineKind::Dotted,
        OutlineKind::Stitched,
        OutlineKind::Wavy,
        OutlineKind::Zigzag,
        OutlineKind::Shapes,
        OutlineKind::Sticker,
        OutlineKind::Bands,
        OutlineKind::Neon,
    ];

    /// The initial values of `kind` (spec 123).
    #[must_use]
    pub fn for_kind(kind: OutlineKind) -> Self {
        use OutlineKind as K;
        let base = Self {
            kind,
            ..Self::default()
        };
        let white = Color::Srgb(Rgba::new(1.0, 1.0, 1.0, 1.0));
        match kind {
            K::Solid | K::Dashed | K::Wavy | K::Zigzag => base,
            K::Double => Self {
                width: 3.0,
                gap: 4.0,
                ..base
            },
            K::Inner => Self {
                position: OutlinePosition::Inside,
                distance: -8.0,
                width: 3.0,
                ..base
            },
            K::Offset => Self {
                distance: 10.0,
                width: 3.0,
                ..base
            },
            K::Dotted => Self {
                width: 5.0,
                dash: 12.0,
                ..base
            },
            K::Stitched => Self {
                position: OutlinePosition::Inside,
                distance: -6.0,
                width: 2.0,
                dash: 8.0,
                ..base
            },
            K::Shapes => Self {
                distance: 10.0,
                dash: 24.0,
                size: 12.0,
                ..base
            },
            K::Sticker => Self {
                color: white,
                second: Some(Color::Srgb(Rgba::new(0.094, 0.141, 0.231, 1.0))),
                width: 16.0,
                ..base
            },
            K::Bands => Self {
                width: 4.0,
                gap: 0.0,
                count: 3,
                second: Some(white),
                ..base
            },
            K::Neon => Self {
                color: Color::Srgb(Rgba::new(0.25, 1.0, 0.85, 1.0)),
                width: 3.0,
                distance: 4.0,
                ..base
            },
        }
    }

    pub(crate) fn problem(&self) -> Option<FinishProblem> {
        let own = checked(
            &[
                (self.width, (0.5, 100.0)),
                (self.distance, (-200.0, 200.0)),
                (self.gap, (0.0, 100.0)),
                (self.dash, (1.0, 200.0)),
                (self.amplitude, (0.0, 100.0)),
                (self.wavelength, (2.0, 400.0)),
                (self.size, (1.0, 200.0)),
                (self.opacity, UNIT),
                (self.gradient_angle_deg, SIGNED_TURN),
            ],
            &[Some(self.color), self.gradient, self.second],
        );
        if own.is_some() {
            return own;
        }
        (!(2..=6).contains(&self.count)).then_some(FinishProblem::OutOfRange)
    }
}

/// What is wrong with a finish (spec 117).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FinishProblem {
    /// A number or a colour is not finite.
    NotFinite,
    /// A value is out of its range, or a perspective has no area.
    OutOfRange,
    /// An image, brush or paper of the finish is not in the asset table.
    MissingAsset,
    /// More shadow layers than [`ShadowFinish::MAX_LAYERS`], or strokes than
    /// a fusion takes (spec 160).
    TooLarge,
    /// The kind of element takes no finishes in this version.
    UnsupportedNode,
}

/// «Relieve»: height and light on the edge (spec 118).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReliefFinish {
    pub kind: ReliefKind,
    /// Width of the edge, in document units (px). 0–200.
    pub width: f64,
    /// Height of the light. 0–100.
    pub depth: f64,
    /// Direction of the light, degrees clockwise from the right. 0–360.
    pub light_azimuth_deg: f64,
    /// Elevation of the light over the surface. 0–90.
    pub light_elevation_deg: f64,
    /// Mix of the shading with the base colour. 0–1.
    pub intensity: f64,
    /// Smoothing of the height and the normal. 0–1.
    pub softness: f64,
    pub profile: ReliefProfile,
    /// Colour of the specular light; none is white.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light_color: Option<Color>,
    /// Colour of the shaded side; none darkens the base colour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shade_color: Option<Color>,
    pub blend: BlendMode,
    /// Inverts the height (sunken).
    pub invert: bool,
    /// Noise of the height. 0–1.
    pub noise: f64,
    /// Seed of the noise; 0 is the node's.
    pub seed: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReliefKind {
    #[default]
    Rounded,
    Chamfered,
    Frame,
    Edge,
    ReliefOnly,
    SoftEdge,
    Sunken,
    InnerFrame,
    Sphere,
    Block,
    Bulged,
    Glass,
    Trail,
    Zoom,
    Backlight,
    Blur,
    GradientLight,
    Noise,
    TexturedRelief,
    SpotHighlight,
    /// A polished stone of the element's colour, cut as a brilliant.
    Gem,
    /// The same, in a step cut: bands down to a flat table.
    GemStep,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReliefProfile {
    #[default]
    Rounded,
    Linear,
    Quadratic,
    Quartic,
    Hyperbolic,
    V,
}

/// The light of finishes by default: upper left (spec 117).
pub const DEFAULT_LIGHT_AZIMUTH_DEG: f64 = 225.0;
/// Its elevation by default.
pub const DEFAULT_LIGHT_ELEVATION_DEG: f64 = 45.0;

impl Default for ReliefFinish {
    /// «Redondeado», the usual button (spec 118, initial values).
    fn default() -> Self {
        Self {
            kind: ReliefKind::Rounded,
            width: 24.0,
            depth: 24.0,
            light_azimuth_deg: DEFAULT_LIGHT_AZIMUTH_DEG,
            light_elevation_deg: DEFAULT_LIGHT_ELEVATION_DEG,
            intensity: 0.85,
            softness: 0.2,
            profile: ReliefProfile::Rounded,
            light_color: None,
            shade_color: None,
            blend: BlendMode::Normal,
            invert: false,
            noise: 0.0,
            seed: 0,
        }
    }
}

impl ReliefFinish {
    /// The initial values of `kind` (spec 118).
    #[must_use]
    pub fn for_kind(kind: ReliefKind) -> Self {
        use ReliefKind::*;
        use ReliefProfile as P;
        let (width, depth, intensity, softness, profile) = match kind {
            Rounded => (24.0, 24.0, 0.85, 0.2, P::Rounded),
            ReliefOnly => (24.0, 24.0, 1.0, 0.2, P::Rounded),
            Sunken | Noise => (24.0, 20.0, 0.85, 0.2, P::Rounded),
            Chamfered => (20.0, 16.0, 0.85, 0.0, P::Linear),
            Frame => (40.0, 20.0, 0.85, 0.15, P::Hyperbolic),
            Edge => (4.0, 0.0, 1.0, 0.0, P::Linear),
            SoftEdge => (12.0, 0.0, 1.0, 0.0, P::Rounded),
            InnerFrame => (40.0, 18.0, 0.85, 0.2, P::Hyperbolic),
            Sphere => (0.0, 60.0, 0.9, 0.0, P::Rounded),
            Block => (24.0, 24.0, 0.9, 0.0, P::Linear),
            Bulged => (0.0, 30.0, 0.85, 0.2, P::Rounded),
            Glass => (24.0, 30.0, 0.8, 0.15, P::Rounded),
            Trail | Zoom => (60.0, 0.0, 0.7, 0.0, P::Linear),
            Backlight => (40.0, 0.0, 0.8, 0.15, P::Rounded),
            Blur => (20.0, 0.0, 1.0, 0.0, P::Linear),
            GradientLight => (0.0, 0.0, 0.5, 0.0, P::Linear),
            TexturedRelief => (32.0, 30.0, 0.85, 0.15, P::Rounded),
            SpotHighlight => (24.0, 24.0, 1.0, 0.1, P::Rounded),
            // A gem has no width or depth: its cut follows the shape.
            Gem | GemStep => (0.0, 0.0, 1.0, 0.0, P::Linear),
        };
        Self {
            kind,
            width,
            depth,
            intensity,
            softness,
            profile,
            // «Hundido»: the hollow of a pressed button, lit from the lower right.
            invert: kind == Sunken,
            light_azimuth_deg: if kind == Sunken {
                45.0
            } else {
                DEFAULT_LIGHT_AZIMUTH_DEG
            },
            noise: if kind == Noise { 0.35 } else { 0.0 },
            ..Self::default()
        }
    }
}

/// «Textura»: an image or a pattern on the surface (spec 119).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextureFinish {
    pub source: TextureSource,
    pub mode: TextureMode,
    /// Repetitions over the box of the element; 1 is once. 0.05–20.
    pub scale: f64,
    /// Turn in degrees. 0–360.
    pub rotation_deg: f64,
    /// Offset in document units. −1000–1000.
    pub offset_x: f64,
    pub offset_y: f64,
    /// Four corners in local space, 0 to 1: upper left, upper right, lower
    /// right, lower left. None is the identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perspective: Option<[TextureCorner; 4]>,
    /// Mix between the base colour and the texture. 0–1.
    pub mix: f64,
    /// Lightens instead of mixing.
    pub screen: bool,
    pub light_azimuth_deg: f64,
    pub light_elevation_deg: f64,
    /// Height of the relief in the height modes. 0–100.
    pub depth: f64,
    pub invert: bool,
    /// Inverts the green channel of a normal map.
    pub flip_y: bool,
    pub wrap: TextureWrap,
    pub blend: BlendMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextureSource {
    /// An original procedural texture of Gafira; no pixels are stored.
    Builtin(BuiltinTexture),
    /// An image of the user, in the asset table by content hash.
    Asset(AssetRef),
    /// A material of Gafira: an image that comes with the app, with its
    /// height (spec 119, D-134).
    Material(MaterialTexture),
}

/// A material of Gafira (spec 119, D-134): a seamless image that comes with
/// the app, and the height its relief modes light, where it has one. The
/// `.gaf` keeps only its name: its pixels are in the content store by the
/// hashes here, put there when the app starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialTexture {
    WatercolorPaper,
    RusticLinen,
    AgedOak,
    BrushedAluminium,
    CrackedConcrete,
    Gold,
    Silver,
    Bronze,
    Copper,
    Brass,
    StainlessSteel,
}

/// 64 hex digits as 32 bytes, at compile time.
pub(crate) const fn hex32(hex: &str) -> [u8; 32] {
    const fn digit(c: u8) -> u8 {
        match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            _ => panic!("not a hex digit"),
        }
    }
    let bytes = hex.as_bytes();
    assert!(bytes.len() == 64, "64 hex digits");
    let mut out = [0_u8; 32];
    let mut i = 0;
    while i < 32 {
        out[i] = digit(bytes[2 * i]) * 16 + digit(bytes[2 * i + 1]);
        i += 1;
    }
    out
}

impl MaterialTexture {
    pub const ALL: [Self; 11] = [
        Self::WatercolorPaper,
        Self::RusticLinen,
        Self::AgedOak,
        Self::BrushedAluminium,
        Self::CrackedConcrete,
        Self::Gold,
        Self::Silver,
        Self::Bronze,
        Self::Copper,
        Self::Brass,
        Self::StainlessSteel,
    ];

    /// The stem of its files in `assets/textures/`.
    #[must_use]
    pub const fn stem(self) -> &'static str {
        match self {
            Self::WatercolorPaper => "watercolor_paper",
            Self::RusticLinen => "rustic_linen",
            Self::AgedOak => "aged_oak",
            Self::BrushedAluminium => "brushed_aluminium",
            Self::CrackedConcrete => "cracked_concrete",
            Self::Gold => "gold",
            Self::Silver => "silver",
            Self::Bronze => "bronze",
            Self::Copper => "copper",
            Self::Brass => "brass",
            Self::StainlessSteel => "stainless_steel",
        }
    }

    /// The BLAKE3 hashes of its colour image and of its height image.
    const fn hashes(self) -> (&'static str, Option<&'static str>) {
        match self {
            Self::WatercolorPaper => (
                "c3ea1cbcabd692a9ea52a5b455b556c6157fb16f7ca6ebdc92b58e41f755cf0c",
                Some("86b952a42d9935d3b8088ecda75ad883c31e857cd892a7fc8cb608d5806f1f66"),
            ),
            Self::RusticLinen => (
                "2135be6a90947db07f1a7e952551437571798f169e94c77794fb893c853bfcb6",
                Some("c90f056fd5c4242bf1b574db8e2b3b8d47ed2847a092aaac72865dce152d826b"),
            ),
            Self::AgedOak => (
                "442b142c60a6a3f775460cf79ff90a5fb7a88c87d571e8739dc89e8229d240f7",
                Some("d0537ac1a401072b5ff725b03d9c07f8516d770b0a1ba8d3b7ba0116c25fbebd"),
            ),
            Self::BrushedAluminium => (
                "52c430ccbc7c111b084d3eb66596d08fd0812646d19b26eb3730ad09f6d5851d",
                None,
            ),
            Self::CrackedConcrete => (
                "926354dfabb9bcf610f08d403934c16985b45105c7b281f9f94a20e7f49f38db",
                Some("a372fc8c2b041412be227d41bd946c4235d973f6c4b282c09713155ba7747eeb"),
            ),
            Self::Gold => (
                "658622181bd95360cf2ad7f19ae42503842f12a81962c825457989221167cd0a",
                Some("17299c4b35bf0552b4daa812b881f512e8d90c8c9aab73f2915063d152f93e9d"),
            ),
            Self::Silver => (
                "34c6c8e2a678334ea88f169109d82210ebfdea718adb812289fbd919e431972d",
                Some("56f6ffad49d4ec8da33bef045d95c85105a04eaae3c95261e417ad10c0bd4869"),
            ),
            Self::Bronze => (
                "0724a9e903277111691d00008c5ce35d0b1294392cc5321a5410b609300e05ac",
                Some("39f8af8b29d4c0f08931c9eb29c05f0cc7475d1bfa1c0b47378999612f5088de"),
            ),
            Self::Copper => (
                "d8416e34d3b548bad85938c2fe850f8a1351f7f070ef7a89868c8d6eecd1bd7e",
                Some("7da333dcaf015146e83aabde69ff106ebdfcbe3f5dfa2503af4e7f15bb6aa3f0"),
            ),
            Self::Brass => (
                "5af1e9996a0deb22c2cd80e77984e2173e09e53561b14f200881d732f7887a64",
                Some("3fb95e1caae41ee3d80194e6942c22f45cc6622263cedd6c02a5372a694b5adc"),
            ),
            Self::StainlessSteel => (
                "4278c291e5ddb5945b4efd1f19e54e7c8ebcf4eeff4bce4027262f5aac47e367",
                Some("5deaee6b21e3f2dd038d005b35cb2927d28ba68dce2d2a42291c580e04f448d2"),
            ),
        }
    }

    /// Its colour image in the content store.
    #[must_use]
    pub const fn color(self) -> AssetRef {
        AssetRef::new(ContentHash(hex32(self.hashes().0)))
    }

    /// Its height image in the content store, where it has one.
    #[must_use]
    pub const fn height(self) -> Option<AssetRef> {
        match self.hashes().1 {
            Some(hex) => Some(AssetRef::new(ContentHash(hex32(hex)))),
            None => None,
        }
    }
}

impl Default for TextureSource {
    fn default() -> Self {
        Self::Builtin(BuiltinTexture::Paper)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuiltinTexture {
    #[default]
    Paper,
    Canvas,
    Fabric,
    Stone,
    Wood,
    Metal,
    Clouds,
    Grain,
    Dots,
    Lines,
    Cracks,
    Noise,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextureMode {
    #[default]
    Color,
    Relief,
    ReliefColor,
    ReliefSoft,
    Height,
    ImageRelief,
    ImageReliefSoft,
    Transparency,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextureWrap {
    #[default]
    Repeat,
    Mirror,
    Clamp,
}

/// A corner of the texture in local space, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextureCorner {
    pub x: f64,
    pub y: f64,
}

impl Default for TextureFinish {
    /// Paper over the colour, half and half.
    fn default() -> Self {
        Self {
            source: TextureSource::default(),
            mode: TextureMode::Color,
            scale: 1.0,
            rotation_deg: 0.0,
            offset_x: 0.0,
            offset_y: 0.0,
            perspective: None,
            mix: 0.5,
            screen: false,
            light_azimuth_deg: DEFAULT_LIGHT_AZIMUTH_DEG,
            light_elevation_deg: DEFAULT_LIGHT_ELEVATION_DEG,
            depth: 20.0,
            invert: false,
            flip_y: false,
            wrap: TextureWrap::Repeat,
            blend: BlendMode::Normal,
        }
    }
}

/// «Acabado artístico»: a hand-drawn look (spec 120).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArtisticFinish {
    pub medium: ArtisticMedium,
    /// Overall strength. 0–1.
    pub intensity: f64,
    /// Width of the outline. 0–100.
    pub outline_width: f64,
    /// Hardness of the outline. 0–1.
    pub outline_hardness: f64,
    pub outline_color: OutlineColor,
    pub outline_brush: BrushSource,
    pub overlap: bool,
    pub use_layer_alpha: bool,
    /// The brush grows with the size of the element.
    pub size_relative: bool,
    pub fill_brush: BrushSource,
    pub multisample: bool,
    /// Relative strength of the fill. 0–1.
    pub fill_intensity: f64,
    pub paint: PaintKind,
    /// Thinning of the paint. 0–1.
    pub thinning: f64,
    /// Smear of the colour. 0–1.
    pub smear: f64,
    /// Wave of the edge. 0–200.
    pub wave: f64,
    pub paper: PaperSource,
    /// Strength of the paper. 0–1.
    pub paper_strength: f64,
    /// Strength of the wave. 0–1.
    pub wave_strength: f64,
    pub shadow_wave: bool,
    pub shadow_clamp: bool,
    pub shadow_texturize: bool,
    pub apply_to_text: bool,
    pub apply_to_images: bool,
    pub small_text: bool,
    pub seed: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtisticMedium {
    #[default]
    Pencil,
    Charcoal,
    Watercolor,
    Oil,
    Marker,
    Crayon,
    Ink,
    Engraving,
    Gouache,
    ColoredPencil,
    DryBrush,
    InkWater,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaintKind {
    Wash,
    Marker,
    Watercolor,
    Acrylic,
    Chalk,
    Oil,
    Gouache,
    #[default]
    Pencil,
    ColoredPencil,
    Ink,
    InkWater,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutlineColor {
    Fixed(Color),
    /// The colour of the element.
    Object,
    /// The colour of the element, darker.
    #[default]
    Darker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrushSource {
    Builtin(BuiltinBrush),
    Asset(AssetRef),
}

impl Default for BrushSource {
    fn default() -> Self {
        Self::Builtin(BuiltinBrush::Pencil)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuiltinBrush {
    Round,
    Flat,
    Chalk,
    Crayon,
    Dry,
    Ink,
    Marker,
    #[default]
    Pencil,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperSource {
    Builtin(BuiltinPaper),
    Asset(AssetRef),
}

impl Default for PaperSource {
    fn default() -> Self {
        Self::Builtin(BuiltinPaper::Grain)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuiltinPaper {
    Smooth,
    #[default]
    Grain,
    Canvas,
    Rough,
    Watercolor,
}

impl ArtisticFinish {
    /// The twelve mediums, in the order of the panel (spec 120).
    pub const MEDIUMS: [ArtisticMedium; 12] = [
        ArtisticMedium::Pencil,
        ArtisticMedium::Charcoal,
        ArtisticMedium::Watercolor,
        ArtisticMedium::Oil,
        ArtisticMedium::Marker,
        ArtisticMedium::Crayon,
        ArtisticMedium::Ink,
        ArtisticMedium::Engraving,
        ArtisticMedium::Gouache,
        ArtisticMedium::ColoredPencil,
        ArtisticMedium::DryBrush,
        ArtisticMedium::InkWater,
    ];

    /// The initial values of `medium` (spec 120, «Valores iniciales por
    /// medio»): its outline, fill, paint, brushes, paper and wave; the rest
    /// as [`Self::default`].
    #[must_use]
    pub fn for_medium(medium: ArtisticMedium) -> Self {
        use ArtisticMedium as M;
        use BuiltinBrush as B;
        use BuiltinPaper as P;
        let (width, hardness, fill, thinning, paper, strength, wave) = match medium {
            M::Pencil => (2.0, 0.7, 0.55, 0.15, P::Grain, 0.55, 8.0),
            M::Charcoal => (6.0, 0.9, 0.70, 0.10, P::Rough, 0.70, 18.0),
            M::Watercolor => (2.0, 0.2, 0.60, 0.55, P::Watercolor, 0.65, 28.0),
            M::Oil => (5.0, 0.8, 0.90, 0.05, P::Canvas, 0.30, 12.0),
            M::Marker => (3.0, 1.0, 0.95, 0.00, P::Smooth, 0.10, 2.0),
            M::Crayon => (4.0, 0.6, 0.65, 0.05, P::Grain, 0.75, 16.0),
            M::Ink => (3.0, 1.0, 0.80, 0.00, P::Smooth, 0.05, 2.0),
            M::Engraving => (1.0, 1.0, 0.75, 0.00, P::Smooth, 0.05, 0.0),
            M::Gouache => (4.0, 0.5, 0.90, 0.10, P::Canvas, 0.25, 6.0),
            M::ColoredPencil => (3.0, 0.6, 0.65, 0.05, P::Grain, 0.60, 10.0),
            M::DryBrush => (5.0, 0.8, 0.50, 0.20, P::Rough, 0.70, 22.0),
            M::InkWater => (3.0, 0.8, 0.70, 0.45, P::Watercolor, 0.60, 30.0),
        };
        let (paint, brush) = match medium {
            M::Pencil => (PaintKind::Pencil, B::Pencil),
            M::Charcoal => (PaintKind::Chalk, B::Chalk),
            M::Watercolor => (PaintKind::Watercolor, B::Round),
            M::Oil => (PaintKind::Oil, B::Flat),
            M::Marker => (PaintKind::Marker, B::Marker),
            M::Crayon => (PaintKind::Chalk, B::Crayon),
            M::Ink | M::Engraving => (PaintKind::Ink, B::Ink),
            M::Gouache => (PaintKind::Gouache, B::Round),
            M::ColoredPencil => (PaintKind::ColoredPencil, B::Pencil),
            M::DryBrush => (PaintKind::Acrylic, B::Dry),
            M::InkWater => (PaintKind::InkWater, B::Ink),
        };
        // Black lines for the inks and the engraving, a darker colour of
        // the element for the rest.
        let outline_color = match medium {
            M::Ink | M::Engraving | M::InkWater | M::Charcoal => {
                OutlineColor::Fixed(Color::Srgb(Rgba::new(0.08, 0.08, 0.09, 1.0)))
            }
            M::Marker | M::Gouache => OutlineColor::Object,
            _ => OutlineColor::Darker,
        };
        Self {
            medium,
            outline_width: width,
            outline_hardness: hardness,
            outline_color,
            outline_brush: BrushSource::Builtin(brush),
            fill_brush: BrushSource::Builtin(brush),
            fill_intensity: fill,
            paint,
            thinning,
            paper: PaperSource::Builtin(paper),
            paper_strength: strength,
            wave,
            ..Self::pencil()
        }
    }
}

impl Default for ArtisticFinish {
    /// «Lápiz» (spec 120, initial values).
    fn default() -> Self {
        Self::pencil()
    }
}

impl ArtisticFinish {
    fn pencil() -> Self {
        Self {
            medium: ArtisticMedium::Pencil,
            intensity: 1.0,
            outline_width: 2.0,
            outline_hardness: 0.7,
            outline_color: OutlineColor::Darker,
            outline_brush: BrushSource::Builtin(BuiltinBrush::Pencil),
            overlap: true,
            use_layer_alpha: true,
            size_relative: false,
            fill_brush: BrushSource::Builtin(BuiltinBrush::Pencil),
            multisample: false,
            fill_intensity: 0.55,
            paint: PaintKind::Pencil,
            thinning: 0.15,
            smear: 0.0,
            wave: 8.0,
            paper: PaperSource::Builtin(BuiltinPaper::Grain),
            paper_strength: 0.55,
            wave_strength: 0.5,
            shadow_wave: false,
            shadow_clamp: false,
            shadow_texturize: false,
            apply_to_text: true,
            apply_to_images: false,
            small_text: true,
            seed: 0,
        }
    }
}

/// «Sombra»: shadow, glow or inset (spec 121).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShadowFinish {
    pub kind: FinishShadowKind,
    pub color: Color,
    /// 0–1.
    pub opacity: f64,
    /// Radius of the visible fall-off. 0–200.
    pub blur: f64,
    /// Distance from the element. 0–500.
    pub distance: f64,
    /// Growth of the silhouette. 0–200.
    pub spread: f64,
    /// Direction, degrees clockwise from the right. −360–360.
    pub angle_deg: f64,
    /// Elevation for the directional and perspective shadows. 5–85.
    pub elevation_deg: f64,
    /// Curvature of the directional shadow: 0 straight, 1 very curved. 0–1.
    pub curve: f64,
    /// The layers of a layered shadow; at most [`Self::MAX_LAYERS`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<ShadowLayer>,
    pub blend: BlendMode,
    /// The shadow follows the silhouette of the artistic finish.
    pub follows_artistic: bool,
    /// The second colour of «Distorsión» (owner request, spec 121).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second: Option<Color>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShadowLayer {
    pub distance: f64,
    pub blur: f64,
    pub spread: f64,
    pub opacity: f64,
    pub angle_deg: f64,
}

/// The kinds of [`ShadowFinish`]. Not the image shadow of spec 085
/// ([`crate::ShadowKind`]), which spec 121 converts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishShadowKind {
    #[default]
    Soft,
    Directional,
    Glow,
    Halo,
    Outline,
    Inset,
    Cutout,
    InsetAndOuter,
    Knockout,
    Gradient,
    Contact,
    Perspective,
    Ambient,
    Layered,
    /// Copies behind, each fainter (owner request).
    Echo,
    /// Two copies apart, of two colours (owner request).
    Split,
}

/// A named style of «Sombra»: the key of its name and the shadow it is.
pub type ShadowStyle = (&'static str, fn() -> ShadowFinish);

impl ShadowFinish {
    pub const MAX_LAYERS: usize = 3;

    /// The fourteen kinds, in the order of the panel: «Básicas»,
    /// «Interiores», «Especiales» (spec 121).
    pub const KINDS: [FinishShadowKind; 16] = [
        FinishShadowKind::Soft,
        FinishShadowKind::Directional,
        FinishShadowKind::Glow,
        FinishShadowKind::Outline,
        FinishShadowKind::Echo,
        FinishShadowKind::Gradient,
        FinishShadowKind::Contact,
        FinishShadowKind::Inset,
        FinishShadowKind::InsetAndOuter,
        FinishShadowKind::Halo,
        FinishShadowKind::Cutout,
        FinishShadowKind::Knockout,
        FinishShadowKind::Perspective,
        FinishShadowKind::Ambient,
        FinishShadowKind::Layered,
        FinishShadowKind::Split,
    ];

    /// The named styles of «Sombra» (owner request): a kind with its colour
    /// and values, under the key of its name.
    pub const STYLES: [ShadowStyle; 9] = [
        ("finish.sh_style_radioactive", || {
            Self::styled(
                FinishShadowKind::Glow,
                (0.22, 1.0, 0.08),
                (0.0, 40.0, 10.0, 1.0),
            )
        }),
        ("finish.sh_style_retro", || {
            Self::styled(
                FinishShadowKind::Outline,
                (0.63, 0.08, 0.24),
                (12.0, 0.0, 0.0, 1.0),
            )
        }),
        ("finish.sh_style_midnight", || {
            Self::styled(
                FinishShadowKind::Glow,
                (0.11, 0.08, 0.39),
                (0.0, 36.0, 8.0, 1.0),
            )
        }),
        ("finish.sh_style_malibu", || {
            Self::styled(
                FinishShadowKind::Glow,
                (0.91, 0.29, 0.54),
                (0.0, 48.0, 12.0, 0.9),
            )
        }),
        ("finish.sh_style_chroma", || Self {
            second: Some(Color::Srgb(Rgba::new(0.62, 0.94, 1.0, 1.0))),
            ..Self::styled(
                FinishShadowKind::Split,
                (0.48, 0.18, 0.97),
                (12.0, 0.0, 0.0, 1.0),
            )
        }),
        ("finish.sh_style_digital", || {
            Self::styled(
                FinishShadowKind::Echo,
                (0.36, 0.55, 1.0),
                (36.0, 0.0, 0.0, 1.0),
            )
        }),
        ("finish.sh_style_aura", || {
            Self::styled(
                FinishShadowKind::Ambient,
                (0.5, 0.86, 1.0),
                (0.0, 70.0, 24.0, 0.9),
            )
        }),
        ("finish.sh_style_vhs", || {
            Self::styled(
                FinishShadowKind::Glow,
                (0.56, 0.18, 0.89),
                (0.0, 28.0, 6.0, 1.0),
            )
        }),
        ("finish.sh_style_laser", || {
            Self::styled(
                FinishShadowKind::Soft,
                (1.0, 0.12, 0.12),
                (8.0, 6.0, 0.0, 1.0),
            )
        }),
    ];

    /// `kind` in the colour `rgb` (sRGB 0–1) with `(distance, blur,
    /// spread, opacity)`, the rest of its initial values.
    fn styled(
        kind: FinishShadowKind,
        (r, g, b): (f32, f32, f32),
        (distance, blur, spread, opacity): (f64, f64, f64, f64),
    ) -> Self {
        Self {
            color: Color::Srgb(Rgba::new(r, g, b, 1.0)),
            distance,
            blur,
            spread,
            opacity,
            ..Self::for_kind(kind)
        }
    }

    /// The shadow of «Editar imagen» (spec 085) as this one (spec 121 §6):
    /// its lengths, shares of the shorter side `side` of the image, as
    /// document units; its blur is seen to three times its radius.
    #[must_use]
    pub fn from_image(shadow: &crate::ImageShadow, side: f64) -> Self {
        use crate::ShadowKind as I;
        use FinishShadowKind as K;
        let side = side.max(0.0);
        let length = |share: f64, most: f64| (share * side).clamp(0.0, most);
        let distance = length(shadow.distance, 500.0);
        let blur = length(3.0 * shadow.blur, 200.0);
        let size = length(shadow.size, 200.0);
        let (kind, rest) = match shadow.kind {
            I::Drop => (K::Soft, Self::for_kind(K::Soft)),
            I::Glow => (K::Glow, Self::for_kind(K::Glow)),
            I::Outline => (K::Outline, Self::for_kind(K::Outline)),
            I::Curved => (
                K::Directional,
                Self {
                    curve: 0.6,
                    elevation_deg: 35.0,
                    ..Self::for_kind(K::Directional)
                },
            ),
            I::Angled => (
                K::Directional,
                Self {
                    curve: 0.0,
                    ..Self::for_kind(K::Directional)
                },
            ),
            I::Floating => (K::Ambient, Self::for_kind(K::Ambient)),
            I::Ground => (K::Perspective, Self::for_kind(K::Perspective)),
        };
        let mut out = Self {
            kind,
            color: shadow.color,
            opacity: shadow.opacity.clamp(0.0, 1.0),
            blur,
            angle_deg: shadow.angle_deg.clamp(-360.0, 360.0),
            ..rest
        };
        match kind {
            K::Soft | K::Directional | K::Perspective => out.distance = distance,
            K::Glow | K::Ambient => out.spread = size,
            K::Outline => {
                out.distance = 0.0;
                out.blur = 0.0;
                out.spread = size;
            }
            _ => {}
        }
        out
    }

    /// The letter shadow or glow of a text of `size` (spec 089) as this
    /// one (spec 121 §6); none for the other letter effects. The lengths
    /// follow the drawing of the letter effects: the shadow moves its share
    /// of 0.4 em and blurs with σ its share of 0.15 em.
    #[must_use]
    pub fn from_letters(effect: &crate::TextEffect, size: f64) -> Option<Self> {
        use crate::TextEffectKind as T;
        let share = |v: f64| v / 100.0;
        let em = size.max(0.0);
        match effect.kind {
            T::Drop => Some(Self {
                kind: FinishShadowKind::Soft,
                color: effect.color,
                opacity: share(effect.opacity).clamp(0.0, 1.0),
                distance: (share(effect.distance) * 0.4 * em).clamp(0.0, 500.0),
                blur: (3.0 * share(effect.blur) * 0.15 * em).clamp(0.0, 200.0),
                angle_deg: effect.angle_deg.clamp(-360.0, 360.0),
                ..Self::for_kind(FinishShadowKind::Soft)
            }),
            T::Glow => {
                let strength = share(effect.intensity).clamp(0.0, 1.0);
                let wide = (0.04 + 0.16 * strength) * em;
                Some(Self {
                    kind: FinishShadowKind::Glow,
                    color: effect.color,
                    opacity: 0.4 + 0.5 * strength,
                    blur: (3.0 * wide).clamp(0.0, 200.0),
                    spread: 0.0,
                    ..Self::for_kind(FinishShadowKind::Glow)
                })
            }
            T::Echo => Some(Self {
                color: effect.color,
                distance: (share(effect.distance) * 0.2 * 3.0 * em).clamp(0.0, 500.0),
                angle_deg: effect.angle_deg.clamp(-360.0, 360.0),
                ..Self::for_kind(FinishShadowKind::Echo)
            }),
            T::Glitch => Some(Self {
                color: effect.color,
                second: Some(effect.second),
                distance: (share(effect.distance) * 0.12 * em).clamp(0.0, 500.0),
                angle_deg: effect.angle_deg.clamp(-360.0, 360.0),
                ..Self::for_kind(FinishShadowKind::Split)
            }),
            _ => None,
        }
    }

    /// The initial values of `kind` (spec 121, «Valores iniciales»); the
    /// layered one has its three layers, near, middle and far.
    #[must_use]
    pub fn for_kind(kind: FinishShadowKind) -> Self {
        use FinishShadowKind as K;
        let (distance, blur, spread, opacity, angle, elevation, curve) = match kind {
            K::Soft | K::Layered => (12.0, 18.0, 0.0, 0.45, 45.0, 45.0, 0.0),
            K::Directional => (40.0, 12.0, 0.0, 0.45, 45.0, 35.0, 0.3),
            K::Glow => (0.0, 24.0, 8.0, 0.55, 0.0, 45.0, 0.0),
            K::Outline => (6.0, 0.0, 2.0, 0.65, 45.0, 45.0, 0.0),
            K::Gradient => (30.0, 10.0, 0.0, 0.55, 45.0, 45.0, 0.0),
            // Owner review: at 4 px under the element it did not show.
            K::Contact => (8.0, 12.0, 0.0, 0.6, 90.0, 45.0, 0.0),
            K::Inset => (6.0, 10.0, 0.0, 0.55, 225.0, 45.0, 0.0),
            K::InsetAndOuter | K::Cutout => (10.0, 14.0, 0.0, 0.55, 45.0, 45.0, 0.0),
            K::Halo => (0.0, 6.0, 12.0, 0.60, 0.0, 45.0, 0.0),
            K::Knockout => (12.0, 16.0, 0.0, 0.60, 45.0, 45.0, 0.0),
            K::Perspective => (60.0, 18.0, 0.6, 0.50, 90.0, 30.0, 0.0),
            K::Ambient => (0.0, 60.0, 20.0, 0.35, 0.0, 45.0, 0.0),
            K::Echo => (30.0, 0.0, 0.0, 1.0, 45.0, 45.0, 0.0),
            K::Split => (12.0, 0.0, 0.0, 0.9, 45.0, 45.0, 0.0),
        };
        let layers = if kind == K::Layered {
            let layer = |distance, blur, opacity| ShadowLayer {
                distance,
                blur,
                spread: 0.0,
                opacity,
                angle_deg: 45.0,
            };
            vec![
                layer(4.0, 4.0, 0.35),
                layer(12.0, 16.0, 0.25),
                layer(28.0, 40.0, 0.15),
            ]
        } else {
            Vec::new()
        };
        // «Distorsión»: magenta and cyan, the colours of a misaligned print.
        let (color, second) = if kind == K::Split {
            (
                Color::Srgb(Rgba::new(0.93, 0.18, 0.72, 1.0)),
                Some(Color::Srgb(Rgba::new(0.36, 0.92, 0.96, 1.0))),
            )
        } else {
            (Self::default().color, None)
        };
        Self {
            kind,
            color,
            second,
            opacity,
            blur,
            distance,
            spread,
            angle_deg: angle,
            elevation_deg: elevation,
            curve,
            layers,
            ..Self::default()
        }
    }
}

impl Default for ShadowFinish {
    /// «Sombra difusa» (spec 121, initial values).
    fn default() -> Self {
        Self {
            kind: FinishShadowKind::Soft,
            color: Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0)),
            opacity: 0.45,
            blur: 18.0,
            distance: 12.0,
            spread: 0.0,
            angle_deg: 45.0,
            elevation_deg: 45.0,
            curve: 0.0,
            layers: Vec::new(),
            blend: BlendMode::Normal,
            follows_artistic: false,
            second: None,
        }
    }
}

impl OutlineFinish {
    /// Its lengths `factor` times as long, inside their ranges.
    pub(crate) fn scale_lengths(&mut self, factor: f64) {
        self.width = (self.width * factor).clamp(0.5, 100.0);
        self.distance = (self.distance * factor).clamp(-200.0, 200.0);
        self.gap = (self.gap * factor).clamp(0.0, 100.0);
        self.dash = (self.dash * factor).clamp(1.0, 200.0);
        self.amplitude = (self.amplitude * factor).clamp(0.0, 100.0);
        self.wavelength = (self.wavelength * factor).clamp(2.0, 400.0);
        self.size = (self.size * factor).clamp(1.0, 200.0);
    }
}

impl FinishStack {
    /// Every length of the finishes that is in document px `factor` times
    /// as long, inside its range (spec 135): a design made larger or
    /// smaller keeps its shadows, outlines, edges and blurs in proportion.
    /// Shares of the element, angles and strengths stay.
    pub fn scale_lengths(&mut self, factor: f64) {
        if !(factor.is_finite() && factor > 0.0) {
            return;
        }
        if let Some(relief) = &mut self.relief {
            relief.width = (relief.width * factor).clamp(0.0, 200.0);
        }
        if let Some(texture) = &mut self.texture {
            texture.offset_x = (texture.offset_x * factor).clamp(-1000.0, 1000.0);
            texture.offset_y = (texture.offset_y * factor).clamp(-1000.0, 1000.0);
        }
        if let Some(artistic) = &mut self.artistic
            && !artistic.size_relative
        {
            artistic.outline_width = (artistic.outline_width * factor).clamp(0.0, 100.0);
            artistic.wave = (artistic.wave * factor).clamp(0.0, 200.0);
        }
        if let Some(shadow) = &mut self.shadow {
            shadow.blur = (shadow.blur * factor).clamp(0.0, 200.0);
            shadow.distance = (shadow.distance * factor).clamp(0.0, 500.0);
            shadow.spread = (shadow.spread * factor).clamp(0.0, 200.0);
            for layer in &mut shadow.layers {
                layer.blur = (layer.blur * factor).clamp(0.0, 200.0);
                layer.distance = (layer.distance * factor).clamp(0.0, 500.0);
                layer.spread = (layer.spread * factor).clamp(0.0, 200.0);
            }
        }
        if let Some(outline) = &mut self.outline {
            outline.scale_lengths(factor);
        }
        if let Some(people) = &mut self.people {
            for stroke in &mut people.strokes {
                stroke.line.scale_lengths(factor);
                stroke.grain = (stroke.grain * factor).clamp(8.0, 800.0);
            }
        }
        if let Some(blur) = &mut self.blur {
            if !matches!(blur.kind, BlurKind::Spin | BlurKind::Zoom) {
                blur.amount = (blur.amount * factor).clamp(0.0, 200.0);
            }
            blur.base = (blur.base * factor).clamp(0.0, 200.0).min(blur.amount);
        }
        if let Some(glass) = &mut self.glass {
            glass.distortion = (glass.distortion * factor).clamp(0.0, 100.0);
            glass.frost = (glass.frost * factor).clamp(0.0, 60.0);
            glass.edge_width = (glass.edge_width * factor).clamp(1.0, 200.0);
        }
        if let Some(reflection) = &mut self.reflection {
            reflection.scale_lengths(factor);
        }
    }

    /// No finish at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.relief.is_none()
            && self.texture.is_none()
            && self.artistic.is_none()
            && self.shadow.is_none()
            && self.outline.is_none()
            && self.people.is_none()
            && self.blur.is_none()
            && self.glass.is_none()
            && self.reflection.is_none()
            && self.fusion.is_none()
    }

    /// Whether a finish changes the surface (relief, texture or artistic):
    /// then the element is drawn flattened (spec 117, «Contrato de render»).
    #[must_use]
    pub fn has_surface(&self) -> bool {
        self.relief.is_some() || self.texture.is_some() || self.artistic.is_some()
    }

    /// Whether elements of `kind` take finishes in this version: shapes,
    /// texts, images and lines.
    #[must_use]
    pub fn supports(kind: &NodeKind) -> bool {
        matches!(
            kind,
            NodeKind::Shape(_) | NodeKind::Text(_) | NodeKind::Image(_) | NodeKind::Line(_)
        )
    }

    /// Whether this stack can be on an element of `kind`: a kind that takes
    /// finishes, and a photo for «Contorno de personas» (spec 125).
    #[must_use]
    pub fn fits(&self, kind: &NodeKind) -> bool {
        Self::supports(kind) && (self.people.is_none() || matches!(kind, NodeKind::Image(_)))
    }

    /// The assets the stack names: a texture image, brushes and paper.
    pub fn assets(&self) -> impl Iterator<Item = AssetRef> + '_ {
        let texture = self.texture.as_ref().and_then(|t| match t.source {
            TextureSource::Asset(asset) => Some(asset),
            TextureSource::Builtin(_) | TextureSource::Material(_) => None,
        });
        let artistic = self.artistic.as_ref();
        let brushes = artistic
            .into_iter()
            .flat_map(|a| [a.outline_brush, a.fill_brush])
            .filter_map(|brush| match brush {
                BrushSource::Asset(asset) => Some(asset),
                BrushSource::Builtin(_) => None,
            });
        let paper = artistic.and_then(|a| match a.paper {
            PaperSource::Asset(asset) => Some(asset),
            PaperSource::Builtin(_) => None,
        });
        let people = self.people.as_ref().map(|p| p.mask);
        texture
            .into_iter()
            .chain(brushes)
            .chain(paper)
            .chain(people)
    }

    /// The images its pixels come from: [`Self::assets`] and the images of a
    /// material, which come with the app and are in the content store, not
    /// in the asset table (spec 119).
    pub fn pixels(&self) -> impl Iterator<Item = AssetRef> + '_ {
        let material = self.texture.as_ref().and_then(|t| match t.source {
            TextureSource::Material(m) => Some(m),
            TextureSource::Builtin(_) | TextureSource::Asset(_) => None,
        });
        let images = material
            .into_iter()
            .flat_map(|m| std::iter::once(m.color()).chain(m.height()));
        let strokes = self.people.iter().flat_map(crate::PeopleOutline::textures);
        self.assets().chain(images).chain(strokes)
    }

    /// What is wrong with the stack on an element of `kind`, if anything;
    /// the assets are checked against the table elsewhere.
    #[must_use]
    pub fn problem(&self, kind: &NodeKind) -> Option<FinishProblem> {
        if self.is_empty() {
            return None;
        }
        if !self.fits(kind) {
            return Some(FinishProblem::UnsupportedNode);
        }
        self.value_problem()
    }

    /// What is wrong with the values of the stack, whatever element it is
    /// on: not finite, out of range or too many layers.
    #[must_use]
    pub fn value_problem(&self) -> Option<FinishProblem> {
        let problems = [
            self.relief.as_ref().and_then(ReliefFinish::problem),
            self.texture.as_ref().and_then(TextureFinish::problem),
            self.artistic.as_ref().and_then(ArtisticFinish::problem),
            self.shadow.as_ref().and_then(ShadowFinish::problem),
            self.outline.as_ref().and_then(OutlineFinish::problem),
            self.people.as_ref().and_then(crate::PeopleOutline::problem),
            self.blur.as_ref().and_then(BlurFinish::problem),
            self.glass.as_ref().and_then(GlassFinish::problem),
            self.reflection
                .as_ref()
                .and_then(|r| checked(&r.values(), &[])),
            self.fusion.as_ref().and_then(|f| {
                let (values, many) = f.values();
                checked(&values, &[]).or(many.then_some(FinishProblem::TooLarge))
            }),
        ];
        problems.into_iter().flatten().next()
    }
}

/// Checks a set of `(value, range)` pairs: a value that is not finite
/// first, then one out of its range; colours must be finite.
fn checked(values: &[(f64, (f64, f64))], colors: &[Option<Color>]) -> Option<FinishProblem> {
    let finite = values.iter().all(|(v, _)| v.is_finite())
        && colors.iter().all(|c| c.is_none_or(Color::is_finite));
    if !finite {
        return Some(FinishProblem::NotFinite);
    }
    values
        .iter()
        .any(|(v, (lo, hi))| v < lo || v > hi)
        .then_some(FinishProblem::OutOfRange)
}

const UNIT: (f64, f64) = (0.0, 1.0);
const TURN: (f64, f64) = (0.0, 360.0);
const SIGNED_TURN: (f64, f64) = (-360.0, 360.0);

impl ReliefFinish {
    fn problem(&self) -> Option<FinishProblem> {
        checked(
            &[
                (self.width, (0.0, 200.0)),
                (self.depth, (0.0, 100.0)),
                (self.light_azimuth_deg, TURN),
                (self.light_elevation_deg, (0.0, 90.0)),
                (self.intensity, UNIT),
                (self.softness, UNIT),
                (self.noise, UNIT),
            ],
            &[self.light_color, self.shade_color],
        )
    }
}

impl TextureFinish {
    fn problem(&self) -> Option<FinishProblem> {
        let corners = self
            .perspective
            .unwrap_or([TextureCorner { x: 0.0, y: 0.0 }; 4]);
        let mut values = vec![
            (self.scale, (0.05, 20.0)),
            (self.rotation_deg, TURN),
            (self.offset_x, (-1000.0, 1000.0)),
            (self.offset_y, (-1000.0, 1000.0)),
            (self.mix, UNIT),
            (self.light_azimuth_deg, TURN),
            (self.light_elevation_deg, (0.0, 90.0)),
            (self.depth, (0.0, 100.0)),
        ];
        values.extend(corners.iter().flat_map(|c| [(c.x, UNIT), (c.y, UNIT)]));
        if let Some(problem) = checked(&values, &[]) {
            return Some(problem);
        }
        // Four corners with no area cannot be mapped (shoelace formula).
        let area = self.perspective.map_or(1.0, |c| {
            (0..4)
                .map(|i| {
                    let (a, b) = (c[i], c[(i + 1) % 4]);
                    a.x * b.y - b.x * a.y
                })
                .sum::<f64>()
                .abs()
                / 2.0
        });
        (area <= 1e-9).then_some(FinishProblem::OutOfRange)
    }
}

impl ArtisticFinish {
    fn problem(&self) -> Option<FinishProblem> {
        let outline = match self.outline_color {
            OutlineColor::Fixed(color) => Some(color),
            OutlineColor::Object | OutlineColor::Darker => None,
        };
        checked(
            &[
                (self.intensity, UNIT),
                (self.outline_width, (0.0, 100.0)),
                (self.outline_hardness, UNIT),
                (self.fill_intensity, UNIT),
                (self.thinning, UNIT),
                (self.smear, UNIT),
                (self.wave, (0.0, 200.0)),
                (self.paper_strength, UNIT),
                (self.wave_strength, UNIT),
            ],
            &[outline],
        )
    }
}

impl ShadowFinish {
    fn problem(&self) -> Option<FinishProblem> {
        let own = checked(
            &[
                (self.opacity, UNIT),
                (self.blur, (0.0, 200.0)),
                (self.distance, (0.0, 500.0)),
                (self.spread, (0.0, 200.0)),
                (self.angle_deg, SIGNED_TURN),
                (self.elevation_deg, (5.0, 85.0)),
                (self.curve, UNIT),
            ],
            &[Some(self.color), self.second],
        );
        if own.is_some() {
            return own;
        }
        if self.layers.len() > Self::MAX_LAYERS {
            return Some(FinishProblem::TooLarge);
        }
        self.layers.iter().find_map(|layer| {
            checked(
                &[
                    (layer.distance, (0.0, 500.0)),
                    (layer.blur, (0.0, 200.0)),
                    (layer.spread, (0.0, 200.0)),
                    (layer.opacity, UNIT),
                    (layer.angle_deg, SIGNED_TURN),
                ],
                &[],
            )
        })
    }
}

#[cfg(test)]
mod scale_tests {
    use super::*;

    // Spec 135: the lengths of the finishes in px follow a design made
    // larger or smaller, inside their ranges; shares and angles stay.
    #[test]
    fn s135_17_the_lengths_of_the_finishes_scale() {
        let mut stack = FinishStack {
            shadow: Some(ShadowFinish {
                blur: 10.0,
                distance: 8.0,
                spread: 2.0,
                angle_deg: 45.0,
                opacity: 0.5,
                ..ShadowFinish::default()
            }),
            outline: Some(OutlineFinish {
                width: 4.0,
                dash: 12.0,
                ..OutlineFinish::default()
            }),
            glass: Some(GlassFinish {
                edge_width: 40.0,
                frost: 3.0,
                ..GlassFinish::default()
            }),
            blur: Some(BlurFinish {
                amount: 20.0,
                ..BlurFinish::default()
            }),
            ..FinishStack::default()
        };
        let before = stack.clone();
        stack.scale_lengths(2.0);
        let shadow = stack.shadow.as_ref().expect("shadow");
        assert_eq!(
            (shadow.blur, shadow.distance, shadow.spread),
            (20.0, 16.0, 4.0)
        );
        assert_eq!((shadow.angle_deg, shadow.opacity), (45.0, 0.5));
        let outline = stack.outline.as_ref().expect("outline");
        assert_eq!((outline.width, outline.dash), (8.0, 24.0));
        let glass = stack.glass.as_ref().expect("glass");
        assert_eq!((glass.edge_width, glass.frost), (80.0, 6.0));
        assert_eq!(stack.blur.as_ref().expect("blur").amount, 40.0);
        // Inside the ranges, whatever the factor.
        stack.scale_lengths(1000.0);
        assert_eq!(stack.shadow.as_ref().expect("shadow").blur, 200.0);
        assert_eq!(stack.outline.as_ref().expect("outline").width, 100.0);
        // A factor that is no factor changes nothing.
        let mut same = before.clone();
        same.scale_lengths(f64::NAN);
        same.scale_lengths(0.0);
        assert_eq!(same, before);
    }
}
