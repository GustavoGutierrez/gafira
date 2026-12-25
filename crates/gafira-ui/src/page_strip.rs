//! The strip of pages under the canvas (spec 172): every page in small, in a
//! row. A click goes to one, dragging moves it, and between two of them there
//! is a page to add and the transition from one to the other.

use std::collections::BTreeMap;
use std::sync::Arc;

use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2};
use gafira_doc::{Document, Page, PageId, TransitionKind};
use gafira_engine::ExportDesk;

use crate::charts::plain;
use crate::icons::{self, Icon, Weight};
use crate::page_grid::{Grid, GridAsk, GridPage};
use crate::page_shots::Shot;
use crate::style::Theme;
use crate::text::Texts;
use crate::transitions::{self, WHOLE};

/// How tall a page is, and how wide at most, in points.
const TALL: f32 = 62.0;
const WIDE: (f32, f32) = (34.0, 132.0);
/// Between two pages: alone, with a transition, and with its buttons.
const GAP: f32 = 14.0;
const GAP_MARK: f32 = 32.0;
const GAP_OPEN: f32 = 44.0;
const MARGIN: f32 = 16.0;
/// The whole strip, with the room of its scroll bar.
pub(crate) const HEIGHT: f32 = TALL + 32.0;
/// How long a page rests after a change before its picture is drawn again.
const REST: f64 = 0.4;

/// What the strip asks of the editor.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum StripAsk {
    Go(PageId),
    Page(GridAsk),
    /// The transition with which this page comes in.
    Transition(PageId),
}

#[derive(Default)]
pub(crate) struct Strip {
    /// The picture of each page and the page it is of.
    pictures: BTreeMap<PageId, (Arc<Page>, Option<egui::TextureHandle>)>,
    shot: Option<Shot<Arc<Page>>>,
    /// The page as last seen and since when, to wait for it to rest.
    seen: BTreeMap<PageId, (Arc<Page>, f64)>,
    /// The gap before this page has its buttons out.
    open: Option<usize>,
    drag: Option<(PageId, f32)>,
    shown: Option<PageId>,
    /// The pointer is on the button of a transition.
    pub(crate) over_change: bool,
    /// The transition of each page, if any.
    kinds: BTreeMap<PageId, Option<TransitionKind>>,
    /// The «⋯» menu of a page, the one of the grid.
    menu: Grid,
}

/// How wide a page of `aspect` is in the strip.
fn width(aspect: f32) -> f32 {
    if aspect.is_finite() && aspect > 0.0 {
        (TALL * aspect).clamp(WIDE.0, WIDE.1)
    } else {
        TALL
    }
}

/// Where each page begins, from the widths of the pages and of the gaps
/// before them, and where the last one ends.
fn starts(widths: &[f32], gaps: &[f32]) -> (Vec<f32>, f32) {
    let mut x = MARGIN;
    let mut out = Vec::with_capacity(widths.len());
    for (i, w) in widths.iter().enumerate() {
        if i > 0 {
            x += gaps.get(i).copied().unwrap_or(GAP);
        }
        out.push(x);
        x += w;
    }
    (out, x)
}

/// Where a page let go at `x` lands among the others, given their middles.
fn landing(middles: &[f32], x: f32) -> usize {
    middles.iter().filter(|m| **m < x).count()
}

impl Strip {
    /// The picture of a page, if it was drawn.
    pub(crate) fn picture(&self, page: PageId) -> Option<&egui::TextureHandle> {
        self.pictures.get(&page)?.1.as_ref()
    }

