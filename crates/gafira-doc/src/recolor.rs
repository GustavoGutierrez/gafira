//! «Recolorear» (spec 161): a photo in the colours of a palette. Part of
//! the look of an image; its pixels do not change.

use gafira_color::Color;
use serde::{Deserialize, Serialize};

/// The palette a photo is brought to (spec 161).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImageRecolor {
    /// One to [`Self::MAX_COLORS`], in any order: the darkest goes to the
    /// shadows and the lightest to the lights.
    pub colors: Vec<Color>,
    /// The darkest to the lights instead.
    pub invert: bool,
    /// Each flat area takes one colour of the palette, not a mixture.
    pub exact: bool,
    /// How much of the light of the photo stays, 0 to 1.
    pub depth: f64,
    /// How much of it shows over the photo, 0 to 100.
    pub intensity: f64,
}

impl Default for ImageRecolor {
    /// Black and white.
    fn default() -> Self {
        Self {
            colors: vec![
                Color::Srgb(gafira_color::Rgba::new(0.0, 0.0, 0.0, 1.0)),
                Color::Srgb(gafira_color::Rgba::new(1.0, 1.0, 1.0, 1.0)),
            ],
            invert: false,
            exact: false,
            depth: 0.0,
            intensity: 100.0,
        }
    }
}

impl ImageRecolor {
    pub const MAX_COLORS: usize = 8;

    pub(crate) fn is_valid(&self) -> bool {
        (1..=Self::MAX_COLORS).contains(&self.colors.len())
            && self.colors.iter().all(|c| c.is_finite())
            && (0.0..=1.0).contains(&self.depth)
            && (0.0..=100.0).contains(&self.intensity)
    }
}
