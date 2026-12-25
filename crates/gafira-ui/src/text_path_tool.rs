//! «Añadir texto al trazo» in the editor (spec 171): the ways in, the
//! controls of a text on a path and keeping its box round it.
//!
//! A child module of the editor, so it reaches the editor's own state.

use super::*;
use crate::vector_ops::on_path;
use gafira_doc::TextPath;

/// The size of the words in the field under the element, in points.
pub(super) const FIELD_SIZE: f32 = 16.0;
/// Between the element and that field, in points.
const FIELD_GAP: f32 = 14.0;

/// What the controls of a text on a path ask for.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum PathAsk {
    Set(Box<TextPath>),
    Detach,
}

/// The path of the text `node`, if it follows one.
fn followed(node: &gafira_doc::Node) -> Option<(&gafira_doc::TextNode, &TextPath)> {
    match &node.kind {
        gafira_doc::NodeKind::Text(text) => Some((text, text.path.as_deref()?)),
        _ => None,
    }
}

/// The outline whose points are edited: that of a path shape, or the one a
/// text follows.
pub(super) fn outline_of(node: &gafira_doc::Node) -> Option<&gafira_doc::ShapePath> {
    match &node.kind {
        gafira_doc::NodeKind::Shape(shape) => match &shape.geometry {
            ShapeGeometry::Path(path) => Some(path),
            _ => None,
        },
        _ => followed(node).map(|(_, follows)| &follows.path),
    }
}

/// The text on a path `node` with `follows` in the box `placement`, its box
/// then made to hold both.
pub(super) fn refitted(
    node: &gafira_doc::Node,
    placement: Placement,
    follows: TextPath,
) -> Option<Property> {
    let (text, _) = followed(node)?;
    let mut text = text.clone();
    text.path = Some(Box::new(follows));
    let (placement, follows) = match on_path::fitted(&text, &placement) {
        Some((placement, follows)) => (placement, Some(Box::new(follows))),
        None => (placement, text.path),
    };
    Some(Property::TextPath(placement, follows))
}

impl Editor {
    /// Puts a text on the selected line or shape and leaves it being
    /// written, or takes it off; and changes how it sits.
    pub(super) fn do_text_path(&mut self, engine: &mut Gafira, asked: &Asked, theme: &Theme) {
        if let Some(words) = &asked.text_on_path {
            self.attach_text(engine, words, theme);
        }
        let Some(ask) = &asked.text_path else {
            return;
        };
        let Some((page, id)) = self.selected.single() else {
            return;
        };
        let Some(document) = engine.edit().document() else {
            return;
        };
        let Some((on, node)) = document.page(page).and_then(|p| Some((p, p.node(id)?))) else {
            return;
        };
        let command: Box<dyn Command> = match ask {
            PathAsk::Detach => {
                let Some(command) = on_path::detach(on, node) else {
                    return;
                };
                self.points = None;
                command
            }
            PathAsk::Set(follows) => {
                let at = node.base.placement;
                let Some(property) = refitted(node, at, follows.as_ref().clone()) else {
                    return;
                };
                if self.text_gesture.is_none() {
                    let gesture = engine.edit().begin_gesture().ok();
                    self.text_gesture = gesture.map(|g| (id, asked.chart_field, g));
                }
                let gesture = self.text_gesture.map(|(_, _, gesture)| gesture);
                Box::new(SetProperty::new(page, vec![id], property, gesture))
            }
        };
        if let Err(error) = engine.edit().execute(command) {
            eprintln!("text path: {error}");
        }
    }

