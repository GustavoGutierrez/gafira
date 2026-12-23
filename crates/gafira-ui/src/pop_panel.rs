//! «Marco con desborde» of «Editar imagen» (spec 162): the shape behind the
//! picture, its colour, the side the picture leaves by and how far.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use egui::{RichText, Ui, Vec2};
use gafira_doc::{FrameNode, FramePop, PathCommand, Placement, PopSide, ShapeGeometry, ShapePath};
use gafira_geom::Rect;

use crate::canvas::{self, Piece};
use crate::charts::plain;
use crate::frames::{Kind, Made};
use crate::icons::Icon;
use crate::image_panel::{GAP, chip, heading, main_button, picture_tile, tile_side};
use crate::looks::Facts;
use crate::slider::Slider;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets::IconButton;

/// What a drag on the canvas moves while the page is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Hold {
    /// The frame and its picture, as any element.
    #[default]
    All,
    Image,
    Frame,
}

/// What the page keeps while it is open.
#[derive(Default)]
pub(crate) struct PopUi {
    pub hold: Hold,
    /// «Refinar»: a zone to show (`true`) or to hide is being drawn.
    pub drawing: Option<bool>,
    /// The guide has the keyboard, and the frame when it took it.
    pub guide: Option<FrameNode>,
    /// Esc on the guide: back to the frame it had.
    pub back: bool,
    /// Enter on the guide: it is let go.
    pub done: bool,
    /// Put on as soon as the picture is read, when it has something clear.
    pub begin: bool,
    /// All the shapes are shown, not only the first.
    more: bool,
    tiles: BTreeMap<u64, Option<egui::TextureHandle>>,
}

/// What the page asks for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ask {
    /// The picture goes in a frame it leaves by the top.
    Begin(Box<Begin>),
    /// The frame and its box now.
    Set(Placement, Box<FrameNode>),
    /// «Quitar efecto»: the whole picture again, where it is.
    End,
}

/// How a picture begins.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Begin {
    pub size: (u32, u32),
    /// The part with something in it, in shares of the sides.
    pub seen: [f64; 4],
    /// The end its head seems to be at, for something wide.
    pub head: PopSide,
}

/// A shape of the document to use as the frame: its name, its outline and
/// its corner radius as a share of its shorter side.
pub(crate) type Own = (String, ShapeGeometry, f64);

/// What the page is drawn from.
pub(crate) struct What<'a> {
    pub at: Placement,
    /// The frame, once the picture is in one.
    pub frame: Option<&'a FrameNode>,
    pub facts: Option<&'a Facts>,
    pub own: &'a [Own],
}

/// A shape to choose: its name, its outline and its corner radius as a
/// share of its shorter side.
pub(crate) type Choice = (&'static str, ShapeGeometry, f64);

/// The four-pointed star with sides that bend in.
pub(crate) fn sparkle() -> ShapeGeometry {
    let q = PathCommand::QuadTo;
    ShapeGeometry::Path(ShapePath::new(vec![
        PathCommand::MoveTo([0.5, 0.0]),
        q([0.66, 0.34], [1.0, 0.5]),
        q([0.66, 0.66], [0.5, 1.0]),
        q([0.34, 0.66], [0.0, 0.5]),
        q([0.34, 0.34], [0.5, 0.0]),
        PathCommand::Close,
    ]))
}

/// The shapes offered first.
pub(crate) fn choices() -> &'static [Choice] {
    static ALL: OnceLock<Vec<Choice>> = OnceLock::new();
    ALL.get_or_init(|| {
        let of = |kind| crate::frames::outline(kind).map(|(shape, _, _)| shape);
        let made = |kind| of(kind).unwrap_or(ShapeGeometry::Rect);
        let star = crate::shapes::finished(crate::shapes::poly(&crate::shapes::star(5, 0.5))).0;
        let hexagon: Vec<(f64, f64)> = (0..6)
            .map(|i| (f64::from(i) * 60.0).to_radians().sin_cos())
            .collect();
        let hexagon = crate::shapes::finished(crate::shapes::poly(&hexagon)).0;
        vec![
            ("pop.sparkle", sparkle(), 0.0),
            ("pop.circle", ShapeGeometry::Ellipse, 0.0),
            ("pop.oval", oval(), 0.0),
            ("pop.rounded", ShapeGeometry::Rect, 0.125),
            ("pop.diamond", made(Kind::Made(Made::Diamond)), 0.0),
            ("pop.star", ShapeGeometry::Path(star), 0.0),
            ("pop.hexagon", ShapeGeometry::Path(hexagon), 0.0),
            ("pop.heart", made(Kind::Piece(Piece::Heart)), 0.0),
            ("pop.arch", made(Kind::Made(Made::Arch)), 0.0),
            ("pop.blob", made(Kind::Made(Made::Blob(1))), 0.0),
        ]
    })
}

