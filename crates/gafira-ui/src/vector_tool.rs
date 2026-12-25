//! «Operaciones vectoriales» in the editor (spec 169): the buttons of the
//! context bar, the menu they share with Edición and the right click, the
//! preview over the canvas and doing it.
//!
//! An operation is worked out off the interface thread, once per document
//! and selection. A change of either throws away what was worked out, so an
//! old result never reaches the page.

use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use super::*;
use crate::vector_ops::{Plan, Reason, VectorOp, check, enough, plan};
use gafira_doc::msg::{Message, MsgArg};

/// How long the pointer rests on an operation before it is previewed.
const REST: Duration = Duration::from_millis(250);
/// The width a primary button takes in the bar, and what the rest of the
/// bar needs beside them, in points.
const BUTTON: f32 = 34.0;
const REST_OF_BAR: f32 = 470.0;

/// The operations with a button of their own, in order.
const PRIMARY: [VectorOp; 4] = [
    VectorOp::Union,
    VectorOp::Difference,
    VectorOp::Intersection,
    VectorOp::Exclusion,
];

/// Which operations the selection takes, by the order of [`VectorOp::ALL`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct VectorCan([Result<(), Reason>; VectorOp::ALL.len()]);

impl Default for VectorCan {
    fn default() -> Self {
        Self(VectorOp::ALL.map(|op| enough(op, 0)))
    }
}

impl VectorCan {
    fn why(self, op: VectorOp) -> Result<(), Reason> {
        let at = VectorOp::ALL.iter().position(|o| *o == op);
        at.map_or(Err(Reason::NeedsAny), |at| self.0[at])
    }

    fn has(self, op: VectorOp) -> bool {
        self.why(op).is_ok()
    }

    /// Whether the letters of a text can become shapes (spec 170), which has
    /// a place of its own.
    pub(super) fn letters(self) -> bool {
        self.has(VectorOp::Letters)
    }

    /// Whether any of the others can be done.
    pub(super) fn any(self) -> bool {
        VectorOp::ALL
            .iter()
            .any(|op| *op != VectorOp::Letters && self.has(*op))
    }
}

type Worked = Result<Arc<Plan>, Reason>;

/// The operations of the selection of now, worked out or being so.
#[derive(Default)]
pub(super) struct VectorTool {
    document: Option<Arc<Document>>,
    selected: Selection,
    can: VectorCan,
    /// What the pointer or the focus rests on, and since when.
    over: Option<(VectorOp, Instant)>,
    /// The one asked for, until its result is there.
    run: Option<VectorOp>,
    working: Option<(VectorOp, Receiver<Worked>)>,
    ready: Vec<(VectorOp, Worked)>,
}

impl VectorTool {
    /// Follows the document and the selection; what is worked out for
    /// others is dropped.
    fn follow(&mut self, document: Option<&Arc<Document>>, selected: &Selection) {
        let same = match (&self.document, document) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if same && self.selected == *selected {
            return;
        }
        *self = Self {
            document: document.cloned(),
            selected: selected.clone(),
            over: self.over,
            // What was asked for is still wanted when only the document
            // changed, as when the click that asks ends the writing.
            run: self.run.filter(|_| self.selected == *selected),
            ..Self::default()
        };
        let page = selected.page().and_then(|page| document?.page(page));
        if let Some(page) = page {
            let nodes = selected.nodes();
            self.can = VectorCan(VectorOp::ALL.map(|op| check(page, nodes, op)));
        }
    }

    fn found(&self, op: VectorOp) -> Option<&Worked> {
        self.ready.iter().find(|(o, _)| *o == op).map(|(_, w)| w)
    }

