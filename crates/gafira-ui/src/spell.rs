//! The spell checker of the texts (specs 116 and 167): the language of each
//! piece of text, what its dictionary and the rules of punctuation find in
//! it, the dictionaries downloaded and the words the person added.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::{Arc, OnceLock, mpsc};

use egui::Pos2;
use gafira_doc::{NO_LANGUAGE, NodeKind, RichText};
use gafira_ports::dictionaries::{DictionaryStore, SpellPrefs};
use gafira_ports::i18n::Locale;
use gafira_ports::update::{Progress, ReleaseFile, UpdateError};
use gafira_spell::catalog::{self, Entry};
use gafira_spell::{Language, Speller, rules};

/// The language of the interface, which texts take when nothing else says.
pub(crate) fn of_the_app(locale: Locale) -> &'static str {
    match locale {
        Locale::Es => "es",
        Locale::En => "en-US",
    }
}

/// The name of `tag` in the language of the interface.
pub(crate) fn name(tag: &str, locale: Locale) -> String {
    catalog::find(tag).map_or_else(|| tag.to_owned(), |entry| name_of(entry, locale).to_owned())
}

pub(crate) fn name_of(entry: &Entry, locale: Locale) -> &'static str {
    match locale {
        Locale::Es => entry.es,
        Locale::En => entry.en,
    }
}

/// The tag of the catalogue for `tag`; one it lacks stays as it is.
fn known(tag: &str) -> String {
    catalog::find(tag).map_or(tag, |entry| entry.tag).to_owned()
}

/// The dictionaries inside Gafira, each read once on first use.
fn inside(tag: &str) -> Option<Option<Arc<Speller>>> {
    static SPANISH: OnceLock<Option<Arc<Speller>>> = OnceLock::new();
    static ENGLISH: OnceLock<Option<Arc<Speller>>> = OnceLock::new();
    let (cell, language) = match tag {
        "es" => (&SPANISH, Language::Spanish),
        "en-US" => (&ENGLISH, Language::English),
        _ => return None,
    };
    let read = || match Speller::new(language) {
        Ok(speller) => Some(Arc::new(speller)),
        Err(error) => {
            eprintln!("spell: {error}");
            None
        }
    };
    Some(cell.get_or_init(read).clone())
}

static READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Reads the dictionaries inside Gafira apart, so no first text waits.
pub(crate) fn read_apart(ctx: &egui::Context) {
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let _ = (inside("es"), inside("en-US"));
        READY.store(true, std::sync::atomic::Ordering::Release);
        ctx.request_repaint();
    });
}

/// What is wrong with a piece of a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Problem {
    /// The dictionary does not know the word.
    Unknown,
    /// Punctuation or a common mistake, and what goes in its place.
    Rule(rules::Kind, String),
}

/// A piece of a text to look at, by its characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mark {
    pub(crate) range: Range<usize>,
    pub(crate) words: String,
    /// The language it was checked in.
    pub(crate) language: String,
    pub(crate) problem: Problem,
    /// Which one it is of the same words in the text, from 0.
    pub(crate) nth: usize,
}

/// What a text has to look at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Review {
    /// The language of the pieces without one of their own.
    pub(crate) inherited: String,
    pub(crate) marks: Vec<Mark>,
    /// The languages without a dictionary here: their words are not marked.
    pub(crate) missing: Vec<String>,
}

struct Download {
    tag: String,
    size: u64,
    first: u64,
    progress: Arc<Progress>,
    done: mpsc::Receiver<Result<(), UpdateError>>,
}

/// The dictionaries and what the person chose, one for every project open.
pub(crate) struct Spelling {
    store: Option<Arc<dyn DictionaryStore>>,
    prefs: SpellPrefs,
    installed: Vec<String>,
    read: BTreeMap<String, Option<Arc<Speller>>>,
    download: Option<Download>,
    /// The download that failed last, and why.
    pub(crate) failed: Option<(String, UpdateError)>,
    /// Goes up with every change that may change what is marked.
    pub(crate) version: u64,
}

impl Default for Spelling {
    fn default() -> Self {
        Self::new(None)
    }
}

impl Spelling {
    pub(crate) fn new(store: Option<Arc<dyn DictionaryStore>>) -> Self {
        Self {
            prefs: store.as_ref().map(|s| s.prefs()).unwrap_or_default(),
            installed: store.as_ref().map(|s| s.installed()).unwrap_or_default(),
            store,
            read: BTreeMap::new(),
            download: None,
            failed: None,
            version: 0,
        }
    }