/// An ellipse wider than it is high, in a square box.
fn oval() -> ShapeGeometry {
    // Four cubics round a centre: the usual factor of a quarter turn.
    const K: f64 = 0.552_284_749_8;
    let (rx, ry) = (0.5, 0.36);
    let at = |x: f64, y: f64| [0.5 + rx * x, 0.5 + ry * y];
    let turn = |a, b, to| PathCommand::CubicTo(a, b, to);
    ShapeGeometry::Path(ShapePath::new(vec![
        PathCommand::MoveTo(at(0.0, -1.0)),
        turn(at(K, -1.0), at(1.0, -K), at(1.0, 0.0)),
        turn(at(1.0, K), at(K, 1.0), at(0.0, 1.0)),
        turn(at(-K, 1.0), at(-1.0, K), at(-1.0, 0.0)),
        turn(at(-1.0, -K), at(-K, -1.0), at(0.0, -1.0)),
        PathCommand::Close,
    ]))
}

/// More shapes: the outlines of Elementos → Marcos.
fn more() -> &'static [(String, ShapeGeometry, f64)] {
    static ALL: OnceLock<Vec<(String, ShapeGeometry, f64)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out: Vec<(String, ShapeGeometry, f64)> = Vec::new();
        for item in crate::frames::collections().iter().flat_map(|c| &c.items) {
            if let Some((shape, _, radius)) = crate::frames::outline(item.kind)
                && !out.iter().any(|(_, s, r)| *s == shape && *r == radius)
            {
                out.push((item.words.clone(), shape, radius));
            }
        }
        out
    })
}

/// The part of a picture with something in it, `[x, y, w, h]` in shares of
/// its sides, and whether all of it is opaque.
pub(crate) fn seen_part(image: &gafira_raster::ImageBuf) -> ([f64; 4], bool) {
    let whole = [0.0, 0.0, 1.0, 1.0];
    let gafira_raster::PixelBuf::Rgba8(px) = image.data() else {
        return (whole, false);
    };
    let (w, h) = (image.width() as usize, image.height() as usize);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    let mut clear = 0usize;
    for (i, p) in px.chunks_exact(4).enumerate() {
        clear += usize::from(p[3] < 250);
        // Loose specks of a cut-out are not what is seen.
        if p[3] > 60 {
            let (x, y) = (i % w, i / w);
            (x0, y0) = (x0.min(x), y0.min(y));
            (x1, y1) = (x1.max(x + 1), y1.max(y + 1));
        }
    }
    // A few soft pixels at the edges of a photo are not transparency.
    let opaque = clear * 200 < w * h;
    if x1 <= x0 || y1 <= y0 {
        return (whole, opaque);
    }
    let of = |v: usize, all: usize| v as f64 / all as f64;
    let part = [of(x0, w), of(y0, h), of(x1 - x0, w), of(y1 - y0, h)];
    (part, opaque)
}

/// The end of a picture with more in it, within its `seen` part: that of a
/// head, for an animal is thin at its tail.
fn heavy_end(image: &gafira_raster::ImageBuf, seen: [f64; 4]) -> PopSide {
    let gafira_raster::PixelBuf::Rgba8(px) = image.data() else {
        return PopSide::Left;
    };
    let wide = image.width() as usize;
    let (mut left, mut right) = (0u64, 0u64);
    for (i, p) in px.chunks_exact(4).enumerate() {
        let x = ((i % wide) as f64 + 0.5) / wide as f64;
        match (x - seen[0]) / seen[2] {
            u if (0.0..0.2).contains(&u) => left += u64::from(p[3]),
            u if (0.8..1.0).contains(&u) => right += u64::from(p[3]),
            _ => {}
        }
    }
    if right > left {
        PopSide::Right
    } else {
        PopSide::Left
    }
}

