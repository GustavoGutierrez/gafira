//! «Ajustar degradado» on the canvas (spec 129): the gradient of the chosen
//! shape or text drawn as its axis or ellipse with handles, its stops on
//! it; a drag moves an end, a radius or a stop and the element shows it as
//! it moves, one undo step a drag; a click on the line adds a stop of the
//! colour shown there. Its buttons sit in the context bar.

use super::*;
use crate::gradient_edit::{self as edit, Handle};
use gafira_doc::{Gradient, GradientKind};
use kurbo::Point as KPoint;

/// How near a handle or the line a press takes it, in screen points.
const REACH: f32 = 8.0;

/// What is adjusted with a line or an ellipse on the canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Adjusted {
    /// The colours of a gradient.
    Colours,
    /// Where a blur is sharp and soft (spec 129).
    Blur,
    /// Where an element fades into what is under it (spec 160).
    Fusion,
}

/// The gradient of an element being adjusted on the canvas.
pub(super) struct GradientEdit {
    pub(super) page: PageId,
    pub(super) node: NodeId,
    /// The chosen stop, whose position the bar shows.
    chosen: Option<usize>,
    /// The handle held, while a drag goes on.
    held: Option<Handle>,
    /// The gesture the drag's changes merge into.
    pub(super) gesture: Option<GestureId>,
    pub(super) what: Adjusted,
}

impl GradientEdit {
    pub(super) fn new(page: PageId, node: NodeId) -> Self {
        Self {
            page,
            node,
            chosen: None,
            held: None,
            gesture: None,
            what: Adjusted::Colours,
        }
    }
}

/// What the line being adjusted belongs to.
#[derive(Clone)]
pub(super) enum Owner {
    /// The fill of a shape.
    Shape,
    /// The letters of a text.
    Text,
    /// The zones, direction or centre of a blur, in this stack of
    /// finishes, on an element of this size.
    Blur(Box<gafira_doc::FinishStack>, [f64; 2]),
    /// The transition of a fusion, in this stack of finishes (spec 160).
    Fusion(Box<gafira_doc::FinishStack>),
}

/// A gradient change asked of the document, applied after the frame.
pub(super) struct GradientAsk {
    pub(super) page: PageId,
    pub(super) node: NodeId,
    /// What the gradient belongs to.
    pub(super) owner: Owner,
    pub(super) gradient: Gradient,
    pub(super) phase: Phase,
}

/// Where a change sits in a drag.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    /// The first change of a drag: it opens a gesture.
    Begin,
    /// A change during the drag, merged into its gesture.
    Move,
    /// The last change of a drag: the gesture closes after it.
    End,
    /// A change on its own: one undo step.
    Once,
}

/// A grey stop of the line of a blur or a fusion, whose colours do not show.
fn zone_stop(offset: f32, v: f32) -> gafira_doc::GradientStop {
    gafira_doc::GradientStop {
        offset,
        color: gafira_color::Color::Srgb(gafira_color::Rgba::new(v, v, v, 1.0)),
    }
}