    /// Takes what is finished and starts what is wanted.
    fn work(&mut self, ctx: &egui::Context) {
        if let Some((op, results)) = &self.working {
            match results.try_recv() {
                Ok(worked) => {
                    self.ready.push((*op, worked));
                    self.working = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.ready.push((*op, Err(Reason::Failed)));
                    self.working = None;
                }
            }
        }
        let rested = self.over.and_then(|(op, since)| {
            let left = REST.saturating_sub(since.elapsed());
            if left.is_zero() {
                return Some(op);
            }
            ctx.request_repaint_after(left);
            None
        });
        let Some(op) = self.run.or(rested) else {
            return;
        };
        if self.working.is_some() || self.found(op).is_some() {
            return;
        }
        let (Some(document), Some(page)) = (self.document.clone(), self.selected.page()) else {
            let why = enough(op, 0).err().unwrap_or(Reason::Failed);
            self.ready.push((op, Err(why)));
            return;
        };
        let nodes = self.selected.nodes().to_vec();
        let (send, receive) = channel();
        let again = ctx.clone();
        let job = move || {
            let worked = document
                .page(page)
                .ok_or(Reason::Failed)
                .and_then(|page| plan(page, &nodes, op))
                .map(Arc::new);
            // Nobody waits for it when the selection changed meanwhile.
            let _ = send.send(worked);
            again.request_repaint();
        };
        match std::thread::Builder::new()
            .name("vector".to_owned())
            .spawn(job)
        {
            Ok(_) => self.working = Some((op, receive)),
            Err(error) => {
                eprintln!("vector: {error}");
                self.ready.push((op, Err(Reason::Failed)));
            }
        }
    }

    /// What is previewed now.
    fn shown(&self) -> Option<(VectorOp, &Worked)> {
        let (op, since) = self.over?;
        (since.elapsed() >= REST).then_some(())?;
        Some((op, self.found(op)?))
    }
}

impl Editor {
    /// Before anything is drawn: which operations can be done.
    pub(super) fn follow_vector(&mut self, ctx: &egui::Context, document: Option<&Arc<Document>>) {
        self.vector.follow(document, &self.selected);
        self.vector.work(ctx);
        self.can.vector = self.vector.can;
    }

    /// At the end of the frame: what was pointed at, and the operation
    /// asked for once it is worked out, as one undo step (S169-08).
    pub(super) fn do_vector(&mut self, engine: &mut Gafira, asked: &Asked) {
        self.vector.over = match (asked.vector_over, self.vector.over) {
            (Some(op), Some((was, since))) if op == was => Some((op, since)),
            (Some(op), _) => Some((op, Instant::now())),
            (None, _) => None,
        };
        if let Some(op) = asked.vector {
            self.vector.run = Some(op);
        }
        let Some(op) = self.vector.run else { return };
        let Some(worked) = self.vector.found(op).cloned() else {
            return;
        };
        self.vector.run = None;
        let say = |key| Message {
            key: MessageKey(key),
            args: Vec::new(),
        };
        let note = match worked {
            Err(reason) => say(reason.key()),
            Ok(plan) => {
                // Only on the very document it was worked out for.
                let now = engine.edit().document();
                let current = matches!((&now, &self.vector.document), (Some(a), Some(b)) if Arc::ptr_eq(a, b));
                if !current {
                    // It changed in this very frame: worked out again.
                    self.vector.run = now.is_some().then_some(op);
                    return;
                }
                let made = now.and_then(|document| {
                    let page = document.page(self.selected.page()?)?;
                    let (command, chosen) = plan.command(page, document.next_id())?;
                    Some((page.id, command, chosen))
                });
                let Some((page, command, chosen)) = made else {
                    return;
                };
                match engine.edit().execute(command) {
                    Ok(_) => {
                        self.selected = Selection::of(page, chosen);
                        let pieces = matches!(
                            op,
                            VectorOp::Division | VectorOp::Fracture | VectorOp::Flatten
                        );
                        Message {
                            key: MessageKey(if pieces {
                                "vector.pieces"
                            } else {
                                "vector.done"
                            }),
                            args: vec![
                                ("name", MsgArg::Key(MessageKey(op.name()))),
                                ("count", MsgArg::Count(plan.outlines().len() as u64)),
                            ],
                        }
                    }
                    Err(error) => {
                        eprintln!("vector: {error}");
                        say(Reason::Failed.key())
                    }
                }
            }
        };
        self.brand_note = Some((note, self.brand_clock));
    }