/// Whether two outlines are the same shape with the same corners.
fn same(frame: &FrameNode, at: &Placement, (shape, radius): (&ShapeGeometry, f64)) -> bool {
    let own = frame.corner_radius / at.w.min(at.h).max(1e-9);
    frame.clip_shape == *shape && (*shape != ShapeGeometry::Rect || (own - radius).abs() < 1e-3)
}

/// `frame` with another outline: its box, colour, guide and picture stay
/// (S162-02).
pub(crate) fn with_shape(
    frame: &FrameNode,
    at: &Placement,
    (shape, radius): (&ShapeGeometry, f64),
) -> FrameNode {
    let mut next = frame.clone();
    next.clip_shape = shape.clone();
    next.corner_radius = radius * at.w.min(at.h);
    next
}

/// The picture whole in the box (`cover` false) or covering it, by what is
/// seen of it, in the middle (S162-04).
pub(crate) fn placed(
    frame: &FrameNode,
    at: &Placement,
    seen: [f64; 4],
    size: Option<bool>,
) -> FrameNode {
    let mut next = frame.clone();
    let part = |frame: &FrameNode| {
        let (w, h) = frame.content?.natural;
        let (w, h) = (f64::from(w), f64::from(h));
        let to = frame.content_transform(at.w, at.h)?;
        Some(to.transform_rect_bbox(Rect::new(
            seen[0] * w,
            seen[1] * h,
            (seen[0] + seen[2]) * w,
            (seen[1] + seen[3]) * h,
        )))
    };
    if let (Some(cover), Some(now)) = (size, part(&next)) {
        let (x, y) = (at.w / now.width(), at.h / now.height());
        let k = if cover { x.max(y) } else { x.min(y) };
        if k.is_finite() && k > 0.0 {
            next.content_scale *= k;
        }
    }
    if let Some(now) = part(&next) {
        let c = now.center();
        next.content_offset.0 += 0.5 - c.x / at.w;
        next.content_offset.1 += 0.5 - c.y / at.h;
    }
    next
}

/// The box of `at` `share` times as large about its centre.
fn grown(at: &Placement, share: f64) -> Rect {
    let (w, h) = (at.w * share, at.h * share);
    let (x, y) = ((at.w - w) / 2.0, (at.h - h) / 2.0);
    Rect::new(x, y, x + w, y + h)
}

fn side_key(side: PopSide) -> &'static str {
    match side {
        PopSide::Top => "pop.top",
        PopSide::Bottom => "pop.bottom",
        PopSide::Left => "pop.left",
        PopSide::Right => "pop.right",
        PopSide::None => "pop.none",
    }
}

/// What the guide says: its side and how far.
pub(crate) fn guide_text(texts: &Texts, pop: &FramePop) -> String {
    let percent = crate::slider::percent(texts);
    let limit = (pop.limit * 100.0).round();
    format!("{} · {limit}{percent}", plain(texts, side_key(pop.side)))
}

fn note(ui: &mut Ui, theme: &Theme, text: String) {
    let text = RichText::new(text)
        .font(theme.font("body-sm"))
        .color(theme.c("text.secondary"));
    ui.add_space(4.0);
    ui.label(text);
    ui.add_space(4.0);
}

impl PopUi {
    /// Leaves what is in hand; whether there was something.
    pub fn leave(&mut self) -> bool {
        if self.guide.is_some() {
            self.back = true;
            return true;
        }
        self.drawing.take().is_some()
    }

    /// Enter: the guide is let go as it is.
    pub fn accept(&mut self) {
        self.done = self.guide.is_some();
    }

    /// The picture in `shape`, small, as it would be.
    fn preview(
        &mut self,
        ctx: &egui::Context,
        (frame, at): (&FrameNode, &Placement),
        facts: &Facts,
        side: f32,
    ) -> Option<(egui::TextureId, Vec2)> {
        let px = f64::from(side * ctx.pixels_per_point());
        let words = format!("{frame:?} {} {} {px}", at.w, at.h);
        let key = words.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        if self.tiles.len() > 400 {
            self.tiles.clear();
        }
        let made = self.tiles.entry(key).or_insert_with(|| {
            let photo = crate::finished::color_image(&facts.small)?;
            // Frame and picture in a square, with room round the frame.
            let long = at.w.max(at.h) * 1.35;
            let zoom = px / long;
            let (image, cover) = canvas::pop_image(frame, (at.w, at.h), &photo, zoom as f32)?;
            let size = px.round().max(1.0) as usize;
            let mut square = egui::ColorImage::filled([size, size], egui::Color32::TRANSPARENT);
            let from = |middle: f64, start: f64| ((start - middle + long / 2.0) * zoom).round();
            // The head has more room than the foot.
            let x0 = from(at.w / 2.0, cover.x0) as i64;
            let y0 = from(at.h / 2.0 - long * 0.08, cover.y0) as i64;
            for y in 0..image.size[1] {
                for x in 0..image.size[0] {
                    let (to_x, to_y) = (x as i64 + x0, y as i64 + y0);
                    let (Ok(to_x), Ok(to_y)) = (usize::try_from(to_x), usize::try_from(to_y))
                    else {
                        continue;
                    };
                    if to_x < size && to_y < size {
                        square.pixels[to_y * size + to_x] = image.pixels[y * image.size[0] + x];
                    }
                }
            }
            Some(ctx.load_texture(format!("pop-{key:x}"), square, egui::TextureOptions::LINEAR))
        });
        made.as_ref().map(|t| (t.id(), t.size_vec2()))
    }

