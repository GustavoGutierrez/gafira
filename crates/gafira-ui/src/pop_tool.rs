//! «Marco con desborde» on the canvas (spec 162): the guide that says how
//! far the picture leaves its frame, moving the picture or the frame alone,
//! and the zones drawn by hand. Each drag is one undo step.

use super::*;
use crate::pop_panel::{Ask, Hold as Holds, guide_text};
use gafira_doc::{FrameNode, FramePop, PopEdit, PopSide};
use kurbo::Point as KPoint;

/// What a drag took.
#[derive(Clone, Debug, PartialEq)]
enum Grab {
    Guide,
    Image,
    ImageCorner,
    Frame,
    /// A corner of the frame: right, bottom.
    FrameCorner(bool, bool),
    /// A point of a zone.
    Point(usize, usize),
    /// A zone being drawn, in shares of the box.
    Zone(bool, Vec<[f64; 2]>),
}

/// A drag: what it took, from where, and the frame then.
pub(super) struct PopDrag {
    at: (PageId, NodeId),
    grab: Grab,
    from: KPoint,
    placement: Placement,
    frame: FrameNode,
}

/// The most points a drawn zone keeps, few enough to move them after.
const ZONE_POINTS: usize = 40;

/// The guide of `pop` across a frame of `w` × `h`, in px of its box.
fn guide_line(pop: &FramePop, (w, h): (f64, f64)) -> Option<[KPoint; 2]> {
    let l = pop.limit;
    Some(match pop.side {
        PopSide::Top => [KPoint::new(0.0, h * l), KPoint::new(w, h * l)],
        PopSide::Bottom => [
            KPoint::new(0.0, h * (1.0 - l)),
            KPoint::new(w, h * (1.0 - l)),
        ],
        PopSide::Left => [KPoint::new(w * l, 0.0), KPoint::new(w * l, h)],
        PopSide::Right => [
            KPoint::new(w * (1.0 - l), 0.0),
            KPoint::new(w * (1.0 - l), h),
        ],
        PopSide::None => return None,
    })
}

/// How far the guide is when it goes through `p`: whole percents.
fn limit_at(side: PopSide, (w, h): (f64, f64), p: KPoint) -> f64 {
    let share = match side {
        PopSide::Top => p.y / h,
        PopSide::Bottom => 1.0 - p.y / h,
        PopSide::Left => p.x / w,
        PopSide::Right => 1.0 - p.x / w,
        PopSide::None => 0.0,
    };
    (share.clamp(0.0, 1.0) * 100.0).round() / 100.0
}

/// The guide after the arrows moved it by (`dx`, `dy`) steps: it goes the
/// way of the arrow (S162-10).
fn limit_moved(pop: &FramePop, (dx, dy): (f64, f64), step: f64) -> f64 {
    let way = match pop.side {
        PopSide::Top => dy,
        PopSide::Bottom => -dy,
        PopSide::Left => dx,
        PopSide::Right => -dx,
        PopSide::None => 0.0,
    };
    ((pop.limit + way * step).clamp(0.0, 1.0) * 100.0).round() / 100.0
}

/// `points` with the ones that change the line by less than `reach` out.
fn simpler(points: &[KPoint], reach: f64) -> Vec<KPoint> {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return Vec::new();
    };
    let line = kurbo::Line::new(*first, *last);
    let far = |p: &KPoint| {
        use kurbo::ParamCurveNearest as _;
        line.nearest(*p, 1e-9).distance_sq.sqrt()
    };
    let top = (1..points.len().saturating_sub(1))
        .max_by(|a, b| far(&points[*a]).total_cmp(&far(&points[*b])));
    match top {
        Some(i) if far(&points[i]) > reach => {
            let mut out = simpler(&points[..=i], reach);
            out.pop();
            out.extend(simpler(&points[i..], reach));
            out
        }
        _ => vec![*first, *last],
    }
}

