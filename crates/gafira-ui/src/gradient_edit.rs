//! Gradients edited on the canvas (spec 129): the axis or the ellipse a
//! gradient runs along, its stops on it, and what each handle does. All in
//! the element's own px (`0..w`, `0..h`); the editor maps them to the
//! screen through the element's placement.

use gafira_color::{Color, Rgba};
use gafira_doc::{Gradient, GradientKind, GradientStop};
use kurbo::{Point, Vec2};

/// A handle of a gradient on the canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Handle {
    /// The start of an axis, or the centre of an ellipse.
    Start,
    /// The end of an axis.
    End,
    /// The first radius of an ellipse, along its turn.
    RadiusX,
    /// The second radius of an ellipse, square to the first.
    RadiusY,
    /// A stop, by index.
    Stop(usize),
}

/// The same gradient placed by hand: a linear one becomes the axis it ran
/// along and a radial one the circle it filled, so editing starts from the
/// look it had.
pub(crate) fn placed(kind: GradientKind, (w, h): (f64, f64)) -> GradientKind {
    let (w, h) = (w.max(1e-9), h.max(1e-9));
    let (cx, cy) = (w / 2.0, h / 2.0);
    match kind {
        GradientKind::Linear { angle_deg } => {
            let (sin, cos) = angle_deg.to_radians().sin_cos();
            let half = (cx * cos).abs() + (cy * sin).abs();
            GradientKind::Axis {
                from: [(cx - cos * half) / w, (cy - sin * half) / h],
                to: [(cx + cos * half) / w, (cy + sin * half) / h],
            }
        }
        GradientKind::Radial => {
            let r = cx.hypot(cy);
            GradientKind::Ellipse {
                center: [0.5, 0.5],
                radii: [r / w, r / h],
                angle_deg: 0.0,
            }
        }
        placed => placed,
    }
}

/// Whether the gradient is linear: an axis or an angle.
pub(crate) fn is_linear(kind: GradientKind) -> bool {
    matches!(
        kind,
        GradientKind::Linear { .. } | GradientKind::Axis { .. }
    )
}

/// The handles of a placed gradient and where they are, in the element's
/// px: the ends or the centre and radii, then every stop.
pub(crate) fn handles(gradient: &Gradient, (w, h): (f64, f64)) -> Vec<(Handle, Point)> {
    let mut out = Vec::new();
    match placed(gradient.kind, (w, h)) {
        GradientKind::Axis { from, to } => {
            let (a, b) = (px(from, w, h), px(to, w, h));
            out.push((Handle::Start, a));
            out.push((Handle::End, b));
            for (i, stop) in gradient.stops.iter().enumerate() {
                out.push((Handle::Stop(i), a + (b - a) * f64::from(stop.offset)));
            }
        }
        GradientKind::Ellipse {
            center,
            radii,
            angle_deg,
        } => {
            let c = px(center, w, h);
            let (ux, uy) = axes(angle_deg);
            let (rx, ry) = (radii[0] * w, radii[1] * h);
            out.push((Handle::Start, c));
            out.push((Handle::RadiusX, c + ux * rx));
            out.push((Handle::RadiusY, c + uy * ry));
            for (i, stop) in gradient.stops.iter().enumerate() {
                out.push((Handle::Stop(i), c + ux * (rx * f64::from(stop.offset))));
            }
        }
        _ => {}
    }
    out
}

/// The unit directions of an ellipse turned `angle_deg`: along its first
/// radius and square to it.
fn axes(angle_deg: f64) -> (Vec2, Vec2) {
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    (Vec2::new(cos, sin), Vec2::new(-sin, cos))
}

fn px(p: [f64; 2], w: f64, h: f64) -> Point {
    Point::new(p[0] * w, p[1] * h)
}

fn unit(p: Point, w: f64, h: f64) -> [f64; 2] {
    [p.x / w.max(1e-9), p.y / h.max(1e-9)]
}

