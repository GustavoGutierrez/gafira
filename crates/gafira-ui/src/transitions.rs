//! The change from one page to the next (spec 172): how each transition is
//! drawn, on the whole screen and in small, and the drawing that stands for it.

use egui::epaint::{Mesh, Vertex};
use egui::{Color32, Painter, Pos2, Rect, Stroke, TextureId, Vec2};
use gafira_doc::{PageTransition, TransitionCorner, TransitionDirection, TransitionKind};

/// A page in a change: its picture and where it rests.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Side {
    pub(crate) texture: TextureId,
    pub(crate) rect: Rect,
}

/// The whole of a picture.
pub(crate) const WHOLE: Rect = Rect {
    min: Pos2::ZERO,
    max: Pos2::new(1.0, 1.0),
};

impl Side {
    pub(crate) fn new(texture: TextureId, rect: Rect) -> Self {
        Self { texture, rect }
    }

    fn vertex(&self, pos: Pos2, color: Color32) -> Vertex {
        let size = self.rect.size().max(Vec2::splat(1e-3));
        let uv = (pos - self.rect.min) / size;
        Vertex {
            pos,
            uv: uv.to_pos2(),
            color,
        }
    }

    fn whole(&self, painter: &Painter, by: Vec2, alpha: f32) {
        let tint = Color32::WHITE.gamma_multiply(alpha);
        painter.image(self.texture, self.rect.translate(by), WHOLE, tint);
    }

    /// The part of the picture inside the convex `points`.
    fn part(&self, painter: &Painter, points: &[Pos2]) {
        if points.len() < 3 {
            return;
        }
        let mut mesh = Mesh::with_texture(self.texture);
        mesh.vertices = points
            .iter()
            .map(|p| self.vertex(*p, Color32::WHITE))
            .collect();
        for i in 2..points.len() as u32 {
            mesh.add_triangle(0, i - 1, i);
        }
        painter.add(mesh);
    }

    /// The part of the picture in a circle, its edge softened.
    fn disc(&self, painter: &Painter, centre: Pos2, radius: f32) {
        const SIDES: u32 = 96;
        if radius <= 0.0 {
            return;
        }
        let mut mesh = Mesh::with_texture(self.texture);
        mesh.vertices.push(self.vertex(centre, Color32::WHITE));
        for i in 0..SIDES {
            let a = std::f32::consts::TAU * i as f32 / SIDES as f32;
            let out = Vec2::angled(a);
            mesh.vertices
                .push(self.vertex(centre + out * radius, Color32::WHITE));
            mesh.vertices
                .push(self.vertex(centre + out * (radius + 1.0), Color32::TRANSPARENT));
        }
        for i in 0..SIDES {
            let (a, b) = (1 + 2 * i, 1 + 2 * ((i + 1) % SIDES));
            mesh.add_triangle(0, a, b);
            mesh.add_triangle(a, a + 1, b);
            mesh.add_triangle(b, a + 1, b + 1);
        }
        painter
            .with_clip_rect(painter.clip_rect().intersect(self.rect))
            .add(mesh);
    }
}

/// Slow, fast, slow.
pub(crate) fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// `points` where `along` is at most `most`, or at least it when `over`.
fn clipped(points: &[Pos2], along: &dyn Fn(Pos2) -> f32, most: f32, over: bool) -> Vec<Pos2> {
    let depth = |p: Pos2| {
        let d = most - along(p);
        if over { -d } else { d }
    };
    let mut out = Vec::with_capacity(points.len() + 2);
    for (i, a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        let (da, db) = (depth(*a), depth(b));
        if da >= 0.0 {
            out.push(*a);
        }
        if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
            out.push(*a + (b - *a) * (da / (da - db)));
        }
    }
    out
}

/// The strip of `rect` between the shares `lo` and `hi` of the way across
/// `stage`, going `way`: from the side it comes from, 0, to the one it goes to.
pub(crate) fn swept(
    rect: Rect,
    stage: Rect,
    way: TransitionDirection,
    (lo, hi): (f32, f32),
) -> Vec<Pos2> {
    let (dx, dy) = way.step();
    // To a corner the edge runs along the other diagonal of the page.
    let size = stage.size().max(Vec2::splat(1e-3));
    let raw = |p: Pos2| (p.x - stage.min.x) / size.x * dx + (p.y - stage.min.y) / size.y * dy;
    let ends = [
        stage.left_top(),
        stage.right_top(),
        stage.right_bottom(),
        stage.left_bottom(),
    ]
    .map(raw);
    let least = ends.iter().copied().fold(f32::INFINITY, f32::min);
    let most = ends.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let along = move |p: Pos2| (raw(p) - least) / (most - least).max(1e-6);
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    let below = clipped(&corners, &along, hi, false);
    if below.is_empty() {
        return below;
    }
    clipped(&below, &along, lo, true)
}

