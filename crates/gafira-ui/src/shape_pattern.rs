//! «Patrón» in the fill of a shape (spec 149, S149-06): the patterns of the
//! page backgrounds, drawn on a swatch each, the colour or gradient of the
//! pattern and the size of its cells.

use super::*;
use gafira_doc::{PatternKind, ShapePattern};

/// The pattern a shape starts with: dots in Gafira's dark ink.
pub(super) fn start() -> ShapePattern {
    ShapePattern::new(PatternKind::Dots, crate::colors::hex(0x18243B))
}

/// The fields of the pattern of `shape`; a change asks for the new one.
pub(super) fn pattern_fields(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    pattern: &ShapePattern,
    asked: &mut Asked,
) {
    let mut next = pattern.clone();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0);
        for kind in PatternKind::ALL {
            let chosen = kind == pattern.kind;
            let response = swatch(ui, theme, |painter, rect| {
                tile(painter, rect, kind, pattern.color);
                if chosen {
                    painter.rect_stroke(
                        rect,
                        6.0,
                        Stroke::new(2.0, theme.c("primary.bg")),
                        egui::StrokeKind::Inside,
                    );
                }
            });
            if response.clicked() {
                next.kind = kind;
            }
        }
    });
    ui.add_space(8.0);
    ui.label(plain(texts, "background.pattern_color"));
    // A colour or a gradient (spec 147's choice).
    if let Some(gradient) = paint_kind_fields(ui, texts, (pattern.gradient.as_ref(), pattern.color))
    {
        next.gradient = gradient;
    }
    if pattern.gradient.is_none()
        && let Some(color) = color_button(ui, Some(pattern.color))
    {
        next.color = color;
    }
    ui.add_space(6.0);
    field_row(ui, |ui| {
        ui.label(plain(texts, "inspector.pattern_size"));
        let mut cell = pattern.cell;
        let field = egui::DragValue::new(&mut cell)
            .speed(0.5)
            .range(ShapePattern::MIN_CELL..=ShapePattern::MAX_CELL)
            .max_decimals(0)
            .suffix(" px");
        if ui.add(field).changed() {
            next.cell = cell;
        }
    });
    if next != *pattern {
        asked.pattern = Some(Some(next));
    }
}

/// `kind` in `color` on white, in `rect`: a few cells of it.
fn tile(painter: &egui::Painter, rect: Rect, kind: PatternKind, color: gafira_color::Color) {
    painter.rect_filled(rect, 6.0, Color32::WHITE);
    let side = f64::from(rect.width());
    let path = gafira_raster::pattern_path(kind, side, side, side / 3.0);
    let fill = canvas::screen_color(color);
    let clip = painter.with_clip_rect(rect.shrink(1.0));
    let mut points: Vec<Pos2> = Vec::new();
    let to_screen = |p: kurbo::Point| Pos2::new(rect.min.x + p.x as f32, rect.min.y + p.y as f32);
    kurbo::flatten(path.elements().iter().copied(), 0.25, |el| match el {
        kurbo::PathEl::MoveTo(p) => {
            points.clear();
            points.push(to_screen(p));
        }
        kurbo::PathEl::LineTo(p) => points.push(to_screen(p)),
        kurbo::PathEl::ClosePath => {
            if points.len() >= 3 {
                clip.add(egui::Shape::convex_polygon(
                    std::mem::take(&mut points),
                    fill,
                    Stroke::NONE,
                ));
            }
        }
        _ => {}
    });
}