/// The handle under `p` within `reach` px: an end or a radius wins over a
/// stop on it, so the line can always be moved; the stop on an end is
/// chosen with it (see [`stop_on`]).
pub(crate) fn hit(gradient: &Gradient, (w, h): (f64, f64), p: Point, reach: f64) -> Option<Handle> {
    let mut best: Option<(f64, Handle)> = None;
    for (handle, at) in handles(gradient, (w, h)) {
        let d = (at - p).hypot();
        // Ends and radii sit a little ahead in the race, so they win a tie.
        let d = if matches!(handle, Handle::Stop(_)) {
            d
        } else {
            d - 0.5
        };
        if d <= reach && best.is_none_or(|(b, _)| d < b) {
            best = Some((d, handle));
        }
    }
    best.map(|(_, h)| h)
}

/// The stop that sits on the end `handle`, if any: the first one on the
/// start or centre, the last one on the end or the first radius.
pub(crate) fn stop_on(gradient: &Gradient, handle: Handle) -> Option<usize> {
    let last = gradient.stops.len().checked_sub(1)?;
    match handle {
        Handle::Start if gradient.stops[0].offset <= 1e-4 => Some(0),
        Handle::End | Handle::RadiusX if gradient.stops[last].offset >= 1.0 - 1e-4 => Some(last),
        _ => None,
    }
}

/// Where along the gradient's line `p` falls, 0 at the start and 1 at the
/// end (unclamped), and how far it is from that line, in px.
pub(crate) fn along(gradient: &Gradient, (w, h): (f64, f64), p: Point) -> (f64, f64) {
    let (a, b) = match placed(gradient.kind, (w, h)) {
        GradientKind::Axis { from, to } => (px(from, w, h), px(to, w, h)),
        GradientKind::Ellipse {
            center,
            radii,
            angle_deg,
        } => {
            let c = px(center, w, h);
            (c, c + axes(angle_deg).0 * (radii[0] * w))
        }
        _ => return (0.0, f64::MAX),
    };
    let d = b - a;
    let length2 = d.hypot2();
    if length2 <= 1e-12 {
        return (0.0, (p - a).hypot());
    }
    let t = (p - a).dot(d) / length2;
    let foot = a + d * t;
    (t, (p - foot).hypot())
}

/// The gradient with `handle` moved to `p` (element px). Shift turns an end
/// in steps of 45° around the other; a stop slides along the line, kept
/// between its neighbours.
pub(crate) fn moved(
    gradient: &Gradient,
    (w, h): (f64, f64),
    handle: Handle,
    p: Point,
    snap: bool,
) -> Gradient {
    let mut out = gradient.clone();
    let kind = placed(gradient.kind, (w, h));
    let snap_45 = |from: Point, p: Point| -> Point {
        if !snap {
            return p;
        }
        let d = p - from;
        let step = std::f64::consts::FRAC_PI_4;
        let angle = (d.atan2() / step).round() * step;
        from + Vec2::from_angle(angle) * d.hypot()
    };
    match (kind, handle) {
        (GradientKind::Axis { to, .. }, Handle::Start) => {
            let p = snap_45(px(to, w, h), p);
            out.kind = GradientKind::Axis {
                from: unit(p, w, h),
                to,
            };
        }
        (GradientKind::Axis { from, .. }, Handle::End) => {
            let p = snap_45(px(from, w, h), p);
            out.kind = GradientKind::Axis {
                from,
                to: unit(p, w, h),
            };
        }
        (
            GradientKind::Ellipse {
                radii, angle_deg, ..
            },
            Handle::Start,
        ) => {
            out.kind = GradientKind::Ellipse {
                center: unit(p, w, h),
                radii,
                angle_deg,
            };
        }
        (
            GradientKind::Ellipse {
                center,
                radii,
                angle_deg,
            },
            Handle::RadiusX | Handle::RadiusY,
        ) => {
            // The radius handle turns the ellipse and sets that radius.
            let c = px(center, w, h);
            let d = snap_45(c, p) - c;
            let length = d.hypot();
            let mut radii = radii;
            let angle = if handle == Handle::RadiusX {
                radii[0] = length / w.max(1e-9);
                d.atan2().to_degrees()
            } else {
                radii[1] = length / h.max(1e-9);
                d.atan2().to_degrees() - 90.0
            };
            let _ = angle_deg;
            out.kind = GradientKind::Ellipse {
                center,
                radii,
                angle_deg: angle,
            };
        }
        (_, Handle::Stop(i)) if i < out.stops.len() => {
            let (t, _) = along(gradient, (w, h), p);
            let low = if i == 0 { 0.0 } else { out.stops[i - 1].offset };
            let high = out.stops.get(i + 1).map_or(1.0, |s| s.offset);
            out.stops[i].offset = (t as f32).clamp(low, high);
            out.kind = kind;
        }
        _ => {}
    }
    out
}

