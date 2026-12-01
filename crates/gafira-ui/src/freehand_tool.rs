//! «Dibujo libre» (spec 128): hold the button and draw; let go, the stroke
//! becomes an editable path of few curves, fitted to the hand within the
//! chosen smoothing, open, or closed when it ends near its start and
//! «Cerrar cerca del inicio» is on.
//!
//! Unlike Dibujo (spec 079), whose brush strokes are filled outlines, this
//! one makes a path with an outline, whose points «Editar puntos» moves.

use super::*;
use kurbo::Point as KPoint;

/// How near its start a stroke that closes must end, in screen points.
const CLOSE_REACH: f32 = 14.0;

/// How much the stroke is smoothed: the most a fitted curve strays from the
/// hand, in screen points at the zoom it was drawn at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Smoothing {
    Low,
    #[default]
    Medium,
    High,
}

impl Smoothing {
    const ALL: [(Self, &'static str); 3] = [
        (Self::Low, "freehand.low"),
        (Self::Medium, "freehand.medium"),
        (Self::High, "freehand.high"),
    ];

    fn tolerance(self) -> f32 {
        match self {
            Self::Low => 1.0,
            Self::Medium => 2.5,
            Self::High => 6.0,
        }
    }
}

/// The settings of «Dibujo libre», kept while it is put down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FreehandPrefs {
    pub(super) smoothing: Smoothing,
    /// Close a stroke that ends near its start.
    pub(super) close_near: bool,
}

impl Default for FreehandPrefs {
    fn default() -> Self {
        Self {
            smoothing: Smoothing::Medium,
            close_near: true,
        }
    }
}

/// «Dibujo libre» in hand, with the stroke being drawn.
#[derive(Default)]
pub(super) struct Freehand {
    page: Option<PageId>,
    /// The samples, in page px.
    points: Vec<KPoint>,
}

impl Editor {
    /// Takes «Dibujo libre» in hand or puts it down; the pen, point editing
    /// and «Lupa» go down with it.
    pub(super) fn toggle_freehand(&mut self, texts: &Texts) {
        if self.freehand.is_some() {
            self.freehand = None;
        } else {
            if self.pen.is_some() {
                self.toggle_pen(texts);
            }
            self.pen = None;
            self.points = None;
            self.lupa = false;
            self.freehand = Some(Freehand::default());
        }
    }