/// The gradient of `node` on `pages`, what it belongs to and the
/// element's placement; `None` when it has none. For a progressive blur or
/// a fusion, its line as an axis or an ellipse (specs 129 and 160).
fn gradient_of(
    pages: &[Arc<Page>],
    page: PageId,
    node: NodeId,
    what: Adjusted,
) -> Option<(Gradient, Owner, Placement)> {
    let found = pages.iter().find(|p| p.id == page)?.node(node)?;
    let placement = found.base.placement;
    if what == Adjusted::Fusion {
        let stack = &found.base.finish;
        let f = stack.fusion.as_ref()?;
        let kind = match f.kind {
            gafira_doc::FusionKind::Linear => GradientKind::Axis {
                from: f.from,
                to: f.to,
            },
            gafira_doc::FusionKind::Radial => GradientKind::Ellipse {
                center: f.center,
                radii: f.radii,
                angle_deg: f.angle_deg,
            },
            gafira_doc::FusionKind::Brush => return None,
        };
        let stops = vec![zone_stop(0.0, 0.0), zone_stop(1.0, 1.0)];
        let owner = Owner::Fusion(Box::new(stack.clone()));
        return Some((Gradient { kind, stops }, owner, placement));
    }
    if what == Adjusted::Blur {
        let stack = &found.base.finish;
        let b = stack.blur.as_ref()?;
        let (w, h) = (placement.w.abs().max(1e-9), placement.h.abs().max(1e-9));
        let kind = match b.kind {
            gafira_doc::BlurKind::Linear => GradientKind::Axis {
                from: b.from,
                to: b.to,
            },
            gafira_doc::BlurKind::Radial => GradientKind::Ellipse {
                center: b.center,
                radii: b.radii,
                angle_deg: b.angle_deg,
            },
            // «Movimiento»: an axis through the centre, as long as the
            // distance and along its direction.
            gafira_doc::BlurKind::Motion => {
                let (sin, cos) = b.angle_deg.to_radians().sin_cos();
                let (dx, dy) = (cos * b.amount / 2.0 / w, sin * b.amount / 2.0 / h);
                GradientKind::Axis {
                    from: [b.center[0] - dx, b.center[1] - dy],
                    to: [b.center[0] + dx, b.center[1] + dy],
                }
            }
            // «Giro» and «Zoom»: only their centre moves.
            gafira_doc::BlurKind::Spin | gafira_doc::BlurKind::Zoom => GradientKind::Ellipse {
                center: b.center,
                radii: [0.0, 0.0],
                angle_deg: 0.0,
            },
            gafira_doc::BlurKind::Uniform => return None,
        };
        let gradient = Gradient {
            kind,
            stops: vec![zone_stop(0.0, 0.0), zone_stop(1.0, 1.0)],
        };
        return Some((
            gradient,
            Owner::Blur(Box::new(stack.clone()), [w, h]),
            placement,
        ));
    }
    match &found.kind {
        gafira_doc::NodeKind::Shape(s) => Some((s.gradient.clone()?, Owner::Shape, placement)),
        gafira_doc::NodeKind::Text(t) => Some((t.gradient.clone()?, Owner::Text, placement)),
        _ => None,
    }
}

impl Editor {
    /// Starts adjusting the gradient of the one selected element.
    pub(super) fn gradient_start(&mut self, what: Adjusted) {
        if let Some((page, node)) = self.selected.single() {
            self.pen = None;
            self.points = None;
            self.freehand = None;
            self.gradient_edit = Some(GradientEdit {
                what,
                ..GradientEdit::new(page, node)
            });
        }
    }