    /// Whether there is a dictionary of `tag` here.
    pub(crate) fn has(&self, tag: &str) -> bool {
        let tag = known(tag);
        matches!(tag.as_str(), "es" | "en-US") || self.installed.contains(&tag)
    }

    /// Whether dictionaries can be downloaded.
    pub(crate) fn can_download(&self) -> bool {
        self.store.is_some()
    }

    /// Whether the dictionaries inside Gafira are read, so checking a whole
    /// document waits for nothing. Without a store (a test) they are read
    /// when first used.
    pub(crate) fn ready(&self) -> bool {
        self.store.is_none() || READY.load(std::sync::atomic::Ordering::Acquire)
    }

    fn speller(&mut self, tag: &str) -> Option<Arc<Speller>> {
        if let Some(found) = inside(tag) {
            return found;
        }
        if !self.has(tag) {
            return None;
        }
        if let Some(found) = self.read.get(tag) {
            return found.clone();
        }
        let found = self
            .store
            .as_ref()
            .and_then(|store| store.read(tag))
            .and_then(|(aff, dic)| match Speller::from_files(&aff, &dic) {
                Ok(speller) => Some(Arc::new(speller)),
                Err(error) => {
                    eprintln!("spell {tag}: {error}");
                    None
                }
            });
        self.read.insert(tag.to_owned(), found.clone());
        found
    }

    pub(crate) fn suggestions(&mut self, mark: &Mark) -> Vec<String> {
        match &mark.problem {
            Problem::Rule(_, fix) => vec![fix.clone()],
            Problem::Unknown => self
                .speller(&mark.language)
                .map(|s| s.suggestions(&mark.words, SPELLINGS))
                .unwrap_or_default(),
        }
    }

    pub(crate) fn detects(&self) -> bool {
        self.prefs.detect
    }

    pub(crate) fn set_detect(&mut self, on: bool) {
        if self.prefs.detect != on {
            self.prefs.detect = on;
            self.keep();
        }
    }

    /// Adds `word` to the words of the person in the language of `tag`, all
    /// its varieties together.
    pub(crate) fn add_word(&mut self, tag: &str, word: &str) {
        self.prefs
            .words
            .entry(catalog::base(tag).to_owned())
            .or_default()
            .insert(word.to_lowercase());
        self.keep();
    }

    fn keep(&mut self) {
        self.version += 1;
        if let Some(Err(error)) = self.store.as_ref().map(|s| s.set_prefs(&self.prefs)) {
            eprintln!("spelling preferences: {error}");
        }
    }

    fn added(&self, tag: &str, word: &str) -> bool {
        self.prefs
            .words
            .get(catalog::base(tag))
            .is_some_and(|words| words.contains(&word.to_lowercase()))
    }

    /// The language the pieces of `text` without one of their own are checked
    /// in: the one of the document, or the one they are written in when it is
    /// clear, or the one of the app.
    pub(crate) fn inherited(
        &mut self,
        text: &RichText,
        document: Option<&str>,
        app: &str,
    ) -> String {
        if let Some(tag) = document {
            return known(tag);
        }
        if !self.prefs.detect {
            return known(app);
        }
        let words = text.plain_text();
        let chars: Vec<char> = words.chars().collect();
        // Only the words without a language of their own tell it.
        let free: String = text
            .languages(0..chars.len())
            .into_iter()
            .filter(|(_, tag)| tag.is_none())
            .flat_map(|(range, _)| chars[range].iter().copied().chain([' ']))
            .collect();
        let share = |this: &mut Self, tag: &str| {
            this.speller(tag)
                .map_or((0, 0), |s| gafira_spell::knows(&s, &free))
        };
        let (known_here, all) = share(self, app);
        // Few words tell nothing, and most of them known is enough.
        if all < 3 || known_here * 10 >= all * 6 {
            return known(app);
        }
        let others: Vec<String> = ["es", "en-US"]
            .into_iter()
            .map(str::to_owned)
            .chain(self.installed.iter().cloned())
            .filter(|tag| catalog::base(tag) != catalog::base(app))
            .collect();
        let mut best = (known_here, known(app));
        for tag in others {
            let (count, _) = share(self, &tag);
            if count > best.0 && count * 10 >= all * 7 {
                best = (count, tag);
            }
        }
        best.1
    }

