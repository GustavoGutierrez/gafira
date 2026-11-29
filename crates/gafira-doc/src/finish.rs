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

use crate::{AssetRef, BlendMode, NodeKind};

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
    /// More shadow layers than [`ShadowFinish::MAX_LAYERS`].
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

impl Default for ArtisticFinish {
    /// «Lápiz» (spec 120, initial values).
    fn default() -> Self {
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
}

impl ShadowFinish {
    pub const MAX_LAYERS: usize = 3;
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
        }
    }
}

impl FinishStack {
    /// No finish at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.relief.is_none()
            && self.texture.is_none()
            && self.artistic.is_none()
            && self.shadow.is_none()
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

    /// The assets the stack names: a texture image, brushes and paper.
    pub fn assets(&self) -> impl Iterator<Item = AssetRef> + '_ {
        let texture = self.texture.as_ref().and_then(|t| match t.source {
            TextureSource::Asset(asset) => Some(asset),
            TextureSource::Builtin(_) => None,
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
        texture.into_iter().chain(brushes).chain(paper)
    }

    /// What is wrong with the stack on an element of `kind`, if anything;
    /// the assets are checked against the table elsewhere.
    #[must_use]
    pub fn problem(&self, kind: &NodeKind) -> Option<FinishProblem> {
        if self.is_empty() {
            return None;
        }
        if !Self::supports(kind) {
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
            &[Some(self.color)],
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
