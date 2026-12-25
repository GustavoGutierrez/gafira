//! Writing with the spell checker (spec 167): the marks of the text being
//! written, its menu, the way through every mark of the document, the
//! language of a piece of text and the box a pasted text takes.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gafira_doc::{NodeKind, RichText as Words};
use gafira_edit::Property;

use super::*;
use crate::spell::{self, Mark, Review, Spelling};
use crate::spell_ui::{Act, Answer, BarAsk, Choice, LanguageDialog, Menu, Status, Target};

/// The word being written is not marked until this long after its last
/// letter.
const REST: f64 = 0.4;

/// What is marked in the texts of one page, in reading order.
type PageReviews = (Arc<Page>, Vec<(NodeId, Rc<Review>)>);

/// The spell checker of an editor.
pub(super) struct Proof {
    pub(super) service: Rc<RefCell<Spelling>>,
    pub(super) menu: Option<Menu>,
    menu_rect: Option<Rect>,
    /// Where its buttons of the bottom bar are: a press there does not end
    /// what is being written.
    bar_rect: Option<Rect>,
    pub(super) dialog: Option<LanguageDialog>,
    /// «Omitir todas»: the language and the word, until the project closes.
    pub(super) ignored: BTreeSet<(String, String)>,
    /// «Omitir una vez»: the text, the words and which one of them.
    once: Vec<(NodeId, String, usize)>,
    /// The language chosen for what is written next at a place.
    pub(super) typing: Option<(NodeId, usize, Option<String>)>,
    /// When the last letter was written.
    written: Option<f64>,
    /// What was found in each text, while its words are the same.
    found: HashMap<NodeId, (Words, Rc<Review>)>,
    pages: HashMap<PageId, PageReviews>,
    /// What the findings hang on: the version of the dictionaries, the
    /// language of the document and the one of the app.
    key: (u64, Option<String>, &'static str),
    /// Open the menu of the mark that starts here once the text is drawn.
    pub(super) open_at: Option<usize>,
    /// When looking for the next mark found none.
    done: Option<f64>,
    /// A dictionary that has just been downloaded.
    arrived: Option<String>,
    /// Frames left to take the keyboard back from the dialog, which holds it
    /// until the frame after it closes.
    back: u8,
    /// Escape closed the menu this frame: the text stays open.
    escaped: bool,
    /// The letters chosen before a right press, which chooses none.
    before_press: Option<Range<usize>>,
}

impl Default for Proof {
    fn default() -> Self {
        Self {
            service: Rc::default(),
            menu: None,
            menu_rect: None,
            bar_rect: None,
            dialog: None,
            ignored: BTreeSet::new(),
            once: Vec::new(),
            typing: None,
            written: None,
            found: HashMap::new(),
            pages: HashMap::new(),
            key: (0, None, "es"),
            open_at: None,
            done: None,
            arrived: None,
            back: 0,
            escaped: false,
            before_press: None,
        }
    }
}

/// What the text being written asks of the checker.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum TextAsk {
    /// These words in place of the ones in the range.
    Fix(Range<usize>, String),
    /// «Idioma de revisión…» on the letters in the range, if any.
    Language(Option<Range<usize>>),
}

/// The field of the text being written, as it is drawn.
pub(super) struct Field<'a> {
    pub(super) node: NodeId,
    pub(super) words: &'a Words,
    pub(super) galley: &'a egui::Galley,
    pub(super) at: Pos2,
    pub(super) clip: Rect,
    pub(super) response: &'a egui::Response,
    /// Whether the words are light, so what is under them is dark: the marks
    /// contrast with the page, not with the mode of the interface.
    pub(super) light: bool,
    /// The caret, or the letters chosen.
    pub(super) chosen: Range<usize>,
}

/// What came of a frame of the field.
#[derive(Default)]
pub(super) struct Outcome {
    pub(super) ask: Option<TextAsk>,
    /// Choose these letters again and go on writing.
    pub(super) select: Option<Range<usize>>,
    /// The field keeps the keyboard though something else was clicked.
    pub(super) held: bool,
}

/// Where the letters of `range` are, a box for each line they lie on.
fn boxes(galley: &egui::Galley, at: Pos2, range: Range<usize>) -> Vec<Rect> {
    let tall = |x: usize| {
        galley
            .pos_from_cursor(egui::text::CCursor::new(x))
            .height()
            .max(1.0)
    };
    let height = tall(range.start);
    spell::underlines(galley, range)
        .into_iter()
        .map(|(from, to)| {
            Rect::from_min_max(from - Vec2::new(0.0, height), to).translate(at.to_vec2())
        })
        .collect()
}

