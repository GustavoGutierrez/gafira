//! Spec 126: a PDF page as editable Gafira elements: its text boxes, its
//! shapes and lines, its pictures and its background colour, read with
//! `hayro-interpret` (Apache-2.0 OR MIT).

use std::collections::BTreeSet;

use gafira_color::{Color, Rgba};
use gafira_doc::{SpanStyle, TextNode};
use hayro_interpret::font::Glyph as PdfGlyph;
use hayro_interpret::kurbo::{self as hk};
use hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageData, ImageDrawProps,
    InterpreterCache, InterpreterSettings, Paint, SoftMask, TransformExt, interpret_page,
};
use hayro_syntax::Pdf;
use kurbo::{BezPath, PathEl, Point, Rect, Shape};

use crate::pdf_text::{self, Glyph};
use crate::{Fill, MAX_SHAPES, VectorError, VectorShape};

/// px per PDF point (96 per inch over 72).
const PX_PER_PT: f64 = 96.0 / 72.0;

/// The pages of a PDF (S126-01).
#[derive(Clone, Debug, PartialEq)]
pub struct PdfInfo {
    /// The size of each page, in px at 96 per inch, as shown (rotation applied).
    pub pages: Vec<(f64, f64)>,
}

/// A text box of a page.
#[derive(Clone, Debug, PartialEq)]
pub struct PdfText {
    /// Its box in page px.
    pub bounds: (f64, f64, f64, f64),
    pub node: TextNode,
    pub opacity: f32,
}

/// A picture of a page, as straight RGBA rows.
#[derive(Clone, Debug, PartialEq)]
pub struct PdfImage {
    /// Its box in page px.
    pub bounds: (f64, f64, f64, f64),
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub opacity: f32,
}

/// A font a PDF page uses that Gafira does not have (S126-05): its family
/// and the width of the letters it drew, each once, in em.
#[derive(Clone, Debug, PartialEq)]
pub struct MissingFont {
    pub family: String,
    pub widths: Vec<(char, f64)>,
}

/// One element of a page.
#[derive(Clone, Debug, PartialEq)]
pub enum PdfItem {
    /// A shape and its opacity.
    Shape(VectorShape, f32),
    Text(PdfText),
    Image(PdfImage),
}

/// A page as Gafira elements, bottom to top.
#[derive(Clone, Debug, PartialEq)]
pub struct PdfPage {
    /// Its size in px.
    pub size: (f64, f64),
    /// The colour of a fill that covers the whole page first (S126-07).
    pub background: Option<Color>,
    pub items: Vec<PdfItem>,
    /// The font families the page uses that Gafira does not have (S126-05).
    pub missing_fonts: BTreeSet<String>,
    /// Whether elements past [`MAX_SHAPES`] were left out (S126-09).
    pub truncated: bool,
}

/// S126-01: how many pages a PDF has and their sizes.
///
/// # Errors
/// [`VectorError::Unreadable`] for a file that is not a readable PDF
/// (also one locked with a password) or has no page.
pub fn pdf_info(bytes: &[u8]) -> Result<PdfInfo, VectorError> {
    let pdf = Pdf::new(bytes.to_vec()).map_err(|_| VectorError::Unreadable)?;
    let pages: Vec<(f64, f64)> = pdf
        .pages()
        .iter()
        .map(|page| {
            let (w, h) = page.render_dimensions();
            (f64::from(w) * PX_PER_PT, f64::from(h) * PX_PER_PT)
        })
        .collect();
    if pages.is_empty() {
        return Err(VectorError::Unreadable);
    }
    Ok(PdfInfo { pages })
}