    /// The operation pointed at, drawn over the canvas: the outlines it
    /// leaves, which one is the base and what it changes besides.
    pub(super) fn paint_vector(
        &self,
        painter: &egui::Painter,
        (theme, texts): (&Theme, &Texts),
        page_rects: &[(PageId, Rect)],
        zoom: f32,
    ) {
        let Some((op, worked)) = self.vector.shown() else {
            return;
        };
        let page = self.selected.page();
        let Some((_, rect)) = page_rects.iter().find(|(id, _)| Some(*id) == page) else {
            return;
        };
        let screen = |p: kurbo::Point| canvas::point_on_screen(*rect, zoom, p);
        let draw = |path: &kurbo::BezPath, stroke: Stroke, dashed: bool| {
            let mut line: Vec<Pos2> = Vec::new();
            let mut start = Pos2::ZERO;
            let flush = |line: &mut Vec<Pos2>| {
                let points = std::mem::take(line);
                if points.len() < 2 {
                    return;
                }
                if dashed {
                    painter.extend(egui::Shape::dashed_line(&points, stroke, 5.0, 4.0));
                } else {
                    painter.add(egui::Shape::line(points, stroke));
                }
            };
            let tolerance = 0.25 / f64::from(zoom.max(1e-3));
            kurbo::flatten(path.elements().iter().copied(), tolerance, |el| match el {
                kurbo::PathEl::MoveTo(p) => {
                    flush(&mut line);
                    start = screen(p);
                    line.push(start);
                }
                kurbo::PathEl::LineTo(p) => line.push(screen(p)),
                kurbo::PathEl::ClosePath => {
                    line.push(start);
                    flush(&mut line);
                }
                _ => {}
            });
            flush(&mut line);
        };
        let tag = |at: Pos2, text: String, align: Align2| {
            let ink = theme.c("topbar.fg");
            let galley = painter.layout_no_wrap(text, theme.font("caption"), ink);
            let size = galley.size() + Vec2::new(16.0, 8.0);
            let place = align.anchor_size(at, size);
            painter.rect_filled(place, 6.0, theme.c("topbar.bg"));
            painter.galley(place.min + Vec2::new(8.0, 4.0), galley, ink);
        };
        let nodes: Vec<Rect> = self
            .selected
            .nodes()
            .iter()
            .filter_map(|id| {
                let page = self.vector.document.as_ref()?.page(page?)?;
                let at = page.node(*id)?.base.placement;
                let to_page = at.to_transform();
                let corners = [(0.0, 0.0), (at.w, 0.0), (at.w, at.h), (0.0, at.h)];
                let points = corners.map(|c| screen(to_page * kurbo::Point::from(c)));
                Some(Rect::from_points(&points))
            })
            .collect();
        let below = nodes
            .iter()
            .copied()
            .reduce(Rect::union)
            .map_or(rect.center_bottom(), |all| all.center_bottom())
            + Vec2::new(0.0, 14.0);
        let plan = match worked {
            Ok(plan) => plan,
            Err(reason) => {
                let text = texts.t(&Message {
                    key: MessageKey(reason.key()),
                    args: Vec::new(),
                });
                tag(below, text, Align2::CENTER_TOP);
                return;
            }
        };
        let accent = theme.c("accent");
        for path in plan.inputs() {
            draw(path, Stroke::new(1.0, theme.c("text.muted")), true);
        }
        // A light edge under each line, so it shows over any colour.
        let left = plan.outlines();
        for path in &left {
            draw(
                path,
                Stroke::new(4.0, Color32::from_white_alpha(200)),
                false,
            );
        }
        for path in &left {
            draw(path, Stroke::new(2.0, accent), false);
        }
        if op.has_cutter() {
            for (i, path) in plan.inputs().into_iter().enumerate() {
                let key = if i == 0 {
                    "vector.base"
                } else {
                    "vector.cutter"
                };
                let bounds = kurbo::Shape::bounding_box(path);
                let (at, align) = if i == 0 {
                    ((bounds.x0, bounds.y0), Align2::LEFT_BOTTOM)
                } else {
                    ((bounds.x1, bounds.y0), Align2::RIGHT_BOTTOM)
                };
                let at = screen(at.into()) - Vec2::new(0.0, 4.0);
                tag(at, plain(texts, key), align);
            }
        }
        let note = if plan.one_look && op == VectorOp::Combine {
            Some("vector.note_one_look")
        } else if plan.idle_cutter {
            Some("vector.note_idle")
        } else {
            None
        };
        if let Some(key) = note {
            tag(below, plain(texts, key), Align2::CENTER_TOP);
        }
    }
}

