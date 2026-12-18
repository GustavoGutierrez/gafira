//! «Pluma» and «Editar puntos» in the editor (spec 128): the pen in hand on
//! the canvas, its draft and its buttons in the context bar, and the points
//! of a path shape edited one by one.
//!
//! A child module of the editor, so it reaches the editor's own state. The
//! draft and the points being dragged live here, outside the document and
//! its history: a finished path is one insert, a point gesture one change.

use super::*;
use crate::pen::{self, Contour, Draft, Hit, Side};
use kurbo::Point as KPoint;

/// How near the first point a click closes the path, in screen points.
const CLOSE_REACH: f32 = 8.0;
/// How near a point, handle or segment a click takes it, in screen points.
const PICK_REACH: f32 = 7.0;
/// How far the pointer moves before a press pulls handles, in screen points.
const PULL_AFTER: f32 = 3.0;
/// The side of a point's square on the canvas, in screen points.
const KNOT_SIDE: f32 = 7.0;

/// Which tool of Formas draws with the pen's draft (spec 142): the Pen
/// itself, «Curva» (smooth points, no handles), «Polilínea» (straight
/// segments) or «Arco» (three points).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PathKind {
    #[default]
    Pen,
    Curve,
    Polyline,
    Arc,
}

impl PathKind {
    /// Whether its points are smooth: the Pen's own mode for the Pen,
    /// always for «Curva», never for the others.
    pub(super) fn smooth(self, pen_smooth: bool) -> bool {
        match self {
            Self::Pen => pen_smooth,
            Self::Curve => true,
            Self::Polyline | Self::Arc => false,
        }
    }

    /// Whether a drag from a new point pulls its handles: only the Pen's.
    pub(super) fn pulls(self) -> bool {
        self == Self::Pen
    }

    /// Whether Shift turns the next segment in steps of 45°.
    pub(super) fn snaps(self) -> bool {
        matches!(self, Self::Pen | Self::Polyline)
    }

    /// Whether a click on the first point closes the path.
    pub(super) fn closes(self) -> bool {
        self != Self::Arc
    }

    /// Its icon, name and the name of what it makes.
    pub(super) fn icon(self) -> Icon {
        match self {
            Self::Pen => Icon::Pen,
            Self::Curve => Icon::PathCurve,
            Self::Polyline => Icon::PathPolyline,
            Self::Arc => Icon::PathArc,
        }
    }

    pub(super) fn tool_key(self) -> &'static str {
        match self {
            Self::Pen => "pen.tool",
            Self::Curve => "curve.tool",
            Self::Polyline => "polyline.tool",
            Self::Arc => "arc.tool",
        }
    }

    fn name_key(self) -> &'static str {
        match self {
            Self::Pen => "pen.name",
            Self::Curve => "curve.name",
            Self::Polyline => "polyline.name",
            Self::Arc => "arc.name",
        }
    }
}

/// The pen in hand (spec 128), or one of the tools of Formas that draw
/// with its draft (spec 142).
#[derive(Default)]
pub(super) struct PenTool {
    /// Which tool it is.
    pub(super) kind: PathKind,
    /// The page of the draft, fixed by its first point.
    page: Option<PageId>,
    draft: Draft,
    /// The press in progress, from where (screen).
    press: Option<Press>,
    /// The path being continued from one of its ends, if any.
    continuing: Option<Continue>,
}

impl PenTool {
    /// The tool `kind` with nothing drawn.
    fn fresh(kind: PathKind) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }
}

/// A path continued with the pen from one of its ends («Continuar línea»):
/// the draft starts as its contour and, finished, replaces it.
struct Continue {
    node: NodeId,
    placement: Placement,
    /// Every contour of the shape, in its own px; `index` is the one drawn.
    contours: Vec<Contour>,
    index: usize,
    /// Whether the contour was turned so the chosen end is the last point.
    reversed: bool,
}

#[derive(Clone, Copy)]
enum Press {
    /// A new point, whose handles a drag pulls.
    Point(Pos2),
    /// A press on the first point, which closes the path on release.
    Close(Pos2),
}

/// The points of a path shape being edited (spec 128).
pub(super) struct PointEdit {
    pub(super) page: PageId,
    pub(super) node: NodeId,
    /// The chosen points, by contour and index.
    chosen: Vec<(usize, usize)>,
    /// The contours being dragged, in the shape's own px, and what is held.
    drag: Option<(Hit, KPoint, Vec<Contour>)>,
}

impl PointEdit {
    pub(super) fn new(page: PageId, node: NodeId) -> Self {
        Self {
            page,
            node,
            chosen: Vec::new(),
            drag: None,
        }
    }
}

/// What a finished pen path or a point change asks of the document.
pub(super) enum PenAsk {
    /// A new path shape on the page.
    Insert(PageId, Box<gafira_edit::NodeSpec>),
    /// The box and path of a shape after editing its points.
    Reshape(PageId, NodeId, Placement, ShapeGeometry),
}

/// The new outline of a pen path: dark, 4 px like a new line, round ends
/// and corners.
pub(super) fn new_outline() -> gafira_doc::ShapeStroke {
    gafira_doc::ShapeStroke {
        cap: gafira_doc::StrokeCap::Round,
        join: gafira_doc::StrokeJoin::Round,
        ..gafira_doc::ShapeStroke::new(
            gafira_color::Color::Srgb(gafira_color::Rgba::new(0.1, 0.1, 0.1, 1.0)),
            4.0,
        )
    }
}

