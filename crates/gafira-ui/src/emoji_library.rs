//! Elementos → Emojis (spec 165): every emoji of Unicode in colour, from Noto Emoji
//! (Apache-2.0), by group with a search in Spanish and English and a skin tone. A click
//! adds one to the page as a picture without background; a drag drops it.
//!
//! The set is `assets/emoji/noto/`, made by `tools/gen_noto_emoji.py`: the index is read
//! the first time the panel opens and each drawing when it is shown.

use std::collections::BTreeMap;
use std::io::Read;
use std::sync::OnceLock;

use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use serde::Deserialize;

use crate::charts::plain;
use crate::icon_library::dynamic;
use crate::style::Theme;
use crate::text::Texts;

const INDEX: &[u8] = include_bytes!("../../../assets/emoji/noto/emoji.json.gz");
const DRAWINGS: &[u8] = include_bytes!("../../../assets/emoji/noto/emoji.bin");

/// The emojis of a group shown before «Ver todo».
const PREVIEW: usize = 18;
/// The most emojis a search shows.
const RESULTS: usize = 180;
/// New drawings made in one frame, so scrolling stays smooth.
const PER_FRAME: usize = 10;
/// The side of a picture of the panel, in px.
const TILE: f32 = 80.0;
/// The side of an emoji placed on a page, in px: enough for print.
const PLACED: f32 = 1024.0;
/// The five skin tones of Unicode, as the panel shows them after the yellow one.
const TONES: [Color32; 6] = [
    Color32::from_rgb(0xFF, 0xC8, 0x3D),
    Color32::from_rgb(0xF9, 0xDD, 0xBD),
    Color32::from_rgb(0xE6, 0xBE, 0x92),
    Color32::from_rgb(0xC6, 0x91, 0x64),
    Color32::from_rgb(0xA0, 0x6B, 0x45),
    Color32::from_rgb(0x5C, 0x44, 0x37),
];

/// Text, group, Spanish and English name, Spanish and English words, where its drawings
/// are and how long, and its skin tones: the text and the digits 1–5 of each.
type Row = (
    String,
    usize,
    String,
    String,
    String,
    String,
    usize,
    usize,
    Vec<(String, String)>,
);

#[derive(Deserialize)]
struct Raw {
    groups: Vec<String>,
    emojis: Vec<Row>,
}

pub(crate) struct Emoji {
    pub(crate) text: String,
    pub(crate) group: usize,
    es: String,
    en: String,
    /// Names, then all its words, ready to search in.
    names: String,
    words: String,
    at: std::ops::Range<usize>,
    /// The digits of each skin tone, in the order of their drawings.
    pub(crate) tones: Vec<String>,
}

pub(crate) struct Library {
    pub(crate) groups: usize,
    pub(crate) emojis: Vec<Emoji>,
}

/// The set, read once.
pub(crate) fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        let mut json = Vec::new();
        let raw = flate2::read::GzDecoder::new(INDEX)
            .read_to_end(&mut json)
            .ok()
            .and_then(|_| serde_json::from_slice::<Raw>(&json).ok());
        let raw = raw.unwrap_or(Raw {
            groups: Vec::new(),
            emojis: Vec::new(),
        });
        let emojis = raw.emojis.into_iter().map(
            |(text, group, es, en, es_words, en_words, start, len, tones)| Emoji {
                names: folded(&format!(" {es} {en}")),
                words: folded(&format!(" {es} {en} {es_words} {en_words}")),
                at: start..start.saturating_add(len),
                tones: tones.into_iter().map(|(_, digits)| digits).collect(),
                text,
                group,
                es,
                en,
            },
        );
        Library {
            groups: raw.groups.len(),
            emojis: emojis.collect(),
        }
    })
}