/// The gradient with a stop at `t` along it, of the colour shown there, so
/// adding it changes nothing until it is edited; and its index. `None` when
/// it already holds the most stops.
pub(crate) fn with_stop_at(
    gradient: &Gradient,
    (w, h): (f64, f64),
    t: f64,
) -> Option<(Gradient, usize)> {
    if gradient.stops.len() >= Gradient::MAX_STOPS {
        return None;
    }
    let t = t.clamp(0.0, 1.0) as f32;
    let kind = placed(gradient.kind, (w, h));
    // The colour at `t`, read on a straight axis of the same stops.
    let probe = Gradient {
        kind: GradientKind::Axis {
            from: [0.0, 0.0],
            to: [1.0, 0.0],
        },
        stops: gradient.stops.clone(),
    };
    let color: Rgba = probe.color_at(f64::from(t), 0.0, 1.0, 1.0);
    let index = gradient
        .stops
        .iter()
        .position(|s| s.offset > t)
        .unwrap_or(gradient.stops.len());
    let mut out = gradient.clone();
    out.kind = kind;
    out.stops.insert(
        index,
        GradientStop {
            offset: t,
            color: Color::Srgb(color),
        },
    );
    Some((out, index))
}

/// The gradient without stop `i`; `None` when only two are left.
pub(crate) fn without_stop(gradient: &Gradient, i: usize) -> Option<Gradient> {
    if gradient.stops.len() <= Gradient::MIN_STOPS || i >= gradient.stops.len() {
        return None;
    }
    let mut out = gradient.clone();
    out.stops.remove(i);
    Some(out)
}

/// The colours run the other way: each offset mirrored and the order
/// reversed, so a hard step stays hard.
pub(crate) fn reversed(gradient: &Gradient) -> Gradient {
    let mut out = gradient.clone();
    out.stops = gradient
        .stops
        .iter()
        .rev()
        .map(|s| GradientStop {
            offset: 1.0 - s.offset,
            color: s.color,
        })
        .collect();
    out
}

/// The gradient turned a quarter clockwise around its middle (element px).
pub(crate) fn turned(gradient: &Gradient, (w, h): (f64, f64)) -> Gradient {
    let mut out = gradient.clone();
    let turn = |p: Point, c: Point| c + Vec2::new(-(p.y - c.y), p.x - c.x);
    out.kind = match placed(gradient.kind, (w, h)) {
        GradientKind::Axis { from, to } => {
            let (a, b) = (px(from, w, h), px(to, w, h));
            let c = a.midpoint(b);
            GradientKind::Axis {
                from: unit(turn(a, c), w, h),
                to: unit(turn(b, c), w, h),
            }
        }
        GradientKind::Ellipse {
            center,
            radii,
            angle_deg,
        } => GradientKind::Ellipse {
            center,
            radii,
            angle_deg: angle_deg + 90.0,
        },
        other => other,
    };
    out
}

/// The place a gradient starts from: across the box left to right, or a
/// circle from its middle to its corners.
pub(crate) fn reset(gradient: &Gradient, (w, h): (f64, f64)) -> Gradient {
    let mut out = gradient.clone();
    out.kind = if is_linear(gradient.kind) {
        placed(GradientKind::Linear { angle_deg: 0.0 }, (w, h))
    } else {
        placed(GradientKind::Radial, (w, h))
    };
    out
}

