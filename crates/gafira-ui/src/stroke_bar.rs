//! The outline's style in the context bar (spec 128): its pattern, ends,
//! corners and the marks at the ends of an open path, each a button that
//! draws the current choice and opens a menu that draws every option, so
//! the shape of an arrowhead or a dash is seen before it is chosen.

use super::*;
use gafira_doc::{LineCap, ShapeStroke, StrokeCap, StrokeDash, StrokeJoin};

/// The size of a drawn sample in a button, in points.
const SAMPLE: Vec2 = Vec2::new(22.0, 16.0);
/// The size of a drawn sample in a menu, in points.
const MENU_SAMPLE: Vec2 = Vec2::new(36.0, 18.0);

const DASHES: [(StrokeDash, &str); 4] = [
    (StrokeDash::Solid, "inspector.dash_solid"),
    (StrokeDash::Dashed, "inspector.dash_dashed"),
    (StrokeDash::Dotted, "inspector.dash_dotted"),
    (StrokeDash::DashDot, "inspector.dash_dash_dot"),
];
const CAPS: [(StrokeCap, &str); 3] = [
    (StrokeCap::Butt, "inspector.cap_butt"),
    (StrokeCap::Round, "inspector.cap_round"),
    (StrokeCap::Square, "inspector.cap_square"),
];
const JOINS: [(StrokeJoin, &str); 3] = [
    (StrokeJoin::Miter, "inspector.join_miter"),
    (StrokeJoin::Round, "inspector.join_round"),
    (StrokeJoin::Bevel, "inspector.join_bevel"),
];
const MARKS: [(LineCap, &str); 9] = [
    (LineCap::None, "inspector.mark_none"),
    (LineCap::Arrow, "inspector.mark_arrow"),
    (LineCap::CircleFilled, "inspector.mark_circle_filled"),
    (LineCap::Circle, "inspector.mark_circle"),
    (LineCap::SquareFilled, "inspector.mark_square_filled"),
    (LineCap::Square, "inspector.mark_square"),
    (LineCap::DiamondFilled, "inspector.mark_diamond_filled"),
    (LineCap::Diamond, "inspector.mark_diamond"),
    (LineCap::Bar, "inspector.mark_bar"),
];

/// Whether `shape` shows the outline's style in the bar: a shape with an
/// outline, not a line, a frame or a photo.
pub(super) fn has_stroke_bar(shape: &Shape) -> bool {
    shape.stroke.is_some_and(|s| s.width > 0.0)
        && shape.line.is_none()
        && shape.frame.is_none()
        && shape.image.is_none()
        && shape.text.is_none()
}

/// Whether the path of `shape` is open, so its ends take marks.
fn open_path(shape: &Shape) -> bool {
    match &shape.geometry {
        ShapeGeometry::Path(path) => !path
            .commands
            .iter()
            .any(|c| matches!(c, gafira_doc::PathCommand::Close)),
        _ => false,
    }
}

/// The width of a line in its bar (owner request).
pub(super) fn line_bar(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    shape: &Shape,
    asked: &mut Asked,
) {
    let Some((line, _)) = &shape.line else {
        return;
    };
    let max = gafira_doc::LineNode::MAX_WIDTH;
    if let Some(width) = width_field(ui, theme, texts, (line.width, max)) {
        asked.line_width = Some(width);
    }
    // How it runs, its pattern and its two ends (spec 152).
    let ink = theme.c("text");
    if let Some(v) = choice(
        ui,
        theme,
        texts,
        ("bar.line.route", "inspector.route"),
        line.route,
        &ROUTES,
        &|p, r, v| paint_route(p, r, v, ink),
    ) {
        asked.line_route = Some(v);
    }
    let dash = match line.dash {
        gafira_doc::LineDash::Solid => StrokeDash::Solid,
        gafira_doc::LineDash::Dashed => StrokeDash::Dashed,
        gafira_doc::LineDash::Dotted => StrokeDash::Dotted,
    };
    if let Some(v) = choice(
        ui,
        theme,
        texts,
        ("bar.line.dash", "inspector.dash"),
        dash,
        &DASHES[..3],
        &|p, r, v| paint_dash(p, r, v, ink),
    ) {
        asked.line_dash = Some(match v {
            StrokeDash::Dashed => gafira_doc::LineDash::Dashed,
            StrokeDash::Dotted => gafira_doc::LineDash::Dotted,
            _ => gafira_doc::LineDash::Solid,
        });
    }
    bar_gap(ui, theme);
    let (mut start, mut end) = (line.start.cap, line.end.cap);
    if let Some(v) = choice(
        ui,
        theme,
        texts,
        ("bar.line.start", "inspector.start_mark"),
        start,
        &MARKS,
        &|p, r, v| paint_mark(p, r, v, false, ink),
    ) {
        start = v;
    }
    let swap = IconButton::new(Icon::ArrowsLeftRight, plain(texts, "inspector.swap_marks"))
        .small()
        .show(ui, theme);
    if swap.clicked() {
        std::mem::swap(&mut start, &mut end);
    }
    if let Some(v) = choice(
        ui,
        theme,
        texts,
        ("bar.line.end", "inspector.end_mark"),
        end,
        &MARKS,
        &|p, r, v| paint_mark(p, r, v, true, ink),
    ) {
        end = v;
    }
    if (start, end) != (line.start.cap, line.end.cap) {
        asked.line_caps = Some((start, end));
    }
}

