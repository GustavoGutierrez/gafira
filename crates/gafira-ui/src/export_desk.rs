//! What «Exportar» shows before writing (spec 164): the pages that go out,
//! drawn on a thread as they come into view, and what their files weigh,
//! worked out on another with the encoder that will write them.

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, mpsc};

use egui::{Color32, Sense, Vec2, vec2};
use gafira_doc::contract::CancelToken;
use gafira_doc::msg::{Message, MsgArg};
use gafira_doc::{Document, PageId};
use gafira_engine::{ExportDesk, Gafira, PagePreview};
use gafira_ports::export::{ExportRequest, ExportScope};
use gafira_ports::store::ContentStore;

use crate::icons::Icon;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// The most pages weighed; the rest are taken to weigh as they do.
pub(crate) const SAMPLE: usize = 6;

/// The side of a page in the strip, in points; its picture has twice that.
const THUMB: f32 = 56.0;

/// The large pictures kept: the page in view and those just seen.
const LARGE_KEPT: usize = 8;

/// How long the options rest before the files are weighed, in seconds.
const REST: f64 = 0.25;

/// A thread that does what is wished now, the first first. A wish no longer
/// there is dropped, and cancelled if it was being done.
struct Bench<Q, R> {
    shared: Arc<(Mutex<Wishes<Q>>, Condvar)>,
    done: mpsc::Receiver<(Q, R)>,
}

struct Wishes<Q> {
    queue: Vec<Q>,
    doing: Option<(Q, CancelToken)>,
    closed: bool,
}

fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<Q: Clone + PartialEq + Send + 'static, R: Send + 'static> Bench<Q, R> {
    fn new(
        name: &str,
        wake: impl Fn() + Send + 'static,
        work: impl Fn(&Q, &CancelToken) -> R + Send + 'static,
    ) -> Self {
        let wishes = Wishes::<Q> {
            queue: Vec::new(),
            doing: None,
            closed: false,
        };
        let shared = Arc::new((Mutex::new(wishes), Condvar::new()));
        let (sender, done) = mpsc::channel();
        let theirs = Arc::clone(&shared);
        let run = move || {
            loop {
                let (wish, cancel) = {
                    let mut wishes = held(&theirs.0);
                    while wishes.queue.is_empty() && !wishes.closed {
                        wishes = theirs
                            .1
                            .wait(wishes)
                            .unwrap_or_else(PoisonError::into_inner);
                    }
                    if wishes.closed {
                        return;
                    }
                    let wish = wishes.queue.remove(0);
                    let cancel = CancelToken::new();
                    wishes.doing = Some((wish.clone(), cancel.clone()));
                    (wish, cancel)
                };
                let made = work(&wish, &cancel);
                held(&theirs.0).doing = None;
                // What was dropped while it was made may be wished again.
                if cancel.check().is_ok() && sender.send((wish, made)).is_err() {
                    return;
                }
                wake();
            }
        };
        // With no thread nothing is ever made: the dialog shows no picture.
        let _ = std::thread::Builder::new().name(name.to_owned()).spawn(run);
        Self { shared, done }
    }

    fn wish(&self, mut queue: Vec<Q>) {
        let mut wishes = held(&self.shared.0);
        if let Some((doing, cancel)) = &wishes.doing {
            let before = queue.len();
            queue.retain(|wish| wish != doing);
            if queue.len() == before {
                cancel.cancel();
            }
        }
        if wishes.queue != queue {
            wishes.queue = queue;
            self.shared.1.notify_one();
        }
    }
}

impl<Q, R> Drop for Bench<Q, R> {
    fn drop(&mut self) {
        let mut wishes = held(&self.shared.0);
        wishes.closed = true;
        if let Some((_, cancel)) = &wishes.doing {
            cancel.cancel();
        }
        self.shared.1.notify_one();
    }
}

/// A page, with its background or without it.
type Sheet = (PageId, bool);
type Drawn = Option<(egui::ColorImage, egui::ColorImage)>;

/// The two threads of an open dialog and what they made.
pub(crate) struct Desk {
    painter: Bench<Sheet, Drawn>,
    scale: Bench<ExportRequest, Option<u64>>,
    large: Vec<(Sheet, egui::TextureHandle)>,
    /// `None` when the page could not be drawn.
    small: HashMap<Sheet, Option<egui::TextureHandle>>,
    weights: Vec<(ExportRequest, Option<u64>)>,
    /// The pages of the strip in view on the last frame.
    in_view: Vec<PageId>,
    /// The weights wished and since when.
    rested: (Vec<ExportRequest>, f64),
    /// The page the strip was last moved to.
    strip_at: Option<PageId>,
    /// The last weights worked out, shown while the next ones are.
    last: Weight,
}