/// The page px of the screen point `at` on the page whose screen box is
/// `rect`.
fn page_point(rect: Rect, zoom: f32, at: Pos2) -> KPoint {
    let p = (at - rect.min) / zoom;
    KPoint::new(f64::from(p.x), f64::from(p.y))
}

/// The screen point of the page px `p` on the page at `rect`.
fn screen_point(rect: Rect, zoom: f32, p: KPoint) -> Pos2 {
    rect.min + Vec2::new(p.x as f32, p.y as f32) * zoom
}

/// Paints `path` (already in screen points) as a thin line with a light
/// halo, so it shows on any colour.
fn paint_path(painter: &egui::Painter, path: &kurbo::BezPath, ink: Color32) {
    let mut runs: Vec<Vec<Pos2>> = Vec::new();
    kurbo::flatten(path.elements().iter().copied(), 0.2, |el| match el {
        kurbo::PathEl::MoveTo(p) => runs.push(vec![Pos2::new(p.x as f32, p.y as f32)]),
        kurbo::PathEl::LineTo(p) => {
            if let Some(run) = runs.last_mut() {
                run.push(Pos2::new(p.x as f32, p.y as f32));
            }
        }
        kurbo::PathEl::ClosePath => {
            if let Some(run) = runs.last_mut()
                && let Some(first) = run.first().copied()
            {
                run.push(first);
            }
        }
        _ => {}
    });
    for run in runs {
        painter.add(egui::Shape::line(
            run.clone(),
            Stroke::new(3.0, Color32::WHITE.gamma_multiply(0.8)),
        ));
        painter.add(egui::Shape::line(run, Stroke::new(1.5, ink)));
    }
}

/// A point of a path on the canvas: a square, filled when chosen; the
/// first point of an open path is a circle, so the ends tell apart.
fn paint_knot(painter: &egui::Painter, at: Pos2, ink: Color32, chosen: bool, round: bool) {
    let fill = if chosen { ink } else { Color32::WHITE };
    if round {
        painter.circle(at, KNOT_SIDE / 2.0 + 0.5, fill, Stroke::new(1.5, ink));
    } else {
        let rect = Rect::from_center_size(at, Vec2::splat(KNOT_SIDE));
        painter.rect(
            rect,
            0.0,
            fill,
            Stroke::new(1.5, ink),
            egui::StrokeKind::Middle,
        );
    }
}

/// A handle: a line from its point and a small dot at its end.
fn paint_handle(painter: &egui::Painter, from: Pos2, to: Pos2, ink: Color32) {
    painter.line_segment([from, to], Stroke::new(1.0, ink));
    painter.circle(to, 3.5, Color32::WHITE, Stroke::new(1.5, ink));
}

/// The tool `icon` as the pointer, its tip (the lower left of the drawing)
/// on `at`, black edged in white so it shows on any colour (owner request);
/// a small ring beside it when a click closes the path.
pub(super) fn paint_pointer(ctx: &egui::Context, at: Pos2, icon: Icon, closing: bool) {
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::new("editor.pen.pointer"),
    ));
    let side = 22.0;
    let rect = Rect::from_min_size(at + Vec2::new(-2.5, -side + 2.5), Vec2::splat(side));
    for d in [
        Vec2::new(-1.0, 0.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, -1.0),
        Vec2::new(0.0, 1.0),
    ] {
        icons::paint(
            &painter,
            rect.translate(d),
            icon,
            Weight::Regular,
            Color32::WHITE,
        );
    }
    icons::paint(&painter, rect, icon, Weight::Regular, Color32::BLACK);
    if closing {
        let ring = at + Vec2::new(14.0, 6.0);
        painter.circle_stroke(ring, 5.0, Stroke::new(3.0, Color32::WHITE));
        painter.circle_stroke(ring, 5.0, Stroke::new(1.5, Color32::BLACK));
    }
}

impl Editor {
    /// Whether «Pluma» is in hand.
    pub(super) fn pen_on(&self) -> bool {
        self.pen.is_some()
    }

    /// Takes the tool `kind` of Formas in hand (spec 142): the one in hand
    /// is put down first, its draft finished as the Pen does; asked for the
    /// one already in hand, it only puts it down.
    pub(super) fn take_path_tool(&mut self, kind: PathKind, texts: &Texts) {
        let same = self.pen.as_ref().is_some_and(|t| t.kind == kind);
        if self.pen.is_some() {
            self.toggle_pen(texts);
        }
        if !same {
            self.toggle_pen(texts);
            if let Some(tool) = self.pen.as_mut() {
                tool.kind = kind;
            }
        }
    }

    /// Takes «Pluma» in hand, or puts it down; down, a valid draft becomes
    /// an open path and a lone point is dropped (spec 128 §2.1).
    pub(super) fn toggle_pen(&mut self, texts: &Texts) {
        if self.pen.is_some() {
            self.pen_finish(false, texts);
            self.pen = None;
        } else {
            self.pen = Some(PenTool::default());
            // Taken while Dibujo is open with a brush in hand (by its
            // key), Dibujo goes back to selecting, or it would put this one
            // down again. Otherwise the brush chosen in Dibujo stays.
            if self.drawing_tool().is_some() {
                self.draw.borrow_mut().tool = crate::draw::Tool::Select;
            }
            self.points = None;
            self.freehand = None;
            self.lupa = false;
        }
    }