    /// What `text` has to look at: the words its dictionaries do not know and
    /// what the rules find, in order.
    pub(crate) fn review(&mut self, text: &RichText, document: Option<&str>, app: &str) -> Review {
        let words = text.plain_text();
        let chars: Vec<char> = words.chars().collect();
        let inherited = self.inherited(text, document, app);
        let pieces: Vec<(Range<usize>, String)> = text
            .languages(0..chars.len())
            .into_iter()
            .map(|(range, tag)| (range, tag.map_or_else(|| inherited.clone(), known)))
            .collect();
        let language_at = |at: usize| {
            pieces
                .iter()
                .find(|(range, _)| range.contains(&at))
                .map(|(_, tag)| tag.as_str())
        };
        let mut out = Review {
            inherited: inherited.clone(),
            ..Review::default()
        };
        let of = |range: &Range<usize>| -> String { chars[range.clone()].iter().collect() };
        for range in gafira_spell::words(&words) {
            let Some(tag) = language_at(range.start).filter(|tag| *tag != NO_LANGUAGE) else {
                continue;
            };
            let Some(speller) = self.speller(tag) else {
                if !out.missing.iter().any(|m| m == tag) {
                    out.missing.push(tag.to_owned());
                }
                continue;
            };
            let word = of(&range);
            if !speller.check(&word) && !self.added(tag, &word) {
                out.marks.push(Mark {
                    range,
                    words: word,
                    language: tag.to_owned(),
                    problem: Problem::Unknown,
                    nth: 0,
                });
            }
        }
        let mut tags: Vec<&str> = pieces.iter().map(|(_, tag)| tag.as_str()).collect();
        tags.sort_unstable();
        tags.dedup();
        for tag in tags.into_iter().filter(|tag| *tag != NO_LANGUAGE) {
            for found in rules::check(&words, tag) {
                let last = found.range.end.saturating_sub(1).max(found.range.start);
                let its =
                    language_at(found.range.start) == Some(tag) && language_at(last) == Some(tag);
                let over = out.marks.iter().any(|mark| {
                    mark.problem == Problem::Unknown
                        && mark.range.start < found.range.end
                        && found.range.start < mark.range.end
                });
                if its && !over {
                    out.marks.push(Mark {
                        words: of(&found.range),
                        range: found.range,
                        language: tag.to_owned(),
                        problem: Problem::Rule(found.kind, found.fix),
                        nth: 0,
                    });
                }
            }
        }
        out.marks.sort_by_key(|mark| mark.range.start);
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for mark in &mut out.marks {
            let count = seen.entry(mark.words.clone()).or_default();
            mark.nth = *count;
            *count += 1;
        }
        out
    }

    /// Starts the download of `entry`, unless one is under way.
    pub(crate) fn install(&mut self, ctx: &egui::Context, entry: &'static Entry) {
        let (Some(store), Some(files), None) = (self.store.clone(), entry.files, &self.download)
        else {
            return;
        };
        self.failed = None;
        let progress = Arc::new(Progress::new());
        let (send, done) = mpsc::channel();
        let (shared, waker) = (Arc::clone(&progress), ctx.clone());
        std::thread::spawn(move || {
            let files = files.map(|file| ReleaseFile {
                name: file.url.rsplit('/').next().unwrap_or_default().to_owned(),
                url: file.url.to_owned(),
                size: file.size,
                sha256: file.sha256.to_owned(),
            });
            let _ = send.send(store.install(entry.tag, &files, &shared));
            waker.request_repaint();
        });
        self.download = Some(Download {
            tag: entry.tag.to_owned(),
            size: entry.size(),
            first: files[0].size,
            progress,
            done,
        });
    }

    /// The language being downloaded and how much of it there is, 0 to 1.
    pub(crate) fn downloading(&self) -> Option<(&str, f32)> {
        let download = self.download.as_ref()?;
        let (done, total) = download.progress.bytes();
        // The rules come first, then the words.
        let before = if total == download.first || total == 0 {
            0
        } else {
            download.first
        };
        let share = (before + done) as f64 / download.size.max(1) as f64;
        Some((&download.tag, share.clamp(0.0, 1.0) as f32))
    }

    pub(crate) fn cancel(&self) {
        if let Some(download) = &self.download {
            download.progress.cancel();
        }
    }

