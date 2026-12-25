//! The lines of the presentation (S101-08): what the pointer draws, without
//! its corners, and the tail of the laser as one piece that narrows.

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, ColorImage, Pos2, Rect, Vec2};

/// The path of a hand that draws a line `width` wide, as a curve: without
/// the pixels the pointer moves by nor the tremble of the hand, which a wide
/// line makes larger.
pub(crate) fn drawn(points: &[Pos2], width: f32) -> Vec<Pos2> {
    let step = (width * 0.25).clamp(3.0, 8.0);
    let mut kept: Vec<Pos2> = Vec::with_capacity(points.len());
    for p in points {
        if kept.last().is_none_or(|l| (*l - *p).length() >= step) {
            kept.push(*p);
        }
    }
    if let (Some(end), Some(last)) = (points.last(), kept.last())
        && end != last
    {
        kept.push(*end);
    }
    let mut calm = kept.clone();
    for (i, three) in kept.windows(3).enumerate() {
        calm[i + 1] = three[1].lerp(three[0].lerp(three[2], 0.5), 0.5);
    }
    smooth(&calm)
}

/// The pointer's path as a curve: it starts and ends where the path does and
/// passes through the middle of every step, so the pixels the pointer moves
/// by are not seen.
pub(crate) fn smooth(points: &[Pos2]) -> Vec<Pos2> {
    let [first, .., last] = points else {
        return points.to_vec();
    };
    let mut out = vec![*first];
    for three in points.windows(3) {
        let (a, control, b) = (
            three[0].lerp(three[1], 0.5),
            three[1],
            three[1].lerp(three[2], 0.5),
        );
        let long = (control - a).length() + (b - control).length();
        let steps = (long / 3.0).ceil().clamp(1.0, 24.0) as usize;
        if out.len() == 1 {
            out.push(a);
        }
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            out.push(a.lerp(control, t).lerp(control.lerp(b, t), t));
        }
    }
    out.push(*last);
    out.dedup_by(|a, b| (*a - *b).length() < 0.05);
    out
}

/// A tail along `points`, from nothing at the first to `width` at the last,
/// in one solid colour so that crossing itself leaves no mark. `feather` is
/// the width of its soft edge.
pub(crate) fn tail(points: &[Pos2], width: f32, color: Color32, feather: f32) -> Mesh {
    ribbon(points, |far| width / 2.0 * far, color, feather)
}

/// A line along `points`, `width` wide with round ends, in one solid colour.
pub(crate) fn line(points: &[Pos2], width: f32, color: Color32, feather: f32) -> Mesh {
    let mut mesh = ribbon(points, |_| width / 2.0, color, feather);
    for end in points.first().into_iter().chain(points.last()) {
        disc(&mut mesh, *end, width / 2.0, color, feather);
    }
    mesh
}

/// A translucent line cannot be made of pieces: where they overlap they are
/// seen. This is the whole of it at once, in white for its colour to be given
/// when it is painted, and where it goes; only what is inside `area`. All in
/// pixels.
pub(crate) fn wash(points: &[Pos2], width: f32, area: Rect) -> Option<(ColorImage, Rect)> {
    let first = points.first()?;
    let bounds = Rect::from_points(points).expand(width / 2.0 + 1.0);
    let bounds = bounds.intersect(area);
    if !bounds.is_positive() {
        return None;
    }
    let bounds = Rect::from_min_max(bounds.min.floor(), bounds.max.ceil());
    let (w, h) = (bounds.width() as u32, bounds.height() as u32);
    let mut pixels = tiny_skia::Pixmap::new(w, h)?;
    let mut path = tiny_skia::PathBuilder::new();
    path.move_to(first.x, first.y);
    // One point alone is a dot.
    path.line_to(first.x + 0.01, first.y);
    for p in &points[1..] {
        path.line_to(p.x, p.y);
    }
    let mut paint = tiny_skia::Paint::default();
    paint.set_color(tiny_skia::Color::WHITE);
    let stroke = tiny_skia::Stroke {
        width,
        line_cap: tiny_skia::LineCap::Round,
        line_join: tiny_skia::LineJoin::Round,
        ..tiny_skia::Stroke::default()
    };
    let at = tiny_skia::Transform::from_translate(-bounds.left(), -bounds.top());
    pixels.stroke_path(&path.finish()?, &paint, &stroke, at, None);
    let image = ColorImage::from_rgba_premultiplied([w as usize, h as usize], pixels.data());
    Some((image, bounds))
}

