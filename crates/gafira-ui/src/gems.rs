//! The gem brush of Dibujo: a stroke that lays gems along the hand instead
//! of a line.
//!
//! Each gem is a stamp: the silhouette of its shape cut as a stone of its
//! colour by the same code as the «Gema» relief, drawn once at a fixed
//! size and kept. A stroke only places stamps, so drawing costs no more
//! than copying small pictures; let go, the whole stroke becomes one image
//! element, however many gems it holds.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use egui::Color32;
use gafira_raster::finish::{GemCut, gem_stamp};

use crate::shapes::Piece;

/// The side of a kept stamp, in px: enough for a gem as large as the brush
/// goes at twice the page's px.
const STAMP: usize = 128;
/// The px of the stroke's image per page px.
const DENSITY: f64 = 2.0;
/// The longest side of a stroke's image, in px.
const MAX_SIDE: f64 = 4096.0;
/// The most gems one stroke lays.
const MAX_GEMS: usize = 3000;

/// The shape of the gems a stroke lays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum GemShape {
    Round,
    Oval,
    Square,
    Heart,
    Star,
    Drop,
    Diamond,
    /// Every shape, mixed.
    Mixed,
}

impl GemShape {
    /// The shapes, in the order of the panel.
    pub(crate) const ALL: [Self; 8] = [
        Self::Round,
        Self::Oval,
        Self::Square,
        Self::Heart,
        Self::Star,
        Self::Drop,
        Self::Diamond,
        Self::Mixed,
    ];
    /// The shapes «Variadas» picks from.
    const SINGLE: [Self; 7] = [
        Self::Round,
        Self::Oval,
        Self::Square,
        Self::Heart,
        Self::Star,
        Self::Drop,
        Self::Diamond,
    ];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Round => "draw.gem.round",
            Self::Oval => "draw.gem.oval",
            Self::Square => "draw.gem.square",
            Self::Heart => "draw.gem.heart",
            Self::Star => "draw.gem.star",
            Self::Drop => "draw.gem.drop",
            Self::Diamond => "draw.gem.diamond",
            Self::Mixed => "draw.gem.mixed",
        }
    }

    /// Whether the shape looks the same however it is turned.
    fn turns_freely(self) -> bool {
        matches!(self, Self::Round | Self::Star)
    }
}

/// The colours of gems, as in a bag of them: aqua, magenta, amber, green,
/// red, pink, blue, clear and violet.
pub(crate) const PALETTE: [u32; 9] = [
    0x35C4E8, 0xD9259B, 0xF0A020, 0x48C060, 0xD92027, 0xF28DA8, 0x1F6FE0, 0xD8DDE6, 0x9A5AD8,
];

/// How the gem brush is set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GemSetting {
    pub(crate) shape: GemShape,
    /// One colour for every gem; `None` mixes the palette.
    pub(crate) colour: Option<Color32>,
    /// The size of a gem, in page px.
    pub(crate) size: f32,
    /// The distance between gems, as a share of their size.
    pub(crate) spacing: f32,
    /// The step cut instead of the brilliant.
    pub(crate) step: bool,
}

impl Default for GemSetting {
    fn default() -> Self {
        Self {
            shape: GemShape::Round,
            colour: None,
            size: 56.0,
            spacing: 1.0,
            step: false,
        }
    }
}

/// The sizes the brush offers, in page px.
pub(crate) const SIZES: (f32, f32) = (12.0, 160.0);

/// One gem of a stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Gem {
    /// Its middle, in page px.
    pub(crate) at: [f64; 2],
    /// Its size, in page px.
    pub(crate) size: f64,
    /// Its turn, in radians.
    pub(crate) turn: f64,
    pub(crate) shape: GemShape,
    /// Its colour, 0xRRGGBB.
    pub(crate) colour: u32,
}

