//! The pieces of a gauge (spec 154): a needle, or an arc of a dial, that
//! knows the dial it belongs to and the value it shows, so a new value is a
//! new outline of the same shape and nothing else of it changes.

use gafira_geom::Point;
use serde::{Deserialize, Serialize};

use crate::{PathCommand, Placement, ShapePath};

/// What a piece of a gauge does with the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GaugeRole {
    /// Points at the value.
    Needle,
    /// The arc from the start of the dial to the value.
    Filled,
    /// The arc from the value to the end of the dial.
    Rest,
    /// A piece of colour that stays: its colour says something, so it
    /// follows no theme.
    Band,
}

/// A piece of a gauge. The dial is told in the box of the shape, a share of
/// its sides, so it goes where the shape goes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GaugePart {
    pub role: GaugeRole,
    /// Which dial of the gauge it belongs to: a group may hold several.
    #[serde(default)]
    pub dial: u8,
    /// The middle of the dial, in the unit box.
    pub center: [f64; 2],
    /// Its radius across and down, in the unit box.
    pub radius: [f64; 2],
    /// Where the inner side of an arc is, or how far the needle reaches, as
    /// a share of the radius.
    pub inner: f64,
    /// Where the dial starts and ends, in degrees from the right, clockwise.
    pub from: f64,
    pub to: f64,
    /// What it shows, from 0 to 1.
    pub value: f64,
    /// What it says at its start and at its end.
    pub range: [f64; 2],
}

/// The narrowest arc drawn: an arc of nothing has no box.
const LEAST_TURN: f64 = 0.01;

impl GaugePart {
    /// Whether its numbers make a dial.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let near = |v: &f64| v.is_finite() && v.abs() <= 1e6;
        self.center.iter().chain(&self.range).all(near)
            && self.radius.iter().all(|r| near(r) && *r > 0.0)
            && (0.0..1.0).contains(&self.inner)
            && near(&self.from)
            && near(&self.to)
            && self.to > self.from
            && self.to - self.from <= 360.0
            && (0.0..=1.0).contains(&self.value)
            && self.range[0] < self.range[1]
    }

    /// The number it says.
    #[must_use]
    pub fn shown(&self) -> f64 {
        self.range[0] + (self.range[1] - self.range[0]) * self.value
    }

    /// The value from 0 to 1 at which it says `number`.
    #[must_use]
    pub fn value_of(&self, number: f64) -> f64 {
        ((number - self.range[0]) / (self.range[1] - self.range[0])).clamp(0.0, 1.0)
    }

    /// The outline at its value on a dial of radius 1 around the origin.
    fn outline(&self) -> Vec<PathCommand> {
        let turn = self.from + (self.to - self.from) * self.value;
        let at = |r: f64, degrees: f64| {
            let t = degrees.to_radians();
            [r * t.cos(), r * t.sin()]
        };
        let (a, b) = match self.role {
            GaugeRole::Needle => {
                let wide = 0.045;
                return vec![
                    PathCommand::MoveTo(at(self.inner, turn)),
                    PathCommand::LineTo(at(wide, turn + 90.0)),
                    PathCommand::LineTo(at(wide * 1.6, turn + 180.0)),
                    PathCommand::LineTo(at(wide, turn - 90.0)),
                    PathCommand::Close,
                ];
            }
            GaugeRole::Filled => (self.from, turn.max(self.from + LEAST_TURN)),
            GaugeRole::Rest => (turn.min(self.to - LEAST_TURN), self.to),
            GaugeRole::Band => (self.from, self.to),
        };
        let mut out = vec![PathCommand::MoveTo(at(1.0, a))];
        arc(&mut out, 1.0, a, b);
        out.push(PathCommand::LineTo(at(self.inner, b)));
        arc(&mut out, self.inner, b, a);
        out.push(PathCommand::Close);
        out
    }

    /// The box, the outline and the piece that show `value` instead, for a
    /// shape placed at `placement`: the middle and the radius of the dial
    /// stay where they are on the page. `None` for numbers that make no
    /// shape, and for a [`GaugeRole::Band`], which shows no value.
    #[must_use]
    pub fn at_value(
        &self,
        placement: &Placement,
        value: f64,
    ) -> Option<(Placement, ShapePath, Self)> {
        if self.role == GaugeRole::Band || !value.is_finite() {
            return None;
        }
        Self {
            value: value.clamp(0.0, 1.0),
            ..*self
        }
        .drawn(placement)
    }

    /// The box, the outline and the piece as it is drawn, for a dial told in
    /// the box `placement`. `None` for numbers that make no shape.
    #[must_use]
    pub fn drawn(&self, placement: &Placement) -> Option<(Placement, ShapePath, Self)> {
        if !self.is_valid() {
            return None;
        }
        let mut next = *self;
        let outline = next.outline();
        let b = tight(&outline)?;
        // The radius and the middle of the dial in px of the old box.
        let radius = [self.radius[0] * placement.w, self.radius[1] * placement.h];
        let center = [self.center[0] * placement.w, self.center[1] * placement.h];
        let (w, h) = ((b[2] - b[0]) * radius[0], (b[3] - b[1]) * radius[1]);
        if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
            return None;
        }
        // The new box in the old one, then its middle on the page: a turn, a
        // skew or a flip is about the middle, so it goes through the same
        // transform.
        let middle = Point::new(
            center[0] + (b[0] + b[2]) / 2.0 * radius[0],
            center[1] + (b[1] + b[3]) / 2.0 * radius[1],
        );
        let on_page = placement.to_transform() * middle;
        let moved = Placement {
            x: on_page.x - w / 2.0,
            y: on_page.y - h / 2.0,
            w,
            h,
            ..*placement
        };
        let unit = |p: [f64; 2]| [(p[0] - b[0]) / (b[2] - b[0]), (p[1] - b[1]) / (b[3] - b[1])];
        let commands = outline
            .into_iter()
            .map(|command| match command {
                PathCommand::MoveTo(p) => PathCommand::MoveTo(unit(p)),
                PathCommand::LineTo(p) => PathCommand::LineTo(unit(p)),
                PathCommand::CubicTo(a, c, p) => PathCommand::CubicTo(unit(a), unit(c), unit(p)),
                other => other,
            })
            .collect();
        next.radius = [1.0 / (b[2] - b[0]), 1.0 / (b[3] - b[1])];
        next.center = unit([0.0, 0.0]);
        Some((moved, ShapePath::new(commands), next))
    }
}