/// A drawn line as a zone of the box of `w` × `h`; `None` when it closes
/// nothing.
fn zone(show: bool, points: &[[f64; 2]], (w, h): (f64, f64), reach: f64) -> Option<PopEdit> {
    let all: Vec<KPoint> = points
        .iter()
        .map(|p| KPoint::new(p[0] * w, p[1] * h))
        .collect();
    let mut reach = reach.max(1e-6);
    let mut kept = simpler(&all, reach);
    while kept.len() > ZONE_POINTS {
        reach *= 1.5;
        kept = simpler(&all, reach);
    }
    let area = kept
        .iter()
        .zip(kept.iter().cycle().skip(1))
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum::<f64>()
        .abs()
        / 2.0;
    (kept.len() >= 3 && area > w * h * 1e-4).then(|| PopEdit {
        show,
        points: kept.iter().map(|p| [p.x / w, p.y / h]).collect(),
    })
}

/// The frame a drag gives with the pointer at `to`, in px of the box it
/// had when it began.
fn dragged(drag: &PopDrag, to: KPoint, keep: bool) -> Option<(Placement, FrameNode)> {
    let (at, mut frame) = (drag.placement, drag.frame.clone());
    let (w, h) = (at.w, at.h);
    let by = to - drag.from;
    match &drag.grab {
        Grab::Guide => {
            let pop = frame.pop.as_mut()?;
            pop.limit = limit_at(pop.side, (w, h), to);
        }
        Grab::Image => {
            frame.content_offset.0 += by.x / w;
            frame.content_offset.1 += by.y / h;
        }
        Grab::ImageCorner => {
            let c = frame.photo_bounds(w, h)?.center();
            let k = (to - c).hypot() / (drag.from - c).hypot().max(1e-9);
            frame.content_scale = (frame.content_scale * k).clamp(0.01, 100.0);
        }
        Grab::Frame => {
            return frame.reboxed(&at, kurbo::Rect::new(by.x, by.y, w + by.x, h + by.y));
        }
        Grab::FrameCorner(right, bottom) => {
            let wide = (if *right { w + by.x } else { w - by.x }).max(8.0);
            let mut high = (if *bottom { h + by.y } else { h - by.y }).max(8.0);
            if keep {
                high = wide * h / w;
            }
            let x0 = if *right { 0.0 } else { w - wide };
            let y0 = if *bottom { 0.0 } else { h - high };
            return frame.reboxed(&at, kurbo::Rect::new(x0, y0, x0 + wide, y0 + high));
        }
        Grab::Point(zone, i) => {
            let far = PopEdit::REACH;
            let p = frame
                .pop
                .as_mut()?
                .edits
                .get_mut(*zone)?
                .points
                .get_mut(*i)?;
            *p = [to.x / w, to.y / h].map(|v| v.clamp(-far, far));
        }
        Grab::Zone(..) => return None,
    }
    Some((at, frame))
}