/// Lower case without accents, so «corazon» finds «corazón».
pub(crate) fn folded(text: &str) -> String {
    crate::colors::plain(&format!(" {text}"))
        .split(|c: char| !(c.is_alphanumeric()))
        .filter(|w| !w.is_empty())
        .fold(String::new(), |all, word| all + " " + word)
}

/// How well something answers a search, from its folded names and words: 0 a name starts
/// with all that is written, 1 every word is in its names, 2 in its keywords; `None` when
/// some word is nowhere. A word matches from its start.
pub(crate) fn rank(names: &str, words: &str, query: &str) -> Option<u8> {
    let starts = |place: &str| query.split(' ').all(|w| place.contains(&format!(" {w}")));
    let query = query.trim();
    if names.starts_with(&format!(" {query}")) {
        Some(0)
    } else if starts(names) {
        Some(1)
    } else {
        starts(words).then_some(2)
    }
}

/// The indices of the emojis that answer `query`, the best ones first.
pub(crate) fn search(lib: &Library, query: &str) -> Vec<usize> {
    let word = folded(query);
    let mut found: Vec<(u8, usize)> = lib
        .emojis
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            // An emoji written or pasted finds itself.
            if word.is_empty() {
                let same = |t: &str| t.trim().replace('\u{fe0f}', "");
                return (same(&e.text) == same(query)).then_some((0, i));
            }
            rank(&e.names, &e.words, &word).map(|r| (r, i))
        })
        .collect();
    found.sort_unstable();
    found.into_iter().map(|(_, i)| i).collect()
}

impl Emoji {
    pub(crate) fn name(&self, texts: &Texts) -> &str {
        if texts.locale == gafira_ports::i18n::Locale::Es {
            &self.es
        } else {
            &self.en
        }
    }

    /// The drawing `tone` for a skin tone of 1 to 5; its own (0) when it has none.
    pub(crate) fn toned(&self, tone: u8) -> usize {
        self.tones
            .iter()
            .position(|t| tone > 0 && t.bytes().all(|b| b == b'0' + tone))
            .map_or(0, |i| i + 1)
    }

    /// The SVG of drawing `which`: 0 its own, then one per skin tone.
    pub(crate) fn svg(&self, which: usize) -> Option<Vec<u8>> {
        let packed = DRAWINGS.get(self.at.clone())?;
        let mut all = Vec::new();
        flate2::read::ZlibDecoder::new(packed)
            .read_to_end(&mut all)
            .ok()?;
        all.split(|b| *b == 0).nth(which).map(<[u8]>::to_vec)
    }

    /// Drawing `which` as a PNG for a page, and its size.
    pub(crate) fn png(&self, which: usize) -> Option<(Vec<u8>, (u32, u32))> {
        let (rgba, w, h) = gafira_io_vector::svg_thumbnail(&self.svg(which)?, PLACED).ok()?;
        let mut png = Vec::new();
        image::RgbaImage::from_raw(w, h, rgba)?
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .ok()?;
        Some((png, (w, h)))
    }
}

/// The emoji chosen: its index, its drawing, and where it was dropped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Picked {
    pub(crate) emoji: usize,
    pub(crate) drawing: usize,
    pub(crate) at: Option<Pos2>,
}

/// The state of the panel.
#[derive(Default)]
pub(crate) struct EmojiPanel {
    query: String,
    open: Option<usize>,
    tone: u8,
    pictures: BTreeMap<(usize, usize), Option<egui::TextureHandle>>,
    drawn: usize,
}