/// What the files weigh, as far as it is known.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Weight {
    pub(crate) page: Option<u64>,
    pub(crate) total: Option<u64>,
}

impl Desk {
    /// The desk of `over`: a design and where its images are read.
    pub(crate) fn new(
        ctx: &egui::Context,
        engine: &Gafira,
        over: (Arc<Document>, Arc<dyn ContentStore>),
    ) -> Self {
        let desk = Arc::new(engine.export().desk_over(over));
        let waker = |ctx: &egui::Context| {
            let ctx = ctx.clone();
            move || ctx.request_repaint()
        };
        let painter = {
            let desk = Arc::clone(&desk);
            Bench::new("gafira-export-view", waker(ctx), move |sheet, _| {
                draw(&desk, *sheet)
            })
        };
        let scale = Bench::new(
            "gafira-export-weight",
            waker(ctx),
            move |request: &ExportRequest, cancel: &CancelToken| match desk.weigh(request, cancel) {
                Ok(bytes) => Some(bytes),
                Err(error) => {
                    if cancel.check().is_ok() {
                        eprintln!("export weight: {error}");
                    }
                    None
                }
            },
        );
        Self {
            painter,
            scale,
            large: Vec::new(),
            small: HashMap::new(),
            weights: Vec::new(),
            in_view: Vec::new(),
            rested: (Vec::new(), 0.0),
            strip_at: None,
            last: Weight::default(),
        }
    }

    /// Takes what the threads made and wishes for `view`, then for the pages
    /// of the strip in sight.
    pub(crate) fn turn(&mut self, ctx: &egui::Context, view: Option<PageId>, transparent: bool) {
        for (sheet, drawn) in self.painter.done.try_iter() {
            let options = egui::TextureOptions::LINEAR;
            let small = drawn.map(|(large, small)| {
                let large = ctx.load_texture("export-preview", large, options);
                self.large.retain(|(of, _)| *of != sheet);
                self.large.push((sheet, large));
                ctx.load_texture("export-thumb", small, options)
            });
            self.small.insert(sheet, small);
        }
        let extra = self.large.len().saturating_sub(LARGE_KEPT);
        self.large.drain(..extra);
        self.weights.extend(self.scale.done.try_iter());
        let mut wished = Vec::new();
        if let Some(view) = view {
            let sheet = (view, transparent);
            let failed = matches!(self.small.get(&sheet), Some(None));
            if !failed && !self.large.iter().any(|(of, _)| *of == sheet) {
                wished.push(sheet);
            }
        }
        for page in std::mem::take(&mut self.in_view) {
            let sheet = (page, transparent);
            if !self.small.contains_key(&sheet) && !wished.contains(&sheet) {
                wished.push(sheet);
            }
        }
        self.painter.wish(wished);
    }

    /// The picture of `page`: its small one while the large one is drawn.
    pub(crate) fn picture(&self, page: PageId, transparent: bool) -> Option<&egui::TextureHandle> {
        let sheet = (page, transparent);
        let large = self.large.iter().find(|(of, _)| *of == sheet);
        large
            .map(|(_, texture)| texture)
            .or_else(|| self.small.get(&sheet)?.as_ref())
    }

    /// Whether `page` is still to be drawn, not failed.
    pub(crate) fn awaits(&self, page: PageId, transparent: bool) -> bool {
        !self.small.contains_key(&(page, transparent))
    }

    /// What the files of `plan` weigh, and whether it is still being worked
    /// out; the last weights stay until then.
    pub(crate) fn weight(&mut self, ctx: &egui::Context, plan: &Plan) -> (Weight, bool) {
        let known = |request: &ExportRequest| {
            let found = self.weights.iter().find(|(of, _)| of == request);
            found.map(|(_, bytes)| *bytes)
        };
        let missing: Vec<ExportRequest> = plan
            .requests
            .iter()
            .filter(|request| known(request).is_none())
            .cloned()
            .collect();
        let now = ctx.input(|i| i.time);
        if self.rested.0 != plan.requests {
            self.rested = (plan.requests.clone(), now);
        }
        let busy = !missing.is_empty();
        if busy && now - self.rested.1 < REST {
            self.scale.wish(Vec::new());
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(REST));
        } else {
            self.scale.wish(missing);
        }
        let known: Vec<Option<Option<u64>>> = plan.requests.iter().map(known).collect();
        let weight = plan.weight(&known);
        if busy {
            // The page as soon as it is known, the total once it settles.
            self.last.page = weight.page.or(self.last.page);
        } else {
            self.last = weight;
        }
        (self.last, busy)
    }
}

