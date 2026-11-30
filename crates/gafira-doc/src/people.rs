//! «Contorno de personas» (spec 125): decorative strokes along the
//! silhouettes of the people of a photo.
//!
//! A model finds the people once; what it found is kept as a mask, an
//! asset of the document, so the outline is drawn again, exported and
//! reopened without the model. Each pixel of the mask holds the person it
//! belongs to (1–255) or 0. The strokes reuse the lines of «Contorno»
//! (spec 123) and may take one of the stroke textures that come with the
//! app; changing a stroke never runs the model again.

use gafira_color::{Color, Rgba};
use serde::{Deserialize, Serialize};

use crate::finish::{FinishProblem, hex32};
use crate::{AssetRef, ContentHash, OutlineFinish, OutlineKind, OutlinePosition};

/// The people outlined on a photo and their strokes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PeopleOutline {
    /// The people found: an 8-bit grey PNG over the whole image (before any
    /// crop), each pixel the person it belongs to, 0 for none.
    pub mask: AssetRef,
    /// How many people the mask holds. 1–255.
    pub found: u32,
    /// The people outlined, by their number in the mask; none draws
    /// nothing.
    #[serde(default)]
    pub chosen: Vec<u8>,
    /// «Grupo»: one outline around the people together; otherwise one
    /// around each («Individual»).
    #[serde(default)]
    pub together: bool,
    /// The strokes, inner first. 1–[`Self::MAX_STROKES`].
    pub strokes: Vec<PeopleStroke>,
}

/// One stroke around the people: a line of «Contorno» and its texture.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PeopleStroke {
    /// The line: its kind, colour, «Grosor» (`width`), «Separación»
    /// (`distance`) and «Espaciado» (`dash`), in document units.
    pub line: OutlineFinish,
    /// The texture of the stroke; none for flat ink.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<StrokeMaterial>,
    /// The side of one tile of the texture, in document units. 8–800.
    #[serde(default = "default_grain")]
    pub grain: f64,
    /// What the stroke is made of: ink, torn paper or a wool yarn.
    #[serde(default, skip_serializing_if = "StrokeLook::is_flat")]
    pub look: StrokeLook,
}

/// What a stroke is made of (spec 125). Torn paper and yarn are drawn by
/// Gafira along the band of the line; they take its colour, «Grosor» and
/// «Separación», not its kind or texture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StrokeLook {
    /// The line, flat or with a texture.
    #[default]
    Flat,
    /// A strip of paper with torn, fibrous edges.
    TornPaper,
    /// A twisted wool yarn.
    Yarn,
}

impl StrokeLook {
    #[must_use]
    pub fn is_flat(&self) -> bool {
        *self == Self::Flat
    }

    /// The stem of the file of its image in `assets/textures/`.
    pub const YARN_STEM: &'static str = "stroke_yarn";

    /// The image it is drawn with, which comes with the app: the photo of a
    /// yarn, laid along the line (spec 125).
    #[must_use]
    pub const fn image(self) -> Option<AssetRef> {
        match self {
            Self::Yarn => Some(AssetRef::new(ContentHash(hex32(
                "bd933ec41b95e262e275fa124277ed11306affbc77151ea6da90c37f1b5979a3",
            )))),
            Self::Flat | Self::TornPaper => None,
        }
    }
}

const fn default_grain() -> f64 {
    120.0
}

/// The stroke textures that come with the app (spec 125): grey images
/// where white is pigment, repeated along the stroke.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StrokeMaterial {
    Chalk,
    Crayon,
    Wool,
    Cotton,
    DryBrush,
    SpeckledInk,
    FineChalk,
    BrokenChalk,
}

impl StrokeMaterial {
    pub const ALL: [Self; 8] = [
        Self::Chalk,
        Self::Crayon,
        Self::Wool,
        Self::Cotton,
        Self::DryBrush,
        Self::SpeckledInk,
        Self::FineChalk,
        Self::BrokenChalk,
    ];

