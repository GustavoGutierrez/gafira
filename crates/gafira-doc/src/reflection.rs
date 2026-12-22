//! «Reflejo» (spec 158): the element mirrored at the edge of what it shows,
//! fading as it goes away. One of the finishes of spec 117.

use serde::{Deserialize, Serialize};

/// The side of the page the reflection falls to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReflectionSide {
    #[default]
    Below,
    Above,
    Left,
    Right,
}

impl ReflectionSide {
    /// Every side, in the order they are offered.
    pub const ALL: [Self; 4] = [Self::Below, Self::Above, Self::Left, Self::Right];
}

/// The reflection of an element (spec 158).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReflectionFinish {
    pub side: ReflectionSide,
    /// How much of the element is mirrored, 0.05 to 1.
    pub length: f64,
    /// How strong it is where it touches the element, 0 to 1.
    pub opacity: f64,
    /// How much of that is lost at its end: 0 none, 1 all.
    pub fade: f64,
    /// Between the element and its reflection, in px; negative overlaps.
    pub gap: f64,
    /// The softness at its far end, a radius in px; sharp at the contact.
    pub blur: f64,
    /// The waves of water, 0 to 1, larger with the distance.
    pub ripple: f64,
}

impl Default for ReflectionFinish {
    /// «Suelo brillante».
    fn default() -> Self {
        Self {
            side: ReflectionSide::Below,
            length: 0.5,
            opacity: 0.5,
            fade: 1.0,
            gap: 0.0,
            blur: 0.0,
            ripple: 0.0,
        }
    }
}

impl ReflectionFinish {
    pub const MIN_LENGTH: f64 = 0.05;
    pub const MAX_GAP: f64 = 200.0;
    pub const MAX_BLUR: f64 = 60.0;

    /// Its values with their ranges.
    pub(crate) fn values(&self) -> [(f64, (f64, f64)); 6] {
        [
            (self.length, (Self::MIN_LENGTH, 1.0)),
            (self.opacity, (0.0, 1.0)),
            (self.fade, (0.0, 1.0)),
            (self.gap, (-Self::MAX_GAP, Self::MAX_GAP)),
            (self.blur, (0.0, Self::MAX_BLUR)),
            (self.ripple, (0.0, 1.0)),
        ]
    }

    pub(crate) fn scale_lengths(&mut self, factor: f64) {
        self.gap = (self.gap * factor).clamp(-Self::MAX_GAP, Self::MAX_GAP);
        self.blur = (self.blur * factor).clamp(0.0, Self::MAX_BLUR);
    }
}