fn draw(desk: &ExportDesk, (page, transparent): Sheet) -> Drawn {
    match desk.preview(page, transparent) {
        Ok(picture) => {
            let small = reduced(&picture, (THUMB * 2.0) as usize);
            let size = [picture.width as usize, picture.height as usize];
            let large = egui::ColorImage::from_rgba_unmultiplied(size, &picture.rgba);
            Some((large, small))
        }
        Err(error) => {
            eprintln!("export preview: {error}");
            None
        }
    }
}

/// `picture` at most about `most` pixels a side, each the mean of those it
/// covers.
fn reduced(picture: &PagePreview, most: usize) -> egui::ColorImage {
    let (w, h) = (picture.width as usize, picture.height as usize);
    let k = (w.max(h) / most.max(1)).max(1);
    let (out_w, out_h) = (w.div_ceil(k), h.div_ceil(k));
    let mut sums = vec![[0_u32; 5]; out_w * out_h];
    for (at, p) in picture.rgba.chunks_exact(4).enumerate() {
        let sum = &mut sums[at / w / k * out_w + at % w / k];
        let alpha = u32::from(p[3]);
        for i in 0..3 {
            sum[i] += u32::from(p[i]) * alpha / 255;
        }
        sum[3] += alpha;
        sum[4] += 1;
    }
    // Means of bytes: each fits one.
    let pixels = sums.iter().map(|s| {
        let mean = |i: usize| (s[i] / s[4].max(1)) as u8;
        Color32::from_rgba_premultiplied(mean(0), mean(1), mean(2), mean(3))
    });
    egui::ColorImage::new([out_w, out_h], pixels.collect())
}

/// What is weighed for a request and how its weight comes out of it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Plan {
    /// Each weighed on its own; the page in view first, when it has a file.
    requests: Vec<ExportRequest>,
    /// Whether the first request is the file of the page in view.
    of_page: bool,
    /// How many times the requests go into the whole export.
    times: f64,
}

impl Plan {
    /// The plan for `request`, `view` being the page shown and `multipage`
    /// whether one file has them all.
    pub(crate) fn new(request: &ExportRequest, view: Option<PageId>, multipage: bool) -> Self {
        let whole = Self {
            requests: vec![request.clone()],
            of_page: false,
            times: 1.0,
        };
        let ExportScope::Pages(pages) = &request.scope else {
            return whole;
        };
        let some = sample(pages, view);
        let times = pages.len() as f64 / some.len().max(1) as f64;
        let of = |pages: Vec<PageId>| ExportRequest {
            scope: ExportScope::Pages(pages),
            ..request.clone()
        };
        if multipage {
            let mut some = some;
            some.sort_by_key(|id| pages.iter().position(|page| page == id));
            return Self {
                requests: vec![of(some)],
                times,
                ..whole
            };
        }
        Self {
            requests: some.into_iter().map(|page| of(vec![page])).collect(),
            of_page: true,
            times,
        }
    }

    /// The weight, from that of each request: unknown, failed or known.
    fn weight(&self, known: &[Option<Option<u64>>]) -> Weight {
        let sum: Option<u64> = known.iter().map(|bytes| (*bytes)?).sum();
        Weight {
            page: known
                .first()
                .copied()
                .flatten()
                .flatten()
                .filter(|_| self.of_page),
            // A size: whole bytes are more than enough.
            total: sum.map(|sum| (sum as f64 * self.times).round() as u64),
        }
    }
}

/// At most [`SAMPLE`] of `pages`: the one in view, then some all along.
fn sample(pages: &[PageId], view: Option<PageId>) -> Vec<PageId> {
    let mut some: Vec<PageId> = view.filter(|v| pages.contains(v)).into_iter().collect();
    let count = pages.len().min(SAMPLE);
    let spread = (0..count).map(|at| pages[at * pages.len() / count]);
    for page in spread.chain(pages.iter().copied()) {
        if some.len() < count && !some.contains(&page) {
            some.push(page);
        }
    }
    some
}

/// The page to show: the one chosen in the strip while it goes out, else the
/// one being edited, else the first that goes out.
pub(crate) fn shown(
    pages: &[PageId],
    chosen: Option<PageId>,
    edited: Option<PageId>,
) -> Option<PageId> {
    let goes = |page: &PageId| pages.contains(page);
    chosen
        .filter(goes)
        .or(edited.filter(goes))
        .or(pages.first().copied())
}