/// A number in `0..1` from `seed` and `n`, the same on every machine.
fn chance(seed: u64, n: u64) -> f64 {
    let mut x = seed ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// The seed of a stroke: where it starts, so the same stroke lays the same
/// gems while it is drawn and when it is kept.
fn seed_of(points: &[[f64; 2]]) -> u64 {
    points
        .first()
        .map_or(0, |p| p[0].to_bits() ^ p[1].to_bits().rotate_left(17))
}

/// The gems `setting` lays along `points` (page px): one every size ×
/// spacing along the line, each a little larger or smaller and turned, of
/// the colour and shape the setting picks. A click lays one.
pub(crate) fn gems(points: &[[f64; 2]], setting: &GemSetting) -> Vec<Gem> {
    let Some(first) = points.first() else {
        return Vec::new();
    };
    let seed = seed_of(points);
    let size = f64::from(setting.size.clamp(SIZES.0, SIZES.1));
    let step = (size * f64::from(setting.spacing.clamp(0.4, 3.0))).max(1.0);
    let gem = |n: usize, at: [f64; 2]| {
        let n = n as u64;
        let shape = match setting.shape {
            GemShape::Mixed => {
                GemShape::SINGLE[(chance(seed, n * 4) * GemShape::SINGLE.len() as f64) as usize
                    % GemShape::SINGLE.len()]
            }
            one => one,
        };
        let colour = match setting.colour {
            Some(c) => (u32::from(c.r()) << 16) | (u32::from(c.g()) << 8) | u32::from(c.b()),
            None => {
                PALETTE[(chance(seed, n * 4 + 1) * PALETTE.len() as f64) as usize % PALETTE.len()]
            }
        };
        // A little larger or smaller, and turned: fully when the shape
        // allows it, a little when it has an up.
        let scale = 0.82 + 0.36 * chance(seed, n * 4 + 2);
        let swing = if shape.turns_freely() {
            std::f64::consts::TAU
        } else {
            0.6
        };
        Gem {
            at,
            size: size * scale,
            turn: (chance(seed, n * 4 + 3) - 0.5) * swing,
            shape,
            colour,
        }
    };
    let mut out = vec![gem(0, *first)];
    let mut walked = 0.0;
    let mut next = step;
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        while length > 0.0 && next <= walked + length && out.len() < MAX_GEMS {
            let t = (next - walked) / length;
            out.push(gem(
                out.len(),
                [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t],
            ));
            next += step;
        }
        walked += length;
    }
    out
}

/// The coverage of `shape` in a [`STAMP`] px square, with a margin of 3 px.
fn mask(shape: GemShape) -> Vec<f32> {
    use kurbo::Shape as _;
    let side = STAMP as f64;
    let inner = kurbo::Rect::new(3.0, 3.0, side - 3.0, side - 3.0);
    let piece = |piece: Piece| -> kurbo::BezPath {
        crate::shapes::built(piece).map_or_else(kurbo::BezPath::new, |(path, aspect)| {
            // The piece in its own proportions, centred in the square.
            let (w, h) = if aspect >= 1.0 {
                (inner.width(), inner.width() / aspect)
            } else {
                (inner.height() * aspect, inner.height())
            };
            let at = kurbo::Affine::translate(((side - w) / 2.0, (side - h) / 2.0));
            at * crate::shapes::bez(&path, w, h)
        })
    };
    let path = match shape {
        GemShape::Round | GemShape::Mixed => {
            kurbo::Circle::new((side / 2.0, side / 2.0), side / 2.0 - 3.0).to_path(0.1)
        }
        GemShape::Oval => kurbo::Ellipse::new(
            (side / 2.0, side / 2.0),
            (side / 2.0 - 3.0, side * 0.34),
            0.0,
        )
        .to_path(0.1),
        GemShape::Square => kurbo::RoundedRect::from_rect(inner.inset(-8.0), 14.0).to_path(0.1),
        GemShape::Heart => piece(Piece::Heart),
        GemShape::Star => piece(Piece::Star5),
        GemShape::Drop => piece(Piece::Drop),
        GemShape::Diamond => piece(Piece::Diamond),
    };
    let mut out = vec![0.0; STAMP * STAMP];
    if let (Some(path), Some(mut pixmap)) = (
        crate::canvas::skia_path(&path),
        tiny_skia::Pixmap::new(STAMP as u32, STAMP as u32),
    ) {
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(255, 255, 255, 255);
        paint.anti_alias = true;
        pixmap.fill_path(
            &path,
            &paint,
            tiny_skia::FillRule::Winding,
            tiny_skia::Transform::identity(),
            None,
        );
        for (o, px) in out.iter_mut().zip(pixmap.pixels()) {
            *o = f32::from(px.alpha()) / 255.0;
        }
    }
    out
}