    /// The stem of its file in `assets/textures/`.
    #[must_use]
    pub const fn stem(self) -> &'static str {
        match self {
            Self::Chalk => "stroke_chalk",
            Self::Crayon => "stroke_crayon",
            Self::Wool => "stroke_wool",
            Self::Cotton => "stroke_cotton",
            Self::DryBrush => "stroke_dry_brush",
            Self::SpeckledInk => "stroke_speckled_ink",
            Self::FineChalk => "stroke_fine_chalk",
            Self::BrokenChalk => "stroke_broken_chalk",
        }
    }

    /// The BLAKE3 hash of its file.
    const fn hash(self) -> &'static str {
        match self {
            Self::Chalk => "1a162ead8d91614ff96769a57ade8200b0cb59cbc0f61b10d1397771bbdf89cc",
            Self::Crayon => "cd1d76b4b36fccc5d3a9707da381730a634968eea7ce2afd43a12e8072b38afd",
            Self::Wool => "366cd1a918061b65967273af6254ae1dd3769587610f9f822b3d4b68991c6379",
            Self::Cotton => "f678d819127493e37c791ce82d8f61e71ea32d566cc84ec73aa332a2ce79de5b",
            Self::DryBrush => "b03ccf390400c89a2283ad982e37368001c24478f3a2b68a9885170ca040d1a7",
            Self::SpeckledInk => "d90eff84689cbf315805ad03bdbbe2625dc0c7583e543b38f62e163f10af63da",
            Self::FineChalk => "e9196e24722855bb0b7b263aa2bd4a5e6e24e12869d901516ab2d1dec272a419",
            Self::BrokenChalk => "78c3323e1255ff9e24e4b6df995f21e60805fe60e13a60da0ab8a755b29c4020",
        }
    }

    /// Its image in the content store, put there when the app starts.
    #[must_use]
    pub const fn image(self) -> AssetRef {
        AssetRef::new(ContentHash(hex32(self.hash())))
    }
}

/// The styles of the panel (spec 125 §6.3): each one a set of strokes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeopleStyle {
    Solid,
    Dotted,
    Dashed,
    Chalk,
    Double,
    Crayon,
    Wool,
    Cotton,
    DryBrush,
    SpeckledInk,
    FineChalk,
    BrokenChalk,
    /// «Papel rasgado».
    TornPaper,
    /// «Hilo de lana».
    Yarn,
}

const WHITE: Color = Color::Srgb(Rgba::new(1.0, 1.0, 1.0, 1.0));
const PINK: Color = Color::Srgb(Rgba::new(0.957, 0.561, 0.722, 1.0));
const PAPER: Color = Color::Srgb(Rgba::new(0.97, 0.965, 0.95, 1.0));
const LILAC: Color = Color::Srgb(Rgba::new(0.78, 0.67, 0.91, 1.0));

impl PeopleStyle {
    /// In the order of the panel.
    pub const ALL: [Self; 14] = [
        Self::Chalk,
        Self::Double,
        Self::TornPaper,
        Self::Yarn,
        Self::Solid,
        Self::Dotted,
        Self::Dashed,
        Self::Crayon,
        Self::Wool,
        Self::Cotton,
        Self::DryBrush,
        Self::SpeckledInk,
        Self::FineChalk,
        Self::BrokenChalk,
    ];

    /// The strokes it starts with.
    #[must_use]
    pub fn strokes(self) -> Vec<PeopleStroke> {
        let line = |kind: OutlineKind, color: Color, width: f64, distance: f64| OutlineFinish {
            kind,
            color,
            width,
            distance,
            position: OutlinePosition::Outside,
            ..OutlineFinish::for_kind(kind)
        };
        let textured = |material: StrokeMaterial, color: Color| PeopleStroke {
            line: line(OutlineKind::Solid, color, 8.0, 14.0),
            material: Some(material),
            grain: default_grain(),
            look: StrokeLook::Flat,
        };
        let flat = |line: OutlineFinish| PeopleStroke {
            line,
            material: None,
            grain: default_grain(),
            look: StrokeLook::Flat,
        };
        let made = |look: StrokeLook, color: Color, width: f64, distance: f64| PeopleStroke {
            line: line(OutlineKind::Solid, color, width, distance),
            material: None,
            grain: default_grain(),
            look,
        };
        match self {
            Self::Solid => vec![flat(line(OutlineKind::Solid, WHITE, 6.0, 12.0))],
            Self::Dotted => vec![flat(OutlineFinish {
                dash: 14.0,
                ..line(OutlineKind::Dotted, WHITE, 6.0, 12.0)
            })],
            Self::Dashed => vec![flat(OutlineFinish {
                dash: 18.0,
                ..line(OutlineKind::Dashed, WHITE, 5.0, 12.0)
            })],
            Self::Chalk => vec![textured(StrokeMaterial::Chalk, WHITE)],
            Self::Double => vec![
                PeopleStroke {
                    line: line(OutlineKind::Solid, PINK, 12.0, 2.0),
                    material: Some(StrokeMaterial::Crayon),
                    grain: default_grain(),
                    look: StrokeLook::Flat,
                },
                PeopleStroke {
                    line: line(OutlineKind::Solid, WHITE, 3.0, 26.0),
                    material: Some(StrokeMaterial::FineChalk),
                    grain: default_grain(),
                    look: StrokeLook::Flat,
                },
            ],
            Self::TornPaper => vec![made(StrokeLook::TornPaper, PAPER, 24.0, 4.0)],
            Self::Yarn => vec![made(StrokeLook::Yarn, LILAC, 22.0, 6.0)],
            Self::Crayon => vec![textured(StrokeMaterial::Crayon, PINK)],
            Self::Wool => vec![textured(StrokeMaterial::Wool, WHITE)],
            Self::Cotton => vec![textured(StrokeMaterial::Cotton, WHITE)],
            Self::DryBrush => vec![textured(StrokeMaterial::DryBrush, WHITE)],
            Self::SpeckledInk => vec![textured(StrokeMaterial::SpeckledInk, WHITE)],
            Self::FineChalk => vec![textured(StrokeMaterial::FineChalk, WHITE)],
            Self::BrokenChalk => vec![textured(StrokeMaterial::BrokenChalk, WHITE)],
        }
    }