/// S126-01..09: page `index` of a PDF as Gafira elements. `families` are the
/// font families Gafira has; a font not among them is set in the family
/// `choose` picks for it and reported in [`PdfPage::missing_fonts`].
///
/// # Errors
/// [`VectorError::Unreadable`] for a file that is not a readable PDF, or an
/// index past its last page.
pub fn pdf_page(
    bytes: &[u8],
    index: usize,
    families: &[&str],
    choose: &dyn Fn(&MissingFont) -> String,
) -> Result<PdfPage, VectorError> {
    let pdf = Pdf::new(bytes.to_vec()).map_err(|_| VectorError::Unreadable)?;
    let page = pdf.pages().get(index).ok_or(VectorError::Unreadable)?;
    let (w, h) = page.render_dimensions();
    let size = (f64::from(w) * PX_PER_PT, f64::from(h) * PX_PER_PT);
    let transform = hk::Affine::scale(PX_PER_PT) * page.initial_transform(true).to_kurbo();
    let cache = InterpreterCache::new();
    let mut context = Context::new(
        transform,
        hk::Rect::new(0.0, 0.0, size.0, size.1),
        &cache,
        pdf.xref(),
        InterpreterSettings::default(),
    );
    let mut reader = Reader::new(size, families, choose);
    interpret_page(page, &mut context, &mut reader);
    Ok(reader.finish())
}

/// The rectangle a path draws, when it is one with sides along the axes.
fn as_rect(path: &BezPath) -> Option<Rect> {
    let mut points = Vec::new();
    for el in path.elements() {
        match el {
            PathEl::MoveTo(p) if points.is_empty() => points.push(*p),
            PathEl::LineTo(p) => points.push(*p),
            PathEl::ClosePath => {}
            _ => return None,
        }
    }
    if points.len() == 5 && points[0].distance(points[4]) < 1e-6 {
        points.pop();
    }
    if points.len() != 4 {
        return None;
    }
    let b = path.bounding_box();
    let near = |p: Point| {
        ((p.x - b.x0).abs() < 1e-6 || (p.x - b.x1).abs() < 1e-6)
            && ((p.y - b.y0).abs() < 1e-6 || (p.y - b.y1).abs() < 1e-6)
    };
    points.iter().all(|p| near(*p)).then_some(b)
}

/// S126-05: how wide `c` is in the font file `font`, in em; `None` when the
/// file is not a font or has no such letter.
#[must_use]
pub fn char_width(font: &[u8], c: char) -> Option<f64> {
    use skrifa::MetadataProvider as _;
    use skrifa::instance::{LocationRef, Size};
    let font = skrifa::FontRef::new(font).ok()?;
    let glyph = font.charmap().map(c)?;
    let upem = f64::from(
        font.metrics(Size::unscaled(), LocationRef::default())
            .units_per_em,
    );
    let advance = font
        .glyph_metrics(Size::unscaled(), LocationRef::default())
        .advance_width(glyph)?;
    (upem > 0.0).then(|| f64::from(advance) / upem)
}

/// S126-05: whether a missing font only drew symbols (a star, a bullet, an
/// arrow): its glyphs then come in as shapes, never as letters of another font.
pub(crate) fn symbols_only(widths: &[(char, f64)]) -> bool {
    !widths.is_empty() && widths.iter().all(|(c, _)| !c.is_alphanumeric())
}

/// What a drawn path becomes under the clips in force (S126-06): the clip's
/// own outline when a fill covers a shaped clip, a rectangle cut to the
/// rectangular clips, the path itself, or nothing when it lies outside.
pub(crate) fn resolve_clip(path: &BezPath, clips: &[BezPath]) -> Option<BezPath> {
    let mut window: Option<Rect> = None;
    let mut shaped: Option<&BezPath> = None;
    for clip in clips {
        match as_rect(clip) {
            Some(r) => window = Some(window.map_or(r, |w| w.intersect(r))),
            None => shaped = Some(clip),
        }
    }
    let drawn = path.bounding_box();
    if let Some(clip) = shaped {
        let c = clip.bounding_box();
        let inside_window = window.is_none_or(|w| w.inflate(0.5, 0.5).contains_rect(c));
        if drawn.inflate(0.5, 0.5).contains_rect(c) && inside_window {
            return Some(clip.clone());
        }
    }
    let Some(window) = window else {
        return Some(path.clone());
    };
    if let Some(r) = as_rect(path) {
        let cut = r.intersect(window);
        return (cut.width() > 0.0 && cut.height() > 0.0).then(|| cut.to_path(0.1));
    }
    let meets = drawn.intersect(window);
    (meets.width() > 0.0 || meets.height() > 0.0).then(|| path.clone())
}