/// How far each of the four bands and the page behind them have come at `e`:
/// 0 before they come in, 1 past the other side.
pub(crate) fn fronts(e: f32) -> [f32; 5] {
    const APART: f32 = 0.12;
    std::array::from_fn(|k| (e * (1.0 + 4.0 * APART) - k as f32 * APART).clamp(0.0, 1.0))
}

/// The slats of «Persianas».
const SLATS: usize = 8;

/// The share of the way across that the slat `k` has open at `e`.
fn slat(k: usize, e: f32) -> (f32, f32) {
    let n = SLATS as f32;
    let start = k as f32 / n;
    (start, start + e / n)
}

/// `from` giving way to `to`, `t` of the way through, from 0 to 1.
pub(crate) fn paint(
    painter: &Painter,
    change: &PageTransition,
    t: f32,
    (from, to): (Side, Side),
    bands: [Color32; 4],
) {
    let stage = from.rect.union(to.rect);
    let painter = &painter.with_clip_rect(painter.clip_rect().intersect(stage));
    let t = t.clamp(0.0, 1.0);
    let e = ease(t);
    let way = change.way();
    let (dx, dy) = way.step();
    let room = Vec2::new(dx * stage.width(), dy * stage.height());
    match change.kind {
        TransitionKind::Dissolve | TransitionKind::Match => {
            // Under a page as large it stays whole, so nothing shows through.
            let covered = to.rect.expand(0.5).contains_rect(from.rect);
            from.whole(painter, Vec2::ZERO, if covered { 1.0 } else { 1.0 - t });
            to.whole(painter, Vec2::ZERO, t);
        }
        TransitionKind::Slide => {
            from.whole(painter, room * e, 1.0);
            to.whole(painter, room * (e - 1.0), 1.0);
        }
        TransitionKind::Circle => {
            let centre = stage.center();
            let far = stage.size().length() / 2.0 + 1.0;
            if way == TransitionDirection::In {
                to.whole(painter, Vec2::ZERO, 1.0);
                from.disc(painter, centre, far * (1.0 - e));
            } else {
                from.whole(painter, Vec2::ZERO, 1.0);
                to.disc(painter, centre, far * e);
            }
        }
        TransitionKind::Line => {
            from.part(painter, &swept(from.rect, stage, way, (e, 1.0)));
            to.part(painter, &swept(to.rect, stage, way, (0.0, e)));
        }
        TransitionKind::Colors => {
            let at = fronts(e);
            from.part(painter, &swept(from.rect, stage, way, (at[0], 1.0)));
            for (k, color) in bands.into_iter().enumerate() {
                let band = swept(stage, stage, way, (at[k + 1], at[k]));
                if band.len() > 2 && at[k] > at[k + 1] {
                    painter.add(egui::Shape::convex_polygon(band, color, Stroke::NONE));
                }
            }
            to.part(painter, &swept(to.rect, stage, way, (0.0, at[4])));
        }
        TransitionKind::Flow => {
            // The faster it goes, the longer the trail it leaves.
            let speed = (std::f32::consts::PI * t).sin();
            let sides = [(from, e), (to, e - 1.0)];
            for (side, at) in sides {
                side.whole(painter, room * at, 1.0);
            }
            for ghost in 1..=5 {
                let back = ghost as f32 * 0.035 * speed;
                for (side, at) in sides {
                    side.whole(painter, room * (at - back), 0.22 * speed);
                }
            }
        }
        TransitionKind::Stack => {
            let small = Side {
                rect: Rect::from_center_size(
                    from.rect.center(),
                    from.rect.size() * (1.0 - 0.08 * e),
                ),
                ..from
            };
            small.whole(painter, Vec2::ZERO, 1.0 - 0.6 * e);
            to.whole(painter, room * (e - 1.0), 1.0);
        }
        TransitionKind::Zoom => {
            let sized = |side: Side, by: f32| Side {
                rect: Rect::from_center_size(side.rect.center(), side.rect.size() * by),
                ..side
            };
            if way == TransitionDirection::Out {
                // The old one goes away and leaves the new one behind it.
                sized(to, 1.25 - 0.25 * e).whole(painter, Vec2::ZERO, 1.0);
                sized(from, 1.0 - 0.6 * e).whole(painter, Vec2::ZERO, 1.0 - e);
            } else {
                sized(from, 1.0 + 0.4 * e).whole(painter, Vec2::ZERO, 1.0);
                sized(to, 0.4 + 0.6 * e).whole(painter, Vec2::ZERO, e);
            }
        }
        TransitionKind::Blinds => {
            from.whole(painter, Vec2::ZERO, 1.0);
            for k in 0..SLATS {
                let slat = swept(to.rect, stage, way, slat(k, e));
                to.part(painter, &slat);
            }
        }
        TransitionKind::Swing => {
            from.whole(painter, Vec2::ZERO, 1.0);
            let pivot = corner_of(stage, change.corner);
            let turn = if way == TransitionDirection::Counterclockwise {
                1.0
            } else {
                -1.0
            };
            let turned =
                egui::emath::Rot2::from_angle(turn * std::f32::consts::FRAC_PI_2 * (1.0 - e));
            let mut mesh = Mesh::with_texture(to.texture);
            mesh.add_rect_with_uv(to.rect, WHOLE, Color32::WHITE);
            mesh.rotate(turned, pivot);
            painter.add(mesh);
        }
    }
}