/// sRGB 8 bits to linear.
fn linear(v: u8) -> f32 {
    let c = f32::from(v) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Linear to sRGB 8 bits.
fn srgb8(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let c = if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (c * 255.0).round() as u8
}

/// The stamp of a gem of `shape`, `colour` and cut: [`STAMP`] px square,
/// premultiplied sRGB, made the first time and kept.
pub(crate) fn stamp(shape: GemShape, colour: u32, step: bool) -> Arc<Vec<u8>> {
    stamp_at(shape, colour, step, 0)
}

/// The smaller copies of a stamp: each level halves its side.
const LEVELS: u8 = 2;

/// The stamp at `level`: its side is [`STAMP`] halved that many times, so a
/// small gem is drawn from a stamp near its size and stays clean.
fn stamp_at(shape: GemShape, colour: u32, step: bool, level: u8) -> Arc<Vec<u8>> {
    static KEPT: OnceLock<Mutex<Kept>> = OnceLock::new();
    let kept = KEPT.get_or_init(|| Mutex::new(HashMap::new()));
    let level = level.min(LEVELS);
    let key = (shape, colour & 0x00FF_FFFF, step, level);
    if let Some(found) = kept.lock().ok().and_then(|k| k.get(&key).cloned()) {
        return found;
    }
    if level > 0 {
        // Each px, the mean of the four above it (premultiplied).
        let above = stamp_at(shape, colour, step, level - 1);
        let side = STAMP >> level;
        let wide = side * 2;
        let mut bytes = Vec::with_capacity(side * side * 4);
        for y in 0..side {
            for x in 0..side {
                for c in 0..4 {
                    let at = |dx: usize, dy: usize| {
                        u32::from(above[((y * 2 + dy) * wide + x * 2 + dx) * 4 + c])
                    };
                    bytes.push(((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8);
                }
            }
        }
        let made = Arc::new(bytes);
        if let Ok(mut k) = kept.lock() {
            k.insert(key, Arc::clone(&made));
        }
        return made;
    }
    let rgb = [
        linear((colour >> 16) as u8),
        linear((colour >> 8) as u8),
        linear(colour as u8),
    ];
    let cut = if step {
        GemCut::Step
    } else {
        GemCut::Brilliant
    };
    // Each shape and colour its own sparkle.
    let seed = u64::from(colour) ^ ((shape as u64) << 40);
    let lin = gem_stamp(&mask(shape), STAMP, rgb, cut, seed);
    let bytes: Vec<u8> = lin
        .chunks_exact(4)
        .flat_map(|p| {
            let a = p[3].clamp(0.0, 1.0);
            // Straight colour through the curve, premultiplied again.
            let un = |c: f32| if a > 0.0 { c / a } else { 0.0 };
            let ch = |c: f32| (f32::from(srgb8(un(c))) * a).round() as u8;
            [ch(p[0]), ch(p[1]), ch(p[2]), (a * 255.0).round() as u8]
        })
        .collect();
    let made = Arc::new(bytes);
    if let Ok(mut k) = kept.lock() {
        k.insert(key, Arc::clone(&made));
    }
    made
}

/// The stamps made so far, by shape, colour, cut and level.
type Kept = HashMap<(GemShape, u32, bool, u8), Arc<Vec<u8>>>;

/// A stroke of gems as one picture.
#[derive(Clone, Debug)]
pub(crate) struct Picture {
    /// Its PNG.
    pub(crate) png: Vec<u8>,
    /// The box it covers on the page: `x, y, w, h` in page px.
    pub(crate) at: [f64; 4],
}

/// A stroke of gems as one picture: its PNG, its size in px, and the box
/// it covers on the page (`x, y, w, h` in page px). `None` for no gems.
pub(crate) fn picture(gems: &[Gem], step: bool) -> Option<Picture> {
    if gems.is_empty() {
        return None;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for g in gems {
        // Turned, a gem reaches its diagonal.
        let r = g.size * 0.75;
        x0 = x0.min(g.at[0] - r);
        y0 = y0.min(g.at[1] - r);
        x1 = x1.max(g.at[0] + r);
        y1 = y1.max(g.at[1] + r);
    }
    let (bw, bh) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
    let k = DENSITY.min(MAX_SIDE / bw.max(bh));
    let (pw, ph) = (
        (bw * k).ceil().max(1.0) as u32,
        (bh * k).ceil().max(1.0) as u32,
    );
    let mut canvas = tiny_skia::Pixmap::new(pw, ph)?;
    let paint = tiny_skia::PixmapPaint {
        quality: tiny_skia::FilterQuality::Bilinear,
        ..tiny_skia::PixmapPaint::default()
    };
    for g in gems {
        // The smallest stamp that is still as large as the gem.
        let mut level = 0u8;
        while level < LEVELS && (STAMP >> (level + 1)) as f64 >= g.size * k {
            level += 1;
        }
        let side = STAMP >> level;
        let bytes = stamp_at(g.shape, g.colour, step, level);
        let Some(sprite) = tiny_skia::PixmapRef::from_bytes(&bytes, side as u32, side as u32)
        else {
            continue;
        };
        // The stamp scaled to the gem, turned about its middle, on its spot.
        let s = (g.size * k / side as f64) as f32;
        let half = side as f32 / 2.0;
        let at = tiny_skia::Transform::from_translate(-half, -half)
            .post_scale(s, s)
            .post_rotate(g.turn.to_degrees() as f32)
            .post_translate(((g.at[0] - x0) * k) as f32, ((g.at[1] - y0) * k) as f32);
        canvas.draw_pixmap(0, 0, sprite, &paint, at, None);
    }
    // Straight alpha for the PNG.
    let straight: Vec<u8> = canvas
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    use image::ImageEncoder as _;
    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(&straight, pw, ph, image::ExtendedColorType::Rgba8)
        .ok()?;
    Some(Picture {
        png,
        at: [x0, y0, bw, bh],
    })
}

/// The texture of a stamp, uploaded once and kept by egui.
pub(crate) fn texture(
    ctx: &egui::Context,
    shape: GemShape,
    colour: u32,
    step: bool,
) -> egui::TextureId {
    let id = egui::Id::new(("gafira.gem", shape, colour & 0x00FF_FFFF, step));
    if let Some(found) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return found.id();
    }
    let bytes = stamp(shape, colour, step);
    let image = egui::ColorImage::from_rgba_premultiplied([STAMP, STAMP], &bytes);
    // With smaller copies, so a small gem on screen stays clean.
    let options = egui::TextureOptions {
        mipmap_mode: Some(egui::TextureFilter::Linear),
        ..egui::TextureOptions::LINEAR
    };
    let handle = ctx.load_texture("gem", image, options);
    let texture = handle.id();
    ctx.data_mut(|d| d.insert_temp(id, handle));
    texture
}

/// Paints `gem` with its middle at `at` (screen) and `size` screen points,
/// turned, at `opacity`.
pub(crate) fn paint(
    painter: &egui::Painter,
    gem: &Gem,
    (at, size): (egui::Pos2, f32),
    (step, opacity): (bool, f32),
) {
    let texture = texture(painter.ctx(), gem.shape, gem.colour, step);
    let (sin, cos) = (gem.turn as f32).sin_cos();
    let half = size / 2.0;
    let corner = |x: f32, y: f32| at + egui::vec2(x * cos - y * sin, x * sin + y * cos) * half;
    let tint = Color32::WHITE.gamma_multiply(opacity);
    let mut mesh = egui::Mesh::with_texture(texture);
    for (x, y, u, v) in [
        (-1.0, -1.0, 0.0, 0.0),
        (1.0, -1.0, 1.0, 0.0),
        (1.0, 1.0, 1.0, 1.0),
        (-1.0, 1.0, 0.0, 1.0),
    ] {
        mesh.vertices.push(egui::epaint::Vertex {
            pos: corner(x, y),
            uv: egui::pos2(u, v),
            color: tint,
        });
    }
    mesh.indices.extend([0, 1, 2, 0, 2, 3]);
    painter.add(egui::Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(length: f64) -> Vec<[f64; 2]> {
        vec![[100.0, 100.0], [100.0 + length, 100.0]]
    }

    #[test]
    fn s130_02_gems_follow_the_stroke_one_per_step() {
        let setting = GemSetting {
            size: 40.0,
            spacing: 1.0,
            ..GemSetting::default()
        };
        let laid = gems(&line(400.0), &setting);
        // At 0, 40, 80, …, 400.
        assert_eq!(laid.len(), 11);
        assert!((laid[5].at[0] - 300.0).abs() < 1e-9 && laid[5].at[1] == 100.0);
        // Twice the spacing, half the gems.
        let wide = gems(
            &line(400.0),
            &GemSetting {
                spacing: 2.0,
                ..setting
            },
        );
        assert_eq!(wide.len(), 6);
        // A click lays one.
        assert_eq!(gems(&[[5.0, 5.0]], &setting).len(), 1);
        assert!(gems(&[], &setting).is_empty());
    }

    #[test]
    fn s130_02_the_same_stroke_lays_the_same_gems() {
        let setting = GemSetting {
            shape: GemShape::Mixed,
            ..GemSetting::default()
        };
        let a = gems(&line(600.0), &setting);
        assert_eq!(a, gems(&line(600.0), &setting));
        // Mixed: more than one shape and colour, never «Mixed» itself.
        let shapes: std::collections::HashSet<_> = a.iter().map(|g| g.shape).collect();
        let colours: std::collections::HashSet<_> = a.iter().map(|g| g.colour).collect();
        assert!(shapes.len() > 2 && colours.len() > 2);
        assert!(!shapes.contains(&GemShape::Mixed));
        // One colour asked: every gem has it.
        let red = gems(
            &line(300.0),
            &GemSetting {
                colour: Some(Color32::from_rgb(200, 10, 20)),
                ..setting
            },
        );
        assert!(red.iter().all(|g| g.colour == 0x00C8_0A14));
    }

    #[test]
    fn s130_03_a_stamp_is_made_once_and_holds_a_gem() {
        let a = stamp(GemShape::Heart, 0xD92027, false);
        let b = stamp(GemShape::Heart, 0xD92027, false);
        assert!(Arc::ptr_eq(&a, &b), "kept, not made again");
        assert_eq!(a.len(), STAMP * STAMP * 4);
        // Clear in the corner, red and solid in the body of the heart.
        assert_eq!(a[3], 0);
        let i = (STAMP * 45 + STAMP / 2 - 26) * 4;
        assert_eq!(a[i + 3], 255);
        assert!(a[i] > a[i + 2]);
    }

    #[test]
    fn s130_03_a_stroke_becomes_one_picture_in_its_box() {
        let setting = GemSetting {
            size: 40.0,
            ..GemSetting::default()
        };
        let laid = gems(&line(200.0), &setting);
        let Picture {
            png,
            at: [x, y, w, h],
        } = picture(&laid, false).expect("a picture");
        let decoded = image::load_from_memory(&png).expect("a PNG");
        let (pw, ph) = (decoded.width(), decoded.height());
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
        // The box holds every gem, with room for its turn.
        assert!(x < 100.0 - 15.0 && x + w > 300.0 + 15.0, "{x} {w}");
        assert!(y < 100.0 - 15.0 && y + h > 100.0 + 15.0);
        // Two px per page px.
        assert!((f64::from(pw) - w * 2.0).abs() <= 1.0 && (f64::from(ph) - h * 2.0).abs() <= 1.0);
        assert!(picture(&[], false).is_none());
    }

    #[test]
    #[ignore = "writes a sample sheet for review"]
    fn sample_sheet() {
        let mut all = Vec::new();
        for (row, shape) in GemShape::SINGLE.into_iter().enumerate() {
            for (col, colour) in PALETTE.into_iter().enumerate() {
                all.push(Gem {
                    at: [60.0 + col as f64 * 110.0, 60.0 + row as f64 * 110.0],
                    size: 100.0,
                    turn: 0.0,
                    shape,
                    colour,
                });
            }
        }
        for (name, step) in [("brilliant", false), ("step", true)] {
            let png = picture(&all, step).expect("a picture").png;
            std::fs::write(std::env::temp_dir().join(format!("gems-{name}.png")), png).unwrap();
        }
    }

    #[test]
    fn s130_03_a_small_gem_comes_from_a_smaller_stamp() {
        let full = stamp_at(GemShape::Round, 0x1F6FE0, false, 0);
        let half = stamp_at(GemShape::Round, 0x1F6FE0, false, 1);
        let quarter = stamp_at(GemShape::Round, 0x1F6FE0, false, 2);
        assert_eq!(half.len(), full.len() / 4);
        assert_eq!(quarter.len(), full.len() / 16);
        // Solid in the middle and clear in the corner at every level.
        for (bytes, side) in [(&half, STAMP / 2), (&quarter, STAMP / 4)] {
            assert_eq!(bytes[(side / 2 * side + side / 2) * 4 + 3], 255);
            assert_eq!(bytes[3], 0);
        }
    }
}