    /// The pointer drawing on the canvas: a press starts the stroke on the
    /// page under it, the drag adds samples, painted as they come; the
    /// release fits and asks for the path.
    pub(super) fn freehand_input(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        response: &egui::Response,
        (page_rects, zoom): (&[(PageId, Rect)], f32),
        (theme, texts): (&Theme, &Texts),
    ) {
        let prefs = self.freehand_prefs;
        let Some(tool) = self.freehand.as_mut() else {
            return;
        };
        let (pointer, pressed, released, down) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_released(),
                i.pointer.primary_down(),
            )
        });
        let to_page = |rect: Rect, at: Pos2| {
            let p = (at - rect.min) / zoom;
            KPoint::new(f64::from(p.x), f64::from(p.y))
        };
        if pressed
            && response.hovered()
            && let Some(at) = pointer
            && let Some((page, rect)) = page_rects.iter().find(|(_, r)| r.contains(at))
        {
            tool.page = Some(*page);
            tool.points = vec![to_page(*rect, at)];
        }
        let rect = tool
            .page
            .and_then(|p| page_rects.iter().find(|(id, _)| *id == p).map(|(_, r)| *r));
        if down
            && let (Some(at), Some(rect)) = (pointer, rect)
            && !tool.points.is_empty()
        {
            let p = to_page(rect, at);
            let far = tool
                .points
                .last()
                .is_none_or(|q| (*q - p).hypot() * f64::from(zoom) > 0.75);
            if far {
                tool.points.push(p);
            }
        }
        let reach = f64::from(CLOSE_REACH / zoom);
        let closes = |points: &[KPoint]| {
            prefs.close_near
                && points.len() > 8
                && points
                    .first()
                    .zip(points.last())
                    .is_some_and(|(a, b)| (*a - *b).hypot() <= reach)
        };
        // The stroke so far, and a ring on its start when letting go there
        // closes it.
        if let Some(rect) = rect
            && tool.points.len() > 1
        {
            let screen = |p: &KPoint| rect.min + Vec2::new(p.x as f32, p.y as f32) * zoom;
            let ink = theme.c("canvas.selection");
            let line: Vec<Pos2> = tool.points.iter().map(screen).collect();
            painter.add(egui::Shape::line(line, Stroke::new(2.0, ink)));
            if closes(&tool.points)
                && let Some(first) = tool.points.first()
            {
                painter.circle_stroke(screen(first), 7.0, Stroke::new(1.5, ink));
            }
            ui.ctx().request_repaint();
        }
        if released && tool.points.len() > 1 {
            let points = std::mem::take(&mut tool.points);
            let page = tool.page.take();
            let closed = closes(&points);
            let tolerance = f64::from(prefs.smoothing.tolerance() / zoom);
            if let Some(page) = page
                && let Some(mut path) = crate::pen_fit::fit_freehand(&points, tolerance)
            {
                if closed {
                    path.close_path();
                }
                if let Some(((x, y, w, h), shape_path)) = crate::pen::to_shape(&path) {
                    let mut shape = gafira_doc::ShapeNode::new(ShapeGeometry::Path(shape_path));
                    shape.stroke = Some(pen_tool::new_outline());
                    if closed {
                        shape.fill = Some(canvas::default_fill());
                    }
                    let spec = gafira_edit::NodeSpec {
                        name: Some(plain(texts, "freehand.name")),
                        ..gafira_edit::NodeSpec::new(
                            gafira_doc::NodeKind::Shape(shape),
                            Placement::new(x, y, w, h),
                        )
                    };
                    self.pen_ask = Some(PenAsk::Insert(page, Box::new(spec)));
                }
            }
        } else if released {
            tool.points.clear();
            tool.page = None;
        }
        // The pencil as the pointer, its tip on the pointer.
        if (response.hovered() || down)
            && let Some(at) = pointer
        {
            ui.ctx().set_cursor_icon(egui::CursorIcon::None);
            ui.ctx().data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(crate::slider::CURSOR_OVERRIDE),
                    egui::CursorIcon::None,
                );
            });
            pen_tool::paint_pointer(ui.ctx(), at, Icon::PencilLine, false);
        }
    }

    /// The bar of «Dibujo libre»: back to selecting, what to do, how smooth
    /// and whether a stroke ending at its start closes.
    pub(super) fn freehand_bar(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        let select = IconButton::new(Icon::Cursor, plain(texts, "pen.select_tool_hint"))
            .small()
            .show(ui, theme);
        let icon = IconButton::new(Icon::PencilLine, plain(texts, "freehand.tool"))
            .small()
            .active(true)
            .show(ui, theme);
        if select.clicked() || icon.clicked() {
            self.freehand = None;
            return;
        }
        bar_gap(ui, theme);
        ui.label(
            RichText::new(plain(texts, "freehand.smoothing"))
                .font(theme.font("caption"))
                .color(theme.c("text.secondary")),
        );
        for (value, key) in Smoothing::ALL {
            if ui
                .selectable_label(self.freehand_prefs.smoothing == value, plain(texts, key))
                .clicked()
            {
                self.freehand_prefs.smoothing = value;
            }
        }
        bar_gap(ui, theme);
        ui.checkbox(
            &mut self.freehand_prefs.close_near,
            plain(texts, "freehand.close_near"),
        );
        bar_gap(ui, theme);
        ui.label(
            RichText::new(plain(texts, "freehand.hint"))
                .font(theme.font("ui-label"))
                .color(theme.c("text.secondary")),
        );
    }
}