    /// Draws again, one at a time, the pages that changed and came to rest.
    pub(crate) fn follow(
        &mut self,
        ctx: &egui::Context,
        document: &Document,
        active: Option<PageId>,
        desk: impl FnOnce() -> Option<Arc<ExportDesk>>,
    ) {
        let pages = document.pages();
        let here = |id: &PageId| pages.iter().any(|p| p.id == *id);
        self.pictures.retain(|id, _| here(id));
        self.seen.retain(|id, _| here(id));
        let (now, held) = ctx.input(|i| (i.time, i.pointer.any_down()));
        for page in pages {
            match self.seen.get(&page.id) {
                Some((was, _)) if Arc::ptr_eq(was, page) => {}
                _ => {
                    self.seen.insert(page.id, (Arc::clone(page), now));
                }
            }
        }
        if let Some(image) = self.shot.as_ref().and_then(Shot::poll)
            && let Some(shot) = self.shot.take()
        {
            let texture = image
                .map(|image| ctx.load_texture("page-strip", image, egui::TextureOptions::LINEAR));
            self.pictures.insert(shot.of.id, (shot.of, texture));
        }
        if self.shot.is_some() {
            return;
        }
        let old = |page: &&Arc<Page>| {
            self.pictures
                .get(&page.id)
                .is_none_or(|(of, _)| !Arc::ptr_eq(of, page))
        };
        // First those with no picture, and the one in view before the rest.
        let next = pages
            .iter()
            .filter(old)
            .min_by_key(|p| (self.pictures.contains_key(&p.id), Some(p.id) != active));
        let Some(page) = next else { return };
        if self.pictures.contains_key(&page.id) {
            let since = self.seen.get(&page.id).map_or(now, |(_, at)| *at);
            let left = REST - (now - since);
            if held || left > 0.0 {
                let wait = std::time::Duration::from_secs_f64(left.max(0.1));
                ctx.request_repaint_after(wait);
                return;
            }
        }
        let scale = ctx.pixels_per_point().clamp(1.0, 2.0);
        // Twice as large as shown, for the previews of the transitions.
        let fit = ((WIDE.1 * scale * 1.5) as u32, (TALL * scale * 1.5) as u32);
        if let Some(desk) = desk() {
            self.shot = Shot::start(ctx, desk, page.id, fit, Arc::clone(page));
        }
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        (theme, texts): (&Theme, &Texts),
        (document, pages): (&Document, &[GridPage]),
        (active, choosing): (Option<PageId>, Option<PageId>),
    ) -> Vec<StripAsk> {
        let mut asks = Vec::new();
        // The wheel goes along the strip.
        ui.style_mut().always_scroll_the_only_direction = true;
        egui::ScrollArea::horizontal()
            .id_salt("page_strip")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.row(
                    ui,
                    (theme, texts),
                    (document, pages),
                    (active, choosing),
                    &mut asks,
                );
            });
        let menu = self.menu.page_menu(ui.ctx(), (theme, texts), pages);
        asks.extend(menu.into_iter().map(StripAsk::Page));
        asks
    }

    fn row(
        &mut self,
        ui: &mut egui::Ui,
        (theme, texts): (&Theme, &Texts),
        (document, pages): (&Document, &[GridPage]),
        (active, choosing): (Option<PageId>, Option<PageId>),
        asks: &mut Vec<StripAsk>,
    ) {
        let ctx = ui.ctx().clone();
        self.kinds = document
            .pages()
            .iter()
            .map(|p| (p.id, p.transition.map(|t| t.kind)))
            .collect();
        let kind_of = |id: PageId| self.kinds.get(&id).copied().flatten();
        let dragged = self.drag.map(|(id, _)| id);
        let others: Vec<&GridPage> = pages.iter().filter(|p| Some(p.id) != dragged).collect();
        let widths: Vec<f32> = others.iter().map(|p| width(p.aspect)).collect();
        let gaps: Vec<f32> = others
            .iter()
            .enumerate()
            .map(|(i, page)| {
                if i == 0 || dragged.is_some() {
                    return GAP;
                }
                let open = self.open == Some(i) || choosing == Some(page.id);
                let id = ui.id().with(("gap", page.id));
                let rest = if kind_of(page.id).is_some() {
                    GAP_MARK
                } else {
                    GAP
                };
                rest + (GAP_OPEN - rest) * ctx.animate_bool_with_time(id, open, 0.12)
            })
            .collect();
        let (mut at, mut end) = starts(&widths, &gaps);
        let origin = ui.max_rect().left_top();
        let pointer = ui.input(|i| i.pointer.hover_pos());
        // The others make room for the page that is dragged.
        let moving = self.drag.and_then(|(id, grab)| {
            let page = pages.iter().find(|p| p.id == id)?;
            let x = pointer?.x - origin.x - grab;
            let w = width(page.aspect);
            let middles: Vec<f32> = at.iter().zip(&widths).map(|(x, w)| x + w / 2.0).collect();
            let to = landing(&middles, x + w / 2.0);
            for x in at.iter_mut().skip(to) {
                *x += w + GAP;
            }
            end += w + GAP;
            Some((id, to, x, w))
        });
        let last = end + GAP;
        let room = Vec2::new(last + 84.0 + MARGIN, HEIGHT - 8.0);
        let (area, _) = ui.allocate_exact_size(room, Sense::hover());
        let top = area.top() + 10.0;
        let tile = |x: f32, w: f32| {
            Rect::from_min_size(Pos2::new(area.left() + x, top), Vec2::new(w, TALL))
        };
        let painter = ui.painter().clone();
        let accent = theme.c("primary.bg");
        for (i, page) in others.iter().enumerate() {
            let rect = tile(at[i], widths[i]);
            // Only what is seen is drawn, however many pages there are.
            if active == Some(page.id) && self.shown != active {
                ui.scroll_to_rect(rect.expand2(Vec2::new(60.0, 0.0)), None);
                self.shown = active;
            }
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let number = pages.iter().position(|p| p.id == page.id).unwrap_or(i) + 1;
            let response = ui.interact(
                rect,
                ui.id().with(("page", page.id)),
                Sense::click_and_drag(),
            );
            let on = active == Some(page.id);
            response.widget_info(|| {
                let name = texts.t(&gafira_doc::msg!(
                    "grid.page_number",
                    number = Count(number as u64)
                ));
                egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, name)
            });
            self.tile(&painter, theme, rect, page);
            let stroke = if on {
                Stroke::new(2.5, accent)
            } else if response.hovered() {
                Stroke::new(1.5, theme.c("border.strong"))
            } else {
                Stroke::new(1.0, theme.c("border"))
            };
            painter.rect_stroke(rect, 6.0, stroke, egui::StrokeKind::Outside);
            let label = painter.layout_no_wrap(
                number.to_string(),
                theme.font("caption"),
                theme.c("topbar.fg"),
            );
            let plate = Rect::from_min_size(
                rect.left_bottom() + Vec2::new(4.0, -18.0),
                Vec2::new(label.size().x + 8.0, 14.0),
            );
            painter.rect_filled(plate, 4.0, theme.c("topbar.bg").gamma_multiply(0.82));
            painter.galley(
                plate.center() - label.size() / 2.0,
                label,
                theme.c("topbar.fg"),
            );
            if page.hidden {
                let eye = Rect::from_center_size(rect.center(), Vec2::splat(20.0));
                icons::paint(
                    &painter,
                    eye,
                    Icon::Hidden,
                    Weight::Regular,
                    theme.c("text"),
                );
            }
            if response.clicked() {
                asks.push(StripAsk::Go(page.id));
            }
            if response.secondary_clicked() {
                let at = Pos2::new(rect.left(), rect.top() - 8.0);
                self.menu.open_menu(page, at);
            }
            if response.drag_started_by(egui::PointerButton::Primary)
                && let Some(p) = ui.input(|i| i.pointer.press_origin())
            {
                self.drag = Some((page.id, p.x - rect.left()));
            }
            response.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        if let Some((id, to, x, w)) = moving {
            let gap_at = if to < at.len() {
                at[to] - w - GAP
            } else {
                end - w
            };
            painter.rect_filled(tile(gap_at, w), 6.0, theme.c("secondary.bg.hover"));
            let ghost = tile(x, w);
            if let Some(page) = pages.iter().find(|p| p.id == id) {
                self.tile(&painter, theme, ghost, page);
            }
            painter.rect_stroke(
                ghost,
                6.0,
                Stroke::new(2.5, accent),
                egui::StrokeKind::Outside,
            );
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            if ui.input(|i| i.pointer.any_released()) {
                if pages.iter().position(|p| p.id == id) != Some(to) {
                    asks.push(StripAsk::Page(GridAsk::MoveTo(id, to)));
                }
                self.drag = None;
            }
        } else if self.drag.is_some() && !ui.input(|i| i.pointer.any_down()) {
            self.drag = None;
        }
        if self.drag.is_none() {
            self.gaps(ui, (theme, texts), &others, (&at, &widths), choosing, asks);
        } else {
            self.open = None;
        }
        self.end(ui, (theme, texts), tile(last, 84.0), pages, asks);
    }

    fn tile(&self, painter: &egui::Painter, theme: &Theme, rect: Rect, page: &GridPage) {
        painter.rect_filled(rect, 6.0, theme.c("surface"));
        let Some(texture) = self.picture(page.id) else {
            return;
        };
        // A page too long for the strip is shown whole inside its tile.
        let size = texture.size_vec2();
        let k = (rect.width() / size.x).min(rect.height() / size.y);
        let shown = Rect::from_center_size(rect.center(), size * k);
        let faint = if page.hidden { 0.35 } else { 1.0 };
        let tint = Color32::WHITE.gamma_multiply(faint);
        painter.add(
            egui::epaint::RectShape::filled(shown, 6.0, tint).with_texture(texture.id(), WHOLE),
        );
    }

    /// The buttons between two pages, and the mark of a transition.
    fn gaps(
        &mut self,
        ui: &mut egui::Ui,
        (theme, texts): (&Theme, &Texts),
        others: &[&GridPage],
        (at, widths): (&[f32], &[f32]),
        choosing: Option<PageId>,
        asks: &mut Vec<StripAsk>,
    ) {
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let area = ui.min_rect();
        let mut open = None;
        self.over_change = false;
        for i in 1..others.len() {
            let page = others[i].id;
            let (from, to) = (at[i - 1] + widths[i - 1], at[i]);
            let gap = Rect::from_min_max(
                Pos2::new(area.left() + from, area.top() + 4.0),
                Pos2::new(area.left() + to, area.top() + TALL + 18.0),
            );
            if !ui.is_rect_visible(gap) {
                continue;
            }
            let near = pointer.is_some_and(|p| gap.expand2(Vec2::new(5.0, 0.0)).contains(p))
                && ui.rect_contains_pointer(gap.expand2(Vec2::new(5.0, 0.0)));
            if near {
                open = Some(i);
            }
            let kind = self.kinds.get(&page).copied().flatten();
            let out = near || choosing == Some(page);
            let middle = Pos2::new(gap.center().x, area.top() + 10.0 + TALL / 2.0);
            // Out only when there is room for them.
            let roomy = to - from >= 28.0;
            if out && roomy {
                let add = Rect::from_center_size(middle - Vec2::new(0.0, 16.0), Vec2::splat(28.0));
                let on = round_button(ui, theme, ("add", page), add, plain(texts, "grid.add_page"));
                icons::paint(
                    ui.painter(),
                    add.shrink(7.0),
                    Icon::ZoomIn,
                    Weight::Regular,
                    theme.c("text"),
                );
                if on {
                    asks.push(StripAsk::Page(GridAsk::AddAt(i)));
                }
            }
            if (out || kind.is_some()) && roomy {
                let by = if out { 16.0 } else { 0.0 };
                let rect = Rect::from_center_size(middle + Vec2::new(0.0, by), Vec2::splat(28.0));
                let name = match kind {
                    None => plain(texts, "transition.add"),
                    kind => format!(
                        "{}: {}",
                        plain(texts, "transition.title"),
                        plain(texts, transitions::name(kind))
                    ),
                };
                self.over_change |= pointer.is_some_and(|p| rect.contains(p));
                let on = round_button(ui, theme, ("change", page), rect, name);
                let ink = theme.c("text");
                match kind {
                    None => transitions::mark(ui.painter(), rect.shrink(5.0), ink),
                    kind => transitions::glyph(ui.painter(), rect.shrink(5.0), kind, ink),
                }
                if on {
                    asks.push(StripAsk::Transition(page));
                }
            }
        }
        if self.open != open {
            self.open = open;
            ui.ctx().request_repaint();
        }
    }

    /// The tile after the last page: a page more, and its menu.
    fn end(
        &mut self,
        ui: &mut egui::Ui,
        (theme, texts): (&Theme, &Texts),
        rect: Rect,
        pages: &[GridPage],
        asks: &mut Vec<StripAsk>,
    ) {
        let (add, more) = rect.split_left_right_at_fraction(0.62);
        let whole = egui::CornerRadius::same(6);
        ui.painter().rect_filled(rect, whole, theme.c("surface"));
        for (part, icon, name, key) in [
            (add, Icon::ZoomIn, "grid.add_page", "end"),
            (more, Icon::Expand, "strip.more", "more"),
        ] {
            let response = ui.interact(part, ui.id().with(key), Sense::click());
            let label = plain(texts, name);
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label.clone())
            });
            if response.hovered() || response.has_focus() {
                ui.painter()
                    .rect_filled(part, whole, theme.c("secondary.bg.hover"));
            }
            icons::paint(
                ui.painter(),
                Rect::from_center_size(part.center(), Vec2::splat(16.0)),
                icon,
                Weight::Regular,
                theme.c("text"),
            );
            let response = response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(label);
            if key == "end" {
                if response.clicked() {
                    asks.push(StripAsk::Page(GridAsk::AddAt(pages.len())));
                }
                continue;
            }
            egui::Popup::menu(&response).show(|ui| {
                if ui.button(plain(texts, "page.add")).clicked() {
                    asks.push(StripAsk::Page(GridAsk::AddAt(pages.len())));
                }
                if let Some(last) = pages.last()
                    && ui.button(plain(texts, "page.duplicate")).clicked()
                {
                    asks.push(StripAsk::Page(GridAsk::Duplicate(vec![last.id])));
                }
            });
        }
    }
}

