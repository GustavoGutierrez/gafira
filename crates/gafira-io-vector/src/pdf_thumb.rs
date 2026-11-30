//! Spec 126 (S126-12): a small picture of a PDF page for the Biblioteca,
//! drawn with tiny-skia (already in the tree through resvg): its fills,
//! strokes, clips, glyph outlines and pictures, on white.

use hayro_interpret::font::Glyph as PdfGlyph;
use hayro_interpret::kurbo::{self as hk, PathEl, Shape};
use hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, FillRule, Image, ImageData,
    ImageDrawProps, InterpreterCache, InterpreterSettings, Paint, SoftMask, TransformExt,
    interpret_page,
};
use hayro_syntax::Pdf;
use resvg::tiny_skia as sk;

use crate::VectorError;

/// Page `index` of a PDF drawn with its longest side `side` px (at most
/// 2048): straight RGBA and its size.
///
/// # Errors
/// [`VectorError::Unreadable`] for a file that is not a readable PDF, or an
/// index past its last page.
pub fn pdf_thumbnail(
    bytes: &[u8],
    index: usize,
    side: f32,
) -> Result<(Vec<u8>, u32, u32), VectorError> {
    let pdf = Pdf::new(bytes.to_vec()).map_err(|_| VectorError::Unreadable)?;
    let page = pdf.pages().get(index).ok_or(VectorError::Unreadable)?;
    let (w, h) = page.render_dimensions();
    let scale = side.clamp(1.0, 2048.0) / w.max(h).max(1.0);
    // Within 1..=2048: the casts are exact.
    let (pw, ph) = (
        (w * scale).round().max(1.0) as u32,
        (h * scale).round().max(1.0) as u32,
    );
    let mut pixmap = sk::Pixmap::new(pw, ph).ok_or(VectorError::Unreadable)?;
    pixmap.fill(sk::Color::WHITE);
    let transform = hk::Affine::scale(f64::from(scale)) * page.initial_transform(true).to_kurbo();
    let cache = InterpreterCache::new();
    let mut context = Context::new(
        transform,
        hk::Rect::new(0.0, 0.0, f64::from(pw), f64::from(ph)),
        &cache,
        pdf.xref(),
        InterpreterSettings::default(),
    );
    let mut painter = Painter {
        pixmap,
        masks: Vec::new(),
        opacity: Vec::new(),
    };
    interpret_page(page, &mut context, &mut painter);
    let straight = painter
        .pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    Ok((straight, pw, ph))
}

struct Painter {
    pixmap: sk::Pixmap,
    masks: Vec<Option<sk::Mask>>,
    opacity: Vec<f32>,
}

/// `path` moved by `at`, for tiny-skia.
fn sk_path(path: &hk::BezPath, at: hk::Affine) -> Option<sk::Path> {
    let p = |q: hk::Point| {
        let q = at * q;
        (q.x as f32, q.y as f32)
    };
    let mut b = sk::PathBuilder::new();
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(a) => {
                let (x, y) = p(a);
                b.move_to(x, y);
            }
            PathEl::LineTo(a) => {
                let (x, y) = p(a);
                b.line_to(x, y);
            }
            PathEl::QuadTo(a, c) => {
                let ((ax, ay), (cx, cy)) = (p(a), p(c));
                b.quad_to(ax, ay, cx, cy);
            }
            PathEl::CurveTo(a, c, d) => {
                let ((ax, ay), (cx, cy), (dx, dy)) = (p(a), p(c), p(d));
                b.cubic_to(ax, ay, cx, cy, dx, dy);
            }
            PathEl::ClosePath => b.close(),
        }
    }
    b.finish()
}

fn rule(fill: &FillRule) -> sk::FillRule {
    match fill {
        FillRule::NonZero => sk::FillRule::Winding,
        FillRule::EvenOdd => sk::FillRule::EvenOdd,
    }
}

impl Painter {
    fn mask(&self) -> Option<&sk::Mask> {
        self.masks.last().and_then(Option::as_ref)
    }