/// The fix of a space or a mark with the words around it, as «viernes, con»:
/// alone it would not be understood. `None` for a fix with letters.
fn around(words: &Words, mark: &Mark) -> Option<String> {
    let spell::Problem::Rule(_, fix) = &mark.problem else {
        return None;
    };
    if fix.chars().any(char::is_alphanumeric) {
        return None;
    }
    let chars: Vec<char> = words.plain_text().chars().collect();
    let before = chars[..mark.range.start]
        .iter()
        .rposition(|c| c.is_whitespace())
        .map_or(0, |at| at + 1);
    let gap = chars[mark.range.end..]
        .iter()
        .take_while(|c| **c == ' ')
        .count();
    let next = mark.range.end + gap;
    let after = chars[next..]
        .iter()
        .position(|c| c.is_whitespace())
        .map_or(chars.len(), |at| next + at);
    let part = |range: Range<usize>| chars[range].iter().collect::<String>();
    let text = format!(
        "{}{fix}{}",
        part(before..mark.range.start),
        part(mark.range.end..after)
    );
    Some(text.trim().to_owned())
}

impl Proof {
    /// Escape closes the menu before anything else reads it: it neither ends
    /// the writing nor lets go of the element.
    pub(super) fn escape(&mut self, ctx: &egui::Context) {
        self.escaped = self.menu.is_some()
            && self.dialog.is_none()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        if self.escaped {
            self.menu = None;
        }
    }