/// The corner `corner` of `rect`.
pub(crate) fn corner_of(rect: Rect, corner: TransitionCorner) -> Pos2 {
    match corner {
        TransitionCorner::TopLeft => rect.left_top(),
        TransitionCorner::TopRight => rect.right_top(),
        TransitionCorner::BottomLeft => rect.left_bottom(),
        TransitionCorner::BottomRight => rect.right_bottom(),
    }
}

/// An arrow of `len` round `centre`, pointing `to`.
pub(crate) fn arrow(painter: &Painter, centre: Pos2, to: Vec2, len: f32, stroke: Stroke) {
    let to = to.normalized();
    let (tail, tip) = (centre - to * len / 2.0, centre + to * len / 2.0);
    painter.line_segment([tail, tip], stroke);
    for side in [-1.0, 1.0] {
        let back = (-to + to.rot90() * side) * len * 0.26;
        painter.line_segment([tip, tip + back], stroke);
    }
}

/// The drawing that stands for a kind, `None` for no transition, in `rect`;
/// in small it goes without its arrow.
pub(crate) fn glyph(painter: &Painter, rect: Rect, kind: Option<TransitionKind>, ink: Color32) {
    let small = rect.width() < 40.0;
    let size = if small {
        Vec2::new(rect.width() * 0.9, rect.width() * 0.62)
    } else {
        Vec2::new(50.0, 33.0)
    };
    let page = Rect::from_center_size(rect.center(), size);
    let (light, mid) = (ink.gamma_multiply(0.28), ink.gamma_multiply(0.58));
    let round = if small { 2.0 } else { 4.0 };
    let line = Stroke::new(if small { 1.5 } else { 2.0 }, ink);
    let x = |share: f32| page.left() + page.width() * share;
    let bar = |a: f32, b: f32, color: Color32| {
        let part = Rect::from_min_max(Pos2::new(x(a), page.top()), Pos2::new(x(b), page.bottom()));
        let r = |on: bool| if on { round as u8 } else { 0 };
        let corners = egui::CornerRadius {
            nw: r(a <= 0.0),
            sw: r(a <= 0.0),
            ne: r(b >= 1.0),
            se: r(b >= 1.0),
        };
        painter.rect_filled(part, corners, color);
    };
    let under = |to: Vec2| {
        if !small {
            let at = Pos2::new(page.center().x, page.bottom() + 12.0);
            arrow(painter, at, to, 16.0, Stroke::new(1.5, ink));
        }
    };
    let left = Vec2::new(-1.0, 0.0);
    let Some(kind) = kind else {
        painter.line_segment([page.left_bottom(), page.right_top()], line);
        return;
    };
    match kind {
        TransitionKind::Dissolve => {
            for (k, share) in [0.28, 0.5, 0.72, 1.0].into_iter().enumerate() {
                let k = k as f32;
                bar(k / 4.0, (k + 1.0) / 4.0, ink.gamma_multiply(share));
            }
        }
        TransitionKind::Slide => {
            bar(0.0, 0.32, light);
            bar(0.36, 1.0, ink);
            under(left);
        }
        TransitionKind::Circle => {
            bar(0.0, 1.0, light);
            painter.circle_filled(page.center(), page.height() * 0.42, mid);
            painter.circle_filled(page.center(), page.height() * 0.22, ink);
        }
        TransitionKind::Colors => {
            bar(0.0, 0.18, light);
            bar(0.18, 0.28, ink);
            bar(0.28, 0.54, mid);
            bar(0.54, 1.0, ink);
            under(left);
        }
        TransitionKind::Line => {
            bar(0.0, 0.4, light);
            bar(0.4, 1.0, ink);
            painter.line_segment(
                [
                    Pos2::new(x(0.4), page.top() - page.height() * 0.18),
                    Pos2::new(x(0.4), page.bottom() + page.height() * 0.18),
                ],
                line,
            );
            under(left);
        }
        TransitionKind::Match => {
            bar(0.0, 1.0, light);
            let r = page.height() * 0.2;
            for (at, share) in [(0.24, 0.35), (0.48, 0.6), (0.76, 1.0)] {
                let c = Pos2::new(x(at), page.center().y);
                let points = [
                    c - Vec2::new(0.0, r),
                    c + Vec2::new(r, 0.0),
                    c + Vec2::new(0.0, r),
                    c - Vec2::new(r, 0.0),
                ];
                painter.add(egui::Shape::convex_polygon(
                    points.to_vec(),
                    ink.gamma_multiply(share),
                    Stroke::NONE,
                ));
            }
        }
        TransitionKind::Flow => {
            bar(0.12, 0.48, light);
            bar(0.48, 1.0, ink);
            for (from, to, y) in [(0.0, 0.34, 0.2), (-0.12, 0.26, 0.5), (0.04, 0.4, 0.8)] {
                let y = page.top() + page.height() * y;
                painter.line_segment([Pos2::new(x(from), y), Pos2::new(x(to), y)], line);
            }
        }
        TransitionKind::Stack => {
            let under = page.shrink2(Vec2::new(page.width() * 0.08, 0.0));
            let drop = page.height() * 0.22;
            painter.rect_filled(under.translate(Vec2::new(0.0, drop)), round, light);
            painter.rect_filled(page.translate(Vec2::new(0.0, -drop / 2.0)), round, ink);
            if !small {
                let at = Pos2::new(page.right() + 11.0, page.center().y);
                arrow(painter, at, Vec2::DOWN, 16.0, Stroke::new(1.5, ink));
            }
        }
        TransitionKind::Zoom => {
            bar(0.0, 1.0, light);
            for (by, color) in [(0.66, mid), (0.36, ink)] {
                let inner = Rect::from_center_size(page.center(), page.size() * by);
                painter.rect_filled(inner, round * 0.6, color);
            }
        }
        TransitionKind::Blinds => {
            bar(0.0, 1.0, light);
            for k in 0..4 {
                let k = k as f32 / 4.0;
                bar(k, k + 0.14, ink);
            }
            under(left);
        }
        TransitionKind::Swing => {
            bar(0.0, 1.0, light);
            let cut = [
                page.left_top(),
                Pos2::new(x(0.72), page.top()),
                Pos2::new(x(0.88), page.top() + page.height() * 0.4),
                Pos2::new(x(0.2), page.bottom()),
                page.left_bottom(),
            ];
            painter.add(egui::Shape::convex_polygon(cut.to_vec(), ink, Stroke::NONE));
            if !small {
                let c = Pos2::new(x(0.1), page.top() + 2.0);
                let points: Vec<Pos2> = (0..=10)
                    .map(|i| c + Vec2::angled(3.3 + i as f32 * 0.13) * Vec2::new(18.0, 15.0))
                    .collect();
                let tip = points[10];
                painter.add(egui::Shape::line(points, Stroke::new(1.5, ink)));
                for back in [Vec2::new(-5.0, -3.5), Vec2::new(-4.5, 4.5)] {
                    painter.line_segment([tip, tip + back], Stroke::new(1.5, ink));
                }
            }
        }
    }
}