    /// The keys of the pen and of point editing, with the canvas in
    /// focus: Enter finishes, Backspace takes the last point away, Esc
    /// lets a drag go, then the draft, then the pen (spec 128 §2.1).
    pub(super) fn pen_keys(&mut self, ctx: &egui::Context, texts: &Texts, pages: &[Arc<Page>]) {
        if ctx.wants_keyboard_input() {
            return;
        }
        if let Some(tool) = self.pen.as_mut() {
            let (enter, back, esc) = ctx.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::Enter),
                    i.consume_key(Modifiers::NONE, Key::Backspace)
                        || i.consume_key(Modifiers::NONE, Key::Delete),
                    i.consume_key(Modifiers::NONE, Key::Escape),
                )
            });
            if back {
                tool.draft.pop();
                tool.press = None;
                if tool.draft.knots.is_empty() {
                    tool.page = None;
                }
            }
            if enter {
                self.pen_finish(false, texts);
            } else if esc {
                let tool = self.pen.as_mut().expect("checked above");
                // A drag in progress lets its handles go first.
                if let Some(press) = tool.press.take() {
                    let knot = match press {
                        Press::Point(_) => tool.draft.knots.last_mut(),
                        Press::Close(_) => tool.draft.knots.first_mut(),
                    };
                    if let Some(knot) = knot {
                        match press {
                            Press::Point(_) => {
                                knot.inn = kurbo::Vec2::ZERO;
                                knot.out = kurbo::Vec2::ZERO;
                            }
                            Press::Close(_) => knot.inn = kurbo::Vec2::ZERO,
                        }
                    }
                } else if tool.continuing.is_some() {
                    // Continuing a path: Esc leaves it as it was.
                    self.pen = None;
                } else if !tool.draft.knots.is_empty() {
                    *tool = PenTool::fresh(tool.kind);
                } else {
                    self.pen = None;
                }
            }
        } else if let Some(edit) = self.points.as_mut() {
            let (done, remove) = ctx.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::Enter)
                        || i.consume_key(Modifiers::NONE, Key::Escape),
                    i.consume_key(Modifiers::NONE, Key::Backspace)
                        || i.consume_key(Modifiers::NONE, Key::Delete),
                )
            });
            // The arrows nudge the chosen points 1 px, 10 with Shift.
            let nudge = if edit.chosen.is_empty() {
                None
            } else {
                ctx.input_mut(|i| {
                    let step = if i.modifiers.shift { 10.0 } else { 1.0 };
                    let mut d = kurbo::Vec2::ZERO;
                    for (key, v) in [
                        (Key::ArrowLeft, kurbo::Vec2::new(-step, 0.0)),
                        (Key::ArrowRight, kurbo::Vec2::new(step, 0.0)),
                        (Key::ArrowUp, kurbo::Vec2::new(0.0, -step)),
                        (Key::ArrowDown, kurbo::Vec2::new(0.0, step)),
                    ] {
                        if i.consume_key(Modifiers::NONE, key)
                            || i.consume_key(Modifiers::SHIFT, key)
                        {
                            d += v;
                        }
                    }
                    (d != kurbo::Vec2::ZERO).then_some(d)
                })
            };
            if done {
                if edit.drag.take().is_none() {
                    self.points = None;
                }
            } else if remove {
                self.points_remove(pages);
            } else if let Some(d) = nudge {
                self.points_move_page(pages, d);
            }
        }
    }

    /// The draft finished as a path shape, closed or open, when it makes
    /// one; the pen stays in hand for the next.
    pub(super) fn pen_finish(&mut self, closed: bool, texts: &Texts) {
        let Some(tool) = self.pen.as_mut() else {
            return;
        };
        let kind = tool.kind;
        let ok = match kind {
            PathKind::Arc => tool.draft.knots.len() == 3,
            _ if closed => tool.draft.can_close(),
            _ => tool.draft.can_finish(),
        };
        let (page, draft) = (tool.page, std::mem::take(&mut tool.draft));
        let continuing = tool.continuing.take();
        *tool = PenTool::fresh(kind);
        if !ok {
            return;
        }
        let Some(page) = page else {
            return;
        };
        // A continued path replaces its contour, in one change.
        if let Some(go) = continuing {
            let to_local = go.placement.to_transform().inverse();
            let knots = draft
                .knots
                .iter()
                .map(|k| {
                    let at = to_local * k.at;
                    pen::Knot {
                        at,
                        inn: to_local * (k.at + k.inn) - at,
                        out: to_local * (k.at + k.out) - at,
                    }
                })
                .collect();
            let mut contour = Contour { knots, closed };
            if go.reversed {
                contour = pen::reverse(&contour);
            }
            let mut contours = go.contours;
            contours[go.index] = contour;
            if let Some((placement, path)) = pen::reshape(&go.placement, &pen::path_of(&contours)) {
                self.pen_ask = Some(PenAsk::Reshape(
                    page,
                    go.node,
                    placement,
                    ShapeGeometry::Path(path),
                ));
            }
            self.pen = None;
            self.points = Some(PointEdit::new(page, go.node));
            return;
        }
        let drawn = match (kind, draft.knots.as_slice()) {
            (PathKind::Arc, [a, b, c]) => crate::path_tools::arc_through(a.at, b.at, c.at),
            _ => draft.path(closed),
        };
        let Some(((x, y, w, h), path)) = pen::to_shape(&drawn) else {
            return;
        };
        let mut shape = gafira_doc::ShapeNode::new(ShapeGeometry::Path(path));
        shape.stroke = Some(new_outline());
        // A new closed shape takes the fill of Formas; an open line none.
        if closed {
            shape.fill = Some(canvas::default_fill());
        }
        let spec = gafira_edit::NodeSpec {
            name: Some(plain(texts, kind.name_key())),
            ..gafira_edit::NodeSpec::new(
                gafira_doc::NodeKind::Shape(shape),
                Placement::new(x, y, w, h),
            )
        };
        self.pen_ask = Some(PenAsk::Insert(page, Box::new(spec)));
    }

    /// The pen on the canvas: a click puts a point, a drag from it pulls
    /// its handles, a click on the first point closes the path. Shift turns
    /// the new segment in steps of 45°. The draft is painted live.
    pub(super) fn pen_input(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        response: &egui::Response,
        (page_rects, zoom): (&[(PageId, Rect)], f32),
        (theme, texts): (&Theme, &Texts),
    ) {
        let pen_smooth = self.pen_smooth;
        let Some(tool) = self.pen.as_mut() else {
            return;
        };
        let kind = tool.kind;
        let smooth = kind.smooth(pen_smooth);
        let (pointer, pressed, released, down, shift) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_released(),
                i.pointer.primary_down(),
                i.modifiers.shift,
            )
        });
        let rect_of = |page: PageId| {
            page_rects
                .iter()
                .find(|(id, _)| *id == page)
                .map(|(_, r)| *r)
        };
        let page_under = |at: Pos2| {
            page_rects
                .iter()
                .find(|(_, r)| r.contains(at))
                .map(|(id, r)| (*id, *r))
        };
        // The page of the draft, or the one under the pointer before it.
        let here = tool
            .page
            .and_then(|p| rect_of(p).map(|r| (p, r)))
            .or_else(|| pointer.and_then(page_under));
        let reach = f64::from(CLOSE_REACH / zoom);
        let snapped = |tool: &PenTool, at: Pos2, rect: Rect| {
            let p = page_point(rect, zoom, at);
            match tool.draft.knots.last() {
                Some(last) if shift && kind.snaps() => pen::snap_45(last.at, p),
                _ => p,
            }
        };
        let closing_here = |tool: &PenTool, at: Pos2, rect: Rect| {
            kind.closes() && tool.draft.near_first(page_point(rect, zoom, at), reach)
        };
        if pressed
            && response.hovered()
            && let (Some(at), Some((page, rect))) = (pointer, here)
        {
            if closing_here(tool, at, rect) {
                tool.press = Some(Press::Close(at));
            } else {
                let p = snapped(tool, at, rect);
                tool.page = Some(page);
                if smooth {
                    tool.draft.push_smooth(p);
                } else {
                    tool.draft.push(p);
                }
                tool.press = Some(Press::Point(at));
            }
        }
        // «Arco» is made by its third point (S142-04).
        if kind == PathKind::Arc && tool.draft.knots.len() == 3 {
            tool.press = None;
            self.pen_finish(false, texts);
            return;
        }
        if down
            && kind.pulls()
            && let (Some(at), Some((_, rect))) = (pointer, here)
            && let Some(press) = tool.press
        {
            match press {
                Press::Point(from) if (at - from).length() > PULL_AFTER => {
                    tool.draft.pull(page_point(rect, zoom, at));
                }
                Press::Close(from) if (at - from).length() > PULL_AFTER => {
                    tool.draft.pull_first_in(page_point(rect, zoom, at));
                }
                _ => {}
            }
        }
        if released && matches!(tool.press.take(), Some(Press::Close(_))) {
            self.pen_finish(true, texts);
            return;
        }
        // A double click ends the path there, open, and goes back to
        // selecting, as V does (owner request); its second click's point,
        // on top of the first, goes.
        let double = response.hovered()
            && ui.input(|i| {
                i.pointer
                    .button_double_clicked(egui::PointerButton::Primary)
            });
        if double && kind != PathKind::Arc {
            tool.press = None;
            tool.draft.drop_repeats(f64::from(CLOSE_REACH / zoom));
            if tool.continuing.is_some() || tool.draft.can_finish() {
                self.pen_finish(false, texts);
                self.pen = None;
                return;
            }
        }
        // The pointer: the nib, with a ring where a click closes.
        let hovering = response.hovered() || response.dragged() || tool.press.is_some();
        let closing =
            matches!((pointer, here), (Some(at), Some((_, rect))) if closing_here(tool, at, rect));
        if hovering && let Some(at) = pointer {
            ui.ctx().set_cursor_icon(egui::CursorIcon::None);
            ui.ctx().data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(crate::slider::CURSOR_OVERRIDE),
                    egui::CursorIcon::None,
                );
            });
            paint_pointer(ui.ctx(), at, Icon::PenNib, closing);
        }
        // The draft and the segment that follows the pointer.
        let Some((_, rect)) = here else {
            return;
        };
        if tool.draft.knots.is_empty() {
            return;
        }
        let ink = theme.c("canvas.selection");
        let to_screen = kurbo::Affine::translate((f64::from(rect.min.x), f64::from(rect.min.y)))
            * kurbo::Affine::scale(f64::from(zoom));
        let follow = match (tool.press, pointer) {
            (None, Some(_)) if closing => tool.draft.knots.first().map(|k| k.at),
            (None, Some(at)) if hovering => Some(snapped(tool, at, rect)),
            _ => None,
        };
        let shown = if kind == PathKind::Arc {
            match (tool.draft.knots.as_slice(), follow) {
                ([a, b], Some(p)) => crate::path_tools::arc_through(a.at, b.at, p),
                _ => tool.draft.preview(follow),
            }
        } else if closing && tool.press.is_none() {
            tool.draft.path(true)
        } else if smooth && tool.press.is_none() {
            tool.draft.preview_smooth(follow)
        } else {
            tool.draft.preview(follow)
        };
        paint_path(painter, &(to_screen * shown), ink);
        let last = tool.draft.knots.len() - 1;
        for (i, knot) in tool.draft.knots.iter().enumerate() {
            let at = screen_point(rect, zoom, knot.at);
            if i == last {
                for handle in [knot.inn, knot.out] {
                    if handle.hypot() > 1e-6 {
                        paint_handle(painter, at, screen_point(rect, zoom, knot.at + handle), ink);
                    }
                }
            }
            paint_knot(painter, at, ink, i == last, i == 0);
        }
        if closing && let Some(first) = tool.draft.knots.first() {
            painter.circle_stroke(
                screen_point(rect, zoom, first.at),
                KNOT_SIDE,
                Stroke::new(1.5, ink),
            );
        }
        if tool.press.is_some() || hovering {
            ui.ctx().request_repaint();
        }
    }

    /// The bar of the pen: what to do next, and the buttons that finish
    /// or close the path, which also serve narrow panels and touch.
    pub(super) fn pen_bar(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        let Some(tool) = self.pen.as_ref() else {
            return;
        };
        let kind = tool.kind;
        let arc = kind == PathKind::Arc;
        let (finish, close) = (
            !arc && tool.draft.can_finish(),
            !arc && tool.draft.can_close(),
        );
        let hint = match (arc, tool.draft.knots.len()) {
            (true, 0) => "arc.first",
            (true, 1) => "arc.second",
            (true, _) => "arc.third",
            (false, 0) => "pen.first",
            (false, 1) => "pen.next",
            _ if close => "pen.next_or_close",
            _ => "pen.next",
        };
        // Back to selecting, the arrow of every editor (V or Esc).
        let select = IconButton::new(Icon::Cursor, plain(texts, "pen.select_tool_hint"))
            .small()
            .show(ui, theme);
        let icon = IconButton::new(kind.icon(), plain(texts, kind.tool_key()))
            .small()
            .active(true)
            .show(ui, theme);
        if select.clicked() || icon.clicked() {
            self.toggle_pen(texts);
            return;
        }
        bar_gap(ui, theme);
        // «Puntos» places corners and curves by hand; «Curva suave» runs the
        // path smoothly through each click (spec 128 §1). Only the Pen has
        // both: the other tools are one of them (spec 142).
        let mut smooth = self.pen_smooth;
        let modes: &[(bool, &str)] = if kind == PathKind::Pen {
            &[(false, "pen.mode_points"), (true, "pen.mode_smooth")]
        } else {
            &[]
        };
        for &(value, key) in modes {
            if ui
                .selectable_label(smooth == value, plain(texts, key))
                .on_hover_text(plain(
                    texts,
                    if value {
                        "pen.mode_smooth_hint"
                    } else {
                        "pen.mode_points_hint"
                    },
                ))
                .clicked()
            {
                smooth = value;
            }
        }
        let corner = (kind == PathKind::Pen).then(|| {
            ui.add_enabled(
                tool.draft.last_is_smooth(),
                egui::Button::new(plain(texts, "pen.corner")),
            )
            .on_hover_text(plain(texts, "pen.corner_hint"))
        });
        bar_gap(ui, theme);
        let (finish_button, close_button) = if arc {
            (None, None)
        } else {
            let finish_button = ui
                .add_enabled(finish, egui::Button::new(plain(texts, "pen.finish")))
                .on_hover_text("Enter");
            let close_button = ui.add_enabled(close, egui::Button::new(plain(texts, "pen.close")));
            (Some(finish_button), Some(close_button))
        };
        let cancel = ui
            .add_enabled(
                !tool.draft.knots.is_empty(),
                egui::Button::new(plain(texts, "pen.cancel")),
            )
            .on_hover_text("Esc");
        // What to do next, last, so the buttons never move as it changes.
        bar_gap(ui, theme);
        ui.label(
            RichText::new(plain(texts, hint))
                .font(theme.font("ui-label"))
                .color(theme.c("text.secondary")),
        )
        .on_hover_text(plain(texts, "pen.keys"));
        self.pen_smooth = smooth;
        if corner.is_some_and(|c| c.clicked())
            && let Some(tool) = self.pen.as_mut()
        {
            tool.draft.corner_last();
        }
        if finish_button.is_some_and(|b| b.clicked()) {
            self.pen_finish(false, texts);
        } else if close_button.is_some_and(|b| b.clicked()) {
            self.pen_finish(true, texts);
        } else if cancel.clicked()
            && let Some(tool) = self.pen.as_mut()
        {
            *tool = PenTool::fresh(tool.kind);
        }
    }

    /// The contours of the shape being edited, in its own px, with its
    /// placement; `None` once it is gone or no longer a path.
    fn points_shape(&self, pages: &[Arc<Page>]) -> Option<(Placement, Vec<Contour>)> {
        let edit = self.points.as_ref()?;
        let page = pages.iter().find(|p| p.id == edit.page)?;
        let node = page.node(edit.node)?;
        let gafira_doc::NodeKind::Shape(shape) = &node.kind else {
            return None;
        };
        let ShapeGeometry::Path(path) = &shape.geometry else {
            return None;
        };
        let placement = node.base.placement;
        let local = pen::local_path(path, &placement);
        Some((placement, pen::contours_of(&local)))
    }

    /// Editing points on the canvas: a press on a handle, a point or a
    /// segment takes it (Shift adds a point to the chosen ones); a drag
    /// moves it, painted live and kept as one change on release; a double
    /// click on a segment puts a point there. Returns whether the press was
    /// the editor's: one elsewhere leaves editing and selects as usual.
    pub(super) fn points_input(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        response: &egui::Response,
        (pages, page_rects, zoom): CanvasView<'_>,
        theme: &Theme,
    ) -> bool {
        let Some((placement, contours)) = self.points_shape(pages) else {
            self.points = None;
            return false;
        };
        let Some(edit) = self.points.as_mut() else {
            return false;
        };
        let Some(rect) = page_rects
            .iter()
            .find(|(id, _)| *id == edit.page)
            .map(|(_, r)| *r)
        else {
            return false;
        };
        // Screen ↔ the shape's own px, through its turn, slant and flips;
        // a box that cannot be undone shows the points without editing.
        let to_screen = kurbo::Affine::translate((f64::from(rect.min.x), f64::from(rect.min.y)))
            * kurbo::Affine::scale(f64::from(zoom))
            * placement.to_transform();
        let invertible = to_screen.determinant().abs() > 1e-12;
        let local = |at: Pos2| to_screen.inverse() * KPoint::new(f64::from(at.x), f64::from(at.y));
        let screen = |p: KPoint| {
            let q = to_screen * p;
            Pos2::new(q.x as f32, q.y as f32)
        };
        // A reach of PICK_REACH screen points, in the shape's px.
        let scale = (to_screen.determinant().abs()).sqrt().max(1e-9);
        let reach = f64::from(PICK_REACH) / scale;
        let (pointer, pressed, shift, alt) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.primary_pressed(),
                i.modifiers.shift,
                i.modifiers.alt,
            )
        });
        let shown = edit
            .drag
            .as_ref()
            .map_or(contours.clone(), |(_, _, now)| now.clone());
        let handles_of: Vec<(usize, usize)> = edit.chosen.clone();
        let mut took = false;
        // Over a point, a handle or a segment, the hand that grabs it wins
        // over the resize arrows of the box under it.
        let over = pointer
            .filter(|_| invertible && response.hovered())
            .and_then(|at| pen::hit(&shown, local(at), reach, &handles_of));
        if over.is_some() || edit.drag.is_some() {
            let icon = if edit.drag.is_some() {
                egui::CursorIcon::Grabbing
            } else {
                egui::CursorIcon::Grab
            };
            ui.ctx().set_cursor_icon(icon);
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::new(crate::slider::CURSOR_OVERRIDE), icon));
        }
        if invertible
            && pressed
            && response.hovered()
            && let Some(at) = pointer
        {
            let p = local(at);
            match pen::hit(&shown, p, reach, &handles_of) {
                Some(hit) => {
                    took = true;
                    if let Hit::Knot(c, k) = hit {
                        if shift {
                            if let Some(i) = edit.chosen.iter().position(|x| *x == (c, k)) {
                                edit.chosen.remove(i);
                            } else {
                                edit.chosen.push((c, k));
                            }
                        } else if !edit.chosen.contains(&(c, k)) {
                            edit.chosen = vec![(c, k)];
                        }
                    }
                    edit.drag = Some((hit, p, contours.clone()));
                }
                None => {
                    // Elsewhere: editing ends and the press selects as usual.
                    self.points = None;
                    return false;
                }
            }
        }
        // A double click on a segment puts a point there.
        if invertible
            && response.double_clicked()
            && let Some(at) = pointer
            && let Some(Hit::Segment(c, s, t)) = pen::hit(&contours, local(at), reach, &[])
        {
            let mut next = contours.clone();
            if let Some(k) = pen::insert(&mut next[c], s, t) {
                edit.chosen = vec![(c, k)];
                edit.drag = None;
                self.pen_ask = reshape_ask(edit, &placement, &next);
            }
            return true;
        }
        if let Some((hit, from, base)) = edit.drag.clone()
            && let Some(at) = pointer
        {
            let p = local(at);
            let d = p - from;
            let mut next = base.clone();
            match hit {
                Hit::Handle(c, k, side) => {
                    let knot = &mut next[c].knots[k];
                    let held = match side {
                        Side::In => base[c].knots[k].inn,
                        Side::Out => base[c].knots[k].out,
                    };
                    pen::move_handle(knot, side, held + d, alt);
                }
                Hit::Knot(..) => {
                    for &(c, k) in &edit.chosen {
                        if let Some(knot) = next.get_mut(c).and_then(|c| c.knots.get_mut(k)) {
                            knot.at += d;
                        }
                    }
                }
                Hit::Segment(..) => {}
            }
            let released = ui.input(|i| i.pointer.primary_released());
            if released {
                edit.drag = None;
                if d.hypot() > 1e-9 && !matches!(hit, Hit::Segment(..)) {
                    self.pen_ask = reshape_ask(edit, &placement, &next);
                }
            } else {
                edit.drag = Some((hit, from, base));
                took = true;
                ui.ctx().request_repaint();
            }
            self.paint_points(painter, theme, &next, &screen);
            return took || released;
        }
        self.paint_points(painter, theme, &contours, &screen);
        took
    }

    /// The contours being edited on the canvas: the path, every point, and
    /// the handles of the chosen points.
    fn paint_points(
        &self,
        painter: &egui::Painter,
        theme: &Theme,
        contours: &[Contour],
        screen: &dyn Fn(KPoint) -> Pos2,
    ) {
        let Some(edit) = self.points.as_ref() else {
            return;
        };
        let ink = theme.c("canvas.selection");
        let path = pen::path_of(contours);
        let mut on_screen = kurbo::BezPath::new();
        for el in path.elements() {
            let map = |p: KPoint| {
                let q = screen(p);
                KPoint::new(f64::from(q.x), f64::from(q.y))
            };
            on_screen.push(match *el {
                kurbo::PathEl::MoveTo(p) => kurbo::PathEl::MoveTo(map(p)),
                kurbo::PathEl::LineTo(p) => kurbo::PathEl::LineTo(map(p)),
                kurbo::PathEl::QuadTo(a, p) => kurbo::PathEl::QuadTo(map(a), map(p)),
                kurbo::PathEl::CurveTo(a, b, p) => kurbo::PathEl::CurveTo(map(a), map(b), map(p)),
                kurbo::PathEl::ClosePath => kurbo::PathEl::ClosePath,
            });
        }
        paint_path(painter, &on_screen, ink);
        for (c, contour) in contours.iter().enumerate() {
            for (k, knot) in contour.knots.iter().enumerate() {
                let at = screen(knot.at);
                let chosen = edit.chosen.contains(&(c, k));
                if chosen {
                    for handle in [knot.inn, knot.out] {
                        if handle.hypot() > 1e-6 {
                            paint_handle(painter, at, screen(knot.at + handle), ink);
                        }
                    }
                }
                let start = !contour.closed && k == 0;
                paint_knot(painter, at, ink, chosen, start);
            }
        }
    }

    /// Takes the chosen points away, keeping each contour drawable.
    pub(super) fn points_remove(&mut self, pages: &[Arc<Page>]) {
        self.points_change(pages, |contours, chosen| {
            let mut chosen = chosen.to_vec();
            // From the last, so the indexes of the others hold.
            chosen.sort_unstable_by(|a, b| b.cmp(a));
            let mut any = false;
            for (c, k) in chosen {
                if let Some(contour) = contours.get_mut(c) {
                    any |= pen::remove(contour, k);
                }
            }
            any
        });
        if let Some(edit) = self.points.as_mut() {
            edit.chosen.clear();
        }
    }

    /// Applies `change` to the contours of the shape being edited and asks
    /// for the result, when it changed something.
    fn points_change(
        &mut self,
        pages: &[Arc<Page>],
        change: impl FnOnce(&mut Vec<Contour>, &[(usize, usize)]) -> bool,
    ) {
        let Some(edit) = self.points.as_ref() else {
            return;
        };
        let Some((placement, mut contours)) = self.points_shape(pages) else {
            return;
        };
        let chosen = edit.chosen.clone();
        if change(&mut contours, &chosen)
            && let Some(edit) = self.points.as_ref()
        {
            self.pen_ask = reshape_ask(edit, &placement, &contours);
        }
    }

    /// Moves the chosen points by `d` page px, whatever the shape's turn.
    pub(super) fn points_move_page(&mut self, pages: &[Arc<Page>], d: kurbo::Vec2) {
        let Some((placement, _)) = self.points_shape(pages) else {
            return;
        };
        let to_local = placement.to_transform().inverse();
        let local = to_local * (KPoint::ORIGIN + d) - to_local * KPoint::ORIGIN;
        self.points_change(pages, |contours, chosen| {
            let mut any = false;
            for &(c, k) in chosen {
                if let Some(knot) = contours.get_mut(c).and_then(|c| c.knots.get_mut(k)) {
                    knot.at += local;
                    any = true;
                }
            }
            any
        });
    }

    /// The bar of point editing: add, remove and turn the chosen points;
    /// open a closed path at one, run the path the other way or continue it
    /// from an end; the chosen point's X and Y on the page; and leave.
    pub(super) fn points_bar(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        pages: &[Arc<Page>],
    ) {
        let Some(edit) = self.points.as_ref() else {
            return;
        };
        let Some((placement, contours)) = self.points_shape(pages) else {
            return;
        };
        let page = edit.page;
        let chosen = !edit.chosen.is_empty();
        let one = match edit.chosen.as_slice() {
            [only] => Some(*only),
            _ => None,
        };
        let knot_of =
            |(c, k): (usize, usize)| contours.get(c).and_then(|c| c.knots.get(k)).copied();
        let can_open = one.is_some_and(|(c, _)| contours.get(c).is_some_and(|c| c.closed));
        let can_continue =
            one.is_some_and(|(c, k)| contours.get(c).is_some_and(|c| pen::is_end(c, k)));
        ui.label(
            RichText::new(plain(texts, "points.edit"))
                .font(theme.font("ui-label"))
                .color(theme.c("text")),
        )
        .on_hover_text(plain(texts, "points.hint"));
        bar_gap(ui, theme);
        let need = plain(texts, "points.choose");
        let button = |ui: &mut egui::Ui, on: bool, key: &'static str, why: &str| {
            ui.add_enabled(on, egui::Button::new(plain(texts, key)))
                .on_disabled_hover_text(why)
        };
        let add = button(ui, chosen, "points.add", &need);
        let remove = button(ui, chosen, "points.remove", &need);
        let toggle = button(ui, chosen, "points.corner_smooth", &need);
        bar_gap(ui, theme);
        let open = button(
            ui,
            can_open,
            "points.open",
            &plain(texts, "points.open_why"),
        );
        let reverse = button(ui, true, "points.reverse", "");
        let go_on = button(
            ui,
            can_continue,
            "points.continue",
            &plain(texts, "points.continue_why"),
        );
        // X and Y of the one chosen point, in page px (spec 128 §2.2).
        let mut moved: Option<KPoint> = None;
        if let Some(at) = one.and_then(knot_of) {
            bar_gap(ui, theme);
            let on_page = placement.to_transform() * at.at;
            let (mut x, mut y) = (on_page.x, on_page.y);
            let far = 1.0e6;
            let a = bar_number(
                ui,
                theme,
                (BarName::Word("X".into()), Some(plain(texts, "points.x"))),
                &mut x,
                (-far..=far, " px"),
                (1.0, 1),
            );
            let b = bar_number(
                ui,
                theme,
                (BarName::Word("Y".into()), Some(plain(texts, "points.y"))),
                &mut y,
                (-far..=far, " px"),
                (1.0, 1),
            );
            if a || b {
                moved = Some(KPoint::new(x, y));
            }
        }
        bar_gap(ui, theme);
        let done = ui.button(plain(texts, "points.done"));
        if add.clicked() {
            self.points_change(pages, |contours, chosen| {
                let Some(&(c, k)) = chosen.first() else {
                    return false;
                };
                let Some(contour) = contours.get_mut(c) else {
                    return false;
                };
                // The middle of the segment after the point, or before it
                // at the end of an open path.
                let count = contour.segments().len();
                let s = if k < count { k } else { k.saturating_sub(1) };
                pen::insert(contour, s, 0.5).is_some()
            });
        } else if remove.clicked() {
            self.points_remove(pages);
        } else if toggle.clicked() {
            self.points_change(pages, |contours, chosen| {
                for &(c, k) in chosen {
                    if let Some(contour) = contours.get_mut(c) {
                        pen::toggle_smooth(contour, k);
                    }
                }
                !chosen.is_empty()
            });
        } else if open.clicked() {
            self.points_change(pages, |contours, chosen| {
                let Some(&(c, k)) = chosen.first() else {
                    return false;
                };
                match contours.get(c).and_then(|contour| pen::open_at(contour, k)) {
                    Some(opened) => {
                        contours[c] = opened;
                        true
                    }
                    None => false,
                }
            });
            if let Some(edit) = self.points.as_mut() {
                edit.chosen.clear();
            }
        } else if reverse.clicked() {
            // The contours of the chosen points, or every one.
            self.points_change(pages, |contours, chosen| {
                let mut which: Vec<usize> = chosen.iter().map(|(c, _)| *c).collect();
                if which.is_empty() {
                    which = (0..contours.len()).collect();
                }
                which.sort_unstable();
                which.dedup();
                for c in which {
                    if let Some(contour) = contours.get(c) {
                        contours[c] = pen::reverse(contour);
                    }
                }
                true
            });
            if let Some(edit) = self.points.as_mut() {
                edit.chosen.clear();
            }
        } else if go_on.clicked()
            && let Some((c, k)) = one
        {
            self.continue_line(page, (placement, contours), (c, k));
        } else if let (Some(to), Some((c, k))) = (moved, one) {
            let local = placement.to_transform().inverse() * to;
            self.points_change(pages, |contours, _| {
                match contours.get_mut(c).and_then(|c| c.knots.get_mut(k)) {
                    Some(knot) => {
                        knot.at = local;
                        true
                    }
                    None => false,
                }
            });
        } else if done.clicked() {
            self.points = None;
        }
    }

    /// «Continuar línea» from the end `(c, k)` of the shape being edited: the
    /// pen takes the contour as its draft, the chosen end last, and adds to
    /// it; finished, it replaces the contour in the same shape.
    fn continue_line(
        &mut self,
        page: PageId,
        (placement, contours): (Placement, Vec<Contour>),
        (c, k): (usize, usize),
    ) {
        let Some(node) = self.points.as_ref().map(|e| e.node) else {
            return;
        };
        let Some(contour) = contours.get(c) else {
            return;
        };
        let reversed = k == 0;
        let drawn = if reversed {
            pen::reverse(contour)
        } else {
            contour.clone()
        };
        let to_page = placement.to_transform();
        let knots = drawn
            .knots
            .iter()
            .map(|k| {
                let at = to_page * k.at;
                pen::Knot {
                    at,
                    inn: to_page * (k.at + k.inn) - at,
                    out: to_page * (k.at + k.out) - at,
                }
            })
            .collect();
        self.points = None;
        self.pen = Some(PenTool {
            kind: PathKind::Pen,
            page: Some(page),
            draft: Draft::of(knots),
            press: None,
            continuing: Some(Continue {
                node,
                placement,
                contours,
                index: c,
                reversed,
            }),
        });
    }
}

/// The change that keeps the edited `contours` in the shape of `edit`;
/// `None` for a path the document cannot hold, so the shape stays as it was.
fn reshape_ask(edit: &PointEdit, placement: &Placement, contours: &[Contour]) -> Option<PenAsk> {
    let (placement, path) = pen::reshape(placement, &pen::path_of(contours))?;
    Some(PenAsk::Reshape(
        edit.page,
        edit.node,
        placement,
        ShapeGeometry::Path(path),
    ))
}