/// A band along `points`, half as wide at each as `half` says of how far
/// along it is, from 0 to 1.
fn ribbon(points: &[Pos2], half: impl Fn(f32) -> f32, color: Color32, feather: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let total: f32 = points.windows(2).map(|p| (p[1] - p[0]).length()).sum();
    if points.len() < 2 || total <= f32::EPSILON {
        return mesh;
    }
    let mut run = 0.0;
    for (i, p) in points.iter().enumerate() {
        let before = points[i.saturating_sub(1)];
        let after = points[(i + 1).min(points.len() - 1)];
        if i > 0 {
            run += (*p - before).length();
        }
        let (into, out_of) = ((*p - before).normalized(), (after - *p).normalized());
        let half = half(run / total);
        // Thinner than its soft edge, it fades instead.
        let ink = color.gamma_multiply((half / feather).min(1.0));
        let across = |mesh: &mut Mesh, along: Vec2| {
            let side = Vec2::new(-along.y, along.x);
            for (reach, color) in [
                (-half - feather, Color32::TRANSPARENT),
                (-half, ink),
                (half, ink),
                (half + feather, Color32::TRANSPARENT),
            ] {
                mesh.vertices.push(Vertex {
                    pos: *p + side * reach,
                    uv: WHITE_UV,
                    color,
                });
            }
        };
        // A sharp turn ends one piece, starts another and is rounded: one
        // edge for both would make them thinner.
        let sharp = i > 0 && i + 1 < points.len() && into.dot(out_of) < 0.95;
        let base = mesh.vertices.len() as u32;
        let along = (after - before).normalized();
        across(&mut mesh, if sharp { into } else { along });
        if i > 0 {
            for k in 0..3 {
                let (a, b) = (base - 4 + k, base + k);
                mesh.add_triangle(a, a + 1, b);
                mesh.add_triangle(a + 1, b + 1, b);
            }
        }
        if sharp {
            disc(&mut mesh, *p, half, ink, feather);
            across(&mut mesh, out_of);
        }
    }
    mesh
}

