//! How a page takes the place of the one before it (spec 172).

use gafira_color::Color;
use serde::{Deserialize, Serialize};

use crate::{PageField, PageLayoutError};

/// What the change of page looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionKind {
    /// One page fades into the other.
    Dissolve,
    /// The new page pushes the old one out.
    Slide,
    /// The new page shows in a growing circle.
    Circle,
    /// Bands of colour sweep the page and leave the new one behind.
    Colors,
    /// An edge sweeps the page and leaves the new one behind.
    Line,
    /// What both pages have goes from one place to the other.
    Match,
    /// The pages stream by with a trail.
    Flow,
    /// The new page comes to rest on top of the old one.
    Stack,
    /// The new page swings in round a corner.
    Swing,
    /// One page comes closer and gives way to the other.
    Zoom,
    /// The new one shows between slats that open.
    Blinds,
}

impl TransitionKind {
    /// Every kind, in the order they are offered.
    pub const ALL: [Self; 11] = [
        Self::Dissolve,
        Self::Slide,
        Self::Circle,
        Self::Colors,
        Self::Line,
        Self::Match,
        Self::Flow,
        Self::Stack,
        Self::Swing,
        Self::Zoom,
        Self::Blinds,
    ];

    /// The directions it can take, in the order they are offered; none for a
    /// kind that has no direction.
    #[must_use]
    pub fn directions(self) -> &'static [TransitionDirection] {
        use TransitionDirection as D;
        match self {
            Self::Dissolve | Self::Match => &[],
            Self::Circle | Self::Zoom => &[D::In, D::Out],
            Self::Slide | Self::Flow | Self::Stack | Self::Blinds => {
                &[D::Left, D::Right, D::Up, D::Down]
            }
            Self::Colors | Self::Line => &[
                D::Left,
                D::Right,
                D::Up,
                D::Down,
                D::UpLeft,
                D::UpRight,
                D::DownRight,
                D::DownLeft,
            ],
            Self::Swing => &[D::Clockwise, D::Counterclockwise],
        }
    }

    /// The direction it is first given.
    #[must_use]
    pub fn first_direction(self) -> TransitionDirection {
        match self {
            Self::Stack => TransitionDirection::Down,
            Self::Circle => TransitionDirection::Out,
            _ => self.directions().first().copied().unwrap_or_default(),
        }
    }
}

/// Where a transition moves to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionDirection {
    /// To the left.
    #[default]
    Left,
    /// To the right.
    Right,
    /// Upwards.
    Up,
    /// Downwards.
    Down,
    /// Up and to the left.
    UpLeft,
    /// Up and to the right.
    UpRight,
    /// Down and to the right.
    DownRight,
    /// Down and to the left.
    DownLeft,
    /// Towards the centre.
    In,
    /// From the centre.
    Out,
    /// Turning as the hands of a clock.
    Clockwise,
    /// Turning against them.
    Counterclockwise,
}

/// The corner a page swings round.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionCorner {
    /// The top left one.
    TopLeft,
    /// The top right one.
    TopRight,
    /// The bottom left one.
    #[default]
    BottomLeft,
    /// The bottom right one.
    BottomRight,
}

impl TransitionCorner {
    /// Every corner, in the order they are offered.
    pub const ALL: [Self; 4] = [
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl TransitionDirection {
    /// Every direction, in the order they are offered.
    pub const ALL: [Self; 12] = [
        Self::Left,
        Self::Right,
        Self::Up,
        Self::Down,
        Self::UpLeft,
        Self::UpRight,
        Self::DownRight,
        Self::DownLeft,
        Self::In,
        Self::Out,
        Self::Clockwise,
        Self::Counterclockwise,
    ];

    /// Across and down, each -1, 0 or 1; nowhere for the centre and a turn.
    #[must_use]
    pub fn step(self) -> (f32, f32) {
        match self {
            Self::Left => (-1.0, 0.0),
            Self::Right => (1.0, 0.0),
            Self::Up => (0.0, -1.0),
            Self::Down => (0.0, 1.0),
            Self::UpLeft => (-1.0, -1.0),
            Self::UpRight => (1.0, -1.0),
            Self::DownRight => (1.0, 1.0),
            Self::DownLeft => (-1.0, 1.0),
            Self::In | Self::Out | Self::Clockwise | Self::Counterclockwise => (0.0, 0.0),
        }
    }
}

/// The transition with which a page comes in.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PageTransition {
    /// What it looks like.
    pub kind: TransitionKind,
    /// Where it moves to; nothing for a kind without a direction.
    #[serde(default)]
    pub direction: TransitionDirection,
    /// How long it lasts, in seconds.
    #[serde(default = "default_seconds")]
    pub seconds: f64,
    /// The bands of «Colors», the first to pass first; `None` takes them
    /// from the page. Written only when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colors: Option<[Color; 4]>,
    /// What «Swing» goes round. Written only when it is not the first one.
    #[serde(default, skip_serializing_if = "TransitionCorner::is_default")]
    pub corner: TransitionCorner,
}

fn default_seconds() -> f64 {
    PageTransition::DEFAULT_SECONDS
}

impl PageTransition {
    /// The shortest one, in seconds.
    pub const MIN_SECONDS: f64 = 0.1;
    /// The longest one, in seconds.
    pub const MAX_SECONDS: f64 = 3.0;
    /// How long a new one lasts, in seconds.
    pub const DEFAULT_SECONDS: f64 = 0.5;