fn colour(c: [f32; 4], opacity: f32) -> Color {
    Color::Srgb(Rgba::new(
        c[0],
        c[1],
        c[2],
        (c[3] * opacity).clamp(0.0, 1.0),
    ))
}

/// The colour of a paint; a pattern or shading gives a mid grey.
fn paint_colour(paint: &Paint<'_>) -> [f32; 4] {
    match paint {
        Paint::Color(c) => c.to_rgba().components(),
        Paint::Pattern(_) => [0.5, 0.5, 0.5, 1.0],
    }
}

fn to_ours(path: &hk::BezPath) -> BezPath {
    path.clone()
}

/// Marks a family Gafira has not, until one is chosen for it.
const UNRESOLVED: char = '\u{0}';

/// The most letters a missing font is described by.
const MAX_SAMPLES: usize = 256;

struct Reader<'f> {
    size: (f64, f64),
    families: &'f [&'f str],
    choose: &'f dyn Fn(&MissingFont) -> String,
    /// The families not found, and the widths of their letters in em.
    unresolved: std::collections::BTreeMap<String, Vec<(char, f64)>>,
    /// The outline, in page px, of each glyph of a family not found, by
    /// its place in `glyphs`: a font of symbols comes in as shapes.
    outlines: std::collections::BTreeMap<usize, BezPath>,
    clips: Vec<BezPath>,
    opacity: Vec<f32>,
    items: Vec<(usize, PdfItem)>,
    glyphs: Vec<Glyph>,
    background: Option<Color>,
    missing: BTreeSet<String>,
    truncated: bool,
}