fn disc(mesh: &mut Mesh, at: Pos2, radius: f32, color: Color32, feather: f32) {
    const SIDES: u32 = 20;
    let centre = mesh.vertices.len() as u32;
    mesh.colored_vertex(at, color);
    for k in 0..SIDES {
        let way = Vec2::angled(std::f32::consts::TAU * k as f32 / SIDES as f32);
        mesh.colored_vertex(at + way * radius, color);
        mesh.colored_vertex(at + way * (radius + feather), Color32::TRANSPARENT);
    }
    for k in 0..SIDES {
        let (a, b) = (centre + 1 + 2 * k, centre + 1 + 2 * ((k + 1) % SIDES));
        mesh.add_triangle(centre, a, b);
        mesh.add_triangle(a, a + 1, b);
        mesh.add_triangle(a + 1, b + 1, b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // S101-08: a staircase of the pointer turns into a curve without corners.
    #[test]
    fn s101_08_the_path_of_the_pointer_has_no_corners() {
        let stairs: Vec<Pos2> = (0..20)
            .map(|i| Pos2::new((i / 2 * 12) as f32, ((i + 1) / 2 * 12) as f32))
            .collect();
        let turn = |p: &[Pos2]| {
            p.windows(3)
                .map(|w| (w[1] - w[0]).normalized().dot((w[2] - w[1]).normalized()))
                .fold(1.0_f32, f32::min)
        };
        let curve = smooth(&stairs);
        assert!(turn(&stairs) < 0.01, "right angles");
        assert!(turn(&curve) > 0.8, "no sharp turn: {}", turn(&curve));
        assert_eq!(curve.first(), stairs.first());
        assert_eq!(curve.last(), stairs.last());
        assert_eq!(smooth(&stairs[..2]), stairs[..2]);
        assert!(smooth(&[]).is_empty());
    }

    // S101-08: a translucent line that crosses and turns over itself is even.
    #[test]
    fn s101_08_a_wide_translucent_line_has_no_patches() {
        let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(200.0, 160.0));
        let loops: Vec<Pos2> = (0..90)
            .map(|i| i as f32 / 6.0)
            .map(|a| Pos2::new(40.0 + 8.0 * a, 80.0) + 9.0 * Vec2::angled(a))
            .collect();
        let (image, at) = wash(&drawn(&loops, 28.0), 28.0, area).expect("a line");
        assert!(area.contains_rect(at));
        // Along its middle every pixel is laid once, whole.
        let row = (80.0 - at.top()) as usize;
        for x in 60..140 {
            assert_eq!(image[(x - at.left() as usize, row)], Color32::WHITE, "{x}");
        }
        let (dot, _) = wash(&[Pos2::new(50.0, 50.0)], 20.0, area).expect("a dot");
        assert_eq!(dot[(dot.width() / 2, dot.height() / 2)], Color32::WHITE);
        assert!(wash(&[Pos2::new(900.0, 50.0)], 20.0, area).is_none());
        assert!(line(&loops, 9.0, Color32::RED, 1.0).is_valid());
    }

    // S101-08: the tremble of the hand does not reach the line.
    #[test]
    fn s101_08_a_trembling_hand_draws_an_even_line() {
        let shaky: Vec<Pos2> = (0..100)
            .map(|i| Pos2::new(i as f32 * 2.0, if i % 2 == 0 { 0.0 } else { 2.0 }))
            .collect();
        let line = drawn(&shaky, 28.0);
        let inside = &line[line.len() / 5..line.len() * 4 / 5];
        let (low, high) = inside
            .iter()
            .fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.y), h.max(p.y)));
        assert!(high - low < 1.0, "{low}..{high}");
        assert_eq!((line.first(), line.last()), (shaky.first(), shaky.last()));
    }

    // S101-09: both arms of a corner are as wide as the line.
    #[test]
    fn s101_09_a_corner_does_not_thin_the_line() {
        let corner = [Pos2::ZERO, Pos2::new(10.0, 0.0), Pos2::new(10.0, 10.0)];
        let mesh = ribbon(&corner, |_| 3.0, Color32::RED, 1.0);
        let wide = |i: usize| (mesh.vertices[i + 2].pos - mesh.vertices[i + 1].pos).length();
        // The two of the first arm, and at the end the two of the second.
        let last = mesh.vertices.len() - 4;
        for at in [0, 4, last - 4, last] {
            assert!((wide(at) - 6.0).abs() < 1e-4, "{at}: {}", wide(at));
        }
        let side = |i: usize| (mesh.vertices[i + 2].pos - mesh.vertices[i + 1].pos).normalized();
        assert!(side(0).dot(side(4)) > 0.999 && side(last - 4).dot(side(last)) > 0.999);
    }

    // S101-08: the tail is one piece that starts at nothing, whatever the path.
    #[test]
    fn s101_08_the_tail_of_the_laser_narrows_to_nothing() {
        let line: Vec<Pos2> = (0..5).map(|i| Pos2::new(10.0 * i as f32, 0.0)).collect();
        let mesh = tail(&line, 8.0, Color32::RED, 1.0);
        let wide =
            |i: usize| (mesh.vertices[4 * i + 2].pos - mesh.vertices[4 * i + 1].pos).length();
        assert_eq!((wide(0), wide(2), wide(4)), (0.0, 4.0, 8.0));
        assert!(mesh.is_valid());
        // Back over itself, and standing still.
        let back = [line[0], line[3], line[0], line[0]];
        let mesh = tail(&back, 8.0, Color32::RED, 1.0);
        assert!(mesh.is_valid() && mesh.vertices.iter().all(|v| v.pos.is_finite()));
        assert!(tail(&[line[0], line[0]], 8.0, Color32::RED, 1.0).is_empty());
    }
}