/// «Unión · Junta las formas en una sola silueta», with its keys.
fn help(ui: &egui::Ui, texts: &Texts, op: VectorOp) -> String {
    let name = plain(texts, op.name());
    let named = with_keys(ui.ctx(), texts, name, op.keys());
    format!("{named}\n{}", plain(texts, op.hint()))
}

/// Tells the preview what the pointer or the focus is on.
fn watch(response: &egui::Response, op: VectorOp, asked: &mut Asked) {
    if response.hovered() || response.has_focus() {
        asked.vector_over = Some(op);
    }
    if response.clicked() {
        asked.vector = Some(op);
    }
}

/// Every operation, in order; the ones the selection does not take are off
/// and say why. The same rows in the bar, in Edición and in the right
/// click.
pub(super) fn vector_items(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    can: VectorCan,
    asked: &mut Asked,
) {
    ui.set_width(330.0);
    for op in VectorOp::ALL {
        let why = can.why(op);
        let keys = Some(keys_text(ui.ctx(), &op.keys())).filter(|k| !k.is_empty());
        let what = (op.icon(), plain(texts, op.name()));
        let item = menu_response(ui, theme, what, keys, why.is_ok());
        // Beside the row, not over the next one.
        let (mut tip, text) = match why {
            Ok(()) => (egui::Tooltip::for_enabled(&item), op.hint()),
            Err(reason) => (egui::Tooltip::for_disabled(&item), reason.key()),
        };
        tip.popup = tip
            .popup
            .align(egui::RectAlign::RIGHT)
            .align_alternatives(&[egui::RectAlign::LEFT, egui::RectAlign::BOTTOM_START]);
        tip.gap(14.0).show(|ui| ui.label(plain(texts, text)));
        watch(&item, op, asked);
        if op.ends_block() {
            ui.separator();
        }
    }
}

/// «Operaciones vectoriales ▸» in a menu.
pub(super) fn vector_submenu(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    can: VectorCan,
    asked: &mut Asked,
) {
    let title = (Icon::VectorUnion, plain(texts, "vector.title"));
    submenu(ui, theme, title, |ui| {
        vector_items(ui, theme, texts, can, asked);
    });
}

/// The same in Edición, whose rows have no icon.
pub(super) fn vector_menu(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    can: VectorCan,
    asked: &mut Asked,
) {
    let arrow = crate::widgets::submenu_arrow(ui);
    let button = egui::Button::new(plain(texts, "vector.title")).right_text(arrow);
    egui::containers::menu::SubMenuButton::from_button(button).ui(ui, |ui| {
        crate::widgets::menu_style(ui, theme);
        vector_items(ui, theme, texts, can, asked);
    });
}

/// The operations in the context bar: the common ones as buttons, as many
/// as fit, and the menu with all of them. Nothing when the selection takes
/// none.
pub(super) fn vector_buttons(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    can: VectorCan,
    asked: &mut Asked,
) -> bool {
    if can.letters() {
        bar_button(ui, theme, texts, VectorOp::Letters, asked);
    }
    if !can.any() {
        return can.letters();
    }
    let first: &[VectorOp] = if can.has(VectorOp::Union) {
        // Exclusión goes first to the menu, then Intersección and Diferencia.
        let room = ui.clip_rect().right() - ui.cursor().left() - REST_OF_BAR;
        let fit = (room / BUTTON).floor().clamp(1.0, 4.0);
        &PRIMARY[..fit as usize]
    } else if can.has(VectorOp::Uncombine) {
        &[VectorOp::Uncombine, VectorOp::Split]
    } else {
        &[]
    };
    for op in first {
        bar_button(ui, theme, texts, *op, asked);
    }
    let more = if first.is_empty() {
        let icon = Some(Icon::VectorUnion);
        more_button(ui, theme, plain(texts, "vector.title"), icon)
    } else {
        more_button(ui, theme, plain(texts, "vector.more"), None)
    };
    egui::Popup::menu(&more).show(|ui| {
        crate::widgets::menu_style(ui, theme);
        vector_items(ui, theme, texts, can, asked);
    });
    true
}