    /// The gradient on the canvas: its line, ends, radii and stops; presses
    /// on them drag them, a press on the line adds a stop there. Returns
    /// whether the press was the editor's; elsewhere adjusting ends.
    pub(super) fn gradient_input(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        response: &egui::Response,
        (pages, page_rects, zoom): CanvasView<'_>,
        (theme, texts): (&Theme, &Texts),
    ) -> bool {
        let Some(state) = self.gradient_edit.as_ref() else {
            return false;
        };
        let (page, node, what) = (state.page, state.node, state.what);
        // A blur's or a fusion's zones have no colours to change.
        let blur = what != Adjusted::Colours;
        let Some((gradient, text, placement)) = gradient_of(pages, page, node, what) else {
            self.gradient_edit = None;
            return false;
        };
        let Some(rect) = page_rects
            .iter()
            .find(|(id, _)| *id == page)
            .map(|(_, r)| *r)
        else {
            return false;
        };
        let size = (placement.w.abs().max(1e-9), placement.h.abs().max(1e-9));
        let to_screen = kurbo::Affine::translate((f64::from(rect.min.x), f64::from(rect.min.y)))
            * kurbo::Affine::scale(f64::from(zoom))
            * placement.to_transform();
        if to_screen.determinant().abs() < 1e-12 {
            return false;
        }
        let local = |at: Pos2| to_screen.inverse() * KPoint::new(f64::from(at.x), f64::from(at.y));
        let screen = |p: KPoint| {
            let q = to_screen * p;
            Pos2::new(q.x as f32, q.y as f32)
        };
        let reach = f64::from(REACH) / to_screen.determinant().abs().sqrt().max(1e-9);
        let (pointer, pressed, released, down, shift) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_released(),
                i.pointer.primary_down(),
                i.modifiers.shift,
            )
        });
        let mut took = false;
        // A stop added this frame is dragged from the next one, which reads
        // the gradient that holds it.
        let mut added = false;
        if pressed
            && response.hovered()
            && let Some(at) = pointer
        {
            let p = local(at);
            let state = self.gradient_edit.as_mut().expect("checked above");
            if let Some(handle) = edit::hit(&gradient, size, p, reach) {
                state.held = Some(handle);
                // A stop is chosen by itself or by the end it sits on.
                state.chosen = match handle {
                    Handle::Stop(i) => Some(i),
                    end => edit::stop_on(&gradient, end).or(state.chosen),
                };
                took = true;
            } else {
                let (t, off) = edit::along(&gradient, size, p);
                if !blur && off <= reach && (0.0..=1.0).contains(&t) {
                    // A press on the line adds a stop there and holds it.
                    if let Some((with_stop, i)) = edit::with_stop_at(&gradient, size, t) {
                        state.chosen = Some(i);
                        state.held = Some(Handle::Stop(i));
                        self.gradient_ask = Some(GradientAsk {
                            page,
                            node,
                            owner: text.clone(),
                            gradient: with_stop,
                            // A click in one frame is a change on its own.
                            phase: if released { Phase::Once } else { Phase::Begin },
                        });
                        if released {
                            state.held = None;
                        }
                    }
                    added = true;
                    took = true;
                } else {
                    // Elsewhere: adjusting ends and the press selects.
                    self.gradient_edit = None;
                    return false;
                }
            }
        }
        // A drag moves the held handle; the element follows as it goes.
        let held = self.gradient_edit.as_ref().and_then(|s| s.held);
        if let (Some(handle), Some(at)) = (held, pointer)
            && (down || released)
            && !added
        {
            let next = edit::moved(&gradient, size, handle, local(at), shift);
            let begun = self
                .gradient_edit
                .as_ref()
                .is_some_and(|s| s.gesture.is_some())
                || self
                    .gradient_ask
                    .as_ref()
                    .is_some_and(|a| a.phase == Phase::Begin);
            let phase = match (released, begun) {
                (true, true) => Phase::End,
                (true, false) => Phase::Once,
                (false, true) => Phase::Move,
                (false, false) => Phase::Begin,
            };
            if next != gradient || phase == Phase::End {
                self.gradient_ask = Some(GradientAsk {
                    page,
                    node,
                    owner: text.clone(),
                    gradient: next,
                    phase,
                });
            }
            if released && let Some(state) = self.gradient_edit.as_mut() {
                state.held = None;
            }
            took = true;
            ui.ctx().request_repaint();
        }
        // «Giro» and «Zoom» show their centre alone.
        let centre_only = matches!(
            &text,
            Owner::Blur(stack, _) if stack.blur.as_ref().is_some_and(|b| matches!(
                b.kind,
                gafira_doc::BlurKind::Spin | gafira_doc::BlurKind::Zoom
            ))
        );
        // The guides: drawn by the editor only, never exported.
        let ink = theme.c("canvas.selection");
        let line = Stroke::new(1.5, ink);
        let halo = Stroke::new(3.5, Color32::WHITE.gamma_multiply(0.85));
        // A blur's zones have no stops to show (spec 129).
        let handles: Vec<(Handle, KPoint)> = edit::handles(&gradient, size)
            .into_iter()
            .filter(|(h, _)| !(blur && matches!(h, Handle::Stop(_))))
            .filter(|(h, _)| !centre_only || *h == Handle::Start)
            .collect();
        let at = |h: Handle| {
            handles
                .iter()
                .find(|(k, _)| *k == h)
                .map(|(_, p)| screen(*p))
        };
        match edit::placed(gradient.kind, size) {
            GradientKind::Axis { .. } => {
                if let (Some(a), Some(b)) = (at(Handle::Start), at(Handle::End)) {
                    painter.line_segment([a, b], halo);
                    painter.line_segment([a, b], line);
                }
            }
            GradientKind::Ellipse { .. } if centre_only => {}
            GradientKind::Ellipse {
                center,
                radii,
                angle_deg,
            } => {
                // The ellipse where the last colour is reached.
                let (sin, cos) = angle_deg.to_radians().sin_cos();
                let (cx, cy) = (center[0] * size.0, center[1] * size.1);
                let (rx, ry) = (radii[0] * size.0, radii[1] * size.1);
                let ring: Vec<Pos2> = (0..=64)
                    .map(|k| {
                        let a = f64::from(k) / 64.0 * std::f64::consts::TAU;
                        let (u, v) = (rx * a.cos(), ry * a.sin());
                        screen(KPoint::new(cx + u * cos - v * sin, cy + u * sin + v * cos))
                    })
                    .collect();
                painter.add(egui::Shape::line(ring.clone(), halo));
                painter.add(egui::Shape::line(ring, line));
                for h in [Handle::RadiusX, Handle::RadiusY] {
                    if let (Some(c), Some(r)) = (at(Handle::Start), at(h)) {
                        painter.line_segment([c, r], halo);
                        painter.line_segment([c, r], line);
                    }
                }
            }
            _ => {}
        }
        let chosen = self.gradient_edit.as_ref().and_then(|s| s.chosen);
        for (handle, p) in &handles {
            let q = screen(*p);
            match handle {
                Handle::Stop(i) => {
                    // A swatch of the stop's colour, edged light and dark.
                    let c = gradient.stop_rgba(*i);
                    let fill = Color32::from_rgba_unmultiplied(
                        (c.r.clamp(0.0, 1.0) * 255.0) as u8,
                        (c.g.clamp(0.0, 1.0) * 255.0) as u8,
                        (c.b.clamp(0.0, 1.0) * 255.0) as u8,
                        255,
                    );
                    let r = if chosen == Some(*i) { 8.0 } else { 6.5 };
                    painter.circle(q, r + 1.5, Color32::WHITE, Stroke::new(1.0, Color32::BLACK));
                    painter.circle_filled(q, r - 0.5, fill);
                    if chosen == Some(*i) {
                        painter.circle_stroke(q, r + 3.5, Stroke::new(1.5, ink));
                    }
                }
                _ => {
                    let side = Rect::from_center_size(q, Vec2::splat(9.0));
                    painter.rect(
                        side,
                        1.0,
                        Color32::WHITE,
                        Stroke::new(1.5, ink),
                        egui::StrokeKind::Middle,
                    );
                }
            }
        }
        // The chosen stop's colour and opacity, in a small bar beside it on
        // the canvas (owner request), while nothing is dragged.
        if !blur
            && held.is_none()
            && let Some(i) = chosen.filter(|i| *i < gradient.stops.len())
            && let Some(at) = at(Handle::Stop(i))
        {
            let c = gradient.stop_rgba(i);
            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            let mut colour = Color32::from_rgb(byte(c.r), byte(c.g), byte(c.b));
            let mut opacity = f64::from(c.a) * 100.0;
            let mut changed = false;
            egui::Area::new(egui::Id::new(("editor.gradient.stop", node)))
                .order(egui::Order::Foreground)
                .fixed_pos(at + Vec2::new(14.0, 14.0))
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        // One row, every control on its middle line, as
                        // tall as the bar's (owner request).
                        ui.allocate_ui_with_layout(
                            Vec2::new(0.0, BAR_CONTROL),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.spacing_mut().interact_size.y = BAR_CONTROL;
                                changed |= egui::color_picker::color_edit_button_srgba(
                                    ui,
                                    &mut colour,
                                    egui::color_picker::Alpha::Opaque,
                                )
                                .changed();
                                ui.label(
                                    RichText::new(plain(texts, "gradient_edit.opacity"))
                                        .font(theme.font("ui-label")),
                                );
                                // The slider of the zoom, with its round knob.
                                changed |= crate::slider::Slider::new(
                                    plain(texts, "gradient_edit.opacity"),
                                    &mut opacity,
                                    (0.0, 100.0),
                                )
                                .compact()
                                .width(110.0)
                                .show(ui, theme);
                                changed |= ui
                                    .add_sized(
                                        Vec2::new(56.0, BAR_CONTROL),
                                        egui::DragValue::new(&mut opacity)
                                            .range(0.0..=100.0)
                                            .max_decimals(0)
                                            .suffix(" %"),
                                    )
                                    .changed();
                            },
                        );
                    });
                });
            if changed {
                let mut next = gradient.clone();
                next.kind = edit::placed(next.kind, size);
                let f = |b: u8| f32::from(b) / 255.0;
                next.stops[i].color = gafira_color::Color::Srgb(gafira_color::Rgba::new(
                    f(colour.r()),
                    f(colour.g()),
                    f(colour.b()),
                    (opacity / 100.0) as f32,
                ));
                self.gradient_ask = Some(GradientAsk {
                    page,
                    node,
                    owner: text.clone(),
                    gradient: next,
                    phase: Phase::Once,
                });
            }
        }
        // The pointer: a hand over what a press would take.
        if let Some(at) = pointer
            && response.hovered()
        {
            let p = local(at);
            let over = edit::hit(&gradient, size, p, reach).is_some() || held.is_some() || {
                let (t, off) = edit::along(&gradient, size, p);
                off <= reach && (0.0..=1.0).contains(&t)
            };
            if over {
                let icon = if held.is_some() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::PointingHand
                };
                ui.ctx().set_cursor_icon(icon);
                ui.ctx().data_mut(|d| {
                    d.insert_temp(egui::Id::new(crate::slider::CURSOR_OVERRIDE), icon);
                });
            }
        }
        took
    }

    /// Takes the chosen stop away (Supr), keeping two.
    pub(super) fn gradient_remove_stop(&mut self, pages: &[Arc<Page>]) {
        let Some(state) = self.gradient_edit.as_ref() else {
            return;
        };
        let Some(i) = state.chosen else {
            return;
        };
        let (page, node) = (state.page, state.node);
        if state.what == Adjusted::Colours
            && let Some((gradient, text, _)) = gradient_of(pages, page, node, Adjusted::Colours)
            && let Some(next) = edit::without_stop(&gradient, i)
        {
            self.gradient_ask = Some(GradientAsk {
                page,
                node,
                owner: text,
                gradient: next,
                phase: Phase::Once,
            });
            if let Some(state) = self.gradient_edit.as_mut() {
                state.chosen = None;
            }
        }
    }

    /// The bar while adjusting: linear or radial, reverse the colours, turn
    /// a quarter, make the ellipse a circle, start again; the chosen stop's
    /// place and removing it; and «Listo».
    pub(super) fn gradient_bar(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        pages: &[Arc<Page>],
    ) {
        let Some(state) = self.gradient_edit.as_ref() else {
            return;
        };
        let (page, node, chosen, what) = (state.page, state.node, state.chosen, state.what);
        let blur = what != Adjusted::Colours;
        let Some((gradient, text, placement)) = gradient_of(pages, page, node, what) else {
            return;
        };
        let size = (placement.w.abs().max(1e-9), placement.h.abs().max(1e-9));
        ui.label(
            RichText::new(plain(
                texts,
                match what {
                    Adjusted::Fusion => "finish.fusion",
                    Adjusted::Blur => "finish.blur",
                    Adjusted::Colours => "gradient_edit.title",
                },
            ))
            .font(theme.font("ui-label"))
            .color(theme.c("text")),
        )
        .on_hover_text(plain(
            texts,
            match what {
                Adjusted::Fusion => "finish.fusion_handles",
                Adjusted::Blur => "gradient_edit.blur_drag",
                Adjusted::Colours => "gradient_edit.hint",
            },
        ));
        bar_gap(ui, theme);
        let linear = edit::is_linear(gradient.kind);
        let mut next: Option<Gradient> = None;
        // A blur keeps its kind, set in «Efectos»; a gradient changes here.
        let kinds: &[(bool, &'static str)] = if blur {
            &[]
        } else {
            &[
                (true, "gradient_edit.linear"),
                (false, "gradient_edit.radial"),
            ]
        };
        for &(value, key) in kinds {
            if ui
                .selectable_label(linear == value, plain(texts, key))
                .clicked()
                && linear != value
            {
                let mut g = gradient.clone();
                g.kind = edit::placed(
                    if value {
                        GradientKind::Linear { angle_deg: 0.0 }
                    } else {
                        GradientKind::Radial
                    },
                    size,
                );
                next = Some(g);
            }
        }
        if !blur {
            bar_gap(ui, theme);
        }
        if !blur
            && ui
                .button(plain(texts, "gradient_edit.reverse"))
                .on_hover_text(plain(texts, "gradient_edit.reverse_hint"))
                .clicked()
        {
            next = Some(edit::reversed(&gradient));
        }
        // A motion's direction and a spin's or zoom's centre are moved by
        // hand only; the rest also turn, round and start again.
        let zones = match &text {
            Owner::Blur(stack, _) => stack.blur.as_ref().is_some_and(|b| {
                matches!(
                    b.kind,
                    gafira_doc::BlurKind::Linear | gafira_doc::BlurKind::Radial
                )
            }),
            _ => true,
        };
        if zones {
            if ui.button(plain(texts, "gradient_edit.turn")).clicked() {
                next = Some(edit::turned(&gradient, size));
            }
            if !linear && ui.button(plain(texts, "gradient_edit.circular")).clicked() {
                next = Some(edit::circular(&gradient, size));
            }
            if ui.button(plain(texts, "gradient_edit.reset")).clicked() {
                next = Some(edit::reset(&gradient, size));
            }
        } else {
            ui.label(
                RichText::new(plain(texts, "gradient_edit.blur_drag"))
                    .font(theme.font("ui-label"))
                    .color(theme.c("text.secondary")),
            );
        }
        // The chosen stop: where it sits, and taking it away.
        if let Some(i) = chosen.filter(|i| !blur && *i < gradient.stops.len()) {
            bar_gap(ui, theme);
            let mut percent = f64::from(gradient.stops[i].offset) * 100.0;
            let low = if i == 0 {
                0.0
            } else {
                f64::from(gradient.stops[i - 1].offset) * 100.0
            };
            let high = gradient
                .stops
                .get(i + 1)
                .map_or(100.0, |s| f64::from(s.offset) * 100.0);
            if bar_number(
                ui,
                theme,
                (
                    BarName::Word(plain(texts, "gradient_edit.stop")),
                    Some(plain(texts, "gradient_edit.stop_hint")),
                ),
                &mut percent,
                (low..=high, " %"),
                (1.0, 0),
            ) {
                let mut g = gradient.clone();
                g.kind = edit::placed(g.kind, size);
                g.stops[i].offset = (percent / 100.0) as f32;
                next = Some(g);
            }
            let remove = ui
                .add_enabled(
                    gradient.stops.len() > Gradient::MIN_STOPS,
                    egui::Button::new(plain(texts, "gradient_edit.remove")),
                )
                .on_hover_text("Supr");
            if remove.clicked() {
                next = edit::without_stop(&gradient, i);
                if let Some(state) = self.gradient_edit.as_mut() {
                    state.chosen = None;
                }
            }
        }
        bar_gap(ui, theme);
        if ui.button(plain(texts, "points.done")).clicked() {
            self.gradient_edit = None;
        }
        if let Some(gradient) = next {
            self.gradient_ask = Some(GradientAsk {
                page,
                node,
                owner: text,
                gradient,
                phase: Phase::Once,
            });
        }
    }

    /// Applies a gradient change: a drag's changes merge into one gesture,
    /// so the drag is one undo step.
    pub(super) fn apply_gradient(&mut self, engine: &mut Gafira) {
        let Some(ask) = self.gradient_ask.take() else {
            return;
        };
        if ask.phase == Phase::Begin
            && let Some(state) = self.gradient_edit.as_mut()
        {
            state.gesture = engine.edit().begin_gesture().ok();
        }
        let gesture = self.gradient_edit.as_ref().and_then(|s| s.gesture);
        let gesture = match ask.phase {
            Phase::Once => None,
            _ => gesture,
        };
        let value = match ask.owner {
            Owner::Text => Property::TextGradient(Some(ask.gradient)),
            Owner::Shape => Property::Gradient(Some(ask.gradient)),
            // The axis or ellipse back into the blur's zones.
            Owner::Blur(mut stack, [w, h]) => {
                if let Some(blur) = stack.blur.as_mut() {
                    use gafira_doc::BlurKind as K;
                    let turn = |deg: f64| (deg + 180.0).rem_euclid(360.0) - 180.0;
                    match (blur.kind, ask.gradient.kind) {
                        (K::Linear, GradientKind::Axis { from, to }) => {
                            blur.from = from;
                            blur.to = to;
                        }
                        // The axis back into a centre, a direction and a
                        // distance.
                        (K::Motion, GradientKind::Axis { from, to }) => {
                            let (dx, dy) = ((to[0] - from[0]) * w, (to[1] - from[1]) * h);
                            blur.center = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
                            blur.amount = dx.hypot(dy).clamp(0.0, 200.0);
                            blur.angle_deg = turn(dy.atan2(dx).to_degrees());
                        }
                        (
                            K::Radial,
                            GradientKind::Ellipse {
                                center,
                                radii,
                                angle_deg,
                            },
                        ) => {
                            blur.center = center;
                            blur.radii = radii.map(|r| r.clamp(0.0, 4.0));
                            blur.angle_deg = turn(angle_deg);
                        }
                        (K::Spin | K::Zoom, GradientKind::Ellipse { center, .. }) => {
                            blur.center = center;
                        }
                        _ => {}
                    }
                    blur.from = blur.from.map(|v| v.clamp(-1.0, 2.0));
                    blur.to = blur.to.map(|v| v.clamp(-1.0, 2.0));
                    blur.center = blur.center.map(|v| v.clamp(-1.0, 2.0));
                }
                Property::Finish(stack)
            }
            // And into the transition of a fusion (spec 160).
            Owner::Fusion(mut stack) => {
                if let Some(fusion) = stack.fusion.as_mut() {
                    let at = |p: [f64; 2]| p.map(|v| v.clamp(-1.0, 2.0));
                    match ask.gradient.kind {
                        GradientKind::Axis { from, to } => {
                            fusion.from = at(from);
                            fusion.to = at(to);
                        }
                        GradientKind::Ellipse {
                            center,
                            radii,
                            angle_deg,
                        } => {
                            fusion.center = at(center);
                            fusion.radii = radii.map(|r| r.clamp(0.0, 4.0));
                            fusion.angle_deg = (angle_deg + 180.0).rem_euclid(360.0) - 180.0;
                        }
                        _ => {}
                    }
                }
                Property::Finish(stack)
            }
        };
        let command = SetProperty::new(ask.page, vec![ask.node], value, gesture);
        if let Err(error) = engine.edit().execute(Box::new(command)) {
            eprintln!("gradient: {error}");
        }
        if ask.phase == Phase::End {
            let _ = engine.edit().end_gesture();
            if let Some(state) = self.gradient_edit.as_mut() {
                state.gesture = None;
            }
        }
    }
}
