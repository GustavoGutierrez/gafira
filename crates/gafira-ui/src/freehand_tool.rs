//! «Dibujo libre» (spec 128): hold the button and draw; let go, the stroke
//! becomes an editable path of few curves, fitted to the hand within the
//! chosen smoothing, open, or closed when it ends near its start and
//! «Cerrar cerca del inicio» is on. Shift held draws a horizontal or
//! vertical line from where it was pressed (S128-15).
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

/// The settings of «Dibujo libre» and «Espiral», kept while they are put
/// down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FreehandPrefs {
    pub(super) smoothing: Smoothing,
    /// Close a stroke that ends near its start.
    pub(super) close_near: bool,
    /// The turns of «Espiral» (S142-05).
    pub(super) turns: u32,
    /// The width of «Pincel vectorial», page px (S142-09).
    pub(super) brush_width: u32,
}

impl Default for FreehandPrefs {
    fn default() -> Self {
        Self {
            smoothing: Smoothing::Medium,
            close_near: true,
            turns: 3,
            brush_width: 12,
        }
    }
}

/// Which tool of Formas draws with a press and a drag: «Dibujo libre»,
/// «Espiral», «Dibujo inteligente» or «Pincel vectorial» (spec 142).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum FreeKind {
    #[default]
    Hand,
    Spiral,
    Smart,
    Brush,
}

impl FreeKind {
    /// Its icon and name.
    pub(super) fn icon(self) -> Icon {
        match self {
            Self::Hand => Icon::PencilLine,
            Self::Spiral => Icon::PathSpiral,
            Self::Smart => Icon::PathSmart,
            Self::Brush => Icon::PathBrush,
        }
    }

    pub(super) fn tool_key(self) -> &'static str {
        match self {
            Self::Hand => "freehand.tool",
            Self::Spiral => "spiral.tool",
            Self::Smart => "smart.tool",
            Self::Brush => "brush_tool.tool",
        }
    }
}

/// The shape of a figure «Dibujo inteligente» saw (S142-08), with its box
/// and the key of its name: a line has the outline of the Pen and no fill;
/// a closed figure, the outline and the fill of Formas. Ellipses and
/// rectangles are the plain shapes of Formas, the rest paths.
fn figure_shape(
    figure: &crate::path_tools::Recognized,
) -> Option<(gafira_doc::ShapeNode, Placement, &'static str)> {
    use crate::path_tools::Recognized;
    let (geometry, (x, y, w, h), key, closed) = match figure {
        Recognized::Line(a, b) => {
            let mut path = kurbo::BezPath::new();
            path.move_to(*a);
            path.line_to(*b);
            let (frame, shape_path) = crate::pen::to_shape(&path)?;
            (ShapeGeometry::Path(shape_path), frame, "smart.line", false)
        }
        Recognized::Ellipse { centre, rx, ry } => (
            ShapeGeometry::Ellipse,
            (centre.x - rx, centre.y - ry, 2.0 * rx, 2.0 * ry),
            if (rx - ry).abs() < 1e-9 {
                "smart.circle"
            } else {
                "smart.ellipse"
            },
            true,
        ),
        Recognized::Rect(r) => (
            ShapeGeometry::Rect,
            (r.x0, r.y0, r.width(), r.height()),
            "smart.rect",
            true,
        ),
        Recognized::Polygon(corners) => {
            let mut path = kurbo::BezPath::new();
            path.move_to(*corners.first()?);
            for p in &corners[1..] {
                path.line_to(*p);
            }
            path.close_path();
            let (frame, shape_path) = crate::pen::to_shape(&path)?;
            let key = if corners.len() == 3 {
                "smart.triangle"
            } else {
                "smart.polygon"
            };
            (ShapeGeometry::Path(shape_path), frame, key, true)
        }
    };
    let mut shape = gafira_doc::ShapeNode::new(geometry);
    shape.stroke = Some(pen_tool::new_outline());
    if closed {
        shape.fill = Some(canvas::default_fill());
    }
    Some((shape, Placement::new(x, y, w, h), key))
}