    /// Takes what changed since the last frame and checks the texts of the
    /// document again, a few milliseconds a frame.
    pub(super) fn begin(
        &mut self,
        ctx: &egui::Context,
        document: Option<&Document>,
        app: &'static str,
    ) {
        if let Some(tag) = self.service.borrow_mut().pump(ctx) {
            self.arrived = Some(tag);
        }
        let language = document.and_then(|d| d.language().map(str::to_owned));
        let key = (self.service.borrow().version, language, app);
        if key != self.key {
            self.found.clear();
            self.pages.clear();
            self.key = key;
        }
        let Some(document) = document else {
            return;
        };
        if !self.service.borrow().ready() {
            return;
        }
        let began = Instant::now();
        let mut changed = false;
        for page in document.pages() {
            let same = |(old, _): &PageReviews| Arc::ptr_eq(old, page);
            if self.pages.get(&page.id).is_some_and(same) {
                continue;
            }
            if began.elapsed() > Duration::from_millis(6) {
                ctx.request_repaint();
                return;
            }
            changed = true;
            let mut texts: Vec<(NodeId, &Words, Placement)> = page
                .nodes
                .iter()
                .filter_map(|(id, node)| {
                    let words = spell::text_of(&node.kind)?;
                    let free = !layers::locked(page, *id) && !layers::hidden(page, *id);
                    free.then_some((*id, words, node.base.placement))
                })
                .collect();
            texts.sort_by(|a, b| {
                (a.2.y, a.2.x)
                    .partial_cmp(&(b.2.y, b.2.x))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let reviews = texts
                .into_iter()
                .map(|(id, words, _)| (id, self.review(id, words)))
                .collect();
            self.pages.insert(page.id, (Arc::clone(page), reviews));
        }
        if changed {
            self.pages.retain(|id, _| document.page(*id).is_some());
            let there: BTreeSet<NodeId> = document
                .pages()
                .iter()
                .flat_map(|page| page.nodes.keys().copied())
                .collect();
            self.found.retain(|id, _| there.contains(id));
        }
    }

    /// What `words`, the ones of `node`, have to look at.
    fn review(&mut self, node: NodeId, words: &Words) -> Rc<Review> {
        if let Some((same, review)) = self.found.get(&node)
            && same == words
        {
            return Rc::clone(review);
        }
        let (_, language, app) = &self.key;
        let review = self
            .service
            .borrow_mut()
            .review(words, language.as_deref(), app);
        let review = Rc::new(review);
        self.found.insert(node, (words.clone(), Rc::clone(&review)));
        review
    }

    fn skipped(&self, node: NodeId, mark: &Mark) -> bool {
        let word = (
            gafira_spell::catalog::base(&mark.language).to_owned(),
            mark.words.to_lowercase(),
        );
        self.ignored.contains(&word)
            || self
                .once
                .iter()
                .any(|(n, words, nth)| *n == node && *words == mark.words && *nth == mark.nth)
    }

    /// Every mark of the document, in the order it is read.
    fn all<'a>(
        &'a self,
        document: &'a Document,
    ) -> impl Iterator<Item = (PageId, NodeId, &'a Mark)> {
        document
            .pages()
            .iter()
            .filter_map(|page| self.pages.get(&page.id).map(|(_, texts)| (page.id, texts)))
            .flat_map(|(page, texts)| {
                texts
                    .iter()
                    .map(move |(node, review)| (page, *node, review))
            })
            .flat_map(move |(page, node, review)| {
                review
                    .marks
                    .iter()
                    .filter(move |mark| !self.skipped(node, mark))
                    .map(move |mark| (page, node, mark))
            })
    }

    /// The mark after the place `from` (a text and a letter of it), or the
    /// first one past the end; `None` when nothing is marked.
    pub(super) fn next(
        &self,
        document: &Document,
        from: Option<(PageId, NodeId, usize)>,
    ) -> Option<(PageId, NodeId, Range<usize>)> {
        let marks: Vec<(PageId, NodeId, &Mark)> = self.all(document).collect();
        let order: Vec<(PageId, NodeId)> = document
            .pages()
            .iter()
            .filter_map(|page| self.pages.get(&page.id).map(|(_, texts)| (page.id, texts)))
            .flat_map(|(page, texts)| texts.iter().map(move |(node, _)| (page, *node)))
            .collect();
        let place = |page: PageId, node: NodeId| order.iter().position(|at| *at == (page, node));
        let after = from.and_then(|(page, node, at)| {
            let here = place(page, node)?;
            marks.iter().find(|(p, n, mark)| {
                place(*p, *n)
                    .is_some_and(|there| there > here || (there == here && mark.range.start >= at))
            })
        });
        after
            .or(marks.first())
            .map(|(page, node, mark)| (*page, *node, mark.range.clone()))
    }

    /// Whether the text takes the keyboard back from the dialog this frame.
    pub(super) fn comes_back(&mut self, ctx: &egui::Context) -> bool {
        let back = self.back > 0;
        if back {
            self.back -= 1;
            ctx.request_repaint();
        }
        back
    }

    /// Reads what the menu takes of the keyboard before the field does.
    pub(super) fn before_field(
        &mut self,
        ui: &egui::Ui,
        texts: &Texts,
        selection: Option<&Range<usize>>,
    ) -> (Option<Act>, bool) {
        if ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary)) {
            self.before_press = selection.cloned();
        }
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let over = |rect: Option<Rect>| rect.zip(pointer).is_some_and(|(r, p)| r.contains(p));
        let held = self.escaped
            || self.menu.is_some()
            || self.dialog.is_some()
            || over(self.menu_rect)
            || over(self.bar_rect);
        let mut act = None;
        if self.dialog.is_none()
            && let Some(menu) = self.menu.as_mut()
        {
            act = menu.keys(ui, texts, selection.is_some());
            // Writing or moving the caret leaves it.
            let gone = ui.input(|i| {
                i.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Ime(_)
                    ) || matches!(event, egui::Event::Key { key, pressed: true, .. }
                        if !matches!(key, Key::ArrowUp | Key::ArrowDown | Key::Enter))
                })
            });
            if gone && act.is_none() {
                self.menu = None;
            }
        }
        (act, held)
    }

    /// Draws the marks of the text over its field and its menu.
    pub(super) fn over_field(
        &mut self,
        ui: &egui::Ui,
        (theme, texts): (&Theme, &Texts),
        field: &Field<'_>,
        mut act: Option<Act>,
    ) -> Outcome {
        let mut out = Outcome::default();
        let now = ui.input(|i| i.time);
        if field.response.changed() {
            self.written = Some(now);
        }
        // Another place than the one a language was chosen for.
        if let Some((node, at, _)) = &self.typing
            && self.dialog.is_none()
            && !field.response.changed()
            && field.response.has_focus()
            && (*node != field.node || field.chosen != (*at..*at))
        {
            self.typing = None;
        }
        let review = self.review(field.node, field.words);
        let marks: Vec<Mark> = review
            .marks
            .iter()
            .filter(|mark| !self.skipped(field.node, mark))
            .cloned()
            .collect();
        let resting = self.written.is_none_or(|at| now - at >= REST);
        if !resting {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(REST));
        }
        let painter = ui.painter_at(field.clip);
        if self.dialog.is_some() && !field.chosen.is_empty() {
            for rect in boxes(field.galley, field.at, field.chosen.clone()) {
                painter.rect_filled(rect, 0.0, theme.c("canvas.selection").gamma_multiply(0.25));
            }
        }
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let mut under = None;
        for (index, mark) in marks.iter().enumerate() {
            // The word in hand is not finished yet.
            let writing = field.chosen.is_empty()
                && mark.range.start <= field.chosen.start
                && field.chosen.start <= mark.range.end;
            if writing && !resting {
                continue;
            }
            let areas = boxes(field.galley, field.at, mark.range.clone());
            let hovered = field.response.hovered()
                && pointer.is_some_and(|p| {
                    areas
                        .iter()
                        .any(|r| r.expand2(Vec2::new(1.0, 3.0)).contains(p))
                });
            let open = self
                .menu
                .as_ref()
                .is_some_and(|menu| menu.mark.as_ref().is_some_and(|m| m.range == mark.range));
            // Red for a word, green for the rest.
            let ink = theme
                .tokens
                .mode(field.light)
                .get(match mark.problem {
                    spell::Problem::Unknown => "error.fg",
                    spell::Problem::Rule(..) => "success.fg",
                })
                .map_or(Color32::RED, color32);
            for rect in &areas {
                if hovered || open {
                    painter.rect_filled(
                        rect.expand2(Vec2::new(1.0, 0.0)),
                        2.0,
                        ink.gamma_multiply(0.14),
                    );
                }
                let (from, to) = (rect.left_bottom(), rect.right_bottom());
                let points = spell::wave(from + Vec2::Y * 2.0, to + Vec2::Y * 2.0, 2.5, 2.5);
                painter.add(egui::Shape::line(points, Stroke::new(1.5, ink)));
            }
            if hovered {
                under = Some(index);
            }
        }
        let clicked = field.response.clicked() && field.chosen.is_empty();
        let right = field.response.secondary_clicked();
        let asked = ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F10));
        if clicked || right {
            self.menu = None;
        }
        let at_caret = || {
            marks.iter().position(|m| {
                m.range.start <= field.chosen.start && field.chosen.end <= m.range.end
            })
        };
        let opened = self.open_at.take();
        let place = if clicked || right {
            under
        } else if asked {
            at_caret()
        } else {
            opened.and_then(|start| marks.iter().position(|m| m.range.start == start))
        };
        if let Some(mark) = place.map(|index| &marks[index]) {
            self.menu = Some(Menu {
                shown: around(field.words, mark),
                spellings: self.service.borrow_mut().suggestions(mark),
                language: mark.language.clone(),
                mark: Some(mark.clone()),
                at: None,
                place: None,
            });
            if opened.is_some()
                && let Some(rect) = boxes(field.galley, field.at, mark.range.clone()).first()
                && !ui.clip_rect().contains_rect(*rect)
            {
                ui.scroll_to_rect(rect.expand(80.0), None);
            }
        } else if right || asked {
            let caret = field
                .galley
                .pos_from_cursor(egui::text::CCursor::new(field.chosen.end))
                .translate(field.at.to_vec2());
            let here = field.chosen.start.saturating_sub(1)..field.chosen.end.max(1);
            self.menu = Some(Menu {
                mark: None,
                shown: None,
                spellings: Vec::new(),
                language: spell::languages(field.words, here, &review.inherited).swap_remove(0),
                at: None,
                place: pointer.filter(|_| right).or(Some(caret.left_bottom())),
            });
            // A right press on the letters chosen keeps them chosen.
            if right && let Some(range) = self.before_press.take() {
                let on = pointer.is_some_and(|p| {
                    boxes(field.galley, field.at, range.clone())
                        .iter()
                        .any(|r| r.contains(p))
                });
                out.select = on.then_some(range);
            }
        }
        if let Some(index) = under
            && self.menu.is_none()
        {
            let tip = match &marks[index].problem {
                spell::Problem::Unknown => plain(texts, "spelling.click"),
                spell::Problem::Rule(kind, _) => format!(
                    "{}. {}",
                    plain(texts, crate::spell_ui::reason(*kind)),
                    plain(texts, "spelling.click")
                ),
            };
            field.response.clone().on_hover_text_at_pointer(tip);
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        self.menu_rect = None;
        if self.dialog.is_none()
            && let Some(menu) = self.menu.clone()
        {
            let anchor = menu
                .mark
                .as_ref()
                .and_then(|mark| {
                    boxes(field.galley, field.at, mark.range.clone())
                        .first()
                        .copied()
                })
                .or_else(|| menu.place.map(|at| Rect::from_min_size(at, Vec2::ZERO)))
                .unwrap_or(field.clip);
            let chosen = !field.chosen.is_empty() || out.select.is_some();
            let (picked, rect) = menu.show(ui.ctx(), (theme, texts), anchor, chosen);
            self.menu_rect = rect;
            act = act.or(picked);
            // A press anywhere else leaves it; on the text, it is opened
            // again by the click if there is a mark under it.
            let away = ui.input(|i| i.pointer.any_pressed())
                && !rect.zip(pointer).is_some_and(|(r, p)| r.contains(p));
            if away {
                self.menu = None;
            }
        }
        if let Some(act) = act {
            self.act(ui.ctx(), field.node, act, &mut out);
        }
        out.held |= self.menu.is_some() || self.dialog.is_some();
        out
    }

    fn act(&mut self, ctx: &egui::Context, node: NodeId, act: Act, out: &mut Outcome) {
        let mark = self.menu.take().and_then(|menu| menu.mark);
        out.held = true;
        let request = |command| ctx.send_viewport_cmd(command);
        match (act, mark) {
            (Act::Use(words), Some(mark)) => out.ask = Some(TextAsk::Fix(mark.range, words)),
            (Act::Once, Some(mark)) => self.once.push((node, mark.words, mark.nth)),
            (Act::All, Some(mark)) => {
                let language = gafira_spell::catalog::base(&mark.language).to_owned();
                self.ignored.insert((language, mark.words.to_lowercase()));
            }
            (Act::Add, Some(mark)) => self
                .service
                .borrow_mut()
                .add_word(&mark.language, &mark.words),
            (Act::Language, mark) => {
                out.ask = Some(TextAsk::Language(mark.map(|mark| mark.range)));
            }
            (Act::Cut, _) => request(egui::ViewportCommand::RequestCut),
            (Act::Copy, _) => request(egui::ViewportCommand::RequestCopy),
            (Act::Paste, _) => request(egui::ViewportCommand::RequestPaste),
            _ => {}
        }
    }
}