    /// The key of its name in the catalogues.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Solid => "people.style_solid",
            Self::Dotted => "people.style_dotted",
            Self::Dashed => "people.style_dashed",
            Self::Chalk => "people.style_chalk",
            Self::Double => "people.style_double",
            Self::Crayon => "people.style_crayon",
            Self::Wool => "people.style_wool",
            Self::Cotton => "people.style_cotton",
            Self::DryBrush => "people.style_dry_brush",
            Self::SpeckledInk => "people.style_speckled_ink",
            Self::FineChalk => "people.style_fine_chalk",
            Self::BrokenChalk => "people.style_broken_chalk",
            Self::TornPaper => "people.style_torn_paper",
            Self::Yarn => "people.style_yarn",
        }
    }

    /// The style whose strokes `strokes` are, ignoring colours and sizes.
    #[must_use]
    pub fn of(strokes: &[PeopleStroke]) -> Option<Self> {
        type Shape = (OutlineKind, Option<StrokeMaterial>, StrokeLook);
        let shape = |s: &[PeopleStroke]| -> Vec<Shape> {
            s.iter()
                .map(|s| (s.line.kind, s.material, s.look))
                .collect()
        };
        let own = shape(strokes);
        Self::ALL.into_iter().find(|s| shape(&s.strokes()) == own)
    }
}

impl PeopleOutline {
    /// The most strokes («Doble»).
    pub const MAX_STROKES: usize = 2;

    /// The outline of the `found` people of `mask`: all of them, apart, in
    /// chalk.
    #[must_use]
    pub fn new(mask: AssetRef, found: u32) -> Self {
        let found = found.min(255);
        Self {
            mask,
            found,
            // At most 255: the cast is exact.
            chosen: (1..=found).map(|n| n as u8).collect(),
            together: false,
            strokes: PeopleStyle::Chalk.strokes(),
        }
    }

    /// The images of the textures it uses, which come with the app.
    pub fn textures(&self) -> impl Iterator<Item = AssetRef> + '_ {
        let mut seen: Vec<AssetRef> = Vec::new();
        self.strokes.iter().filter_map(move |s| {
            let image = s.look.image().or(s.material.map(StrokeMaterial::image))?;
            (!seen.contains(&image)).then(|| {
                seen.push(image);
                image
            })
        })
    }

    /// What is wrong with it, if anything; the mask is checked against the
    /// asset table elsewhere.
    #[must_use]
    pub fn problem(&self) -> Option<FinishProblem> {
        for stroke in &self.strokes {
            if !stroke.grain.is_finite() {
                return Some(FinishProblem::NotFinite);
            }
            if let Some(problem) = stroke.line.problem() {
                return Some(problem);
            }
        }
        if self.strokes.len() > Self::MAX_STROKES {
            return Some(FinishProblem::TooLarge);
        }
        let mut seen = [false; 256];
        let chosen_ok = self.chosen.iter().all(|&n| {
            let fresh = !seen[usize::from(n)];
            seen[usize::from(n)] = true;
            n >= 1 && u32::from(n) <= self.found && fresh
        });
        let ok = (1..=255).contains(&self.found)
            && chosen_ok
            && !self.strokes.is_empty()
            && self
                .strokes
                .iter()
                .all(|s| (8.0..=800.0).contains(&s.grain));
        (!ok).then_some(FinishProblem::OutOfRange)
    }
}