/// The filled shape of a stroke of «Pincel vectorial» (S142-09), in the
/// ink of the Pen's outline and without an outline of its own.
fn brush_shape(points: &[KPoint], width: f64) -> Option<(gafira_doc::ShapeNode, Placement)> {
    let outline = crate::path_tools::brush_outline(points, width)?;
    let ((x, y, w, h), shape_path) = crate::pen::to_shape(&outline)?;
    let mut shape = gafira_doc::ShapeNode::new(ShapeGeometry::Path(shape_path));
    shape.fill = Some(pen_tool::new_outline().color);
    Some((shape, Placement::new(x, y, w, h)))
}

/// The least drag that makes a spiral, in screen points (S142-05).
const SPIRAL_LEAST: f64 = 4.0;

/// «Dibujo libre» or «Espiral» in hand, with the stroke being drawn; a
/// spiral keeps its centre and the pointer as its two samples.
#[derive(Default)]
pub(super) struct Freehand {
    /// Which tool it is.
    pub(super) kind: FreeKind,
    page: Option<PageId>,
    /// The samples, in page px.
    points: Vec<KPoint>,
    /// While Shift is held (S128-15): how many samples were drawn when it
    /// was pressed; the stroke runs straight from the last of them.
    straight_from: Option<usize>,
}

/// `p` held to the horizontal or the vertical through `anchor`, whichever
/// it is furthest along (S128-15).
fn straightened(anchor: KPoint, p: KPoint) -> KPoint {
    if (p.x - anchor.x).abs() >= (p.y - anchor.y).abs() {
        KPoint::new(p.x, anchor.y)
    } else {
        KPoint::new(anchor.x, p.y)
    }
}