const ROUTES: [(gafira_doc::LineRoute, &str); 3] = [
    (gafira_doc::LineRoute::Straight, "inspector.route_straight"),
    (gafira_doc::LineRoute::Curved, "inspector.route_curved"),
    (gafira_doc::LineRoute::Elbow, "inspector.route_elbow"),
];

/// A sample of how a line runs (spec 152): a straight diagonal, a curve or
/// an elbow, from the bottom left to the top right of `rect`.
fn paint_route(painter: &egui::Painter, rect: Rect, route: gafira_doc::LineRoute, ink: Color32) {
    let r = rect.shrink(2.0);
    let (a, b) = (r.left_bottom(), r.right_top());
    let stroke = Stroke::new(1.5, ink);
    match route {
        gafira_doc::LineRoute::Straight => {
            painter.line_segment([a, b], stroke);
        }
        gafira_doc::LineRoute::Curved => {
            let points: Vec<Pos2> = (0..=16)
                .map(|k| {
                    let t = k as f32 / 16.0;
                    let c = Pos2::new(r.left() + r.width() * 0.15, r.top());
                    let u = 1.0 - t;
                    Pos2::new(
                        u * u * a.x + 2.0 * u * t * c.x + t * t * b.x,
                        u * u * a.y + 2.0 * u * t * c.y + t * t * b.y,
                    )
                })
                .collect();
            painter.add(egui::Shape::line(points, stroke));
        }
        gafira_doc::LineRoute::Elbow => {
            let mid = r.center().x;
            painter.add(egui::Shape::line(
                vec![a, Pos2::new(mid, a.y), Pos2::new(mid, b.y), b],
                stroke,
            ));
        }
    }
}

/// The width of a frame's outline in its bar (owner request), once it
/// has one.
pub(super) fn frame_bar(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    shape: &Shape,
    asked: &mut Asked,
) {
    let Some(stroke) = shape.stroke.filter(|_| shape.frame.is_some()) else {
        return;
    };
    if let Some(width) = width_field(ui, theme, texts, (stroke.width, ShapeStroke::MAX_WIDTH)) {
        asked.stroke = Some(Some(stroke.with(stroke.color, width)));
    }
}

/// The width field of the bar, named by three lines from thin to thick:
/// the width typed or dragged this frame.
fn width_field(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    (width, max): (f64, f64),
) -> Option<f64> {
    let (glyph, _) = ui.allocate_exact_size(Vec2::new(16.0, BAR_CONTROL), egui::Sense::hover());
    let muted = theme.c("text.secondary");
    for (i, w) in [1.0_f32, 2.0, 3.0].into_iter().enumerate() {
        let y = glyph.center().y - 5.0 + i as f32 * 5.0;
        ui.painter().line_segment(
            [
                Pos2::new(glyph.left() + 1.0, y),
                Pos2::new(glyph.right() - 1.0, y),
            ],
            Stroke::new(w, muted),
        );
    }
    let mut width = width;
    let drag = egui::DragValue::new(&mut width)
        .speed(0.5)
        .range(0.0..=max)
        .max_decimals(1)
        .suffix(" px");
    ui.add_sized(Vec2::new(56.0, BAR_CONTROL), drag)
        .on_hover_text(plain(texts, "inspector.outline_width"))
        .changed()
        .then_some(width)
}