/// The mark of «Transición» where there is none yet: pages one after another.
pub(crate) fn mark(painter: &Painter, rect: Rect, ink: Color32) {
    let r = rect.height() * 0.32;
    for (k, share) in [(2, 0.35), (1, 0.6), (0, 1.0)] {
        let c = rect.center() + Vec2::new(k as f32 * r * 0.55 - r * 0.85, 0.0);
        let mut points = vec![c + Vec2::new(0.0, r), c - Vec2::new(0.0, r)];
        points.extend((0..=8).map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 8.0;
            c + Vec2::angled(a) * r
        }));
        let stroke = Stroke::new(1.5, ink.gamma_multiply(share));
        if k == 0 {
            painter.add(egui::Shape::closed_line(points, stroke));
        } else {
            painter.add(egui::Shape::line(points[2..].to_vec(), stroke));
        }
    }
}

/// The name of a kind in the catalog.
pub(crate) fn name(kind: Option<TransitionKind>) -> &'static str {
    match kind {
        None => "transition.none",
        Some(TransitionKind::Dissolve) => "transition.dissolve",
        Some(TransitionKind::Slide) => "transition.slide",
        Some(TransitionKind::Circle) => "transition.circle",
        Some(TransitionKind::Colors) => "transition.colors",
        Some(TransitionKind::Line) => "transition.line",
        Some(TransitionKind::Match) => "transition.match",
        Some(TransitionKind::Flow) => "transition.flow",
        Some(TransitionKind::Stack) => "transition.stack",
        Some(TransitionKind::Zoom) => "transition.zoom",
        Some(TransitionKind::Blinds) => "transition.blinds",
        Some(TransitionKind::Swing) => "transition.swing",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TransitionDirection as D;

    fn area(points: &[Pos2]) -> f32 {
        let n = points.len();
        (0..n)
            .map(|i| points[i].x * points[(i + 1) % n].y - points[(i + 1) % n].x * points[i].y)
            .sum::<f32>()
            .abs()
            / 2.0
    }

    #[test]
    fn s172_05_an_edge_sweeps_the_page_from_the_right_side() {
        let page = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(200.0, 100.0));
        // To the left, the new page shows first at the right.
        let quarter = swept(page, page, D::Left, (0.0, 0.25));
        let bounds = Rect::from_points(&quarter);
        assert!((bounds.left() - 160.0).abs() < 0.01 && (bounds.right() - 210.0).abs() < 0.01);
        let down = Rect::from_points(&swept(page, page, D::Down, (0.0, 0.25)));
        assert!((down.top() - 20.0).abs() < 0.01 && (down.bottom() - 45.0).abs() < 0.01);
        for way in D::ALL.into_iter().filter(|w| w.step() != (0.0, 0.0)) {
            for e in [0.0, 0.1, 0.5, 0.8, 1.0] {
                let new = area(&swept(page, page, way, (0.0, e)));
                let old = area(&swept(page, page, way, (e, 1.0)));
                assert!((new + old - 20_000.0).abs() < 1.0, "{way:?} {e}");
            }
            assert!(area(&swept(page, page, way, (0.0, 1.0))) > 19_999.0);
        }
    }

    #[test]
    fn s172_05_the_bands_pass_and_leave_the_page() {
        assert_eq!(fronts(0.0), [0.0; 5]);
        assert_eq!(fronts(1.0), [1.0; 5]);
        let half = fronts(0.5);
        assert!(half.windows(2).all(|w| w[0] > w[1]), "{half:?}");
    }

    #[test]
    fn s172_05_the_slats_open_to_the_whole_page() {
        for k in 0..SLATS - 1 {
            assert_eq!(slat(k, 0.0).0, slat(k, 0.0).1);
            assert_eq!(slat(k, 1.0).1, slat(k + 1, 1.0).0);
        }
        assert_eq!((slat(0, 1.0).0, slat(SLATS - 1, 1.0).1), (0.0, 1.0));
    }

    #[test]
    fn s172_05_every_kind_starts_and_ends_softly() {
        assert_eq!((ease(0.0), ease(1.0)), (0.0, 1.0));
        assert!((ease(0.5) - 0.5).abs() < 1e-6);
        assert!((0..100).all(|i| ease(i as f32 / 100.0) <= ease((i + 1) as f32 / 100.0)));
    }
}