    /// Takes the download that ended; the language that is ready then.
    pub(crate) fn pump(&mut self, ctx: &egui::Context) -> Option<String> {
        let download = self.download.as_ref()?;
        let result = match download.done.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
                return None;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                Err(UpdateError::Failed("the download stopped".to_owned()))
            }
        };
        let tag = self.download.take()?.tag;
        self.version += 1;
        if let Some(store) = &self.store {
            self.installed = store.installed();
        }
        self.read.remove(&tag);
        match result {
            Ok(()) => Some(tag),
            Err(UpdateError::Cancelled) => None,
            Err(error) => {
                eprintln!("dictionary {tag}: {error}");
                self.failed = Some((tag, error));
                None
            }
        }
    }
}

/// The languages of the characters of `text` in `range`, each once, in
/// reading order; the pieces without one are in `inherited`.
pub(crate) fn languages(text: &RichText, range: Range<usize>, inherited: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (_, tag) in text.languages(range) {
        let tag = tag.map_or_else(|| inherited.to_owned(), known);
        if !out.contains(&tag) {
            out.push(tag);
        }
    }
    if out.is_empty() {
        out.push(inherited.to_owned());
    }
    out
}

/// The words of an element that are checked: a text, the words inside a shape
/// or the ones on a line.
pub(crate) fn text_of(kind: &NodeKind) -> Option<&RichText> {
    match kind {
        NodeKind::Text(text) => Some(&text.content),
        NodeKind::Shape(shape) => shape.text.as_ref().map(|text| &text.content),
        NodeKind::Line(line) => line.label.as_ref().map(|text| &text.content),
        _ => None,
    }
}

/// The change that leaves `content` as the words of an element.
pub(crate) fn with_text(kind: &NodeKind, content: RichText) -> Option<gafira_edit::Property> {
    use gafira_edit::Property;
    match kind {
        NodeKind::Text(_) => Some(Property::TextContent(content)),
        NodeKind::Shape(shape) => {
            let mut text = shape.text.clone()?;
            text.content = content;
            Some(Property::ShapeText(Some(text)))
        }
        NodeKind::Line(line) => {
            let mut line = line.clone();
            line.label.as_mut()?.content = content;
            Some(Property::Line(Box::new(line)))
        }
        _ => None,
    }
}

/// How many spellings the menu offers.
pub(crate) const SPELLINGS: usize = 5;

/// The wavy line under a word from `from` to `to` on one row: up and down
/// by `height` every `step` px.
pub(crate) fn wave(from: Pos2, to: Pos2, height: f32, step: f32) -> Vec<Pos2> {
    let mut points = vec![from];
    if step <= 0.0 || to.x <= from.x {
        points.push(to);
        return points;
    }
    let mut x = from.x;
    let mut up = true;
    while x + step < to.x {
        x += step;
        let y = if up { from.y - height } else { from.y };
        points.push(Pos2::new(x, y));
        up = !up;
    }
    points.push(Pos2::new(to.x, if up { from.y - height } else { from.y }));
    points
}