/// The outline's style of `shape` in the bar; a change asks for the new
/// outline.
pub(super) fn stroke_bar(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    shape: &Shape,
    asked: &mut Asked,
) {
    let Some(stroke) = shape.stroke else {
        return;
    };
    let ink = theme.c("text");
    let mut next = stroke;
    // The width first.
    if let Some(width) = width_field(ui, theme, texts, (stroke.width, ShapeStroke::MAX_WIDTH)) {
        next.width = width;
    }
    if let Some(v) = choice(
        ui,
        theme,
        texts,
        ("bar.stroke.dash", "inspector.dash"),
        stroke.dash,
        &DASHES,
        &|p, r, v| paint_dash(p, r, v, ink),
    ) {
        next.dash = v;
    }
    // Dashes stretch a little so each end falls on a whole dash.
    if matches!(next.dash, StrokeDash::Dashed | StrokeDash::DashDot) {
        let fit = ui
            .selectable_label(stroke.fit_dashes, plain(texts, "inspector.fit_dashes"))
            .on_hover_text(plain(texts, "inspector.fit_dashes_hint"));
        if fit.clicked() {
            next.fit_dashes = !stroke.fit_dashes;
        }
    }
    if let Some(v) = choice(
        ui,
        theme,
        texts,
        ("bar.stroke.cap", "inspector.cap"),
        stroke.cap,
        &CAPS,
        &|p, r, v| paint_cap(p, r, v, ink),
    ) {
        next.cap = v;
    }
    if let Some(v) = choice(
        ui,
        theme,
        texts,
        ("bar.stroke.join", "inspector.join"),
        stroke.join,
        &JOINS,
        &|p, r, v| paint_join(p, r, v, ink),
    ) {
        next.join = v;
    }
    // The marks only mean something at the ends of an open path; a closed
    // one keeps them for when it opens (spec 128 §3).
    if open_path(shape) {
        bar_gap(ui, theme);
        if let Some(v) = choice(
            ui,
            theme,
            texts,
            ("bar.stroke.start", "inspector.start_mark"),
            stroke.start,
            &MARKS,
            &|p, r, v| paint_mark(p, r, v, false, ink),
        ) {
            next.start = v;
        }
        let swap = IconButton::new(Icon::ArrowsLeftRight, plain(texts, "inspector.swap_marks"))
            .small()
            .show(ui, theme);
        if swap.clicked() {
            std::mem::swap(&mut next.start, &mut next.end);
        }
        if let Some(v) = choice(
            ui,
            theme,
            texts,
            ("bar.stroke.end", "inspector.end_mark"),
            stroke.end,
            &MARKS,
            &|p, r, v| paint_mark(p, r, v, true, ink),
        ) {
            next.end = v;
        }
        // How large both marks are, in percent.
        if stroke.start != LineCap::None || stroke.end != LineCap::None {
            let mut percent = stroke.mark_size * 100.0;
            let range = ShapeStroke::MARK_SIZE;
            if bar_number(
                ui,
                theme,
                (
                    BarName::Word(plain(texts, "inspector.mark_size_short")),
                    Some(plain(texts, "inspector.mark_size")),
                ),
                &mut percent,
                (range.start() * 100.0..=range.end() * 100.0, " %"),
                (1.0, 0),
            ) {
                next.mark_size = percent / 100.0;
            }
        }
    }
    if next != stroke {
        asked.stroke = Some(Some(next));
    }
}