    fn paint(&self, paint: &Paint<'_>) -> sk::Paint<'static> {
        let [r, g, b, a] = match paint {
            Paint::Color(c) => c.to_rgba().components(),
            Paint::Pattern(_) => [0.5, 0.5, 0.5, 1.0],
        };
        let alpha = a * self.opacity.iter().product::<f32>();
        let mut out = sk::Paint::default();
        out.set_color(
            sk::Color::from_rgba(r, g, b, alpha.clamp(0.0, 1.0)).unwrap_or(sk::Color::BLACK),
        );
        out.anti_alias = true;
        out
    }

    fn fill(
        &mut self,
        path: &hk::BezPath,
        at: hk::Affine,
        paint: &sk::Paint<'_>,
        fill: sk::FillRule,
    ) {
        if let Some(path) = sk_path(path, at) {
            let mask = self.masks.last().and_then(Option::as_ref).cloned();
            self.pixmap
                .fill_path(&path, paint, fill, sk::Transform::identity(), mask.as_ref());
        }
    }
}

impl<'a> Device<'a> for Painter {
    fn draw_path(&mut self, path: &hk::BezPath, props: DrawProps<'a>, mode: &DrawMode) {
        let paint = self.paint(&props.paint);
        let at = props.transform;
        let stroke = |this: &mut Self, width: f32| {
            if let Some(p) = sk_path(path, at) {
                let scale = at.determinant().abs().sqrt() as f32;
                let stroke = sk::Stroke {
                    width: (width * scale).max(0.5),
                    ..sk::Stroke::default()
                };
                let mask = this.mask().cloned();
                this.pixmap.stroke_path(
                    &p,
                    &paint,
                    &stroke,
                    sk::Transform::identity(),
                    mask.as_ref(),
                );
            }
        };
        match mode {
            DrawMode::Fill(f) => self.fill(path, at, &paint, rule(f)),
            DrawMode::Stroke(s) => stroke(self, s.line_width),
            DrawMode::FillAndStroke(f, s) => {
                self.fill(path, at, &paint, rule(f));
                stroke(self, s.line_width);
            }
            DrawMode::Invisible => {}
        }
    }

    fn push_clip_path(&mut self, clip: &ClipPath) {
        let size = (self.pixmap.width(), self.pixmap.height());
        let mask = sk_path(&clip.path, hk::Affine::IDENTITY).and_then(|path| {
            let mut mask = match self.mask() {
                Some(m) => m.clone(),
                None => {
                    let mut m = sk::Mask::new(size.0, size.1)?;
                    m.data_mut().fill(255);
                    m
                }
            };
            mask.intersect_path(&path, rule(&clip.fill), true, sk::Transform::identity());
            Some(mask)
        });
        self.masks.push(mask);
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
        let paint = self.paint(&props.paint);
        for glyph in run.glyphs() {
            if let PdfGlyph::Outline(o) = &**glyph {
                let at = props.transform * glyph.transform();
                self.fill(&o.outline(), at, &paint, sk::FillRule::Winding);
            }
        }
    }

    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        let Image::Raster(raster) = image else {
            return;
        };
        let (w, h) = (raster.width(), raster.height());
        // A thumbnail needs no more pixels than it shows.
        let shown = (props.transform
            * hk::Rect::new(0.0, 0.0, f64::from(w), f64::from(h)).to_path(0.1))
        .bounding_box();
        let target = (
            (shown.width().ceil() as u32).clamp(1, w.max(1)),
            (shown.height().ceil() as u32).clamp(1, h.max(1)),
        );
        let mut decoded: Option<sk::Pixmap> = None;
        raster.with_rgba(
            |data, alpha| decoded = pixmap_of(&data, alpha.as_ref()),
            Some(target),
        );
        let Some(picture) = decoded else {
            return;
        };
        // Image space is its own px, `w` × `h`; the decoded one may be smaller.
        let (sx, sy) = (
            w as f32 / picture.width() as f32,
            h as f32 / picture.height() as f32,
        );
        let [a, b, c, d, e, f] = props.transform.as_coeffs();
        let t = sk::Transform::from_row(a as f32, b as f32, c as f32, d as f32, e as f32, f as f32)
            .pre_scale(sx, sy);
        let paint = sk::PixmapPaint {
            opacity: self.opacity.iter().product::<f32>().clamp(0.0, 1.0),
            quality: sk::FilterQuality::Bilinear,
            ..sk::PixmapPaint::default()
        };
        let mask = self.mask().cloned();
        self.pixmap
            .draw_pixmap(0, 0, picture.as_ref(), &paint, t, mask.as_ref());
    }

    fn pop_clip(&mut self) {
        self.masks.pop();
    }

    fn pop_transparency_group(&mut self) {
        self.opacity.pop();
    }
}

fn pixmap_of(data: &ImageData, alpha: Option<&hayro_interpret::LumaData>) -> Option<sk::Pixmap> {
    let (rgba, w, h) = crate::pdf_page::rgba_of(data, alpha);
    let mut pixmap = sk::Pixmap::new(w, h)?;
    for (px, c) in pixmap.pixels_mut().iter_mut().zip(rgba.chunks_exact(4)) {
        *px = sk::ColorU8::from_rgba(c[0], c[1], c[2], c[3]).premultiply();
    }
    Some(pixmap)
}