/// The free texts among `nodes` of `page` and below them, and whether there
/// were locked ones.
fn texts_in(page: &Page, nodes: &[NodeId]) -> (Vec<NodeId>, bool) {
    let mut locked = false;
    let found = page
        .nodes
        .iter()
        .filter(|(id, node)| {
            spell::text_of(&node.kind).is_some_and(|words| words.char_count() > 0)
                && nodes.iter().any(|outer| group::holds(page, *outer, **id))
        })
        .filter(|(id, _)| {
            let free = !layers::locked(page, **id);
            locked |= !free;
            free
        })
        .map(|(id, _)| *id)
        .collect();
    (found, locked)
}

impl Editor {
    pub(crate) fn set_spelling(&mut self, service: Rc<RefCell<Spelling>>) {
        self.proof.service = service;
    }

    /// Where the caret is in the text being written, or the letters chosen.
    fn written_range(&self) -> Option<(PageId, NodeId, Range<usize>)> {
        let editing = self.editing.as_ref()?;
        let range = editing.selection.clone().or_else(|| {
            self.caret
                .as_ref()
                .filter(|(p, n, _)| (*p, *n) == (editing.page, editing.node))
                .map(|(_, _, range)| range.clone())
        });
        Some((editing.page, editing.node, range.unwrap_or(0..0)))
    }