impl EmojiPanel {
    /// The panel. `can_drop` tells whether a screen point is over a page.
    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        can_drop: &dyn Fn(Pos2) -> bool,
    ) -> Option<Picked> {
        let lib = library();
        self.drawn = 0;
        ui.add(crate::widgets::field(
            &mut self.query,
            plain(texts, "emoji.search"),
        ));
        ui.add_space(8.0);
        self.tones(ui, theme, texts);
        ui.add_space(8.0);
        let mut picked = None;
        egui::ScrollArea::vertical()
            .id_salt("emoji.library")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() - 12.0);
                let mut grid = |me: &mut Self, ui: &mut egui::Ui, items: &[usize]| {
                    if let Some(found) = me.grid(ui, (theme, texts), items, can_drop) {
                        picked = Some(found);
                    }
                };
                if !self.query.trim().is_empty() {
                    let mut found = search(lib, &self.query);
                    found.truncate(RESULTS);
                    if found.is_empty() {
                        ui.label(
                            RichText::new(plain(texts, "emoji.none"))
                                .font(theme.font("body-sm"))
                                .color(theme.c("text.secondary")),
                        );
                    }
                    grid(self, ui, &found);
                    return;
                }
                let of = |g: usize| -> Vec<usize> {
                    (0..lib.emojis.len())
                        .filter(|i| lib.emojis[*i].group == g)
                        .collect()
                };
                let name = |g: usize| texts.t(&dynamic(&format!("emoji.group_{g}")));
                if let Some(open) = self.open {
                    if back(ui, theme, &name(open)) {
                        self.open = None;
                    }
                    grid(self, ui, &of(open));
                    return;
                }
                for g in 0..lib.groups {
                    let items = of(g);
                    if section(ui, theme, &name(g), &plain(texts, "icons.see_all")) {
                        self.open = Some(g);
                    }
                    grid(self, ui, &items[..items.len().min(PREVIEW)]);
                    ui.add_space(10.0);
                }
            });
        if self.drawn >= PER_FRAME {
            ui.ctx().request_repaint();
        }
        picked
    }

    /// The skin tone for the emojis that take one.
    fn tones(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(
                RichText::new(plain(texts, "emoji.tone"))
                    .font(theme.font("caption"))
                    .color(theme.c("text.secondary")),
            );
            ui.add_space(4.0);
            for (tone, color) in (0u8..).zip(TONES) {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                let name = texts.t(&dynamic(&format!("emoji.tone_{tone}")));
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::WidgetType::RadioButton,
                        true,
                        self.tone == tone,
                        &name,
                    )
                });
                ui.painter().circle(
                    rect.center(),
                    8.0,
                    color,
                    Stroke::new(1.0, theme.c("border")),
                );
                if self.tone == tone || response.has_focus() {
                    ui.painter().circle_stroke(
                        rect.center(),
                        11.0,
                        Stroke::new(2.0, theme.c("focus.ring")),
                    );
                }
                if response.on_hover_text(name).clicked() {
                    self.tone = tone;
                }
            }
        });
    }

    fn grid(
        &mut self,
        ui: &mut egui::Ui,
        (theme, texts): (&Theme, &Texts),
        items: &[usize],
        can_drop: &dyn Fn(Pos2) -> bool,
    ) -> Option<Picked> {
        let lib = library();
        let mut picked = None;
        let columns = 6;
        let gap = 4.0;
        let side = ((ui.available_width() - gap * (columns as f32 - 1.0)) / columns as f32).floor();
        for row in items.chunks(columns) {
            // Rows out of sight only take their room.
            let place = Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), side));
            if !ui.is_rect_visible(place) {
                ui.allocate_space(Vec2::new(side, side));
                ui.add_space(gap - ui.spacing().item_spacing.y);
                continue;
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(gap);
                for &i in row {
                    let emoji = &lib.emojis[i];
                    let which = emoji.toned(self.tone);
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::splat(side), Sense::click_and_drag());
                    self.tile(ui, theme, rect, &response, (i, which));
                    let mut name = emoji.name(texts).to_owned();
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name)
                    });
                    if !emoji.tones.is_empty() {
                        name = format!("{name}\n{}", plain(texts, "emoji.more_tones"));
                    }
                    if !emoji.tones.is_empty() {
                        egui::Popup::context_menu(&response).show(|ui| {
                            if let Some(which) = self.variants(ui, theme, i) {
                                picked = Some(Picked {
                                    emoji: i,
                                    drawing: which,
                                    at: None,
                                });
                                ui.close();
                            }
                        });
                    }
                    let response = response.on_hover_text(name);
                    let pointer = ui.input(|input| input.pointer.latest_pos());
                    if let Some(p) = pointer
                        && response.dragged()
                        && let Some(texture) = self.picture(ui.ctx(), (i, which))
                    {
                        let ghost = ui.ctx().layer_painter(egui::LayerId::new(
                            egui::Order::Tooltip,
                            egui::Id::new("emoji.ghost"),
                        ));
                        let at = Rect::from_center_size(p, Vec2::splat(64.0));
                        ghost.image(texture, at, WHOLE, Color32::from_white_alpha(220));
                    }
                    let chosen = |at| Picked {
                        emoji: i,
                        drawing: which,
                        at,
                    };
                    if response.clicked() {
                        picked = Some(chosen(None));
                    }
                    if let Some(p) = pointer
                        && response.drag_stopped()
                        && can_drop(p)
                    {
                        picked = Some(chosen(Some(p)));
                    }
                }
            });
            ui.add_space(gap - ui.spacing().item_spacing.y);
        }
        picked
    }

    /// Every drawing of an emoji with skin tones, in a menu: the one chosen, if any.
    fn variants(&mut self, ui: &mut egui::Ui, theme: &Theme, i: usize) -> Option<usize> {
        let count = library().emojis[i].tones.len() + 1;
        let mut chosen = None;
        for from in (0..count).step_by(6) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(4.0);
                for which in from..count.min(from + 6) {
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::splat(44.0), Sense::click());
                    self.tile(ui, theme, rect, &response, (i, which));
                    if response.clicked() {
                        chosen = Some(which);
                    }
                }
            });
        }
        chosen
    }

    fn tile(
        &mut self,
        ui: &egui::Ui,
        theme: &Theme,
        rect: Rect,
        response: &egui::Response,
        which: (usize, usize),
    ) {
        if response.hovered() || response.dragged() || response.has_focus() {
            ui.painter()
                .rect_filled(rect, 8.0, theme.c("secondary.bg.hover"));
            ui.ctx().set_cursor_icon(if response.dragged() {
                egui::CursorIcon::Grabbing
            } else {
                egui::CursorIcon::PointingHand
            });
        }
        if let Some(texture) = self.picture(ui.ctx(), which) {
            let at = Rect::from_center_size(rect.center(), rect.size() * 0.8);
            ui.painter().image(texture, at, WHOLE, Color32::WHITE);
        }
    }

    /// The picture of a drawing; at most [`PER_FRAME`] new ones a frame.
    fn picture(
        &mut self,
        ctx: &egui::Context,
        (i, which): (usize, usize),
    ) -> Option<egui::TextureId> {
        if let Some(found) = self.pictures.get(&(i, which)) {
            return found.as_ref().map(egui::TextureHandle::id);
        }
        if self.drawn >= PER_FRAME {
            return None;
        }
        self.drawn += 1;
        let texture = library()
            .emojis
            .get(i)
            .and_then(|e| e.svg(which))
            .and_then(|svg| gafira_io_vector::svg_thumbnail(&svg, TILE).ok())
            .map(|(rgba, w, h)| {
                let image =
                    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                ctx.load_texture(
                    format!("emoji-{i}-{which}"),
                    image,
                    egui::TextureOptions::LINEAR,
                )
            });
        let id = texture.as_ref().map(egui::TextureHandle::id);
        self.pictures.insert((i, which), texture);
        id
    }
}