fn bar_button(ui: &mut egui::Ui, theme: &Theme, texts: &Texts, op: VectorOp, asked: &mut Asked) {
    let button = IconButton::new(op.icon(), plain(texts, op.name()))
        .small()
        .tooltip(help(ui, texts, op))
        .show(ui, theme);
    watch(&button, op, asked);
}

/// «Convertir letras en forma» in the right click of a text (spec 170).
pub(super) fn letters_item(ui: &mut egui::Ui, theme: &Theme, texts: &Texts, asked: &mut Asked) {
    let op = VectorOp::Letters;
    let keys = Some(keys_text(ui.ctx(), &op.keys())).filter(|k| !k.is_empty());
    let what = (op.icon(), plain(texts, op.name()));
    let item = menu_response(ui, theme, what, keys, true).on_hover_text(plain(texts, op.hint()));
    watch(&item, op, asked);
}

/// The button of the menu: an arrow down, after an icon when it is alone.
fn more_button(
    ui: &mut egui::Ui,
    theme: &Theme,
    name: String,
    icon: Option<Icon>,
) -> egui::Response {
    let wide = if icon.is_some() { 46.0 } else { 22.0 };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(wide, BAR_CONTROL), egui::Sense::click());
    if response.hovered()
        || response.has_focus()
        || egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&response))
    {
        ui.painter()
            .rect_filled(rect, 6.0, theme.c("surface.sunken"));
    }
    if response.has_focus() {
        let edge = Stroke::new(2.0, theme.c("accent"));
        ui.painter()
            .rect_stroke(rect, 6.0, edge, egui::StrokeKind::Inside);
    }
    if let Some(icon) = icon {
        crate::icons::paint_turned(
            ui.painter(),
            rect.left_center() + Vec2::new(16.0, 0.0),
            16.0,
            0.0,
            icon,
            crate::icons::Weight::Regular,
            theme.c("text"),
        );
    }
    crate::icons::paint_turned(
        ui.painter(),
        rect.right_center() - Vec2::new(11.0, 0.0),
        12.0,
        std::f32::consts::FRAC_PI_2,
        Icon::Submenu,
        crate::icons::Weight::Regular,
        theme.c("text"),
    );
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name.clone()));
    response.on_hover_text(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::StartFormat;
    use crate::shell::start;

    // Spec 170: the click that asks for it may end the writing of the text,
    // which changes the document.
    #[test]
    fn s170_what_was_asked_for_outlives_a_change_of_the_document() {
        let document = || {
            let mut engine = crate::editor::tests::engine_over(Arc::new(
                gafira_format::GafRepository::default(),
            ));
            start(&mut engine, StartFormat::Social).expect("a document");
            engine.edit().document().expect("a document")
        };
        let (one, two) = (document(), document());
        let page = one.pages()[0].id;
        let selected = Selection::of(page, vec![NodeId::new(9)]);
        let mut tool = VectorTool::default();
        tool.follow(Some(&one), &selected);
        tool.run = Some(VectorOp::Letters);
        tool.ready.push((VectorOp::Letters, Err(Reason::Failed)));
        tool.follow(Some(&two), &selected);
        assert_eq!(tool.run, Some(VectorOp::Letters));
        assert!(tool.found(VectorOp::Letters).is_none(), "of the old one");
        tool.follow(Some(&two), &Selection::of(page, vec![NodeId::new(8)]));
        assert_eq!(tool.run, None);
    }
}