    /// What the bottom bar says of the spelling.
    pub(super) fn proof_status(&mut self, document: &Document, now: f64) -> Status {
        let app = self.proof.key.2;
        let base = document.language().unwrap_or(app).to_owned();
        let mut languages: Vec<String> = Vec::new();
        let mut missing: Option<String> = None;
        let mut only_locked = false;
        let mut add = |tags: Vec<String>| {
            for tag in tags {
                if !languages.contains(&tag) {
                    languages.push(tag);
                }
            }
        };
        if let Some((page, node, range)) = self.written_range() {
            let words = document
                .page(page)
                .and_then(|p| p.node(node))
                .and_then(|n| spell::text_of(&n.kind))
                .cloned();
            let typing = self
                .proof
                .typing
                .as_ref()
                .filter(|(n, ..)| *n == node)
                .map(|(.., tag)| tag.clone().unwrap_or_else(|| base.clone()));
            if let Some(tag) = typing {
                add(vec![tag]);
            } else if let Some(words) = words {
                let review = self.proof.review(node, &words);
                let here = if range.is_empty() {
                    range.start.saturating_sub(1)..range.start.max(1)
                } else {
                    range
                };
                add(spell::languages(&words, here, &review.inherited));
                missing = review.missing.first().cloned();
            }
        } else if let Some(page) = self.selected.page().and_then(|id| document.page(id)) {
            let (texts, locked) = texts_in(page, self.selected.nodes());
            only_locked = locked && texts.is_empty();
            for id in texts {
                if let Some(words) = page.node(id).and_then(|n| spell::text_of(&n.kind)) {
                    let review = self.proof.review(id, words);
                    add(spell::languages(
                        words,
                        0..words.char_count(),
                        &review.inherited,
                    ));
                    missing = missing.or_else(|| review.missing.first().cloned());
                }
            }
        }
        if languages.is_empty() {
            languages.push(base);
        }
        let count = self.proof.all(document).count();
        let can = self.proof.service.borrow().can_download();
        Status {
            languages,
            count,
            missing: missing.filter(|_| can),
            done: self.proof.done.is_some_and(|at| now - at < 4.0),
            locked: only_locked,
        }
    }