impl<'f> Reader<'f> {
    fn new(
        size: (f64, f64),
        families: &'f [&'f str],
        choose: &'f dyn Fn(&MissingFont) -> String,
    ) -> Self {
        Self {
            size,
            families,
            choose,
            unresolved: std::collections::BTreeMap::new(),
            outlines: std::collections::BTreeMap::new(),
            clips: Vec::new(),
            opacity: Vec::new(),
            items: Vec::new(),
            glyphs: Vec::new(),
            background: None,
            missing: BTreeSet::new(),
            truncated: false,
        }
    }

    fn group_opacity(&self) -> f32 {
        self.opacity.iter().product()
    }

    /// The z order the next element takes: after every element so far.
    fn next_z(&self) -> usize {
        self.items.len() + self.glyphs.len()
    }

    fn push(&mut self, item: PdfItem) {
        if self.items.len() >= MAX_SHAPES {
            self.truncated = true;
            return;
        }
        let z = self.next_z();
        self.items.push((z, item));
    }

    /// A filled or stroked path in page px.
    fn shape(&mut self, drawn: BezPath, fill: Option<[f32; 4]>, stroke: Option<([f32; 4], f64)>) {
        let Some(drawn) = resolve_clip(&drawn, &self.clips) else {
            return;
        };
        // S126-07: a solid fill over the whole page before anything else.
        if self.items.is_empty()
            && self.glyphs.is_empty()
            && stroke.is_none()
            && let Some(c) = fill
            && c[3] >= 0.999
            && self.group_opacity() >= 0.999
            && as_rect(&drawn).is_some_and(|r| {
                r.x0 <= 1.0 && r.y0 <= 1.0 && r.x1 >= self.size.0 - 1.0 && r.y1 >= self.size.1 - 1.0
            })
        {
            self.background = Some(colour(c, 1.0));
            return;
        }
        if let Some(shape) = Self::vector_shape(drawn, fill, stroke) {
            let opacity = self.group_opacity();
            self.push(PdfItem::Shape(shape, opacity));
        }
    }

    /// A path in page px as a shape of its box.
    fn vector_shape(
        drawn: BezPath,
        fill: Option<[f32; 4]>,
        stroke: Option<([f32; 4], f64)>,
    ) -> Option<VectorShape> {
        let mut b = drawn.bounding_box();
        let half = stroke.map_or(0.5, |(_, w)| (w / 2.0).max(0.5));
        if b.width() <= 0.0 {
            b = b.inflate(half, 0.0);
        }
        if b.height() <= 0.0 {
            b = b.inflate(0.0, half);
        }
        let outline = crate::outline(drawn, (b.width(), b.height())).ok()?;
        Some(VectorShape {
            bounds: (b.x0, b.y0, b.width(), b.height()),
            path: outline.path,
            fill: fill.map(|c| Fill::Solid(colour(c, 1.0))),
            stroke: stroke.map(|(c, w)| (colour(c, 1.0), w)),
        })
    }

    /// The style of a glyph: its family (matched, or marked to be chosen
    /// once the page is read), its face, size and colour; `letter` and
    /// `advance` (in em) describe a missing font.
    fn style(
        &mut self,
        glyph: &PdfGlyph<'_>,
        size: f64,
        colour_of: [f32; 4],
        (letter, advance): (Option<char>, Option<f64>),
    ) -> SpanStyle {
        let (name, weight) = match glyph {
            PdfGlyph::Outline(o) => o
                .font_data()
                .map_or((None, None), |d| (d.postscript_name, d.weight)),
            PdfGlyph::Type3(_) => (None, None),
        };
        let (family, mut bold, italic) = name
            .as_deref()
            .map_or((String::new(), false, false), pdf_text::family_of);
        bold |= weight.is_some_and(|w| w >= 600);
        let font = if let Some(found) = pdf_text::match_family(&family, self.families) {
            found
        } else {
            let widths = self.unresolved.entry(family.clone()).or_default();
            if let (Some(c), Some(w)) = (letter, advance)
                && !c.is_whitespace()
                && widths.len() < MAX_SAMPLES
                && !widths.iter().any(|(seen, _)| *seen == c)
            {
                widths.push((c, w));
            }
            format!("{UNRESOLVED}{family}")
        };
        SpanStyle {
            font,
            size: size.clamp(0.1, TextNode::MAX_SIZE),
            color: colour(colour_of, 1.0),
            bold,
            italic,
            gradient: None,
        }
    }

    fn finish(mut self) -> PdfPage {
        // S126-05: a font that drew symbols alone comes in as shapes.
        let mut glyphs = std::mem::take(&mut self.glyphs);
        let symbols: BTreeSet<String> = self
            .unresolved
            .iter()
            .filter(|(_, widths)| symbols_only(widths))
            .map(|(family, _)| format!("{UNRESOLVED}{family}"))
            .collect();
        self.unresolved
            .retain(|family, _| !symbols.contains(&format!("{UNRESOLVED}{family}")));
        let mut outlines = std::mem::take(&mut self.outlines);
        let mut kept = Vec::with_capacity(glyphs.len());
        for (index, glyph) in glyphs.drain(..).enumerate() {
            if !symbols.contains(&glyph.style.font) {
                kept.push(glyph);
                continue;
            }
            let ink = match glyph.style.color {
                Color::Srgb(c) => [c.r, c.g, c.b, c.a],
                _ => [0.0, 0.0, 0.0, 1.0],
            };
            if let Some(outline) = outlines.remove(&index)
                && let Some(shape) = Self::vector_shape(outline, Some(ink), None)
            {
                self.items
                    .push((glyph.z, PdfItem::Shape(shape, glyph.opacity)));
            }
        }
        let mut glyphs = kept;
        // S126-05: a family for each other font Gafira has not.
        let mut chosen = std::collections::BTreeMap::new();
        for (family, widths) in std::mem::take(&mut self.unresolved) {
            let pick = (self.choose)(&MissingFont {
                family: family.clone(),
                widths,
            });
            if !family.is_empty() {
                self.missing.insert(family.clone());
            }
            chosen.insert(format!("{UNRESOLVED}{family}"), pick);
        }
        for glyph in &mut glyphs {
            if let Some(pick) = chosen.get(&glyph.style.font) {
                glyph.style.font.clone_from(pick);
            }
        }
        // A text box takes the place of its first glyph among the other elements.
        for text in pdf_text::boxes(pdf_text::lines(&glyphs)) {
            if self.items.len() >= MAX_SHAPES {
                self.truncated = true;
                break;
            }
            self.items.push((
                text.z,
                PdfItem::Text(PdfText {
                    bounds: text.bounds,
                    node: text.node,
                    opacity: text.opacity,
                }),
            ));
        }
        self.items.sort_by_key(|(z, _)| *z);
        PdfPage {
            size: self.size,
            background: self.background,
            items: self.items.into_iter().map(|(_, item)| item).collect(),
            missing_fonts: self.missing,
            truncated: self.truncated,
        }
    }
}

