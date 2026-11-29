//! «Perspectiva» of a texture on the canvas (spec 119): four corners in the
//! local box of the element, from 0 to 1, that the hands move one at a
//! time. A corner that would cross the others, or leave the four with no
//! area, does not move: the texture stays readable.

use gafira_doc::{NodeId, PageId, TextureCorner, TextureFinish};

/// The corners with no perspective: the box of the element, clockwise from
/// the upper left.
pub(crate) const IDENTITY: [TextureCorner; 4] = [
    TextureCorner { x: 0.0, y: 0.0 },
    TextureCorner { x: 1.0, y: 0.0 },
    TextureCorner { x: 1.0, y: 1.0 },
    TextureCorner { x: 0.0, y: 1.0 },
];

/// The smallest area the four corners may cover, of the unit square.
const LEAST_AREA: f64 = 0.01;

/// The corners `texture` is drawn with.
pub(crate) fn corners(texture: &TextureFinish) -> [TextureCorner; 4] {
    texture.perspective.unwrap_or(IDENTITY)
}

/// Whether the four corners make a convex quad with some area, in either
/// turning sense: what a homography maps without folding.
pub(crate) fn is_sound(c: &[TextureCorner; 4]) -> bool {
    let cross = |a: TextureCorner, b: TextureCorner, o: TextureCorner| {
        (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
    };
    let turns: Vec<f64> = (0..4)
        .map(|i| cross(c[(i + 1) % 4], c[(i + 2) % 4], c[i]))
        .collect();
    let same = turns.iter().all(|t| *t > 0.0) || turns.iter().all(|t| *t < 0.0);
    let area = (0..4)
        .map(|i| {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            a.x * b.y - b.x * a.y
        })
        .sum::<f64>()
        .abs()
        / 2.0;
    same && area >= LEAST_AREA
}

/// `corners` with corner `i` moved to `to`, kept inside the box; `None`
/// when that would cross the others or leave them with no area.
pub(crate) fn moved(
    corners: [TextureCorner; 4],
    i: usize,
    (x, y): (f64, f64),
) -> Option<[TextureCorner; 4]> {
    if i >= 4 || !x.is_finite() || !y.is_finite() {
        return None;
    }
    let mut next = corners;
    next[i] = TextureCorner {
        x: x.clamp(0.0, 1.0),
        y: y.clamp(0.0, 1.0),
    };
    is_sound(&next).then_some(next)
}

/// The point of the quad at `(u, v)` of the unit square: what the lines of
/// the grid of reference go through.
pub(crate) fn grid_point(c: &[TextureCorner; 4], u: f64, v: f64) -> (f64, f64) {
    let top = (
        c[0].x + (c[1].x - c[0].x) * u,
        c[0].y + (c[1].y - c[0].y) * u,
    );
    let bottom = (
        c[3].x + (c[2].x - c[3].x) * u,
        c[3].y + (c[2].y - c[3].y) * u,
    );
    (
        top.0 + (bottom.0 - top.0) * v,
        top.1 + (bottom.1 - top.1) * v,
    )
}

/// `texture` with `corners`; the box itself is no perspective.
pub(crate) fn with_corners(texture: &TextureFinish, corners: [TextureCorner; 4]) -> TextureFinish {
    let mut next = texture.clone();
    next.perspective = (corners != IDENTITY).then_some(corners);
    next
}

/// The element whose texture the hands are on, and whether anything was
/// changed since the mode began: «Esc» takes those changes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Editing {
    pub(crate) page: PageId,
    pub(crate) node: NodeId,
    pub(crate) changed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(c: &[TextureCorner; 4]) -> Vec<(f64, f64)> {
        c.iter().map(|c| (c.x, c.y)).collect()
    }

    // S119-09: a hand moves its corner only; the other three stay.
    #[test]
    fn s119_09_a_hand_moves_only_its_corner() {
        let next = moved(IDENTITY, 2, (0.8, 0.7)).expect("sound");
        assert_eq!(
            at(&next),
            vec![(0.0, 0.0), (1.0, 0.0), (0.8, 0.7), (0.0, 1.0)]
        );
        // Outside the box it stays on its edge.
        let clamped = moved(IDENTITY, 0, (-0.5, 0.2)).expect("sound");
        assert_eq!((clamped[0].x, clamped[0].y), (0.0, 0.2));
    }

    // S119-09: corners that cross, or that cover nothing, are refused.
    #[test]
    fn s119_09_crossed_or_flat_corners_are_refused() {
        // The upper left past the lower right: folded.
        assert!(moved(IDENTITY, 0, (1.0, 1.0)).is_none());
        // The upper right dragged over to the left of the upper left.
        let near = moved(IDENTITY, 0, (0.5, 0.0)).expect("sound");
        assert!(moved(near, 1, (0.2, 0.0)).is_none());
        // Three corners in a line.
        assert!(moved(IDENTITY, 1, (0.0, 0.5)).is_none());
        assert!(moved(IDENTITY, 0, (f64::NAN, 0.0)).is_none());
        assert!(is_sound(&IDENTITY));
    }

    // The grid follows the corners; the box with no change is no
    // perspective.
    #[test]
    fn s119_09_grid_and_identity() {
        assert_eq!(grid_point(&IDENTITY, 0.25, 0.5), (0.25, 0.5));
        let c = moved(IDENTITY, 2, (0.6, 0.6)).expect("sound");
        assert_eq!(grid_point(&c, 1.0, 1.0), (0.6, 0.6));
        let texture = TextureFinish::default();
        assert_eq!(with_corners(&texture, IDENTITY).perspective, None);
        assert_eq!(with_corners(&texture, c).perspective, Some(c));
        assert_eq!(corners(&texture), IDENTITY);
    }
}