    /// The language and the count at the left of the bottom bar.
    pub(super) fn proof_bar(
        &mut self,
        ui: &mut egui::Ui,
        (theme, texts): (&Theme, &Texts),
        document: &Document,
        asked: &mut Asked,
    ) {
        let now = ui.input(|i| i.time);
        let status = self.proof_status(document, now);
        if status.done {
            ui.ctx().request_repaint_after(Duration::from_secs(1));
        }
        let tip = with_keys(
            ui.ctx(),
            texts,
            plain(texts, "spelling.next"),
            keys_of::NEXT_MISTAKE,
        );
        let size = ui.available_size();
        let shown = ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_size(ui.cursor().min, size))
                .layout(Layout::left_to_right(Align::Center)),
            |ui| crate::spell_ui::bar(ui, (theme, texts), &status, tip),
        );
        self.proof.bar_rect = Some(shown.response.rect);
        match shown.inner {
            Some(BarAsk::Language) => self.open_language(document, None),
            Some(BarAsk::Next) => asked.next_mistake = true,
            None => {}
        }
    }

    /// Opens «Idioma de revisión» on what is chosen; `word` is the marked
    /// one it was asked from.
    pub(super) fn open_language(&mut self, document: &Document, word: Option<Range<usize>>) {
        let app = self.proof.key.2.to_owned();
        let base = document.language().unwrap_or(&app).to_owned();
        let status = self.proof_status(document, f64::INFINITY);
        let words_of = |page: PageId, node: NodeId| {
            document
                .page(page)
                .and_then(|p| p.node(node))
                .and_then(|n| spell::text_of(&n.kind))
        };
        // The one language of their own that all the letters have.
        let one = |pieces: Vec<Option<String>>| {
            let first = pieces.first().cloned()?;
            pieces.iter().all(|tag| *tag == first).then_some(first)
        };
        let own = |words: &Words, range: Range<usize>| -> Vec<Option<String>> {
            words
                .languages(range)
                .into_iter()
                .map(|(_, tag)| tag.map(str::to_owned))
                .collect()
        };
        let (target, set) = if let Some((page, node, range)) = self.written_range() {
            let range = word.unwrap_or(range);
            let words = words_of(page, node);
            if range.is_empty() {
                let typing = self.proof.typing.as_ref().filter(|(n, ..)| *n == node);
                let set = typing.map(|(.., tag)| tag.clone()).or_else(|| {
                    let before = range.start.saturating_sub(1)..range.start.max(1);
                    words.and_then(|w| one(own(w, before)))
                });
                (Target::Next(page, node, range.start), set)
            } else {
                if let Some(editing) = self.editing.as_mut() {
                    editing.selection = Some(range.clone());
                }
                let set = words.and_then(|w| one(own(w, range.clone())));
                (Target::Letters(page, node, range), set)
            }
        } else {
            let chosen = self.selected.page().and_then(|id| {
                let (texts, _) = texts_in(document.page(id)?, self.selected.nodes());
                (!texts.is_empty()).then_some((id, texts))
            });
            match chosen {
                Some((page, nodes)) => {
                    let all = nodes
                        .iter()
                        .filter_map(|node| words_of(page, *node))
                        .flat_map(|w| own(w, 0..w.char_count()))
                        .collect();
                    (Target::Elements(page, nodes), one(all))
                }
                None => (
                    Target::Document,
                    Some(document.language().map(str::to_owned)),
                ),
            }
        };
        let detect = self.proof.service.borrow().detects();
        self.proof.service.borrow_mut().failed = None;
        self.proof.menu = None;
        self.proof.arrived = None;
        self.proof.dialog = Some(LanguageDialog::new(
            target,
            status.languages,
            set,
            (base, app),
            detect,
        ));
    }

    /// «Idioma de revisión», while it is open.
    pub(super) fn language_dialog(
        &mut self,
        ctx: &egui::Context,
        theme: &Theme,
        texts: &Texts,
        asked: &mut Asked,
    ) {
        let Some(dialog) = self.proof.dialog.as_mut() else {
            return;
        };
        let arrived = self.proof.arrived.take();
        let answer = dialog.show(
            ctx,
            (theme, texts),
            &mut self.proof.service.borrow_mut(),
            arrived.as_deref(),
        );
        if answer == Answer::Open {
            return;
        }
        self.proof.dialog = None;
        if let Answer::Apply(choice) = answer {
            asked.language = Some(choice);
        }
        // Back to the text, with the same letters chosen.
        if let Some((_, _, range)) = self.written_range()
            && let Some(editing) = self.editing.as_mut()
        {
            editing.selection = Some(range);
            self.proof.back = 3;
        }
    }

    /// The next mark of the document, its text open with the words chosen.
    /// The text to start writing in, when it is not the one open.
    pub(super) fn next_mistake(
        &mut self,
        document: &Document,
        now: f64,
    ) -> Option<(PageId, NodeId, Range<usize>)> {
        self.proof.menu = None;
        let from = self
            .written_range()
            .map(|(page, node, range)| (page, node, range.end))
            .or_else(|| self.selected.single().map(|(page, node)| (page, node, 0)));
        let found = self.proof.next(document, from);
        self.proof.done = found.is_none().then_some(now);
        let (page, _, range) = found.as_ref()?;
        self.proof.open_at = Some(range.start);
        if self.active != Some(*page) {
            self.scroll_to = Some(*page);
            self.active = Some(*page);
        }
        found
    }

    /// Commands that are one undo step of their own inside a writing.
    fn own_step(&mut self, engine: &mut Gafira, commands: Vec<Box<dyn Command>>) {
        if commands.is_empty() {
            return;
        }
        let writing = self.editing.as_ref().is_some_and(|e| e.gesture.is_some());
        if writing && let Err(error) = engine.edit().end_gesture() {
            eprintln!("write: {error}");
        }
        let step = Transaction::new(MessageKey("edit.write"), commands);
        if let Err(error) = engine.edit().execute(Box::new(step)) {
            eprintln!("write: {error}");
        }
        if let Some(editing) = self.editing.as_mut() {
            editing.gesture = engine.edit().begin_gesture().ok();
        }
    }

    /// Puts `words` in place of the letters in `range` of the text being
    /// written, in their look and language, and leaves the caret after them.
    pub(super) fn fix_words(&mut self, engine: &mut Gafira, range: &Range<usize>, words: &str) {
        let Some((page, node)) = self.editing.as_ref().map(|e| (e.page, e.node)) else {
            return;
        };
        let Some(document) = engine.edit().document() else {
            return;
        };
        let Some(on) = document.page(page) else {
            return;
        };
        let Some(found) = on.node(node) else {
            return;
        };
        let Some(content) =
            spell::text_of(&found.kind).map(|w| w.with_replaced(range.clone(), words))
        else {
            return;
        };
        let end = range.start + words.chars().count();
        let plain = content.plain_text();
        let commands = match &found.kind {
            NodeKind::Text(text) => {
                let room = canvas::text_room(on, document.dpi());
                let (sizing, placement) =
                    boxed(text, &content, &found.base.placement, None, room, false);
                text_commands((page, node), text, content, sizing, placement, None)
            }
            kind => spell::with_text(kind, content)
                .map(|p| Box::new(SetProperty::new(page, vec![node], p, None)) as Box<dyn Command>)
                .into_iter()
                .collect(),
        };
        self.own_step(engine, commands);
        if let Some(editing) = self.editing.as_mut() {
            editing.words = plain;
            editing.selection = Some(end..end);
            editing.focused = false;
        }
        self.caret = Some((page, node, end..end));
    }

    /// Sets the language «Idioma de revisión» chose, one undo step.
    pub(super) fn set_language(&mut self, engine: &mut Gafira, choice: &Choice) {
        let Some(document) = engine.edit().document() else {
            return;
        };
        let tag = choice.language.clone();
        let of = |page: PageId, node: NodeId, range: Option<Range<usize>>| {
            let kind = &document.page(page)?.node(node)?.kind;
            let mut words = spell::text_of(kind)?.clone();
            let range = range.unwrap_or(0..words.char_count());
            words.set_language(range, tag.as_deref());
            let property = spell::with_text(kind, words)?;
            let command = SetProperty::new(page, vec![node], property, None);
            Some(Box::new(command) as Box<dyn Command>)
        };
        let commands: Vec<Box<dyn Command>> = match &choice.target {
            Target::Next(_, node, at) => {
                self.proof.typing = Some((*node, *at, tag));
                return;
            }
            Target::Letters(page, node, range) => {
                of(*page, *node, Some(range.clone())).into_iter().collect()
            }
            Target::Elements(page, nodes) => {
                nodes.iter().filter_map(|n| of(*page, *n, None)).collect()
            }
            Target::Document => {
                vec![Box::new(SetProperty::document(
                    Property::Language(tag),
                    None,
                ))]
            }
        };
        self.own_step(engine, commands);
    }
}