impl<'a> Device<'a> for Reader<'_> {
    fn draw_path(&mut self, path: &hk::BezPath, props: DrawProps<'a>, mode: &DrawMode) {
        let mut drawn = to_ours(path);
        drawn.apply_affine(props.transform);
        let scale = props.transform.determinant().abs().sqrt();
        let c = paint_colour(&props.paint);
        let (fill, stroke) = match mode {
            DrawMode::Fill(_) => (Some(c), None),
            DrawMode::Stroke(s) => (None, Some((c, f64::from(s.line_width) * scale))),
            DrawMode::FillAndStroke(_, s) => (Some(c), Some((c, f64::from(s.line_width) * scale))),
            DrawMode::Invisible => return,
        };
        self.shape(drawn, fill, stroke);
    }

    fn push_clip_path(&mut self, clip: &ClipPath) {
        self.clips.push(to_ours(&clip.path));
    }

    fn push_transparency_group(&mut self, opacity: f32, _: Option<SoftMask<'a>>, _: BlendMode) {
        self.opacity.push(opacity.clamp(0.0, 1.0));
    }

    fn draw_glyph_run(
        &mut self,
        run: &hayro_interpret::font::GlyphRun<'_, 'a>,
        props: DrawProps<'a>,
        mode: &DrawMode,
    ) {
        if matches!(mode, DrawMode::Invisible) {
            return;
        }
        let c = paint_colour(&props.paint);
        for positioned in run.glyphs() {
            let t = props.transform * positioned.transform();
            let [a, b, cc, d, e, f] = t.as_coeffs();
            // Upright text (y flipped from the font's space): a box line.
            let upright =
                a > 0.0 && d < 0.0 && b.abs() < 1e-3 * a.abs() && cc.abs() < 1e-3 * d.abs();
            if !upright {
                if let PdfGlyph::Outline(o) = &**positioned {
                    let mut outline = o.outline();
                    outline.apply_affine(t);
                    self.shape(outline, Some(c), None);
                }
                continue;
            }
            let size = -d * 1000.0;
            let text = match positioned.as_unicode() {
                Some(hayro_interpret::hayro_cmap::BfString::Char(ch)) => ch.to_string(),
                Some(hayro_interpret::hayro_cmap::BfString::String(s)) => s,
                None => continue,
            };
            let text = text.replace('\u{a0}', " ");
            let advance = match &**positioned {
                PdfGlyph::Outline(o) => o.advance_width(),
                PdfGlyph::Type3(g) => g.advance_width(),
            };
            let width = advance.map_or(size * 0.5, |w| f64::from(w) / 1000.0 * a * 1000.0);
            let letter = {
                let mut chars = text.chars();
                chars.next().filter(|_| chars.next().is_none())
            };
            let em = advance.map(|w| f64::from(w) / 1000.0);
            let style = self.style(positioned, size, c, (letter, em));
            if style.font.starts_with(UNRESOLVED)
                && let PdfGlyph::Outline(o) = &**positioned
            {
                let mut outline = o.outline();
                outline.apply_affine(t);
                self.outlines.insert(self.glyphs.len(), outline);
            }
            let z = self.next_z();
            self.glyphs.push(Glyph {
                text,
                x: e,
                baseline: f,
                width,
                style,
                z,
                opacity: self.group_opacity(),
            });
        }
    }

    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        let Image::Raster(raster) = image else {
            return;
        };
        let (w, h) = (f64::from(raster.width()), f64::from(raster.height()));
        let t = props.transform;
        let placed = (t * Rect::new(0.0, 0.0, w, h).to_path(0.1)).bounding_box();
        let [a, b, c, d, _, _] = t.as_coeffs();
        let axis = b.abs() < 1e-9 && c.abs() < 1e-9;
        let window = self
            .clips
            .iter()
            .filter_map(as_rect)
            .fold(None::<Rect>, |acc, r| {
                Some(acc.map_or(r, |w| w.intersect(r)))
            });
        let shown = match window {
            Some(win) if axis => placed.intersect(win),
            _ => placed,
        };
        if !(shown.width() > 0.5 && shown.height() > 0.5) {
            return;
        }
        let mut decoded: Option<(Vec<u8>, u32, u32)> = None;
        raster.with_rgba(
            |data, alpha| decoded = Some(rgba_of(&data, alpha.as_ref())),
            None,
        );
        let Some((mut rgba, mut iw, mut ih)) = decoded else {
            return;
        };
        if axis {
            // Rows and columns as shown on the page.
            if a < 0.0 {
                flip(&mut rgba, iw, ih, true);
            }
            if d < 0.0 {
                flip(&mut rgba, iw, ih, false);
            }
            if shown != placed {
                let fx = f64::from(iw) / placed.width();
                let fy = f64::from(ih) / placed.height();
                let x0 = ((shown.x0 - placed.x0) * fx).floor().max(0.0) as u32;
                let y0 = ((shown.y0 - placed.y0) * fy).floor().max(0.0) as u32;
                let x1 = (((shown.x1 - placed.x0) * fx).ceil() as u32).min(iw);
                let y1 = (((shown.y1 - placed.y0) * fy).ceil() as u32).min(ih);
                if x1 <= x0 || y1 <= y0 {
                    return;
                }
                rgba = crop(&rgba, iw, (x0, y0, x1, y1));
                iw = x1 - x0;
                ih = y1 - y0;
            }
        }
        let opacity = self.group_opacity();
        self.push(PdfItem::Image(PdfImage {
            bounds: (shown.x0, shown.y0, shown.width(), shown.height()),
            rgba,
            width: iw,
            height: ih,
            opacity,
        }));
    }

    fn pop_clip(&mut self) {
        self.clips.pop();
    }

    fn pop_transparency_group(&mut self) {
        self.opacity.pop();
    }
}