    /// Tiles of `shapes`; the one chosen.
    fn shapes<'s>(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        (frame, at, facts): (&FrameNode, &Placement, Option<&Facts>),
        shapes: impl Iterator<Item = (String, &'s ShapeGeometry, f64)>,
    ) -> Option<FrameNode> {
        let side = tile_side(ui);
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(GAP);
            for (name, shape, radius) in shapes {
                let next = with_shape(frame, at, (shape, radius));
                // Drawn once it is about to be seen.
                let near = ui.is_rect_visible(egui::Rect::from_min_size(
                    ui.cursor().min - Vec2::splat(side),
                    Vec2::splat(3.0 * side),
                ));
                let picture = facts
                    .filter(|_| near)
                    .and_then(|facts| self.preview(ui.ctx(), (&next, at), facts, side));
                let on = same(frame, at, (shape, radius));
                if picture_tile(ui, theme, picture, name, (side, on)).clicked() && !on {
                    chosen = Some(next);
                }
            }
        });
        chosen
    }

    /// The page, over what the document has now.
    pub fn page(
        &mut self,
        ui: &mut Ui,
        (theme, texts): (&Theme, &Texts),
        what: &What<'_>,
    ) -> Option<Ask> {
        let t = |key: &'static str| plain(texts, key);
        let part = what.facts.map(|facts| seen_part(&facts.small));
        note(ui, theme, t("pop.hint"));
        if part.is_some_and(|(_, opaque)| opaque) {
            ui.add_space(8.0);
            ui.label(
                RichText::new(t("pop.opaque"))
                    .font(theme.font("body-sm"))
                    .color(ui.visuals().warn_fg_color),
            );
        }
        ui.add_space(12.0);
        let Some((frame, pop)) = what.frame.and_then(|f| Some((f, f.pop.as_deref()?))) else {
            let ready = what.facts.is_some();
            let pressed = main_button(ui, theme, t("pop.begin"), ready);
            let (facts, (seen, opaque)) = what.facts.zip(part)?;
            // A picture without transparency asks first.
            let pressed = pressed || (std::mem::take(&mut self.begin) && !opaque);
            let size = facts.size;
            let head = heavy_end(&facts.small, seen);
            return pressed.then(|| Ask::Begin(Box::new(Begin { size, seen, head })));
        };
        let at = what.at;
        let seen = part.map_or([0.0, 0.0, 1.0, 1.0], |(seen, _)| seen);
        // The box and the frame, changed by any of the controls.
        let mut next: Option<(Placement, FrameNode)> = None;
        let mut set = |frame: FrameNode| next = Some((at, frame));

        heading(ui, theme, t("pop.shape"));
        let first = choices()
            .iter()
            .map(|(key, shape, radius)| (t(key), shape, *radius));
        if let Some(frame) = self.shapes(ui, theme, (frame, &at, what.facts), first) {
            set(frame);
        }
        ui.horizontal_wrapped(|ui| {
            let key = if self.more { "pop.fewer" } else { "pop.more" };
            if ui.button(t(key)).clicked() {
                self.more = !self.more;
            }
            if !what.own.is_empty() {
                ui.menu_button(t("pop.own"), |ui| {
                    crate::widgets::menu_style(ui, theme);
                    egui::ScrollArea::vertical()
                        .max_height(320.0)
                        .show(ui, |ui| {
                            for (name, shape, radius) in what.own {
                                if ui.button(name).clicked() {
                                    set(with_shape(frame, &at, (shape, *radius)));
                                    ui.close();
                                }
                            }
                        });
                })
                .response
                .on_hover_text(t("pop.own_hint"));
            }
        });
        if self.more {
            ui.add_space(GAP);
            let all = more()
                .iter()
                .map(|(name, shape, radius)| (name.clone(), shape, *radius));
            if let Some(frame) = self.shapes(ui, theme, (frame, &at, what.facts), all) {
                set(frame);
            }
        }

        let with = |change: &dyn Fn(&mut FramePop)| {
            let mut frame = frame.clone();
            let mut pop = pop.clone();
            change(&mut pop);
            frame.pop = Some(Box::new(pop));
            frame
        };
        heading(ui, theme, t("pop.fill"));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(GAP);
            let mut rgba = canvas::picker_rgba(pop.fill);
            if crate::eyedropper::color_edit(ui, &mut rgba).changed() {
                let fill = canvas::picked_color(pop.fill, rgba);
                set(with(&|pop| pop.fill = Some(fill)));
            }
            let colors = what.facts.map(|f| f.colors.as_slice()).unwrap_or_default();
            for color in colors.iter().take(4) {
                let ink = canvas::screen_color(*color);
                let size = Vec2::splat(28.0);
                let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
                let edge = theme.c(if response.hovered() {
                    "accent"
                } else {
                    "border"
                });
                ui.painter()
                    .circle(rect.center(), 13.0, ink, egui::Stroke::new(1.0, edge));
                response.widget_info(|| {
                    let name = t("pop.photo_color");
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name)
                });
                let response = response.on_hover_text(t("pop.photo_color"));
                if response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    set(with(&|pop| pop.fill = Some(*color)));
                }
            }
        });
        ui.add_space(GAP);
        let mut opacity = pop.fill.map_or(0.0, |c| f64::from(c.alpha()) * 100.0);
        if Slider::new(t("pop.opacity"), &mut opacity, (0.0, 100.0))
            .rest(100.0)
            .suffix(crate::slider::percent(texts))
            .show(ui, theme)
        {
            let black = canvas::document_color(egui::Color32::BLACK);
            let mut rgba = canvas::picker_rgba(pop.fill);
            rgba[3] = (opacity * 2.55).round().clamp(0.0, 255.0) as u8;
            let fill = canvas::picked_color(pop.fill.or(Some(black)), rgba);
            set(with(&|pop| pop.fill = Some(fill)));
        }

        heading(ui, theme, t("pop.out"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(GAP);
            for side in [
                PopSide::Top,
                PopSide::Bottom,
                PopSide::Left,
                PopSide::Right,
                PopSide::None,
            ] {
                if chip(ui, theme, t(side_key(side)), pop.side == side).clicked() {
                    set(with(&|pop| pop.side = side));
                }
            }
        });
        if pop.side == PopSide::None {
            note(ui, theme, t("pop.none_hint"));
        } else {
            ui.add_space(GAP);
            let mut limit = pop.limit * 100.0;
            if Slider::new(t("pop.limit"), &mut limit, (0.0, 100.0))
                .rest(50.0)
                .suffix(crate::slider::percent(texts))
                .show(ui, theme)
            {
                set(with(&|pop| pop.limit = (limit / 100.0).clamp(0.0, 1.0)));
            }
            note(ui, theme, t("pop.limit_hint"));
        }

        heading(ui, theme, t("pop.drag"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(GAP);
            for (hold, key) in [
                (Hold::All, "pop.hold_all"),
                (Hold::Image, "pop.hold_image"),
                (Hold::Frame, "pop.hold_frame"),
            ] {
                if chip(ui, theme, t(key), self.hold == hold).clicked() {
                    self.hold = hold;
                    self.drawing = None;
                }
            }
        });
        note(ui, theme, t("pop.drag_hint"));

        heading(ui, theme, t("pop.image"));
        let mut size = frame.content_scale * 100.0;
        if Slider::new(t("pop.size"), &mut size, (10.0, 500.0))
            .rest(100.0)
            .logarithmic()
            .suffix(crate::slider::percent(texts))
            .show(ui, theme)
        {
            let mut frame = frame.clone();
            frame.content_scale = (size / 100.0).max(0.01);
            set(frame);
        }
        let mut turn = crate::rotation::signed(frame.content_rotation_deg);
        if Slider::new(t("pop.turn"), &mut turn, (-180.0, 180.0))
            .rest(0.0)
            .suffix(crate::slider::degrees(texts))
            .show(ui, theme)
        {
            let mut frame = frame.clone();
            frame.content_rotation_deg = turn;
            set(frame);
        }
        ui.add_space(GAP);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(GAP);
            for (key, size) in [
                ("pop.center", None),
                ("pop.whole", Some(false)),
                ("pop.cover", Some(true)),
            ] {
                if ui.button(t(key)).clicked() {
                    set(placed(frame, &at, seen, size));
                }
            }
        });

        heading(ui, theme, t("pop.frame"));
        // Against the picture, which stays: 100 is as wide as it.
        let wide = frame.photo_bounds(at.w, at.h).map_or(at.w, |b| b.width());
        let mut size = at.w / wide.max(1e-9) * 100.0;
        if Slider::new(t("pop.size"), &mut size, (10.0, 300.0))
            .rest(100.0)
            .logarithmic()
            .suffix(crate::slider::percent(texts))
            .show(ui, theme)
        {
            let share = size / 100.0 * wide / at.w;
            next = frame.reboxed(&at, grown(&at, share)).map(|(to, mut f)| {
                f.corner_radius *= share;
                (to, f)
            });
        }
        let was = crate::rotation::signed(at.rotation_deg);
        let mut turn = was;
        if Slider::new(t("pop.turn"), &mut turn, (-180.0, 180.0))
            .rest(0.0)
            .suffix(crate::slider::degrees(texts))
            .show(ui, theme)
        {
            next = Some(frame.turned(&at, turn - was));
        }

        heading(ui, theme, t("pop.refine"));
        note(ui, theme, t("pop.refine_hint"));
        let room = pop.edits.len() < FramePop::MAX_EDITS;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(GAP);
            for (show, key) in [(true, "pop.show"), (false, "pop.hide")] {
                let on = self.drawing == Some(show);
                if chip(ui, theme, t(key), on).clicked() && room {
                    self.drawing = (!on).then_some(show);
                }
            }
        });
        let zones = |change: &dyn Fn(&mut Vec<gafira_doc::PopEdit>)| {
            with(&|pop: &mut FramePop| change(&mut pop.edits))
        };
        for (i, edit) in pop.edits.iter().enumerate() {
            ui.push_id(("pop.zone", i), |ui| {
                ui.horizontal(|ui| {
                    let key = if edit.show { "pop.shown" } else { "pop.hidden" };
                    let icon = if edit.show {
                        Icon::Visible
                    } else {
                        Icon::Hidden
                    };
                    let button = IconButton::new(icon, t("pop.swap"));
                    if button.small().show(ui, theme).clicked() {
                        next = Some((at, zones(&|e| e[i].show = !e[i].show)));
                    }
                    ui.label(format!("{} {}", t(key), i + 1));
                    let button = IconButton::new(Icon::Close, t("pop.remove"));
                    if button.small().show(ui, theme).clicked() {
                        next = Some((
                            at,
                            zones(&|e| {
                                e.remove(i);
                            }),
                        ));
                    }
                });
            });
        }
        if !pop.edits.is_empty() && ui.button(t("pop.reset")).clicked() {
            next = Some((at, zones(&|e| e.clear())));
        }

        next.map(|(at, frame)| Ask::Set(at, Box::new(frame)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_doc::timeline::AssetRef;
    use gafira_doc::{ContentHash, ImageNode};
    use gafira_raster::{ImageBuf, PixelBuf};

    fn frame() -> (Placement, FrameNode) {
        let image = ImageNode::new(AssetRef::new(ContentHash([3; 32])));
        let at = Placement::new(10.0, 20.0, 200.0, 300.0);
        let seen = [0.1, 0.1, 0.8, 0.8];
        FrameNode::popping(
            &image,
            (400, 600),
            &at,
            sparkle(),
            None,
            (seen, PopSide::Left),
        )
        .expect("a frame")
    }

    #[test]
    fn s162_02_ten_shapes_that_keep_the_rest() {
        assert_eq!(choices().len(), 10);
        let (at, frame) = frame();
        for (key, shape, radius) in choices() {
            let next = with_shape(&frame, &at, (shape, *radius));
            assert!(next.is_valid(), "{key}");
            assert!(same(&next, &at, (shape, *radius)), "{key}");
            assert_eq!(next.pop, frame.pop);
            assert_eq!(
                next.photo_bounds(at.w, at.h),
                frame.photo_bounds(at.w, at.h)
            );
        }
    }

    #[test]
    fn s162_01_the_part_with_something_in_it() {
        let mut px = vec![0u8; 20 * 10 * 4];
        for y in 2..8 {
            for x in 5..15 {
                px[(y * 20 + x) * 4 + 3] = 255;
            }
        }
        let image = |px| ImageBuf::new(20, 10, PixelBuf::Rgba8(px)).expect("an image");
        assert_eq!(seen_part(&image(px)), ([0.25, 0.2, 0.5, 0.6], false));
        assert_eq!(
            seen_part(&image(vec![255; 800])),
            ([0.0, 0.0, 1.0, 1.0], true)
        );
        assert_eq!(
            seen_part(&image(vec![0; 800])),
            ([0.0, 0.0, 1.0, 1.0], false)
        );
    }

    #[test]
    fn s162_01_the_head_is_at_the_heavy_end() {
        // Full at one end and a thin line to the other.
        let image = |flip: bool| {
            let px = (0..100 * 20).flat_map(|i| {
                let (x, y) = (i % 100, i / 100);
                let x = if flip { 99 - x } else { x };
                [0, 0, 0, if x < 40 || y == 10 { 255 } else { 0 }]
            });
            ImageBuf::new(100, 20, PixelBuf::Rgba8(px.collect())).expect("an image")
        };
        for (flip, end) in [(false, PopSide::Left), (true, PopSide::Right)] {
            let image = image(flip);
            assert_eq!(heavy_end(&image, seen_part(&image).0), end);
        }
    }

    #[test]
    fn s162_04_whole_covering_and_in_the_middle() {
        let (at, frame) = frame();
        let seen = [0.1, 0.1, 0.8, 0.8];
        let part = |frame: &FrameNode| {
            let to = frame.content_transform(at.w, at.h).expect("a photo");
            to.transform_rect_bbox(Rect::new(40.0, 60.0, 360.0, 540.0))
        };
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{a} {b}");
        for size in [None, Some(false), Some(true)] {
            let now = part(&placed(&frame, &at, seen, size));
            near(now.center().x, at.w / 2.0);
            near(now.center().y, at.h / 2.0);
            match size {
                None => near(now.width(), part(&frame).width()),
                Some(false) => near((now.width() / at.w).max(now.height() / at.h), 1.0),
                Some(true) => near((now.width() / at.w).min(now.height() / at.h), 1.0),
            }
        }
    }

    // Owner report: turned past half a turn with the handle of the element,
    // it spun like a wheel: the page changed what its sliders cannot show.
    #[test]
    fn s162_04_the_page_alone_changes_nothing() {
        let theme = Theme::new(gafira_theme::ThemeTokens::embedded().expect("tokens"));
        let texts = Texts::new(gafira_ports::i18n::Locale::Es);
        let ctx = egui::Context::default();
        theme.apply(&ctx);
        let mut state = PopUi::default();
        let mut quiet = |at: Placement, frame: &FrameNode| {
            for _ in 0..3 {
                let _ = ctx.run(egui::RawInput::default(), |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let what = What {
                            at,
                            frame: Some(frame),
                            facts: None,
                            own: &[],
                        };
                        let ask = state.page(ui, (&theme, &texts), &what);
                        assert!(ask.is_none(), "{at:?} {}", frame.content_scale);
                    });
                });
            }
        };
        let (at, frame) = frame();
        for degrees in [-200.0, -30.5, 0.0, 90.25, 180.0, 180.5, 270.0, 359.9] {
            let mut turned = at;
            turned.rotation_deg = degrees;
            quiet(turned, &frame);
            let mut inside = frame.clone();
            inside.content_rotation_deg = degrees;
            quiet(at, &inside);
        }
        // Nor with sizes past the ends of the sliders.
        for scale in [0.02, 9.0] {
            let mut sized = frame.clone();
            sized.content_scale = scale;
            quiet(at, &sized);
        }
    }

    #[test]
    fn s162_10_esc_goes_back_and_enter_keeps() {
        let mut ui = PopUi::default();
        assert!(!ui.leave());
        ui.guide = Some(frame().1);
        assert!(ui.leave() && ui.back);
        ui.accept();
        assert!(ui.done);
        ui.guide = None;
        ui.drawing = Some(true);
        assert!(ui.leave() && ui.drawing.is_none());
    }
}