/// A round button of the strip at `rect`; its icon is drawn over it.
fn round_button(
    ui: &mut egui::Ui,
    theme: &Theme,
    id: (&str, PageId),
    rect: Rect,
    name: String,
) -> bool {
    let response = ui.interact(rect, ui.id().with(id), Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name.clone()));
    let fill = if response.hovered() || response.has_focus() {
        theme.c("secondary.bg.hover")
    } else {
        theme.c("surface")
    };
    ui.painter().circle(
        rect.center(),
        rect.width() / 2.0,
        fill,
        Stroke::new(1.0, theme.c("border.strong")),
    );
    // Over it, so it never hides the other button.
    let mut tip = egui::Tooltip::for_enabled(&response);
    tip.popup = tip.popup.anchor(rect).align(egui::RectAlign::TOP).gap(6.0);
    tip.show(|ui| ui.label(name));
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s172_02_each_page_takes_its_shape() {
        assert_eq!(width(1.0), TALL);
        assert_eq!((width(20.0), width(0.01)), (WIDE.1, WIDE.0));
        assert_eq!((width(f32::NAN), width(0.0)), (TALL, TALL));
        let (at, end) = starts(&[100.0, 50.0, 60.0], &[14.0, 44.0, 14.0]);
        assert_eq!(at, [MARGIN, MARGIN + 144.0, MARGIN + 208.0]);
        assert_eq!(end, MARGIN + 268.0);
        assert_eq!(starts(&[], &[]).1, MARGIN);
    }

    #[test]
    fn s172_03_a_page_lands_where_it_is_let_go() {
        let middles = [50.0, 150.0, 250.0];
        assert_eq!(landing(&middles, 10.0), 0);
        assert_eq!(landing(&middles, 160.0), 2);
        assert_eq!(landing(&middles, 900.0), 3);
    }
}