/// «aprox. 640 KB» or «aprox. 3,1 MB».
pub(crate) fn size_text(bytes: u64) -> Message {
    let kb = bytes as f64 / 1000.0;
    let (key, value) = if kb < 999.5 {
        ("export.weight_kb", kb.ceil().max(1.0))
    } else {
        ("export.weight_mb", (kb / 100.0).round() / 10.0)
    };
    Message {
        key: gafira_doc::msg::MessageKey(key),
        args: vec![("size", MsgArg::Decimal(value))],
    }
}

fn number(document: &Document, page: PageId) -> u64 {
    let at = document.pages().iter().position(|p| p.id == page);
    at.map_or(0, |at| at as u64 + 1)
}

/// «‹ Página 3 · 2 de 5 ›» and the strip of the pages that go out; the one
/// chosen, if any.
pub(crate) fn pages_row(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    desk: &mut Desk,
    (document, pages): (&Document, &[PageId]),
    (view, transparent): (PageId, bool),
) -> Option<PageId> {
    let at = pages.iter().position(|page| *page == view)?;
    let mut chosen = None;
    let mut step = |by: isize| {
        if let Some(page) = at.checked_add_signed(by).and_then(|at| pages.get(at)) {
            chosen = Some(*page);
        }
    };
    // The words are painted in the middle, so the row is never wider than
    // the preview.
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let words = texts.t(&gafira_doc::msg!(
        "export.page_of",
        page = Count(number(document, view)),
        at = Count(at as u64 + 1),
        count = Count(pages.len() as u64)
    ));
    ui.painter().text(
        row.center(),
        egui::Align2::CENTER_CENTER,
        words,
        theme.font("body-sm"),
        theme.c("text"),
    );
    for (icon, key, by, layout) in [
        (
            Icon::CaretLeft,
            "export.page_before",
            -1,
            egui::Layout::left_to_right(egui::Align::Center),
        ),
        (
            Icon::CaretRight,
            "export.page_after",
            1,
            egui::Layout::right_to_left(egui::Align::Center),
        ),
    ] {
        let on = at.checked_add_signed(by).is_some_and(|to| to < pages.len());
        let name = texts.t(&Message {
            key: gafira_doc::msg::MessageKey(key),
            args: Vec::new(),
        });
        let place = egui::UiBuilder::new().max_rect(row).layout(layout);
        ui.scope_builder(place, |ui| {
            let button = widgets::IconButton::new(icon, name).small();
            if ui
                .add_enabled_ui(on, |ui| button.show(ui, theme).clicked())
                .inner
            {
                step(by);
            }
        });
    }
    // The arrows, unless a field has the keyboard.
    if ui.memory(|m| m.focused().is_none()) {
        let pressed = |key| ui.input(|i| i.key_pressed(key));
        if pressed(egui::Key::ArrowLeft) {
            step(-1);
        }
        if pressed(egui::Key::ArrowRight) {
            step(1);
        }
    }
    ui.add_space(6.0);
    let moved = desk.strip_at != Some(view);
    desk.strip_at = Some(view);
    egui::ScrollArea::horizontal()
        .id_salt("export.strip")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for page in pages {
                    let current = *page == view;
                    let response = thumb(
                        ui,
                        theme,
                        texts,
                        desk,
                        (document, *page),
                        transparent,
                        current,
                    );
                    if current && moved {
                        response.scroll_to_me(Some(egui::Align::Center));
                    }
                    if response.clicked() {
                        chosen = Some(*page);
                    }
                }
            });
            // Room for the scroll bar under the numbers.
            ui.add_space(10.0);
        });
    chosen
}