/// RGBA rows from decoded colour and an optional alpha (S126-08).
pub(crate) fn rgba_of(
    data: &ImageData,
    alpha: Option<&hayro_interpret::LumaData>,
) -> (Vec<u8>, u32, u32) {
    let (w, h) = (data.width(), data.height());
    let n = (w as usize) * (h as usize);
    let mut out = Vec::with_capacity(n * 4);
    for i in 0..n {
        let (r, g, b) = match data {
            ImageData::Rgb(d) => (d.data[i * 3], d.data[i * 3 + 1], d.data[i * 3 + 2]),
            ImageData::Luma(d) => (d.data[i], d.data[i], d.data[i]),
        };
        out.extend_from_slice(&[r, g, b, 255]);
    }
    if let Some(mask) = alpha {
        if mask.width == w && mask.height == h {
            for i in 0..n {
                out[i * 4 + 3] = mask.data[i];
            }
        } else if mask.width > 0 && mask.height > 0 {
            for y in 0..h {
                for x in 0..w {
                    let mx = (u64::from(x) * u64::from(mask.width) / u64::from(w)) as usize;
                    let my = (u64::from(y) * u64::from(mask.height) / u64::from(h)) as usize;
                    out[(y as usize * w as usize + x as usize) * 4 + 3] =
                        mask.data[my * mask.width as usize + mx];
                }
            }
        }
    }
    (out, w, h)
}