/// The way the box of `text` grows and where it is once its words are
/// `content` (specs 061, 095, 167). `height` is the one of the words laid
/// out on screen, for a text drawn that way; `pasted` whether they came all
/// at once.
pub(super) fn boxed(
    text: &gafira_doc::TextNode,
    content: &Words,
    placement: &Placement,
    height: Option<f64>,
    room: Option<(f64, f64)>,
    pasted: bool,
) -> (gafira_doc::TextSizing, Placement) {
    use gafira_doc::TextSizing;
    // On a path the box is made to fit once written (spec 171).
    if text.path.is_some() {
        return (text.sizing, *placement);
    }
    let mut next = text.clone();
    next.content = content.clone();
    // A text drawn from its outline (its own spacing, line height, several
    // styles…) is measured as it is drawn, so the box is as tall while
    // written as when left.
    let height = if height.is_none() || (next.styled() && next.curve == 0.0) {
        canvas::curved_height(&next, placement.w, placement.h).or(height)
    } else {
        height
    };
    let mut fitted = height
        .and_then(|h| canvas::text_fit(text.sizing, placement, h))
        .unwrap_or(*placement);
    // A box that grows sideways follows its widest line as it is written.
    if text.sizing != TextSizing::AutoWidth {
        return (text.sizing, fitted);
    }
    let natural =
        canvas::natural_width(&next).unwrap_or_else(|| crate::textbox::min_width(&next.content));
    // Up to the width of a paragraph; written on, up to the one of the page.
    // A line on a curve stays one.
    let limit = room.filter(|_| text.curve == 0.0).and_then(|(_, room)| {
        let style = content.first_style()?;
        if pasted {
            Some(canvas::paragraph_width(room, style).max(placement.w))
        } else {
            (placement.w <= room).then_some(room)
        }
    });
    if let (Some(limit), Some(room)) = (limit, room)
        && natural > limit
    {
        let (paragraph, height) = canvas::as_paragraph(&next, limit);
        let mut wide = canvas::text_width_fit(text.align, &fitted, limit).unwrap_or(fitted);
        wide.h = height;
        if wide.rotation_deg == 0.0 {
            wide.x = canvas::kept_in(wide.x, wide.w, room);
        }
        return (paragraph.sizing, wide);
    }
    if let Some(wide) = canvas::text_width_fit(text.align, &fitted, natural) {
        fitted = wide;
    }
    (text.sizing, fitted)
}