    fn attach_text(&mut self, engine: &mut Gafira, words: &str, theme: &Theme) {
        let Some(document) = engine.edit().document() else {
            return;
        };
        let Some(page) = self.selected.page().and_then(|page| document.page(page)) else {
            return;
        };
        let style = text_style(theme, canvas::TextPreset::Body);
        let made = on_path::attach(
            page,
            self.selected.nodes(),
            document.next_id(),
            (words, &style),
        );
        let Some((command, id, new)) = made else {
            return;
        };
        if let Err(error) = engine.edit().execute(command) {
            eprintln!("text path: {error}");
            return;
        }
        self.points = None;
        self.selected = Selection::one(page.id, id);
        if new {
            let begin = Asked {
                begin_edit: Some((page.id, id)),
                edit_all: true,
                ..Asked::default()
            };
            self.text_editing(engine, &begin, theme);
        }
    }

    /// The line the selected text follows, faint, when it is not shown.
    pub(super) fn paint_text_path(
        &self,
        painter: &egui::Painter,
        theme: &Theme,
        pages: &[impl std::ops::Deref<Target = Page>],
        page_rects: &[(PageId, Rect)],
        zoom: f32,
    ) {
        if self.points.is_some() || self.drag.is_some() {
            return;
        }
        let Some((page, id)) = self.selected.single() else {
            return;
        };
        let Some((_, rect)) = page_rects.iter().find(|(on, _)| *on == page) else {
            return;
        };
        let Some(node) = pages.iter().find(|p| p.id == page).and_then(|p| p.node(id)) else {
            return;
        };
        let Some((_, follows)) = followed(node).filter(|(_, f)| f.shown().is_none()) else {
            return;
        };
        let at = &node.base.placement;
        let path = at.to_transform() * crate::pen::local_path(&follows.path, at);
        let stroke = Stroke::new(1.0, theme.c("accent"));
        let tolerance = 0.25 / f64::from(zoom.max(1e-3));
        let mut from = (Pos2::ZERO, Pos2::ZERO);
        kurbo::flatten(path.elements().iter().copied(), tolerance, |el| match el {
            kurbo::PathEl::MoveTo(p) => {
                let p = canvas::point_on_screen(*rect, zoom, p);
                from = (p, p);
            }
            kurbo::PathEl::LineTo(p) => {
                let p = canvas::point_on_screen(*rect, zoom, p);
                painter.line_segment([from.1, p], stroke);
                from.1 = p;
            }
            kurbo::PathEl::ClosePath => {
                painter.line_segment([from.1, from.0], stroke);
            }
            _ => {}
        });
    }

    /// Makes the box of `node` hold its path and its letters, in `gesture`
    /// or alone. Whether it is a text on a path.
    pub(super) fn fit_text_path(
        engine: &mut Gafira,
        (page, id): (PageId, NodeId),
        gesture: Option<GestureId>,
    ) -> bool {
        let Some(document) = engine.edit().document() else {
            return false;
        };
        let Some(node) = document.page(page).and_then(|p| p.node(id)) else {
            return false;
        };
        let Some((text, _)) = followed(node) else {
            return false;
        };
        if let Some((placement, follows)) = on_path::fitted(text, &node.base.placement) {
            let property = Property::TextPath(placement, Some(Box::new(follows)));
            let command = SetProperty::new(page, vec![id], property, gesture);
            if let Err(error) = engine.edit().execute(Box::new(command)) {
                eprintln!("fit text path: {error}");
            }
        }
        true
    }
}

/// Where the words of a text on a path are written: a field of its own under
/// the element at `at`, inside `view`, while the letters show on the path.
pub(super) fn field_rect(at: Rect, view: Rect, lines: usize) -> Rect {
    let view = view.shrink(FIELD_GAP);
    let size = Vec2::new(
        at.width().clamp(260.0, 420.0).min(view.width()),
        lines.max(1) as f32 * FIELD_SIZE * 1.4,
    );
    let room = FIELD_GAP + 10.0;
    let x = (at.center().x - size.x / 2.0).clamp(view.left(), view.right() - size.x);
    let below = at.bottom() + room;
    let y = if below + size.y <= view.bottom() {
        below
    } else {
        (at.top() - room - size.y).max(view.top())
    };
    Rect::from_min_size(Pos2::new(x, y), size)
}

