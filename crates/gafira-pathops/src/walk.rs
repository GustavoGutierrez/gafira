//! Walking along a contour by its length (spec 171).

use gafira_geom::{Point, Vec2};
use kurbo::{BezPath, ParamCurve, ParamCurveArclen, ParamCurveDeriv, PathSeg};

use crate::vector::{is_closed, subpaths};

/// The accuracy of lengths, in the units of the path.
const ACCURACY: f64 = 1e-3;

/// The longest contour of a path, walked by length.
#[derive(Clone, Debug)]
pub struct PathWalk {
    /// Each segment, how far along it starts and how long it is.
    segments: Vec<(PathSeg, f64, f64)>,
    length: f64,
    closed: bool,
}

impl PathWalk {
    /// `None` for a path with no length, or not finite.
    #[must_use]
    pub fn new(path: &BezPath) -> Option<Self> {
        if !path.is_finite() {
            return None;
        }
        subpaths(path)
            .iter()
            .filter_map(Self::of)
            .reduce(|a, b| if b.length > a.length { b } else { a })
    }

    fn of(contour: &BezPath) -> Option<Self> {
        let mut segments = Vec::new();
        let mut length = 0.0;
        for segment in contour.segments() {
            let long = segment.arclen(ACCURACY);
            if long > 1e-9 {
                segments.push((segment, length, long));
                length += long;
            }
        }
        (length > ACCURACY && length.is_finite()).then(|| Self {
            segments,
            length,
            closed: is_closed(contour),
        })
    }

    #[must_use]
    pub fn length(&self) -> f64 {
        self.length
    }

    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// The point `s` along the contour. Past an end, an open one goes on
    /// straight and a closed one goes round again.
    #[must_use]
    pub fn at(&self, s: f64) -> Point {
        let s = if self.closed {
            s.rem_euclid(self.length)
        } else {
            s
        };
        if s < 0.0 {
            return self.segments[0].0.eval(0.0) + self.end_direction(false) * s;
        }
        if s > self.length {
            let (last, ..) = self.segments[self.segments.len() - 1];
            return last.eval(1.0) + self.end_direction(true) * (s - self.length);
        }
        let (segment, t) = self.locate(s);
        segment.eval(t)
    }

    /// The unit direction of the contour `s` along it.
    #[must_use]
    pub fn direction(&self, s: f64) -> Vec2 {
        let s = if self.closed {
            s.rem_euclid(self.length)
        } else if s <= 0.0 {
            return self.end_direction(false);
        } else if s >= self.length {
            return self.end_direction(true);
        } else {
            s
        };
        let (segment, t) = self.locate(s);
        direction(&segment, t)
    }

    fn end_direction(&self, last: bool) -> Vec2 {
        let at = if last { self.segments.len() - 1 } else { 0 };
        direction(&self.segments[at].0, f64::from(u8::from(last)))
    }

    fn locate(&self, s: f64) -> (PathSeg, f64) {
        let at = self
            .segments
            .partition_point(|(_, start, _)| *start <= s)
            .saturating_sub(1);
        let (segment, start, long) = self.segments[at];
        let along = (s - start).clamp(0.0, long);
        (segment, segment.inv_arclen(along, ACCURACY))
    }
}

/// The unit direction of `segment` at `t`. A handle on top of its point has
/// none there: the chord to a point close by says it.
fn direction(segment: &PathSeg, t: f64) -> Vec2 {
    let d = match segment {
        PathSeg::Line(line) => line.p1 - line.p0,
        PathSeg::Quad(quad) => quad.deriv().eval(t).to_vec2(),
        PathSeg::Cubic(cubic) => cubic.deriv().eval(t).to_vec2(),
    };
    if d.hypot() > 1e-6 {
        return d.normalize();
    }
    let (a, b) = ((t - 1e-2).max(0.0), (t + 1e-2).min(1.0));
    let d = segment.eval(b) - segment.eval(a);
    if d.hypot() > 0.0 {
        d.normalize()
    } else {
        Vec2::new(1.0, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kurbo::{Circle, Shape as _};

    fn near(a: Point, b: (f64, f64)) {
        assert!(a.distance(Point::new(b.0, b.1)) < 0.02, "{a:?} {b:?}");
    }

    #[test]
    fn s171_05_an_open_contour_goes_on_straight() {
        let path = BezPath::from_svg("M0,0 L10,0 L10,10").expect("a path");
        let walk = PathWalk::new(&path).expect("a walk");
        assert!((walk.length() - 20.0).abs() < 1e-9 && !walk.is_closed());
        near(walk.at(5.0), (5.0, 0.0));
        near(walk.at(15.0), (10.0, 5.0));
        near(walk.at(-4.0), (-4.0, 0.0));
        near(walk.at(23.0), (10.0, 13.0));
        assert_eq!(walk.direction(15.0), Vec2::new(0.0, 1.0));
    }

    #[test]
    fn s171_05_a_closed_contour_goes_round() {
        let walk = PathWalk::new(&Circle::new((0.0, 0.0), 100.0).to_path(1e-3)).expect("a walk");
        let quarter = walk.length() / 4.0;
        assert!(walk.is_closed());
        near(walk.at(0.0), (100.0, 0.0));
        near(walk.at(quarter), (0.0, 100.0));
        near(walk.at(5.0 * quarter), (0.0, 100.0));
        near(walk.at(-quarter), (0.0, -100.0));
    }

    #[test]
    fn s171_04_the_longest_contour_is_walked_and_a_flat_handle_has_a_direction() {
        let path = BezPath::from_svg("M0,0 L5,0 M0,20 C0,20 30,20 30,20").expect("a path");
        let walk = PathWalk::new(&path).expect("a walk");
        assert!((walk.length() - 30.0).abs() < 0.01);
        for s in [0.0, 12.0, 30.0] {
            assert!((walk.direction(s) - Vec2::new(1.0, 0.0)).hypot() < 1e-6);
        }
        assert!(PathWalk::new(&BezPath::from_svg("M3,3 L3,3").expect("a path")).is_none());
        assert!(PathWalk::new(&BezPath::new()).is_none());
    }
}