/// The words, the way it grows and the box of a text, in one step.
pub(super) fn text_commands(
    (page, node): (PageId, NodeId),
    text: &gafira_doc::TextNode,
    content: Words,
    sizing: gafira_doc::TextSizing,
    placement: Placement,
    gesture: Option<GestureId>,
) -> Vec<Box<dyn Command>> {
    let set = |property| {
        Box::new(SetProperty::new(page, vec![node], property, gesture)) as Box<dyn Command>
    };
    let mut commands = vec![set(Property::TextContent(content))];
    if sizing != text.sizing {
        commands.push(set(Property::TextSizing(sizing)));
    }
    commands.push(set(Property::Placement(placement)));
    commands
}

#[cfg(test)]
mod tests {
    use super::*;

    // S167-20: the fix of a space or a mark reads with the words around it.
    #[test]
    fn s167_20_a_mark_reads_with_its_words() {
        let mut spelling = Spelling::default();
        let theme = Theme::new(gafira_theme::ThemeTokens::embedded().expect("tokens"));
        let mut shown = |text: &str| -> Vec<Option<String>> {
            let words = Words::plain(text, &text_style(&theme, canvas::TextPreset::Body));
            let review = spelling.review(&words, Some("es"), "es");
            review
                .marks
                .iter()
                .map(|mark| around(&words, mark))
                .collect()
        };
        let some = |text: &str| vec![Some(text.to_owned())];
        assert_eq!(shown("Este viernes , con todo"), some("viernes, con"));
        assert_eq!(shown("Hola  mundo"), some("Hola mundo"));
        assert_eq!(shown("Es el final ."), some("final."));
        assert_eq!(shown("Es para para ti"), [None]);
    }
}
