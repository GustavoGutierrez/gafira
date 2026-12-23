//! The background of a page (spec 069): a colour, a gradient, a pattern of
//! two colours or an image, under every element of the page.

use gafira_color::Color;
use serde::{Deserialize, Serialize};

use crate::timeline::AssetRef;

/// The patterns a background repeats (spec 069).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatternKind {
    Dots,
    Grid,
    Stripes,
    Checks,
    Zigzag,
    Crosses,
    /// Paper patterns (spec 069, owner request): bricks, a grid with
    /// diagonals, hexagons, isometric (±30°), diamonds (±45°) and
    /// triangles.
    Bricks,
    GridDiagonal,
    Hexagons,
    Isometric,
    Diamonds,
    Triangles,
    /// Bricks twice the size, and a fine grid (quadrille).
    BricksLarge,
    GridFine,
}

impl PatternKind {
    pub const ALL: [Self; 14] = [
        Self::Dots,
        Self::Grid,
        Self::Stripes,
        Self::Checks,
        Self::Zigzag,
        Self::Crosses,
        Self::Bricks,
        Self::GridDiagonal,
        Self::Hexagons,
        Self::Isometric,
        Self::Diamonds,
        Self::Triangles,
        Self::BricksLarge,
        Self::GridFine,
    ];
}

/// A pattern that fills a shape (spec 149, S149-01): drawn over its fill,
/// in a colour or a gradient, cells of `cell` px.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShapePattern {
    pub kind: PatternKind,
    /// The colour of the pattern.
    pub color: Color,
    /// A gradient that paints the pattern instead of `color`, over the box
    /// of the shape as its fill's is. Written only when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gradient: Option<crate::Gradient>,
    /// The size of a cell in px of the shape.
    #[serde(default = "default_cell")]
    pub cell: f64,
    /// The box it is laid out over, `[x, y, w, h]` in px from the corner of
    /// the shape's own: a piece cut from a shape keeps the pattern where it
    /// was (spec 169). Written only when it is not the shape's box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over: Option<[f64; 4]>,
}

fn default_cell() -> f64 {
    ShapePattern::DEFAULT_CELL
}

impl ShapePattern {
    /// The cell of the page backgrounds.
    pub const DEFAULT_CELL: f64 = 32.0;
    pub const MIN_CELL: f64 = 4.0;
    pub const MAX_CELL: f64 = 256.0;
    /// The most cells a shape is drawn with (S149-04).
    pub const MAX_CELLS: usize = 4096;

    /// `kind` in `color`, cells of the default size.
    #[must_use]
    pub const fn new(kind: PatternKind, color: Color) -> Self {
        Self {
            kind,
            color,
            gradient: None,
            cell: Self::DEFAULT_CELL,
            over: None,
        }
    }

    /// Whether it can be drawn (S149-02): a finite colour, a valid
    /// gradient and a cell in its range.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.color.is_finite()
            && self.gradient.as_ref().is_none_or(|g| g.problem().is_none())
            && (Self::MIN_CELL..=Self::MAX_CELL).contains(&self.cell)
            && self.over.is_none_or(|[x, y, w, h]| {
                [x, y, w, h].iter().all(|v| v.abs() <= 1e6) && w >= 0.0 && h >= 0.0
            })
    }

    /// The cell it is drawn with in a box of `w` × `h` px (S149-04): its
    /// own, or larger so the box holds at most [`Self::MAX_CELLS`].
    #[must_use]
    pub fn drawn_cell(&self, w: f64, h: f64) -> f64 {
        let (w, h) = self.over.map_or((w, h), |[_, _, w, h]| (w, h));
        let area = (w * h).abs();
        let least = if area.is_finite() {
            (area / Self::MAX_CELLS as f64).sqrt()
        } else {
            Self::MAX_CELL
        };
        self.cell.max(least)
    }
}

/// How a background image covers its page (spec 069).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundFit {
    /// «Rellenar»: covers the page; what overflows is cut.
    #[default]
    Fill,
    /// «Encajar»: the whole image shows, centred.
    Fit,
    /// «Mosaico»: repeated at its own size from the top left corner.
    Tile,
}

/// The background of a page (spec 069).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageBackground {
    Solid(Color),
    Gradient(crate::Gradient),
    Pattern {
        kind: PatternKind,
        color: Color,
        back: Color,
    },
    Image {
        asset: AssetRef,
        natural: (u32, u32),
        #[serde(default)]
        fit: BackgroundFit,
    },
}

impl PageBackground {
    /// Whether its numbers can be drawn: finite colours, a valid gradient,
    /// an image of some size. Whether the image is in the asset table is
    /// checked with the document (P7).
    #[must_use]
    pub fn is_valid(&self) -> bool {
        match self {
            Self::Solid(color) => color.is_finite(),
            Self::Gradient(gradient) => gradient.problem().is_none(),
            Self::Pattern { color, back, .. } => color.is_finite() && back.is_finite(),
            Self::Image { natural, .. } => natural.0 > 0 && natural.1 > 0,
        }
    }

    /// The asset an image background shows.
    #[must_use]
    pub fn asset(&self) -> Option<AssetRef> {
        match self {
            Self::Image { asset, .. } => Some(*asset),
            _ => None,
        }
    }
}