/// A button drawing `now` that opens a menu drawing every option with its
/// name; the option picked, when it differs.
fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    (id, name): (&str, &'static str),
    now: T,
    options: &[(T, &'static str)],
    paint: &dyn Fn(&egui::Painter, Rect, T),
) -> Option<T> {
    let current = options
        .iter()
        .find(|(v, _)| *v == now)
        .map_or_else(String::new, |(_, key)| plain(texts, key));
    let size = Vec2::new(SAMPLE.x + 16.0, BAR_CONTROL);
    let (rect, button) = ui.allocate_exact_size(size, egui::Sense::click());
    let visuals = ui.style().interact(&button);
    ui.painter().rect(
        rect,
        px(theme.tokens.radius.sm),
        visuals.weak_bg_fill,
        visuals.bg_stroke,
        egui::StrokeKind::Inside,
    );
    let sample = Rect::from_center_size(
        Pos2::new(rect.left() + 4.0 + SAMPLE.x / 2.0, rect.center().y),
        SAMPLE,
    );
    paint(ui.painter(), sample, now);
    // A small caret: this opens a menu.
    let c = Pos2::new(rect.right() - 6.0, rect.center().y);
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            c + Vec2::new(-3.0, -1.5),
            c + Vec2::new(3.0, -1.5),
            c + Vec2::new(0.0, 2.0),
        ],
        theme.c("text.secondary"),
        Stroke::NONE,
    ));
    let button = button.on_hover_text(format!("{}: {current}", plain(texts, name)));
    let mut chosen = None;
    egui::Popup::menu(&button)
        .id(egui::Id::new(id))
        .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
        .show(|ui| {
            widgets::menu_style(ui, theme);
            // As wide as the sample and the longest name, no wider (owner
            // request).
            let widest = options
                .iter()
                .map(|(_, key)| {
                    ui.painter()
                        .layout_no_wrap(plain(texts, key), theme.font("ui-label"), theme.c("text"))
                        .size()
                        .x
                })
                .fold(0.0, f32::max);
            let width = 8.0 + MENU_SAMPLE.x + 10.0 + widest + 10.0;
            ui.set_width(width);
            for (value, key) in options {
                let row = Vec2::new(width, BAR_CONTROL + 2.0);
                let (row_rect, row) = ui.allocate_exact_size(row, egui::Sense::click());
                if row.hovered() || *value == now {
                    let fill = if *value == now {
                        theme.c("primary.bg").gamma_multiply(0.15)
                    } else {
                        ui.style().visuals.widgets.hovered.weak_bg_fill
                    };
                    ui.painter()
                        .rect_filled(row_rect, px(theme.tokens.radius.sm), fill);
                }
                let sample = Rect::from_center_size(
                    Pos2::new(
                        row_rect.left() + 8.0 + MENU_SAMPLE.x / 2.0,
                        row_rect.center().y,
                    ),
                    MENU_SAMPLE,
                );
                paint(ui.painter(), sample, *value);
                ui.painter().text(
                    Pos2::new(sample.right() + 10.0, row_rect.center().y),
                    Align2::LEFT_CENTER,
                    plain(texts, key),
                    theme.font("ui-label"),
                    theme.c("text"),
                );
                if row.clicked() {
                    chosen = Some(*value);
                }
            }
        });
    chosen.filter(|v| *v != now)
}

/// A straight sample of the pattern `dash` across `rect`.
fn paint_dash(painter: &egui::Painter, rect: Rect, dash: StrokeDash, ink: Color32) {
    let y = rect.center().y;
    let (x0, x1) = (rect.left() + 1.0, rect.right() - 1.0);
    let w = 2.0;
    let line = |a: f32, b: f32| {
        painter.line_segment([Pos2::new(a, y), Pos2::new(b, y)], Stroke::new(w, ink));
    };
    let dot = |x: f32| {
        painter.circle_filled(Pos2::new(x, y), w / 2.0 + 0.3, ink);
    };
    match dash {
        StrokeDash::Solid => line(x0, x1),
        StrokeDash::Dashed => {
            let mut x = x0;
            while x < x1 {
                line(x, (x + 4.0 * w).min(x1));
                x += 6.0 * w;
            }
        }
        StrokeDash::Dotted => {
            let mut x = x0 + w / 2.0;
            while x <= x1 {
                dot(x);
                x += 2.0 * w;
            }
        }
        StrokeDash::DashDot => {
            let mut x = x0;
            while x < x1 {
                line(x, (x + 4.0 * w).min(x1));
                if x + 6.0 * w <= x1 {
                    dot(x + 6.0 * w);
                }
                x += 8.0 * w;
            }
        }
    }
}

/// A thick line ending at the middle right of `rect` with the end `cap`,
/// and a thin line through the end point, so the cap shows past it.
fn paint_cap(painter: &egui::Painter, rect: Rect, cap: StrokeCap, ink: Color32) {
    let half = 4.0;
    let y = rect.center().y;
    let end = rect.right() - 9.0;
    let body = Rect::from_min_max(
        Pos2::new(rect.left() + 2.0, y - half),
        Pos2::new(end, y + half),
    );
    painter.rect_filled(body, 0.0, ink);
    match cap {
        StrokeCap::Butt => {}
        StrokeCap::Round => {
            painter.circle_filled(Pos2::new(end, y), half, ink);
        }
        StrokeCap::Square => {
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(end, y - half), Pos2::new(end + half, y + half)),
                0.0,
                ink,
            );
        }
    }
    painter.vline(
        end,
        rect.y_range(),
        Stroke::new(1.0, Color32::from_rgb(0xFF, 0x6A, 0x55)),
    );
}