    /// One of `kind` as it is first given.
    #[must_use]
    pub fn new(kind: TransitionKind) -> Self {
        Self {
            kind,
            direction: kind.first_direction(),
            seconds: Self::DEFAULT_SECONDS,
            colors: None,
            corner: TransitionCorner::default(),
        }
    }

    /// The direction it moves in: its own, or the first of its kind when that
    /// one does not take it.
    #[must_use]
    pub fn way(&self) -> TransitionDirection {
        let ways = self.kind.directions();
        if ways.contains(&self.direction) {
            self.direction
        } else {
            self.kind.first_direction()
        }
    }

    /// The same one as `kind`: how long it lasts and its colours stay, and
    /// its direction where the new kind takes it.
    #[must_use]
    pub fn turned_into(self, kind: TransitionKind) -> Self {
        let mut out = Self { kind, ..self };
        out.direction = out.way();
        out
    }

    /// Checks the duration; nothing is changed.
    ///
    /// # Errors
    /// [`PageLayoutError`] when it is not a number or out of its range.
    pub fn check(&self) -> Result<(), PageLayoutError> {
        let field = PageField::TransitionSeconds;
        if !self.seconds.is_finite() {
            return Err(PageLayoutError::NonFinite { field });
        }
        if !(Self::MIN_SECONDS..=Self::MAX_SECONDS).contains(&self.seconds) {
            return Err(PageLayoutError::OutOfRange {
                field,
                value: self.seconds,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use gafira_geom::{Length, Unit};

    use super::*;
    use crate::{Dpi, Page, PageId, PageSize};

    fn page() -> Page {
        let side = Length::new(100.0, Unit::Px);
        let size = PageSize {
            width: side,
            height: side,
        };
        Page::new(PageId::new(1), String::new(), size)
    }

    #[test]
    fn s172_09_a_page_without_one_is_written_as_before() {
        let mut page = page();
        assert!(!serde_json::to_string(&page).unwrap().contains("transition"));
        for kind in TransitionKind::ALL {
            page.transition = Some(PageTransition::new(kind));
            let json = serde_json::to_string(&page).unwrap();
            assert_eq!(serde_json::from_str::<Page>(&json).unwrap(), page);
        }
        let short: PageTransition = serde_json::from_str(r#"{"kind":"slide"}"#).unwrap();
        assert_eq!(short, PageTransition::new(TransitionKind::Slide));
    }

    #[test]
    fn s172_06_each_kind_keeps_to_its_own_directions() {
        use TransitionDirection as D;
        use TransitionKind as K;
        let corner = PageTransition {
            direction: D::UpLeft,
            seconds: 1.5,
            ..PageTransition::new(K::Colors)
        };
        assert_eq!(corner.way(), D::UpLeft);
        let flow = corner.turned_into(K::Flow);
        assert_eq!((flow.direction, flow.seconds), (D::Left, 1.5));
        assert_eq!(corner.turned_into(K::Line).direction, D::UpLeft);
        assert_eq!(corner.turned_into(K::Circle).direction, D::Out);
        assert!(K::Dissolve.directions().is_empty());
    }

    #[test]
    fn s172_09_a_wrong_duration_is_refused() {
        let mut page = page();
        for (seconds, good) in [
            (0.1, true),
            (3.0, true),
            (0.09, false),
            (3.1, false),
            (-1.0, false),
            (f64::NAN, false),
            (f64::INFINITY, false),
        ] {
            page.transition = Some(PageTransition {
                seconds,
                ..PageTransition::new(TransitionKind::Dissolve)
            });
            assert_eq!(page.check_layout(Dpi::new(96)).is_ok(), good, "{seconds}");
        }
    }
}