/// The plate behind that field.
pub(super) fn paint_field(ui: &egui::Ui, theme: &Theme, rect: Rect) {
    ui.painter().rect(
        rect.expand2(Vec2::new(12.0, 8.0)),
        8.0,
        theme.c("bg"),
        Stroke::new(1.5, theme.c("accent")),
        egui::StrokeKind::Outside,
    );
}

/// «Añadir texto al trazo» in the right click.
pub(super) fn path_item(ui: &mut egui::Ui, theme: &Theme, texts: &Texts, asked: &mut Asked) {
    let keys = Some(keys_text(ui.ctx(), &keys_of::TEXT_ON_PATH)).filter(|k| !k.is_empty());
    let what = (Icon::TextPath, plain(texts, "textpath.add"));
    let item =
        menu_response(ui, theme, what, keys, true).on_hover_text(plain(texts, "textpath.add_hint"));
    if item.clicked() {
        asked.text_on_path = Some(plain(texts, "textpath.words"));
    }
}

/// Its button in the bar.
pub(super) fn path_button(ui: &mut egui::Ui, theme: &Theme, texts: &Texts, asked: &mut Asked) {
    let name = plain(texts, "textpath.add");
    let tip = with_keys(ui.ctx(), texts, name.clone(), keys_of::TEXT_ON_PATH);
    let button = IconButton::new(Icon::TextPath, name)
        .small()
        .tooltip(tip)
        .show(ui, theme);
    if button.clicked() {
        asked.text_on_path = Some(plain(texts, "textpath.words"));
    }
}

/// How the text sits on its path: along it, away from it, on which side and
/// with its line or not; its points and taking it off.
pub(super) fn path_controls(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    follows: &TextPath,
    asked: &mut Asked,
) {
    use crate::slider::Slider;
    let mut next = follows.clone();
    let mut changed = false;
    let mut shift = next.shift * 100.0;
    let slid = Slider::new(plain(texts, "textpath.shift"), &mut shift, (-100.0, 100.0))
        .rest(0.0)
        .suffix(" %")
        .show(ui, theme);
    if slid {
        next.shift = (shift / 100.0).clamp(-1.0, 1.0);
        changed = true;
    }
    let lift = (*TextPath::LIFT.start(), *TextPath::LIFT.end());
    changed |= Slider::new(plain(texts, "textpath.lift"), &mut next.lift, lift)
        .rest(0.0)
        .suffix(" %")
        .show(ui, theme);
    ui.add_space(4.0);
    let switch = |ui: &mut egui::Ui, key: &'static str, on: &mut bool| {
        ui.horizontal(|ui| {
            let label = plain(texts, key);
            let response = crate::widgets::toggle(ui, theme, on);
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, label.clone())
            });
            ui.label(
                RichText::new(&label)
                    .font(theme.font("ui-label"))
                    .color(theme.c("text")),
            );
            response.changed()
        })
        .inner
    };
    if switch(ui, "textpath.flip", &mut next.flip) {
        // Round a closed path it goes to where it reads: on top outside, at
        // the bottom inside.
        let path = crate::shapes::bez(&next.path, 1000.0, 1000.0);
        next.shift = if on_path::closed(&path) {
            on_path::resting(&path, next.flip)
        } else {
            -next.shift
        };
        changed = true;
    }
    if switch(ui, "textpath.line", &mut next.line_shown) {
        next.line.get_or_insert_with(new_outline);
        changed = true;
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button(plain(texts, "points.edit")).clicked() {
            asked.points_edit = true;
        }
        let detach = ui
            .button(plain(texts, "textpath.detach"))
            .on_hover_text(plain(texts, "textpath.detach_hint"));
        if detach.clicked() {
            asked.text_path = Some(PathAsk::Detach);
        }
    });
    if changed {
        asked.text_path = Some(PathAsk::Set(Box::new(next)));
    }
}