/// A thick corner, two strokes meeting at the top of `rect`, with `join`.
fn paint_join(painter: &egui::Painter, rect: Rect, join: StrokeJoin, ink: Color32) {
    let half = 3.0;
    let a = Pos2::new(rect.left() + 3.0, rect.bottom() - 1.0);
    let c = Pos2::new(rect.center().x, rect.top() + 4.0);
    let b = Pos2::new(rect.right() - 3.0, rect.bottom() - 1.0);
    // Each stroke as a quad, its sides `half` from the centre line.
    let side = |p: Pos2, q: Pos2| {
        let d = (q - p).normalized();
        let n = Vec2::new(-d.y, d.x) * half;
        (n, [p + n, q + n, q - n, p - n])
    };
    let (n1, q1) = side(a, c);
    let (n2, q2) = side(c, b);
    painter.add(egui::Shape::convex_polygon(q1.to_vec(), ink, Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(q2.to_vec(), ink, Stroke::NONE));
    // The outer corners, on the side away from the bend.
    let (o1, o2) = (c - n1, c - n2);
    match join {
        StrokeJoin::Round => {
            painter.circle_filled(c, half, ink);
        }
        StrokeJoin::Bevel => {
            painter.add(egui::Shape::convex_polygon(
                vec![c, o1, o2],
                ink,
                Stroke::NONE,
            ));
        }
        StrokeJoin::Miter => {
            let d1 = (c - a).normalized();
            let d2 = (c - b).normalized();
            // Where the outer edges meet.
            let along = |o: Pos2, d: Vec2, p: Pos2, e: Vec2| {
                let den = d.x * e.y - d.y * e.x;
                if den.abs() < 1e-3 {
                    return None;
                }
                let t = ((p.x - o.x) * e.y - (p.y - o.y) * e.x) / den;
                Some(o + d * t)
            };
            let point = along(o1, d1, o2, d2).unwrap_or(c);
            painter.add(egui::Shape::convex_polygon(
                vec![c, o1, point, o2],
                ink,
                Stroke::NONE,
            ));
        }
    }
}

/// A line across `rect` with the mark `cap` at its right end (`at_end`)
/// or its left one.
fn paint_mark(painter: &egui::Painter, rect: Rect, cap: LineCap, at_end: bool, ink: Color32) {
    let y = rect.center().y;
    let size = 5.0;
    let (tip, dir) = if at_end {
        (Pos2::new(rect.right() - 2.0, y), Vec2::new(1.0, 0.0))
    } else {
        (Pos2::new(rect.left() + 2.0, y), Vec2::new(-1.0, 0.0))
    };
    let other = if at_end {
        Pos2::new(rect.left() + 2.0, y)
    } else {
        Pos2::new(rect.right() - 2.0, y)
    };
    let stroke = Stroke::new(1.5, ink);
    let normal = Vec2::new(0.0, 1.0);
    let reach = match cap {
        LineCap::None | LineCap::Arrow | LineCap::Bar => 0.0,
        _ => size * 2.0,
    };
    painter.line_segment([other, tip - dir * reach], stroke);
    let centre = tip - dir * size;
    match cap {
        LineCap::None => {}
        LineCap::Arrow => {
            let back = tip - dir * size * 1.6;
            painter.line_segment([back + normal * size, tip], stroke);
            painter.line_segment([back - normal * size, tip], stroke);
        }
        LineCap::Circle => {
            painter.circle_stroke(centre, size, stroke);
        }
        LineCap::CircleFilled => {
            painter.circle_filled(centre, size, ink);
        }
        LineCap::Bar => {
            painter.line_segment([tip + normal * size, tip - normal * size], stroke);
        }
        LineCap::Square | LineCap::SquareFilled => {
            let r = Rect::from_center_size(centre, Vec2::splat(size * 1.6));
            if cap == LineCap::SquareFilled {
                painter.rect_filled(r, 0.0, ink);
            } else {
                painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Middle);
            }
        }
        LineCap::Diamond | LineCap::DiamondFilled => {
            let points = vec![
                tip,
                centre + normal * size,
                centre - dir * size,
                centre - normal * size,
            ];
            if cap == LineCap::DiamondFilled {
                painter.add(egui::Shape::convex_polygon(points, ink, Stroke::NONE));
            } else {
                painter.add(egui::Shape::closed_line(points, stroke));
            }
        }
    }
}