fn flip(rgba: &mut [u8], w: u32, h: u32, sideways: bool) {
    let (w, h) = (w as usize, h as usize);
    if sideways {
        for row in rgba.chunks_exact_mut(w * 4) {
            for x in 0..w / 2 {
                for k in 0..4 {
                    row.swap(x * 4 + k, (w - 1 - x) * 4 + k);
                }
            }
        }
    } else {
        for y in 0..h / 2 {
            for i in 0..w * 4 {
                rgba.swap(y * w * 4 + i, (h - 1 - y) * w * 4 + i);
            }
        }
    }
}

fn crop(rgba: &[u8], w: u32, (x0, y0, x1, y1): (u32, u32, u32, u32)) -> Vec<u8> {
    let mut out = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 4) as usize);
    for y in y0..y1 {
        let start = ((y * w + x0) * 4) as usize;
        let end = ((y * w + x1) * 4) as usize;
        out.extend_from_slice(&rgba[start..end]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
        Rect::new(x0, y0, x1, y1).to_path(0.1)
    }

    fn bbox(path: &BezPath) -> (f64, f64, f64, f64) {
        let b = path.bounding_box();
        (b.x0, b.y0, b.x1, b.y1)
    }

    #[test]
    fn s126_06_rect_clipped_by_rect_is_the_intersection() {
        // A language bar: the full bar drawn, clipped to its filled part.
        let got = resolve_clip(&rect(0.0, 0.0, 100.0, 10.0), &[rect(0.0, 0.0, 30.0, 10.0)]);
        assert_eq!(got.as_ref().map(bbox), Some((0.0, 0.0, 30.0, 10.0)));
        // Two nested rectangular clips: their intersection.
        let got = resolve_clip(
            &rect(0.0, 0.0, 100.0, 100.0),
            &[rect(10.0, 0.0, 100.0, 100.0), rect(0.0, 20.0, 50.0, 100.0)],
        );
        assert_eq!(got.as_ref().map(bbox), Some((10.0, 20.0, 50.0, 100.0)));
        // No clip: the path itself.
        let got = resolve_clip(&rect(5.0, 5.0, 6.0, 6.0), &[]);
        assert_eq!(got.as_ref().map(bbox), Some((5.0, 5.0, 6.0, 6.0)));
    }

    #[test]
    fn s126_06_fill_under_a_shaped_clip_takes_the_clip() {
        // A ring of a skill chart: a square filled under a round clip.
        let ring = kurbo::Circle::new((50.0, 50.0), 40.0).to_path(0.1);
        let got = resolve_clip(
            &rect(0.0, 0.0, 100.0, 100.0),
            &[rect(0.0, 0.0, 100.0, 100.0), ring.clone()],
        );
        assert_eq!(got, Some(ring));
    }

    #[test]
    fn s126_05_a_font_of_symbols_alone() {
        assert!(symbols_only(&[('✦', 0.6)]));
        assert!(symbols_only(&[('•', 0.3), ('→', 0.8)]));
        assert!(!symbols_only(&[('✦', 0.6), ('a', 0.5)]));
        assert!(!symbols_only(&[('7', 0.5)]), "digits are letters to read");
        assert!(!symbols_only(&[]), "nothing seen is not a symbol font");
    }

    #[test]
    fn s126_05_letter_widths_from_a_font_file() {
        let font = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/fonts/library/opensans/OpenSans-Regular.ttf"
        ))
        .expect("a font");
        let m = char_width(&font, 'm').expect("an m");
        let i = char_width(&font, 'i').expect("an i");
        assert!(m > i && m < 1.2 && i > 0.1, "m {m}, i {i}");
        assert_eq!(char_width(b"not a font", 'm'), None);
    }

    #[test]
    fn s126_06_outside_the_clip_is_left_out() {
        let got = resolve_clip(
            &rect(200.0, 0.0, 300.0, 10.0),
            &[rect(0.0, 0.0, 100.0, 100.0)],
        );
        assert_eq!(got, None);
        // A shape that is not a rectangle, partly inside: kept whole.
        let star = kurbo::Circle::new((100.0, 50.0), 20.0).to_path(0.1);
        let got = resolve_clip(&star, &[rect(0.0, 0.0, 100.0, 100.0)]);
        assert_eq!(got, Some(star));
    }
}