/// One page of the strip; only one in sight is ever drawn.
fn thumb(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    desk: &mut Desk,
    (document, page): (&Document, PageId),
    transparent: bool,
    current: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(THUMB, THUMB + 18.0), Sense::click());
    let number = number(document, page);
    response.widget_info(|| {
        let name = texts.t(&gafira_doc::msg!("export.page", page = Count(number)));
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, current, name)
    });
    if !ui.is_rect_visible(rect) {
        return response;
    }
    desk.in_view.push(page);
    let square = egui::Rect::from_min_size(rect.min, Vec2::splat(THUMB));
    let painter = ui.painter();
    painter.rect_filled(square, 6.0, theme.c("surface.sunken"));
    if let Some(Some(texture)) = desk.small.get(&(page, transparent)) {
        let size = texture.size_vec2();
        let room = square.shrink(4.0);
        let k = (room.width() / size.x).min(room.height() / size.y);
        let at = egui::Rect::from_center_size(square.center(), size * k);
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(texture.id(), at, uv, Color32::WHITE);
    }
    let edge = if current {
        egui::Stroke::new(2.0, theme.c("primary.bg"))
    } else if response.hovered() || response.has_focus() {
        egui::Stroke::new(1.5, theme.c("text.secondary"))
    } else {
        egui::Stroke::new(1.0, theme.c("border"))
    };
    painter.rect_stroke(square, 6.0, edge, egui::StrokeKind::Inside);
    painter.text(
        egui::pos2(rect.center().x, rect.bottom()),
        egui::Align2::CENTER_BOTTOM,
        number.to_string(),
        theme.font("caption"),
        theme.c(if current { "text" } else { "text.secondary" }),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_doc::contract::ParamValues;

    fn ids(numbers: &[u64]) -> Vec<PageId> {
        numbers.iter().map(|n| PageId::new(*n)).collect()
    }

    fn of(pages: Vec<PageId>) -> ExportRequest {
        ExportRequest {
            format_id: "png".to_owned(),
            scope: ExportScope::Pages(pages),
            options: ParamValues::new(),
        }
    }

    // S164-01: the picture is always of a page that goes out.
    #[test]
    fn s164_01_the_page_shown_goes_out() {
        let pages = ids(&[3, 5, 7]);
        let id = |n| Some(PageId::new(n));
        assert_eq!(shown(&pages, None, id(1)), id(3), "the first of the range");
        assert_eq!(shown(&pages, None, id(5)), id(5), "the one being edited");
        assert_eq!(shown(&pages, id(7), id(5)), id(7), "the one chosen");
        assert_eq!(shown(&pages, id(9), None), id(3), "no longer in the range");
        assert_eq!(shown(&[], id(9), id(1)), None);
    }

    // S164-11: up to six pages are weighed, the one in view first; the total
    // of more is in proportion.
    #[test]
    fn s164_11_a_long_document_is_weighed_by_a_sample() {
        let few = Plan::new(&of(ids(&[1, 2, 3])), Some(PageId::new(2)), false);
        let pages = |plan: &Plan| -> Vec<Vec<PageId>> {
            let scopes = plan.requests.iter().map(|r| match &r.scope {
                ExportScope::Pages(pages) => pages.clone(),
                _ => Vec::new(),
            });
            scopes.collect()
        };
        assert_eq!(pages(&few), [ids(&[2]), ids(&[1]), ids(&[3])]);
        let known = [Some(Some(10)), Some(Some(20)), Some(Some(30))];
        let weight = few.weight(&known);
        assert_eq!((weight.page, weight.total), (Some(10), Some(60)));
        let weight = few.weight(&[Some(Some(10)), None, Some(Some(30))]);
        assert_eq!((weight.page, weight.total), (Some(10), None));

        let many: Vec<u64> = (1..=60).collect();
        let long = Plan::new(&of(ids(&many)), Some(PageId::new(31)), false);
        assert_eq!(long.requests.len(), SAMPLE);
        assert_eq!(pages(&long)[0], ids(&[31]));
        assert_eq!(long.weight(&[Some(Some(5)); SAMPLE]).total, Some(300));

        let book = Plan::new(&of(ids(&many)), Some(PageId::new(60)), true);
        let part = &pages(&book)[0];
        assert_eq!((part.len(), part.is_sorted()), (SAMPLE, true));
        assert_eq!(book.weight(&[Some(Some(600))]).total, Some(6000));
        assert_eq!(book.weight(&[Some(Some(600))]).page, None);
    }

    // S164-11: the size reads in KB, then in MB.
    #[test]
    fn s164_11_the_size_in_words() {
        let read = |bytes| {
            let message = size_text(bytes);
            (message.key.0, message.args[0].1.clone())
        };
        assert_eq!(read(10), ("export.weight_kb", MsgArg::Decimal(1.0)));
        assert_eq!(read(639_100), ("export.weight_kb", MsgArg::Decimal(640.0)));
        assert_eq!(read(3_140_000), ("export.weight_mb", MsgArg::Decimal(3.1)));
    }

    // S164-12: a wish that is no longer there is cancelled and gives nothing.
    #[test]
    fn s164_12_only_what_is_wished_is_made() {
        let (started, starts) = mpsc::channel();
        let bench: Bench<u32, u32> = Bench::new(
            "test",
            || {},
            move |n, cancel| {
                let _ = started.send(*n);
                while *n == 1 && cancel.check().is_ok() {
                    std::thread::yield_now();
                }
                n * 10
            },
        );
        bench.wish(vec![1, 2]);
        assert_eq!(starts.recv(), Ok(1));
        bench.wish(vec![3]);
        let wait = std::time::Duration::from_secs(20);
        assert_eq!(bench.done.recv_timeout(wait), Ok((3, 30)));
    }
}
