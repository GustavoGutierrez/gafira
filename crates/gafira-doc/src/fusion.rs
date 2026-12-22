//! «Fusión» (spec 160): where an element fades into what is under it, along
//! a line, around a circle or where a brush passed. One of the finishes of
//! spec 117; how its colours mix is the blend mode of the element.

use serde::{Deserialize, Serialize};

/// The shape of the transition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FusionKind {
    /// Whole at `from`, gone at `to`.
    #[default]
    Linear,
    /// Whole in the middle of the ellipse, gone at its edge.
    Radial,
    /// Whole but where the brush passed.
    Brush,
}

/// A stroke of the brush of «Fusión».
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FusionStroke {
    /// Its way, in the element's unit box.
    pub points: Vec<[f64; 2]>,
    /// The width of the brush, a share of the element's shorter side.
    pub size: f64,
    /// How much of the brush is at full strength from its middle, 0 to 1.
    pub hardness: f64,
    /// How much a pass takes or gives back, 0 to 1.
    pub strength: f64,
    /// Whether it brings the element back instead of hiding it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub restore: bool,
}

impl FusionStroke {
    /// The most points of a stroke.
    pub const MAX_POINTS: usize = 4096;
}

/// The transition of an element into what is under it (spec 160). Points
/// are in the element's unit box: 0,0 its top left, 1,1 its bottom right.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FusionFinish {
    pub kind: FusionKind,
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub center: [f64; 2],
    /// The radii of the ellipse, shares of the width and the height.
    pub radii: [f64; 2],
    pub angle_deg: f64,
    /// How wide the transition is: 0 a hard edge, 1 the whole way.
    pub softness: f64,
    /// Gone where it was whole, and whole where it was gone. The strokes
    /// are not turned over: they always do what the brush did.
    pub invert: bool,
    /// The strokes of the brush, over any kind, the oldest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub strokes: Vec<FusionStroke>,
}

impl Default for FusionFinish {
    fn default() -> Self {
        Self {
            kind: FusionKind::Linear,
            from: [0.35, 0.5],
            to: [0.95, 0.5],
            center: [0.5, 0.5],
            radii: [0.5, 0.5],
            angle_deg: 0.0,
            softness: 1.0,
            invert: false,
            strokes: Vec::new(),
        }
    }
}

/// A value and the least and the most it may be.
type Ranged = (f64, (f64, f64));

impl FusionFinish {
    /// The most strokes of the brush.
    pub const MAX_STROKES: usize = 512;

    /// Its values with their ranges, and whether it has too many strokes.
    pub(crate) fn values(&self) -> (Vec<Ranged>, bool) {
        let point = (-1.0, 2.0);
        let unit = (0.0, 1.0);
        let mut out = vec![
            (self.angle_deg, (-360.0, 360.0)),
            (self.softness, unit),
            (self.radii[0], (0.0, 4.0)),
            (self.radii[1], (0.0, 4.0)),
        ];
        for p in [self.from, self.to, self.center] {
            out.extend(p.map(|v| (v, point)));
        }
        let many = self.strokes.len() > Self::MAX_STROKES
            || self
                .strokes
                .iter()
                .any(|s| s.points.is_empty() || s.points.len() > FusionStroke::MAX_POINTS);
        for s in self.strokes.iter().take(Self::MAX_STROKES) {
            out.extend([
                (s.size, (0.001, 4.0)),
                (s.hardness, unit),
                (s.strength, unit),
            ]);
            // A stroke may leave the box a long way.
            let points = s.points.iter().take(FusionStroke::MAX_POINTS);
            out.extend(points.flatten().map(|v| (*v, (-100.0, 100.0))));
        }
        (out, many)
    }
}
