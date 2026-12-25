//! The path a text follows (spec 171).

use serde::{Deserialize, Serialize};

use crate::{ShapePath, ShapeStroke};

/// The path the lines of a text sit on, in the box of the text (spec 171).
/// The text owns it: it is not another element of the page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextPath {
    /// The path, in the unit box of the element. The letters follow its
    /// longest contour, in the direction it is drawn.
    pub path: ShapePath,
    /// How far along the path the text is moved, as a part of its length,
    /// in [`TextPath::SHIFT`].
    #[serde(default, skip_serializing_if = "is_zero")]
    pub shift: f64,
    /// How far from the path the letters sit, in hundredths of their size,
    /// in [`TextPath::LIFT`]; negative is across the path.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub lift: f64,
    /// Whether the text runs the other way, on the other side of the path.
    #[serde(default, skip_serializing_if = "is_false")]
    pub flip: bool,
    /// The line the path had, or is given, kept while it is not shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<ShapeStroke>,
    /// Whether the line is drawn under the letters.
    #[serde(default, skip_serializing_if = "is_false")]
    pub line_shown: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(v: &bool) -> bool {
    !*v
}

impl TextPath {
    pub const SHIFT: std::ops::RangeInclusive<f64> = -1.0..=1.0;
    pub const LIFT: std::ops::RangeInclusive<f64> = -300.0..=300.0;

    /// A text on `path`, right on it.
    #[must_use]
    pub fn new(path: ShapePath) -> Self {
        Self {
            path,
            shift: 0.0,
            lift: 0.0,
            flip: false,
            line: None,
            line_shown: false,
        }
    }

    /// The line to draw, if any.
    #[must_use]
    pub fn shown(&self) -> Option<&ShapeStroke> {
        self.line
            .as_ref()
            .filter(|line| self.line_shown && line.width > 0.0)
    }

    /// Whether every number is in its range and the path can be drawn.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        crate::validate::path_problem(&self.path).is_none()
            && self
                .path
                .coordinates()
                .all(|v| (ShapePath::MIN_COORDINATE..=ShapePath::MAX_COORDINATE).contains(&v))
            && Self::SHIFT.contains(&self.shift)
            && Self::LIFT.contains(&self.lift)
            && self.line.as_ref().is_none_or(|line| {
                line.color.is_finite()
                    && (0.0..=1.0).contains(&line.color.alpha())
                    && (0.0..=ShapeStroke::MAX_WIDTH).contains(&line.width)
                    && ShapeStroke::MARK_SIZE.contains(&line.mark_size)
            })
    }
}
