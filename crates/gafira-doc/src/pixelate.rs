//! «Pixelado» (spec 159): a photo as large cells of one colour each. Part
//! of the look of an image; its pixels do not change.

use gafira_color::Color;
use serde::{Deserialize, Serialize};

/// The figure of a cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PixelShape {
    #[default]
    Square,
    Circle,
    Diamond,
    Hexagon,
}

impl PixelShape {
    /// Every figure, in the order they are offered.
    pub const ALL: [Self; 4] = [Self::Square, Self::Circle, Self::Diamond, Self::Hexagon];
}

/// How a photo is turned into cells (spec 159).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImagePixelate {
    pub shape: PixelShape,
    /// The side of a cell, a share of the longer side of the whole photo,
    /// so the cells are the same at any resolution.
    pub size: f64,
    /// The room between cells, a share of a cell, 0 to [`Self::MAX_GAP`].
    pub gap: f64,
    /// What shows between the cells; none leaves it transparent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<Color>,
    /// The most colours, 2 to 64; 0 keeps them all.
    pub colors: u32,
    /// How much the limited colours are mixed in a regular pattern, 0 to 1.
    pub dither: f64,
    /// How much of the cells shows over the photo, 0 to 100.
    pub intensity: f64,
}

impl Default for ImagePixelate {
    /// «Clásico».
    fn default() -> Self {
        Self {
            shape: PixelShape::Square,
            size: 0.02,
            gap: 0.0,
            background: None,
            colors: 0,
            dither: 0.0,
            intensity: 100.0,
        }
    }
}

impl ImagePixelate {
    pub const MIN_SIZE: f64 = 0.002;
    pub const MAX_SIZE: f64 = 0.2;
    pub const MAX_GAP: f64 = 0.6;
    pub const MAX_COLORS: u32 = 64;

    pub(crate) fn is_valid(&self) -> bool {
        (Self::MIN_SIZE..=Self::MAX_SIZE).contains(&self.size)
            && (0.0..=Self::MAX_GAP).contains(&self.gap)
            && (0.0..=1.0).contains(&self.dither)
            && (0.0..=100.0).contains(&self.intensity)
            && (self.colors == 0 || (2..=Self::MAX_COLORS).contains(&self.colors))
            && self
                .background
                .is_none_or(|c| c.is_finite() && (0.0..=1.0).contains(&c.alpha()))
    }
}
