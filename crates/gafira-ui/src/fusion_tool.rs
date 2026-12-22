//! The brush of «Fusión» on the canvas (spec 160): it hides the element
//! where it passes, or brings it back. A stroke shows as it is painted and
//! joins the element when let go, one undo step.

use super::*;
use gafira_doc::{FusionFinish, FusionKind, FusionStroke};
use kurbo::Point as KPoint;

/// A stroke being painted.
pub(super) struct FusionDraft {
    page: PageId,
    node: NodeId,
    points: Vec<[f64; 2]>,
}

/// `fusion` with `stroke` after the others; the oldest go when there are
/// too many.
fn with_stroke(fusion: Option<&FusionFinish>, stroke: FusionStroke) -> FusionFinish {
    let mut next = fusion
        .cloned()
        .unwrap_or_else(|| crate::fusion_panel::fusion_of(None, FusionKind::Brush));
    next.strokes.push(stroke);
    let extra = next.strokes.len().saturating_sub(FusionFinish::MAX_STROKES);
    next.strokes.drain(..extra);
    next
}

impl Editor {
    /// Whether the brush of «Fusión» is in hand: its page is open and it is
    /// on. Asked once a frame.
    pub(super) fn fusion_brush(&mut self) -> bool {
        let shown = std::mem::take(&mut self.finish_ui.fusion.shown);
        if !shown {
            self.finish_ui.fusion.on = false;
            self.fusion_draft = None;
        }
        // The brush or the handles, one of the two.
        let adjusting = |edit: &GradientEdit| edit.what == Adjusted::Fusion;
        if self.finish_ui.fusion.on {
            self.gradient_edit = self.gradient_edit.take().filter(|e| !adjusting(e));
        }
        self.finish_ui.fusion.handles = self.gradient_edit.as_ref().is_some_and(adjusting);
        self.finish_ui.fusion.on
    }

    /// Paints with the brush over the one selected element; whether it has
    /// the pointer.
    pub(super) fn fusion_input(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        response: &egui::Response,
        (pages, page_rects, zoom): CanvasView<'_>,
        theme: &Theme,
        asked: &mut Asked,
    ) -> bool {
        let Some((page, node)) = self.selected.single() else {
            return false;
        };
        let brush = self.finish_ui.fusion;
        let found = pages
            .iter()
            .find(|p| p.id == page)
            .and_then(|p| p.node(node));
        let rect = page_rects.iter().find(|(id, _)| *id == page).map(|r| r.1);
        let (Some(found), Some(rect)) = (found, rect) else {
            return false;
        };
        let placement = found.base.placement;
        let turn = rotation::to_screen(rect, zoom, &placement);
        let (w, h) = (placement.w, placement.h);
        if w <= 0.0 || h <= 0.0 || turn.determinant().abs() < 1e-12 {
            return false;
        }
        let (pointer, pressed, down, released) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
            )
        });
        let unit = |at: Pos2| {
            let p = turn.inverse() * KPoint::new(f64::from(at.x), f64::from(at.y));
            // As far as a stroke may go (its range in the model).
            [p.x / w, p.y / h].map(|v| v.clamp(-50.0, 50.0))
        };
        if pressed
            && response.hovered()
            && let Some(at) = pointer
        {
            self.fusion_draft = Some(FusionDraft {
                page,
                node,
                points: vec![unit(at)],
            });
        }
        if let Some(draft) = self
            .fusion_draft
            .as_mut()
            .filter(|d| (d.page, d.node) == (page, node))
        {
            if (down || released)
                && let Some(at) = pointer
            {
                let next = unit(at);
                let last = draft.points.last().copied().unwrap_or(next);
                // A point each hundredth of the shorter side is enough.
                let far = ((next[0] - last[0]) * w).hypot((next[1] - last[1]) * h);
                if far > 0.01 * w.min(h) && draft.points.len() < FusionStroke::MAX_POINTS {
                    draft.points.push(next);
                }
            }
            // The way painted so far: what goes in coral, what comes back
            // in mint.
            let ink = if brush.restore {
                theme.c("accent")
            } else {
                theme.c("primary.bg")
            }
            .gamma_multiply(0.45);
            let wide = (brush.size * w.min(h)) as f32 * zoom;
            let way: Vec<Pos2> = draft
                .points
                .iter()
                .map(|p| rotation::screen(turn, p[0] * w, p[1] * h))
                .collect();
            for p in [way.first(), way.last()].into_iter().flatten() {
                painter.circle_filled(*p, wide / 2.0, ink);
            }
            if way.len() > 1 {
                painter.add(egui::Shape::line(way, Stroke::new(wide, ink)));
            }
            ui.ctx().request_repaint();
        }
        if released && let Some(draft) = self.fusion_draft.take() {
            let mut finish = found.base.finish.clone();
            finish.fusion = Some(with_stroke(
                finish.fusion.as_ref(),
                FusionStroke {
                    points: draft.points,
                    size: brush.size,
                    hardness: brush.hardness,
                    strength: brush.strength,
                    restore: brush.restore,
                },
            ));
            asked.set_finish = Some((page, vec![(node, finish)]));
        }
        // The brush in place of the pointer: its width, seen over any photo.
        let r = (brush.size * w.min(h)) as f32 * zoom / 2.0;
        let near = |at: &Pos2| response.hovered() && rect.expand(r).contains(*at);
        if let Some(at) = pointer.filter(near) {
            painter.circle_stroke(at, r, Stroke::new(3.0, Color32::WHITE.gamma_multiply(0.8)));
            painter.circle_stroke(at, r, Stroke::new(1.5, theme.c("canvas.selection")));
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s160_05_strokes_join_what_there_is() {
        let stroke = FusionStroke {
            points: vec![[0.5, 0.5]],
            size: 0.2,
            hardness: 0.5,
            strength: 1.0,
            restore: false,
        };
        let first = with_stroke(None, stroke.clone());
        assert_eq!((first.kind, first.strokes.len()), (FusionKind::Brush, 1));
        let radial = crate::fusion_panel::fusion_of(None, FusionKind::Radial);
        let over = with_stroke(Some(&radial), stroke.clone());
        assert_eq!((over.kind, over.strokes.len()), (FusionKind::Radial, 1));
        let mut full = first;
        for _ in 0..FusionFinish::MAX_STROKES + 5 {
            full = with_stroke(Some(&full), stroke.clone());
        }
        assert_eq!(full.strokes.len(), FusionFinish::MAX_STROKES);
    }
}