/// An arc of `r` around the origin, from where the path is at `from` degrees
/// to `to`, in curves of a quarter turn at most.
fn arc(out: &mut Vec<PathCommand>, r: f64, from: f64, to: f64) {
    let n = ((to - from).abs() / 90.0).ceil().max(1.0);
    let step = ((to - from) / n).to_radians();
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    let mut t = from.to_radians();
    for _ in 0..n as usize {
        let end = t + step;
        // A point of the circle, and one `k` along its tangent.
        let on = |t: f64, k: f64| [r * (t.cos() - k * t.sin()), r * (t.sin() + k * t.cos())];
        out.push(PathCommand::CubicTo(on(t, k), on(end, -k), on(end, 0.0)));
        t = end;
    }
}

/// The box around an outline: `[x0, y0, x1, y1]`.
fn tight(outline: &[PathCommand]) -> Option<[f64; 4]> {
    let mut now = [0.0; 2];
    let mut points: Vec<[f64; 2]> = Vec::new();
    for command in outline {
        match *command {
            PathCommand::MoveTo(p) | PathCommand::LineTo(p) => {
                points.push(p);
                now = p;
            }
            PathCommand::CubicTo(a, c, p) => {
                points.push(p);
                for axis in [0, 1] {
                    for t in extremes([now, a, c, p].map(|q| q[axis])) {
                        let u = 1.0 - t;
                        points.push([0, 1].map(|i| {
                            now[i] * u * u * u
                                + a[i] * 3.0 * u * u * t
                                + c[i] * 3.0 * u * t * t
                                + p[i] * t * t * t
                        }));
                    }
                }
                now = p;
            }
            PathCommand::QuadTo(..) | PathCommand::Close => {}
        }
    }
    points.into_iter().fold(None, |out, [x, y]| {
        let b = out.unwrap_or([x, y, x, y]);
        Some([b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)])
    })
}

/// Where a cubic turns back on one axis, inside the curve.
fn extremes([p0, p1, p2, p3]: [f64; 4]) -> Vec<f64> {
    let (a, b, c) = (
        p3 - 3.0 * p2 + 3.0 * p1 - p0,
        2.0 * (p2 - 2.0 * p1 + p0),
        p1 - p0,
    );
    let roots = if a.abs() < 1e-12 {
        vec![-c / b]
    } else {
        let d = (b * b - 4.0 * a * c).sqrt();
        vec![(-b + d) / (2.0 * a), (-b - d) / (2.0 * a)]
    };
    roots
        .into_iter()
        .filter(|t| t.is_finite() && *t > 0.0 && *t < 1.0)
        .collect()
}