/// An ellipse made a circle: the second radius as long as the first, in
/// the element's px.
pub(crate) fn circular(gradient: &Gradient, (w, h): (f64, f64)) -> Gradient {
    let mut out = gradient.clone();
    if let GradientKind::Ellipse {
        center,
        radii,
        angle_deg,
    } = placed(gradient.kind, (w, h))
    {
        out.kind = GradientKind::Ellipse {
            center,
            radii: [radii[0], radii[0] * w / h.max(1e-9)],
            angle_deg,
        };
    }
    out
}

/// «Desvanecer»: `color` whole at the start and clear at the end.
pub(crate) fn fade(color: Color) -> Gradient {
    let srgb = match color.convert(gafira_color::ColorSpaceId::Srgb) {
        Color::Srgb(c) => c,
        _ => Rgba::new(0.0, 0.0, 0.0, 1.0),
    };
    Gradient {
        kind: GradientKind::Linear { angle_deg: 90.0 },
        stops: vec![
            GradientStop {
                offset: 0.0,
                color: Color::Srgb(Rgba::new(srgb.r, srgb.g, srgb.b, 1.0)),
            },
            GradientStop {
                offset: 1.0,
                color: Color::Srgb(Rgba::new(srgb.r, srgb.g, srgb.b, 0.0)),
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: (f64, f64) = (200.0, 100.0);

    fn red_blue(kind: GradientKind) -> Gradient {
        Gradient {
            kind,
            stops: vec![
                GradientStop {
                    offset: 0.0,
                    color: Color::Srgb(Rgba::new(1.0, 0.0, 0.0, 1.0)),
                },
                GradientStop {
                    offset: 1.0,
                    color: Color::Srgb(Rgba::new(0.0, 0.0, 1.0, 1.0)),
                },
            ],
        }
    }

    fn same_look(a: &Gradient, b: &Gradient) {
        for (x, y) in [
            (0.0, 0.0),
            (37.0, 12.0),
            (100.0, 50.0),
            (180.0, 90.0),
            (200.0, 100.0),
        ] {
            let (p, q) = (
                a.position(x, y, BOX.0, BOX.1),
                b.position(x, y, BOX.0, BOX.1),
            );
            assert!((p - q).abs() < 1e-9, "({x}, {y}): {p} vs {q}");
        }
    }

    #[test]
    fn s129_02_placing_a_gradient_keeps_its_look() {
        for angle in [0.0, 37.0, 90.0, 225.0] {
            let old = red_blue(GradientKind::Linear { angle_deg: angle });
            let mut new = old.clone();
            new.kind = placed(old.kind, BOX);
            assert!(matches!(new.kind, GradientKind::Axis { .. }));
            same_look(&old, &new);
        }
        let old = red_blue(GradientKind::Radial);
        let mut new = old.clone();
        new.kind = placed(old.kind, BOX);
        same_look(&old, &new);
    }

    #[test]
    fn s129_02_dragging_an_end_moves_the_axis_and_shift_snaps() {
        let g = red_blue(placed(GradientKind::Linear { angle_deg: 0.0 }, BOX));
        let moved_end = moved(&g, BOX, Handle::End, Point::new(150.0, 80.0), false);
        let GradientKind::Axis { to, .. } = moved_end.kind else {
            panic!("an axis")
        };
        assert_eq!(to, [0.75, 0.8]);
        // From (0, 50), a pull to (100, 60) snaps level.
        let snapped = moved(&g, BOX, Handle::End, Point::new(100.0, 60.0), true);
        let GradientKind::Axis { to, .. } = snapped.kind else {
            panic!("an axis")
        };
        assert!((to[1] - 0.5).abs() < 1e-9, "{to:?}");
    }

    #[test]
    fn s129_02_a_stop_slides_between_its_neighbours() {
        let g = red_blue(placed(GradientKind::Linear { angle_deg: 0.0 }, BOX));
        let (g, i) = with_stop_at(&g, BOX, 0.5).expect("room for one");
        assert_eq!(i, 1);
        // The new stop has the colour shown there: half red, half blue.
        let c = g.stop_rgba(1);
        assert!((c.r - 0.5).abs() < 1e-6 && (c.b - 0.5).abs() < 1e-6);
        let slid = moved(&g, BOX, Handle::Stop(1), Point::new(60.0, 90.0), false);
        assert!((slid.stops[1].offset - 0.3).abs() < 1e-6);
        // It cannot pass the last stop.
        let far = moved(&g, BOX, Handle::Stop(1), Point::new(400.0, 50.0), false);
        assert_eq!(far.stops[1].offset, 1.0);
        assert!(far.problem().is_none());
        assert!(without_stop(&g, 1).is_some());
        assert!(without_stop(&red_blue(GradientKind::Radial), 0).is_none());
    }

    #[test]
    fn s129_02_handles_and_hits() {
        let g = red_blue(placed(GradientKind::Radial, BOX));
        let hs = handles(&g, BOX);
        assert_eq!(hs[0], (Handle::Start, Point::new(100.0, 50.0)));
        // The centre wins over the start stop on it, which it chooses.
        assert_eq!(
            hit(&g, BOX, Point::new(101.0, 50.0), 6.0),
            Some(Handle::Start)
        );
        assert_eq!(stop_on(&g, Handle::Start), Some(0));
        let rx_at = hs[1].1;
        assert_eq!(
            hit(&g, BOX, rx_at + Vec2::new(0.0, 3.0), 6.0),
            Some(Handle::RadiusX)
        );
        assert_eq!(stop_on(&g, Handle::RadiusX), Some(1));
        // A stop away from the ends is taken on its own.
        let (with, i) = with_stop_at(&g, BOX, 0.5).expect("room");
        let mid = handles(&with, BOX)[3 + i].1;
        assert_eq!(hit(&with, BOX, mid, 6.0), Some(Handle::Stop(i)));
        assert_eq!(hit(&g, BOX, Point::new(0.0, 99.0), 6.0), None);
    }

    #[test]
    fn s129_02_reverse_turn_reset_and_circle() {
        let mut g = red_blue(placed(GradientKind::Linear { angle_deg: 0.0 }, BOX));
        g.stops.insert(
            1,
            GradientStop {
                offset: 0.25,
                color: Color::Srgb(Rgba::new(0.0, 1.0, 0.0, 1.0)),
            },
        );
        let r = reversed(&g);
        assert_eq!(r.stops[1].offset, 0.75);
        assert!(r.problem().is_none());
        assert_eq!(reversed(&r), g);
        // A level axis turned a quarter runs down, through the same middle.
        let t = turned(&g, BOX);
        let GradientKind::Axis { from, to } = t.kind else {
            panic!("an axis")
        };
        assert!(
            (from[0] - 0.5).abs() < 1e-9 && (to[0] - 0.5).abs() < 1e-9,
            "{from:?} {to:?}"
        );
        let back = reset(&t, BOX);
        same_look(&back, &red_blue(GradientKind::Linear { angle_deg: 0.0 }));
        let e = circular(&red_blue(placed(GradientKind::Radial, BOX)), BOX);
        let GradientKind::Ellipse { radii, .. } = e.kind else {
            panic!("an ellipse")
        };
        assert!((radii[0] * BOX.0 - radii[1] * BOX.1).abs() < 1e-9);
    }

    #[test]
    fn s129_02_fade_keeps_the_colour_and_clears_the_end() {
        let g = fade(Color::Srgb(Rgba::new(0.2, 0.4, 0.6, 1.0)));
        let (a, b) = (g.stop_rgba(0), g.stop_rgba(1));
        assert_eq!((a.r, a.a), (0.2, 1.0));
        assert_eq!((b.r, b.a), (0.2, 0.0));
    }
}