impl Freehand {
    /// Adds the sample `p` (page px) at `zoom`. With `straight` (Shift
    /// held) the stroke after the point where Shift was pressed is a
    /// horizontal or vertical line to `p`, sampled every few screen points
    /// so the fit keeps it straight; without it, `p` joins the stroke when
    /// it is far enough from the last sample.
    fn sample(&mut self, p: KPoint, straight: bool, zoom: f64) {
        if !straight {
            self.straight_from = None;
            let far = self
                .points
                .last()
                .is_none_or(|q| (*q - p).hypot() * zoom > 0.75);
            if far {
                self.points.push(p);
            }
            return;
        }
        let kept = *self.straight_from.get_or_insert(self.points.len());
        self.points.truncate(kept);
        let Some(&anchor) = self.points.last() else {
            return;
        };
        let end = straightened(anchor, p);
        let length = (end - anchor).hypot();
        let steps = (length * zoom / 4.0).ceil().max(1.0) as usize;
        for k in 1..=steps {
            self.points.push(anchor.lerp(end, k as f64 / steps as f64));
        }
    }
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
            // Taken while Dibujo is open with a brush in hand (by its
            // key), Dibujo goes back to selecting, or it would put this one
            // down again. Otherwise the brush chosen in Dibujo stays.
            if self.drawing_tool().is_some() {
                self.draw.borrow_mut().tool = crate::draw::Tool::Select;
            }
        }
    }

    /// Takes the tool `kind` of Formas in hand (spec 142), or puts it down
    /// when it is the one in hand.
    pub(super) fn take_free_tool(&mut self, kind: FreeKind, texts: &Texts) {
        if self.freehand.as_ref().is_some_and(|t| t.kind == kind) {
            self.freehand = None;
            return;
        }
        if self.freehand.is_none() {
            self.toggle_freehand(texts);
        }
        if let Some(tool) = self.freehand.as_mut() {
            *tool = Freehand {
                kind,
                ..Freehand::default()
            };
        }
    }

    /// «Espiral» on the canvas (S142-05): a press puts the centre, the drag
    /// the end, painted as it goes; the release asks for the spiral.
    fn spiral_input(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        response: &egui::Response,
        (page_rects, zoom): (&[(PageId, Rect)], f32),
        (theme, texts): (&Theme, &Texts),
    ) {
        let turns = self.freehand_prefs.turns;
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
            tool.points.truncate(1);
            tool.points.push(to_page(rect, at));
        }
        let big = |points: &[KPoint]| match points {
            [c, e] => (*e - *c).hypot() * f64::from(zoom) >= SPIRAL_LEAST,
            _ => false,
        };
        if let (Some(rect), [centre, end]) = (rect, tool.points.as_slice())
            && big(&tool.points)
        {
            let to_screen =
                kurbo::Affine::translate((f64::from(rect.min.x), f64::from(rect.min.y)))
                    * kurbo::Affine::scale(f64::from(zoom));
            let path = to_screen * crate::path_tools::spiral(*centre, *end, turns);
            let mut line = Vec::new();
            kurbo::flatten(&path, 0.25, |el| match el {
                kurbo::PathEl::MoveTo(p) | kurbo::PathEl::LineTo(p) => {
                    line.push(Pos2::new(p.x as f32, p.y as f32));
                }
                _ => {}
            });
            painter.add(egui::Shape::line(
                line,
                Stroke::new(2.0, theme.c("canvas.selection")),
            ));
            ui.ctx().request_repaint();
        }
        if released {
            let points = std::mem::take(&mut tool.points);
            let page = tool.page.take();
            if let (Some(page), [centre, end]) = (page, points.as_slice())
                && big(&points)
                && let Some(((x, y, w, h), shape_path)) =
                    crate::pen::to_shape(&crate::path_tools::spiral(*centre, *end, turns))
            {
                let mut shape = gafira_doc::ShapeNode::new(ShapeGeometry::Path(shape_path));
                shape.stroke = Some(pen_tool::new_outline());
                let spec = gafira_edit::NodeSpec {
                    name: Some(plain(texts, "spiral.name")),
                    ..gafira_edit::NodeSpec::new(
                        gafira_doc::NodeKind::Shape(shape),
                        Placement::new(x, y, w, h),
                    )
                };
                self.pen_ask = Some(PenAsk::Insert(page, Box::new(spec)));
            }
        }
        if (response.hovered() || down) && pointer.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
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
        if self
            .freehand
            .as_ref()
            .is_some_and(|t| t.kind == FreeKind::Spiral)
        {
            self.spiral_input(ui, painter, response, (page_rects, zoom), (theme, texts));
            return;
        }
        let prefs = self.freehand_prefs;
        let Some(tool) = self.freehand.as_mut() else {
            return;
        };
        let (pointer, pressed, released, down, shift) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_released(),
                i.pointer.primary_down(),
                i.modifiers.shift,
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
            tool.straight_from = None;
        }
        let rect = tool
            .page
            .and_then(|p| page_rects.iter().find(|(id, _)| *id == p).map(|(_, r)| *r));
        if down
            && let (Some(at), Some(rect)) = (pointer, rect)
            && !tool.points.is_empty()
        {
            tool.sample(to_page(rect, at), shift, f64::from(zoom));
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
            tool.straight_from = None;
            let kind = tool.kind;
            let insert = |shape: gafira_doc::ShapeNode, placement: Placement, key: &'static str| {
                let spec = gafira_edit::NodeSpec {
                    name: Some(plain(texts, key)),
                    ..gafira_edit::NodeSpec::new(gafira_doc::NodeKind::Shape(shape), placement)
                };
                page.map(|page| PenAsk::Insert(page, Box::new(spec)))
            };
            // «Pincel vectorial» fills its stroke; «Dibujo inteligente» makes
            // the figure it sees, or else the stroke as «Dibujo libre» does.
            if kind == FreeKind::Brush {
                if let Some((shape, placement)) = brush_shape(&points, f64::from(prefs.brush_width))
                {
                    self.pen_ask = insert(shape, placement, "brush_tool.name");
                }
                return;
            }
            if kind == FreeKind::Smart
                && let Some(figure) = crate::path_tools::recognize(&points)
                && let Some((shape, placement, key)) = figure_shape(&figure)
            {
                self.pen_ask = insert(shape, placement, key);
                return;
            }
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
            tool.straight_from = None;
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
        let spiral = self
            .freehand
            .as_ref()
            .is_some_and(|t| t.kind == FreeKind::Spiral);
        let select = IconButton::new(Icon::Cursor, plain(texts, "pen.select_tool_hint"))
            .small()
            .show(ui, theme);
        let kind = self.freehand.as_ref().map_or(FreeKind::Hand, |t| t.kind);
        let icon = IconButton::new(kind.icon(), plain(texts, kind.tool_key()))
            .small()
            .active(true)
            .show(ui, theme);
        if select.clicked() || icon.clicked() {
            self.freehand = None;
            return;
        }
        bar_gap(ui, theme);
        if spiral {
            // The turns of «Espiral» (S142-05), and what to do.
            ui.label(
                RichText::new(plain(texts, "spiral.turns"))
                    .font(theme.font("caption"))
                    .color(theme.c("text.secondary")),
            );
            ui.add(
                egui::DragValue::new(&mut self.freehand_prefs.turns)
                    .range(crate::path_tools::TURNS)
                    .speed(0.05),
            );
            bar_gap(ui, theme);
            ui.label(
                RichText::new(plain(texts, "spiral.hint"))
                    .font(theme.font("ui-label"))
                    .color(theme.c("text.secondary")),
            );
            return;
        }
        if kind == FreeKind::Brush {
            // The width of «Pincel vectorial» (S142-09), and what to do.
            ui.label(
                RichText::new(plain(texts, "brush_tool.width"))
                    .font(theme.font("caption"))
                    .color(theme.c("text.secondary")),
            );
            ui.add(
                egui::DragValue::new(&mut self.freehand_prefs.brush_width)
                    .range(2..=80)
                    .suffix(" px")
                    .speed(0.2),
            );
            bar_gap(ui, theme);
            ui.label(
                RichText::new(plain(texts, "brush_tool.hint"))
                    .font(theme.font("ui-label"))
                    .color(theme.c("text.secondary")),
            );
            return;
        }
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
            RichText::new(plain(
                texts,
                if kind == FreeKind::Smart {
                    "smart.hint"
                } else {
                    "freehand.hint"
                },
            ))
            .font(theme.font("ui-label"))
            .color(theme.c("text.secondary")),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(points: &[(f64, f64)]) -> Freehand {
        Freehand {
            page: None,
            points: points.iter().map(|(x, y)| KPoint::new(*x, *y)).collect(),
            straight_from: None,
            ..Freehand::default()
        }
    }

    // S142-08: the figures of «Dibujo inteligente» are shapes of Formas:
    // a line open with the Pen's outline, an ellipse, circle or rectangle
    // the plain shape in its box with the fill of Formas, a triangle a
    // closed path.
    #[test]
    fn s142_08_figures_become_shapes() {
        use crate::path_tools::Recognized;
        let (line, _, key) = figure_shape(&Recognized::Line(
            KPoint::new(0.0, 0.0),
            KPoint::new(100.0, 0.0),
        ))
        .expect("a line");
        assert_eq!(key, "smart.line");
        assert!(line.fill.is_none() && line.stroke.is_some());
        let (round, placement, key) = figure_shape(&Recognized::Ellipse {
            centre: KPoint::new(100.0, 100.0),
            rx: 50.0,
            ry: 50.0,
        })
        .expect("a circle");
        assert_eq!(key, "smart.circle");
        assert_eq!(round.geometry, ShapeGeometry::Ellipse);
        assert!(round.fill.is_some());
        assert_eq!(
            (placement.x, placement.y, placement.w, placement.h),
            (50.0, 50.0, 100.0, 100.0)
        );
        let (rect, _, key) =
            figure_shape(&Recognized::Rect(kurbo::Rect::new(0.0, 0.0, 40.0, 20.0))).expect("rect");
        assert_eq!((rect.geometry, key), (ShapeGeometry::Rect, "smart.rect"));
        let (tri, _, key) = figure_shape(&Recognized::Polygon(vec![
            KPoint::new(0.0, 0.0),
            KPoint::new(50.0, 80.0),
            KPoint::new(-50.0, 80.0),
        ]))
        .expect("a triangle");
        assert_eq!(key, "smart.triangle");
        assert!(matches!(tri.geometry, ShapeGeometry::Path(_)));
        // S142-09: a brush stroke is filled in the Pen's ink, no outline.
        let stroke: Vec<KPoint> = (0..50)
            .map(|k| KPoint::new(f64::from(k) * 4.0, 10.0))
            .collect();
        let (brush, _) = brush_shape(&stroke, 12.0).expect("a stroke");
        assert_eq!(brush.fill, Some(pen_tool::new_outline().color));
        assert!(brush.stroke.is_none());
    }

    // S128-15: with Shift held the stroke runs straight from where Shift
    // was pressed, along the axis the pointer has gone furthest:
    // horizontal or vertical.
    #[test]
    fn s128_15_shift_draws_a_horizontal_or_vertical_line() {
        let mut flat = tool(&[(10.0, 10.0)]);
        flat.sample(KPoint::new(60.0, 14.0), true, 1.0);
        flat.sample(KPoint::new(110.0, 18.0), true, 1.0);
        assert!(flat.points.iter().all(|p| (p.y - 10.0).abs() < 1e-9));
        assert_eq!(flat.points.last(), Some(&KPoint::new(110.0, 10.0)));
        let mut tall = tool(&[(10.0, 10.0)]);
        tall.sample(KPoint::new(13.0, 90.0), true, 1.0);
        assert!(tall.points.iter().all(|p| (p.x - 10.0).abs() < 1e-9));
        assert_eq!(tall.points.last(), Some(&KPoint::new(10.0, 90.0)));
        // Back the other way, the line follows: it is not left behind.
        tall.sample(KPoint::new(12.0, 40.0), true, 1.0);
        assert_eq!(tall.points.last(), Some(&KPoint::new(10.0, 40.0)));
        assert!(tall.points.iter().all(|p| p.y <= 40.0 + 1e-9));
    }

    // S128-15: Shift pressed in the middle of a stroke keeps what was drawn
    // and goes straight from its end; let go, the hand draws on from the
    // end of the line. The fitted path keeps the line straight.
    #[test]
    fn s128_15_shift_mid_stroke_keeps_the_hand_and_goes_straight() {
        let mut t = tool(&[(0.0, 0.0), (5.0, 3.0), (10.0, 0.0)]);
        t.sample(KPoint::new(60.0, 2.0), true, 1.0);
        assert_eq!(
            &t.points[..3],
            &tool(&[(0.0, 0.0), (5.0, 3.0), (10.0, 0.0)]).points[..]
        );
        assert_eq!(t.points.last(), Some(&KPoint::new(60.0, 0.0)));
        t.sample(KPoint::new(64.0, 6.0), false, 1.0);
        assert_eq!(t.points.last(), Some(&KPoint::new(64.0, 6.0)));
        assert!(t.points.iter().any(|p| *p == KPoint::new(60.0, 0.0)));
        // A whole straight stroke fits to one line.
        let mut line = tool(&[(0.0, 0.0)]);
        line.sample(KPoint::new(200.0, 30.0), true, 1.0);
        let path = crate::pen_fit::fit_freehand(&line.points, 2.5).expect("a path");
        let segs: Vec<_> = path.segments().collect();
        assert_eq!(segs.len(), 1);
        assert!(matches!(segs[0], kurbo::PathSeg::Line(_)));
    }
}