impl Editor {
    /// Draws the helps of the page over the frame and takes its drags;
    /// whether it has the pointer.
    pub(super) fn pop_input(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        response: &egui::Response,
        (document, page_rects, zoom): (Option<&Document>, &[(PageId, Rect)], f32),
        (theme, texts): (&Theme, &Texts),
        asked: &mut Asked,
    ) -> bool {
        let Some(edit) = self.image_edit.as_mut().filter(|e| e.popping()) else {
            self.pop_drag = None;
            return false;
        };
        let at = (edit.page, edit.node);
        let node = document.and_then(|d| d.page(at.0)?.node(at.1));
        let rect = page_rects.iter().find(|(id, _)| *id == at.0).map(|r| r.1);
        let (Some(node), Some(rect)) = (node, rect) else {
            return false;
        };
        let gafira_doc::NodeKind::Frame(frame) = &node.kind else {
            return false;
        };
        let Some(pop) = frame.pop.as_deref().filter(|_| !node.base.locked) else {
            return false;
        };
        let placement = node.base.placement;
        let size = (placement.w, placement.h);
        let turn = rotation::to_screen(rect, zoom, &placement);
        if size.0 <= 0.0 || size.1 <= 0.0 || turn.determinant().abs() < 1e-12 {
            return false;
        }
        let on = |p: KPoint| rotation::screen(turn, p.x, p.y);
        let ui_state = &mut edit.pop;
        // Esc on the guide: as it was; Enter: as it is.
        let id = egui::Id::new(("pop.guide", at.1));
        if std::mem::take(&mut ui_state.back) {
            if let Some(before) = ui_state.guide.take() {
                asked.pop = Some((at.0, at.1, Ask::Set(placement, Box::new(before))));
            }
            ui.memory_mut(|m| m.surrender_focus(id));
        }
        if std::mem::take(&mut ui_state.done) {
            ui_state.guide = None;
            ui.memory_mut(|m| m.surrender_focus(id));
        }

        let ink = theme.c("canvas.selection");
        let halo = Color32::WHITE.gamma_multiply(0.85);
        let mut taken: Option<(Grab, egui::Response)> = None;
        let mut handle = |p: Pos2, key: (&str, usize, usize), grab: Grab, cursor| {
            let area = Rect::from_center_size(p, Vec2::splat(16.0));
            let r = ui.interact(area, egui::Id::new(("pop", at.1, key)), egui::Sense::drag());
            let r = r.on_hover_cursor(cursor);
            painter.circle(p, 5.0, Color32::WHITE, Stroke::new(2.0, ink));
            if r.drag_started() {
                taken = Some((grab, r));
            }
        };

        // The picture whole, or the box of the frame, with its corners.
        let quad = |corners: [KPoint; 4]| {
            let points: Vec<Pos2> = corners.iter().map(|p| on(*p)).collect();
            painter.add(egui::Shape::closed_line(points, Stroke::new(1.5, ink)));
        };
        let (w, h) = size;
        match ui_state.hold {
            Holds::All => {}
            Holds::Image => {
                if let (Some(content), Some(to)) = (frame.content, frame.content_transform(w, h)) {
                    let (iw, ih) = content.natural;
                    let (iw, ih) = (f64::from(iw), f64::from(ih));
                    let corners = [(0.0, 0.0), (iw, 0.0), (iw, ih), (0.0, ih)]
                        .map(|(x, y)| to * KPoint::new(x, y));
                    quad(corners);
                    for (i, c) in corners.iter().enumerate() {
                        let cursor = egui::CursorIcon::ResizeNwSe;
                        handle(on(*c), ("image", i, 0), Grab::ImageCorner, cursor);
                    }
                }
            }
            Holds::Frame => {
                let corner = |r: bool, b: bool| {
                    KPoint::new(if r { w } else { 0.0 }, if b { h } else { 0.0 })
                };
                let all = [(false, false), (true, false), (true, true), (false, true)];
                quad(all.map(|(r, b)| corner(r, b)));
                for (i, (r, b)) in all.into_iter().enumerate() {
                    let cursor = egui::CursorIcon::ResizeNwSe;
                    handle(
                        on(corner(r, b)),
                        ("frame", i, 0),
                        Grab::FrameCorner(r, b),
                        cursor,
                    );
                }
            }
        }
        // The zones drawn by hand, while they are being refined.
        if ui_state.drawing.is_some() {
            for (z, edit) in pop.edits.iter().enumerate() {
                let color = theme.c(if edit.show { "accent" } else { "primary.bg" });
                let points: Vec<Pos2> = edit
                    .points
                    .iter()
                    .map(|p| on(KPoint::new(p[0] * w, p[1] * h)))
                    .collect();
                let mut ring = points.clone();
                ring.extend(points.first().copied());
                painter.add(egui::Shape::line(ring.clone(), Stroke::new(3.0, halo)));
                let line = Stroke::new(1.5, color);
                // Told apart by the line too, not only by the colour.
                if edit.show {
                    painter.add(egui::Shape::line(ring, line));
                } else {
                    painter.extend(egui::Shape::dashed_line(&ring, line, 5.0, 4.0));
                }
                for (i, p) in points.iter().enumerate() {
                    handle(
                        *p,
                        ("zone", z, i),
                        Grab::Point(z, i),
                        egui::CursorIcon::Move,
                    );
                }
            }
        }

        // The guide, its grip and what it says.
        if let Some([a, b]) = guide_line(pop, size) {
            let (pa, pb) = (on(a), on(b));
            let middle = pa + (pb - pa) * 0.5;
            let grip = ui.interact(
                Rect::from_center_size(middle, Vec2::splat(26.0)),
                id,
                egui::Sense::click_and_drag(),
            );
            let words = guide_text(texts, pop);
            grip.widget_info(|| {
                let name = format!("{}: {words}", plain(texts, "pop.limit"));
                egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, name)
            });
            if grip.clicked() || grip.drag_started() {
                grip.request_focus();
            }
            let focus = grip.has_focus();
            if focus {
                ui_state.guide.get_or_insert_with(|| frame.clone());
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        id,
                        egui::EventFilter {
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            ..Default::default()
                        },
                    );
                });
                let (moved, shift) = ui.input(|i| {
                    let key = |k| i.num_presses(k) as f64;
                    let dx = key(egui::Key::ArrowRight) - key(egui::Key::ArrowLeft);
                    let dy = key(egui::Key::ArrowDown) - key(egui::Key::ArrowUp);
                    ((dx, dy), i.modifiers.shift)
                });
                if moved != (0.0, 0.0) {
                    let step = if shift { 0.1 } else { 0.01 };
                    let mut next = frame.clone();
                    if let Some(pop) = next.pop.as_mut() {
                        pop.limit = limit_moved(pop, moved, step);
                    }
                    asked.pop = Some((at.0, at.1, Ask::Set(placement, Box::new(next))));
                    asked.nudge = None;
                }
            } else {
                ui_state.guide = None;
            }
            let guiding = self
                .pop_drag
                .as_ref()
                .is_some_and(|d| d.grab == Grab::Guide);
            // What is let out, hatched while the guide is in hand.
            if (guiding || focus || grip.hovered())
                && let Some(out) = pop.released(size, frame.drawn_box(w, h))
            {
                let step = 14.0 / f64::from(zoom).max(1e-3);
                let (from, to) = (out.x0 - out.height(), out.x1);
                let lines = (((to - from) / step).ceil().clamp(0.0, 600.0)) as usize;
                for i in 0..lines {
                    // Up to the right, cut to the zone.
                    let x = from + i as f64 * step;
                    let t0 = (out.x0 - x).max(0.0);
                    let t1 = (out.x1 - x).min(out.height());
                    if t1 > t0 {
                        let p = [t0, t1].map(|t| on(KPoint::new(x + t, out.y1 - t)));
                        painter.line_segment(p, Stroke::new(1.0, ink.gamma_multiply(0.45)));
                    }
                }
                let corners = [
                    (out.x0, out.y0),
                    (out.x1, out.y0),
                    (out.x1, out.y1),
                    (out.x0, out.y1),
                ];
                quad(corners.map(|(x, y)| KPoint::new(x, y)));
            }
            painter.line_segment([pa, pb], Stroke::new(4.0, halo));
            painter.extend(egui::Shape::dashed_line(
                &[pa, pb],
                Stroke::new(2.0, ink),
                7.0,
                5.0,
            ));
            let r = if focus { 11.0 } else { 9.0 };
            painter.circle(
                middle,
                r,
                Color32::WHITE,
                Stroke::new(if focus { 3.0 } else { 2.0 }, ink),
            );
            painter.circle_filled(middle, 3.0, ink);
            // Its words by the end of the line, on a card of their own.
            let galley = painter.layout_no_wrap(words, theme.font("caption"), theme.c("text"));
            let end = if pa.x > pb.x { pa } else { pb };
            let card = Rect::from_min_size(
                end + Vec2::new(10.0, -galley.size().y / 2.0 - 4.0),
                galley.size() + Vec2::new(16.0, 8.0),
            );
            painter.rect(
                card,
                6.0,
                theme.c("surface"),
                Stroke::new(1.0, theme.c("border")),
                egui::StrokeKind::Inside,
            );
            painter.galley(card.min + Vec2::new(8.0, 4.0), galley, theme.c("text"));
            let cursor = match pop.side {
                PopSide::Left | PopSide::Right => egui::CursorIcon::ResizeHorizontal,
                _ => egui::CursorIcon::ResizeVertical,
            };
            let grip = grip.on_hover_cursor(cursor);
            if grip.drag_started() {
                taken = Some((Grab::Guide, grip));
            }
        }

        // A press anywhere else, by what is chosen in the panel.
        let (pointer, pressed, down, shift) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.modifiers.shift,
            )
        });
        let local = |p: Pos2| turn.inverse() * KPoint::new(f64::from(p.x), f64::from(p.y));
        let body = match (ui_state.drawing, ui_state.hold) {
            (Some(show), _) => Some(Grab::Zone(show, Vec::new())),
            (None, Holds::Image) => Some(Grab::Image),
            (None, Holds::Frame) => Some(Grab::Frame),
            (None, Holds::All) => None,
        };
        let holds = body.is_some();
        if holds && response.hovered() {
            let icon = match body {
                Some(Grab::Zone(..)) => egui::CursorIcon::Crosshair,
                _ => egui::CursorIcon::Move,
            };
            ui.ctx().set_cursor_icon(icon);
        }
        let origin = ui.input(|i| i.pointer.press_origin());
        let grab = match (taken, body) {
            (Some((grab, _)), _) => origin.map(|from| (grab, from)),
            (None, Some(grab)) if pressed && response.hovered() => pointer.map(|from| (grab, from)),
            _ => None,
        };
        if let Some((grab, from)) = grab {
            self.pop_drag = Some(PopDrag {
                at,
                grab,
                from: local(from),
                placement,
                frame: frame.clone(),
            });
        }
        let Some(drag) = self.pop_drag.as_mut().filter(|d| d.at == at) else {
            return holds;
        };
        if let Some(p) = pointer {
            // In the box it had when the drag began.
            let before = rotation::to_screen(rect, zoom, &drag.placement);
            let to = before.inverse() * KPoint::new(f64::from(p.x), f64::from(p.y));
            if let Grab::Zone(show, points) = &mut drag.grab {
                let unit = [to.x / w, to.y / h].map(|v| v.clamp(-PopEdit::REACH, PopEdit::REACH));
                let near = points
                    .last()
                    .is_some_and(|l| on(KPoint::new(l[0] * w, l[1] * h)).distance(p) < 2.0);
                if !near && points.len() < 4000 {
                    points.push(unit);
                }
                let color = theme.c(if *show { "accent" } else { "primary.bg" });
                let way: Vec<Pos2> = points
                    .iter()
                    .map(|p| on(KPoint::new(p[0] * w, p[1] * h)))
                    .collect();
                painter.add(egui::Shape::line(way.clone(), Stroke::new(4.0, halo)));
                painter.add(egui::Shape::line(way, Stroke::new(2.0, color)));
            } else if let Some((to, next)) = dragged(drag, to, shift)
                && (to != placement || next != *frame)
            {
                asked.pop = Some((at.0, at.1, Ask::Set(to, Box::new(next))));
            }
            ui.ctx().request_repaint();
        }
        if !down
            && let Some(PopDrag {
                grab: Grab::Zone(show, points),
                ..
            }) = self.pop_drag.take()
            && let Some(edit) = zone(show, &points, size, 1.5 / f64::from(zoom).max(1e-3))
            && pop.edits.len() < FramePop::MAX_EDITS
        {
            let mut next = frame.clone();
            if let Some(pop) = next.pop.as_mut() {
                pop.edits.push(edit);
            }
            asked.pop = Some((at.0, at.1, Ask::Set(placement, Box::new(next))));
        }
        true
    }

    /// What «Marco con desborde» asks for: a drag or a control is one undo
    /// step; putting it on and taking it off are steps of their own.
    pub(super) fn pop_asked(&mut self, engine: &mut Gafira, asked: &Asked) {
        let Some((page, node, ask)) = &asked.pop else {
            return;
        };
        let (page, node) = (*page, *node);
        let Some(document) = engine.edit().document() else {
            return;
        };
        let Some(found) = document.page(page).and_then(|p| p.node(node)) else {
            return;
        };
        match ask {
            Ask::Set(placement, frame) => {
                if self.image_gesture.is_none() {
                    let gesture = engine.edit().begin_gesture().ok();
                    self.image_gesture = gesture.map(|g| (node, asked.chart_field, g));
                }
                let gesture = self.image_gesture.map(|(_, _, gesture)| gesture);
                let property = Property::Frame(*placement, frame.clone());
                let command = SetProperty::new(page, vec![node], property, gesture);
                if let Err(error) = engine.edit().execute(Box::new(command)) {
                    eprintln!("frame: {error}");
                }
            }
            Ask::Begin(begin) => {
                self.end_image_step(engine);
                let blue = canvas::document_color(Color32::from_rgb(0x00, 0x9b, 0xd3));
                match &found.kind {
                    // A frame keeps its shape.
                    gafira_doc::NodeKind::Frame(frame) => {
                        let mut next = frame.clone();
                        next.pop = Some(Box::new(FramePop::new(Some(blue))));
                        let property = Property::Frame(found.base.placement, Box::new(next));
                        let command = SetProperty::new(page, vec![node], property, None);
                        if let Err(error) = engine.edit().execute(Box::new(command)) {
                            eprintln!("frame: {error}");
                        }
                    }
                    gafira_doc::NodeKind::Image(image) => {
                        let shape = crate::pop_panel::choices()[0].1.clone();
                        let at = &found.base.placement;
                        let made = FrameNode::popping(
                            image,
                            begin.size,
                            at,
                            shape,
                            Some(blue),
                            (begin.seen, begin.head),
                        );
                        if let Some((at, frame)) = made {
                            let kind = gafira_doc::NodeKind::Frame(frame);
                            let made = self.put_instead(engine, (page, node), kind, at);
                            if let Some(made) = made {
                                self.image_edit =
                                    Some(crate::image_panel::Editing::pops(page, made, false));
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ask::End => {
                self.end_image_step(engine);
                let gafira_doc::NodeKind::Frame(frame) = &found.kind else {
                    return;
                };
                let (Some(image), Some(at)) =
                    (frame.photo(), frame.photo_placement(&found.base.placement))
                else {
                    return;
                };
                let kind = gafira_doc::NodeKind::Image(image);
                if let Some(made) = self.put_instead(engine, (page, node), kind, at) {
                    self.image_edit = Some(crate::image_panel::Editing::new(page, made));
                }
            }
        }
    }

    /// `kind` at `at` in the place of `node`, with its name, opacity, blend
    /// and order, chosen; one undo step.
    fn put_instead(
        &mut self,
        engine: &mut Gafira,
        (page, node): (PageId, NodeId),
        kind: gafira_doc::NodeKind,
        at: Placement,
    ) -> Option<NodeId> {
        let document = engine.edit().document()?;
        let on = document.page(page)?;
        let base = &on.node(node)?.base;
        let mut spec = gafira_edit::NodeSpec::new(kind, at);
        spec.name.clone_from(&base.name);
        spec.opacity = base.opacity;
        spec.blend = base.blend;
        let (parent, list) = group::siblings(on, &[node])?;
        let place = list.iter().position(|id| *id == node).unwrap_or(0);
        let made = NodeId::new(document.next_id());
        let commands: Vec<Box<dyn Command>> = vec![
            Box::new(InsertNodes::new(page, parent, place + 1, vec![spec])),
            Box::new(RemoveNodes::new(page, vec![node])),
        ];
        let step = Transaction::new(MessageKey("edit.set_property"), commands);
        match engine.edit().execute(Box::new(step)) {
            Ok(_) => {
                self.selected = Selection::one(page, made);
                Some(made)
            }
            Err(error) => {
                eprintln!("frame: {error}");
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_doc::timeline::AssetRef;
    use gafira_doc::{ContentHash, ImageNode};

    fn drag(grab: Grab, from: (f64, f64)) -> PopDrag {
        let image = ImageNode::new(AssetRef::new(ContentHash([3; 32])));
        let mut at = Placement::new(10.0, 20.0, 200.0, 300.0);
        at.rotation_deg = 30.0;
        let shape = crate::pop_panel::sparkle();
        let seen = [0.0, 0.0, 1.0, 1.0];
        let (placement, frame) =
            FrameNode::popping(&image, (400, 600), &at, shape, None, (seen, PopSide::Left))
                .expect("a frame");
        PopDrag {
            at: (PageId::new(1), NodeId::new(2)),
            grab,
            from: from.into(),
            placement,
            frame,
        }
    }

    /// Where the middle of the photo is on the page.
    fn middle((at, frame): &(Placement, FrameNode)) -> KPoint {
        let b = frame.photo_bounds(at.w, at.h).expect("a photo");
        at.to_transform() * b.center()
    }

    #[test]
    fn s162_03_the_guide_follows_the_pointer() {
        let it = drag(Grab::Guide, (0.0, 0.0));
        let h = it.placement.h;
        let (_, next) = dragged(&it, KPoint::new(5.0, h * 0.304), false).expect("a frame");
        assert_eq!(next.pop.expect("pop").limit, 0.3);
        let (_, next) = dragged(&it, KPoint::new(5.0, h * 3.0), false).expect("a frame");
        assert_eq!(next.pop.expect("pop").limit, 1.0);
        assert_eq!(
            limit_at(PopSide::Right, (200.0, 100.0), KPoint::new(150.0, 0.0)),
            0.25
        );
    }

    #[test]
    fn s162_10_the_arrows_move_the_guide_their_way() {
        let mut pop = FramePop::new(None);
        let down = (0.0, 1.0);
        assert_eq!(limit_moved(&pop, down, 0.01), 0.51);
        assert_eq!(limit_moved(&pop, down, 0.1), 0.6);
        pop.side = PopSide::Bottom;
        assert_eq!(limit_moved(&pop, down, 0.1), 0.4);
        pop.side = PopSide::Left;
        assert_eq!(limit_moved(&pop, down, 0.1), 0.5);
        assert_eq!(limit_moved(&pop, (1.0, 0.0), 0.1), 0.6);
        pop.limit = 0.95;
        assert_eq!(limit_moved(&pop, (1.0, 0.0), 0.1), 1.0);
    }

    #[test]
    fn s162_04_one_moves_and_the_other_stays() {
        let of = |d: &PopDrag| (d.placement, d.frame.clone());
        let it = drag(Grab::Image, (10.0, 10.0));
        let next = dragged(&it, KPoint::new(40.0, 50.0), false).expect("a frame");
        assert_eq!(next.0, it.placement);
        assert!(((middle(&next) - middle(&of(&it))).hypot() - 50.0).abs() < 1e-6);
        for grab in [
            Grab::Frame,
            Grab::FrameCorner(true, true),
            Grab::FrameCorner(false, true),
        ] {
            let it = drag(grab, (10.0, 10.0));
            let next = dragged(&it, KPoint::new(40.0, 50.0), false).expect("a frame");
            assert_ne!(next.0, it.placement);
            assert!((middle(&next) - middle(&of(&it))).hypot() < 1e-6);
        }
    }

    #[test]
    fn s162_05_a_drawn_line_is_a_zone_of_few_points() {
        let ring: Vec<[f64; 2]> = (0..500)
            .map(|i| f64::from(i) / 500.0 * std::f64::consts::TAU)
            .map(|a| [0.5 + 0.4 * a.cos(), 0.5 + 0.4 * a.sin()])
            .collect();
        let made = zone(true, &ring, (300.0, 200.0), 0.5).expect("a zone");
        assert!(
            (8..=ZONE_POINTS).contains(&made.points.len()),
            "{}",
            made.points.len()
        );
        assert!(zone(true, &ring[..2], (300.0, 200.0), 0.5).is_none());
        let line: Vec<[f64; 2]> = (0..50).map(|i| [f64::from(i) / 50.0, 0.2]).collect();
        assert!(zone(false, &line, (300.0, 200.0), 0.5).is_none());
    }
}