/// The rows of `galley` the chars at `range` lie on, as underline ends in
/// galley coordinates: one segment per row a wrapped word spans.
pub(crate) fn underlines(galley: &egui::Galley, range: Range<usize>) -> Vec<(Pos2, Pos2)> {
    let at = |i: usize| galley.pos_from_cursor(egui::text::CCursor::new(i));
    let mut out: Vec<(Pos2, Pos2)> = Vec::new();
    for i in range {
        let (a, b) = (at(i), at(i + 1));
        // A char at the end of a row: the next one starts the next row.
        if (a.max.y - b.max.y).abs() > 0.5 {
            continue;
        }
        let y = a.max.y;
        match out.last_mut() {
            Some((_, end)) if (end.y - y).abs() <= 0.5 && (end.x - a.min.x).abs() <= 0.5 => {
                end.x = b.min.x;
            }
            _ => out.push((Pos2::new(a.min.x, y), Pos2::new(b.min.x, y))),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(words: &str) -> RichText {
        RichText::plain(
            words,
            &gafira_doc::SpanStyle {
                font: "Inter".to_owned(),
                size: 24.0,
                color: gafira_color::Color::Srgb(gafira_color::Rgba::new(0.0, 0.0, 0.0, 1.0)),
                bold: false,
                italic: false,
                gradient: None,
            },
        )
    }

    fn marked(review: &Review) -> Vec<(&str, &str)> {
        review
            .marks
            .iter()
            .map(|m| (m.words.as_str(), m.language.as_str()))
            .collect()
    }

    // S116-05: the wavy line runs from one end to the other, up and down.
    #[test]
    fn s116_05_the_wave_spans_the_word() {
        let points = wave(Pos2::new(0.0, 10.0), Pos2::new(10.0, 10.0), 2.0, 3.0);
        assert_eq!(points.first(), Some(&Pos2::new(0.0, 10.0)));
        assert_eq!(points.last().map(|p| p.x), Some(10.0));
        assert!(points.iter().any(|p| p.y == 8.0) && points.iter().all(|p| p.y >= 8.0));
        assert!(points.windows(2).all(|w| w[0].x <= w[1].x));
        assert_eq!(wave(Pos2::ZERO, Pos2::ZERO, 2.0, 3.0).len(), 2);
    }

    // I01: a phrase in English inside a Spanish text is checked in English,
    // and only it; one not checked marks nothing.
    #[test]
    fn s167_08_each_piece_in_its_language() {
        let mut spelling = Spelling::default();
        let mut words = text("La nueva Summer collection llega hoy a la tienda");
        let before = spelling.review(&words, None, "es");
        assert_eq!(marked(&before), [("Summer", "es"), ("collection", "es")]);
        words.set_language(9..26, Some("en-US"));
        assert!(spelling.review(&words, None, "es").marks.is_empty());
        assert_eq!(languages(&words, 0..48, "es"), ["es", "en-US"]);
        assert_eq!(languages(&words, 9..26, "es"), ["en-US"]);
        let mut none = text("xyzt qwrt");
        none.set_language(0..9, Some(NO_LANGUAGE));
        assert!(spelling.review(&none, None, "es").marks.is_empty());
    }

    // S167-09: the language set wins over the one of the document, that one
    // over what the words look like, and it over the one of the app.
    #[test]
    fn s167_09_where_a_language_comes_from() {
        let mut spelling = Spelling::default();
        let english = text("Welcome to our big summer sale");
        assert_eq!(spelling.inherited(&english, None, "es"), "en-US");
        assert_eq!(spelling.inherited(&english, Some("es"), "es"), "es");
        assert_eq!(
            spelling.inherited(&text("Gran sale"), None, "es"),
            "es",
            "few words"
        );
        assert_eq!(
            spelling.inherited(&text("Xaq zzq wwq kkq"), None, "es"),
            "es"
        );
        spelling.set_detect(false);
        assert_eq!(spelling.inherited(&english, None, "es"), "es");
        let mut own = english.clone();
        own.set_language(0..30, Some("en"));
        assert_eq!(languages(&own, 0..30, "es"), ["en-US"]);
    }

    // S167-10: without its dictionary a language marks no word and says so.
    #[test]
    fn s167_10_a_language_without_a_dictionary() {
        let mut spelling = Spelling::default();
        let mut words = text("Bonjour à tous");
        words.set_language(0..14, Some("fr"));
        let review = spelling.review(&words, None, "es");
        assert_eq!(
            (review.marks.len(), review.missing),
            (0, vec!["fr".to_owned()])
        );
        assert!(!spelling.has("fr") && spelling.has("en") && spelling.has("es-ES"));
    }

    // S167-11: a word added is right in every variety of its language, in
    // any case, and not in another language.
    #[test]
    fn s167_11_the_words_of_the_person() {
        let mut spelling = Spelling::default();
        let words = text("Gafira diseña");
        assert_eq!(
            marked(&spelling.review(&words, None, "es")),
            [("Gafira", "es")]
        );
        let version = spelling.version;
        spelling.add_word("es-CO", "Gafira");
        assert!(spelling.version > version, "checked again");
        assert!(spelling.review(&words, None, "es").marks.is_empty());
        assert_eq!(
            spelling
                .review(&text("Gafira"), Some("en"), "es")
                .marks
                .len(),
            1
        );
    }

    // S167-12: words and rules together, in order; the same words apart are
    // told by their number.
    #[test]
    fn s167_12_words_and_rules_in_order() {
        let mut spelling = Spelling::default();
        let review = spelling.review(&text("Hola  munod, munod para para ti"), None, "es");
        let found: Vec<(&str, usize)> = review
            .marks
            .iter()
            .map(|m| (m.words.as_str(), m.nth))
            .collect();
        assert_eq!(
            found,
            [("  ", 0), ("munod", 0), ("munod", 1), ("para para", 0)]
        );
        assert_eq!(spelling.suggestions(&review.marks[3]), ["para"]);
        assert!(
            spelling
                .suggestions(&review.marks[1])
                .contains(&"mundo".to_owned())
        );
    }
}