const WHOLE: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

/// The name of the open group, which goes back; whether it was clicked.
pub(crate) fn back(ui: &mut egui::Ui, theme: &Theme, name: &str) -> bool {
    let label = RichText::new(format!("← {name}")).font(theme.font("ui-label"));
    let clicked = ui.add(egui::Button::new(label).frame(false)).clicked();
    ui.add_space(8.0);
    clicked
}

/// The title of a group with «Ver todo»; whether that was clicked.
pub(crate) fn section(ui: &mut egui::Ui, theme: &Theme, name: &str, all: &str) -> bool {
    let mut see = false;
    crate::widgets::section_rule(ui, theme);
    ui.horizontal(|ui| {
        ui.label(crate::widgets::section_text(ui, theme, name.to_owned()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let link = RichText::new(all)
                .font(theme.font("caption"))
                .color(theme.c("text.secondary"));
            see = ui.add(egui::Button::new(link).frame(false)).clicked();
        });
    });
    ui.add_space(4.0);
    see
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(query: &str) -> Vec<&'static str> {
        search(library(), query)
            .into_iter()
            .map(|i| library().emojis[i].text.as_str())
            .collect()
    }

    // S165-01: every emoji of Unicode 18 is there, in nine groups.
    #[test]
    fn s165_01_the_set_loads_with_every_drawing() {
        let lib = library();
        assert_eq!((lib.groups, lib.emojis.len()), (9, 1923));
        let tones: usize = lib.emojis.iter().map(|e| e.tones.len()).sum();
        assert_eq!(lib.emojis.len() + tones, 3963);
        for (i, emoji) in lib.emojis.iter().enumerate() {
            assert!(emoji.group < lib.groups);
            let last = emoji.svg(emoji.tones.len()).expect("a drawing");
            assert!(last.starts_with(b"<svg"), "{}", emoji.text);
            assert!(emoji.svg(emoji.tones.len() + 1).is_none());
            // Every drawing opens; one of each dozen is drawn.
            if i % 12 == 0 {
                let (rgba, ..) = gafira_io_vector::svg_thumbnail(&last, 32.0).expect("drawn");
                assert!(
                    rgba.iter().skip(3).step_by(4).any(|a| *a > 200),
                    "{}",
                    emoji.text
                );
            }
        }
    }

    // S165-02: the search takes Spanish and English, without accents, best first.
    #[test]
    fn s165_02_the_search_finds_emojis() {
        assert!(found("corazón rojo").contains(&"\u{2764}\u{fe0f}"));
        assert_eq!(found("corazon rojo"), found("corazón rojo"));
        assert!(found("red heart").contains(&"\u{2764}\u{fe0f}"));
        assert!(found("fuego").contains(&"\u{1f525}"));
        assert!(found("pizza").contains(&"\u{1f355}"));
        assert!(found("colombia").contains(&"\u{1f1e8}\u{1f1f4}"));
        assert_eq!(found("\u{1f525}"), ["\u{1f525}"]);
        assert!(found("zzzz").is_empty());
    }

    // S165-03: a skin tone changes the emojis that take one, and only them.
    #[test]
    fn s165_03_the_skin_tone_picks_a_drawing() {
        let lib = library();
        let get = |text: &str| lib.emojis.iter().find(|e| e.text == text).expect("emoji");
        let hand = get("\u{1f44b}");
        assert_eq!(hand.toned(0), 0);
        assert_ne!(hand.svg(hand.toned(5)), hand.svg(0));
        assert_eq!(get("\u{1f525}").toned(5), 0);
    }

    // S165-04: it goes on the page big, in colour and without background.
    #[test]
    fn s165_04_the_picture_is_large_and_see_through() {
        let fire = &library().emojis[search(library(), "\u{1f525}")[0]];
        let (png, size) = fire.png(0).expect("a picture");
        assert_eq!(size, (1024, 1024));
        let picture = image::load_from_memory(&png).expect("png").to_rgba8();
        assert_eq!(picture.get_pixel(0, 0).0[3], 0);
        let [r, _, b, a] = picture.get_pixel(512, 900).0;
        assert!(a == 255 && r > b, "a colour");
    }
}
