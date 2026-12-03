//! The recipes of each medium (spec 137 §4). Each one takes the photo, as
//! planes, and returns the drawing in straight linear RGB.

use gafira_color::Oklab;
use gafira_doc::{ImageArt, ImageArtMedium};

use super::field::{
    Anchor, EPS, Lab, Plane, bilateral, broad_edges, edges, flow, gauss, gauss_by, gradient, hatch,
    mix, noise, planes, sat, smooth, strands,
};
use super::technical;

/// A colour plane by plane, in linear RGB.
pub(super) type Rgb = [Plane; 3];

/// The photo, ready to be drawn.
pub(super) struct Photo {
    pub alpha: Plane,
    /// Oklab, see-through pixels filled from their neighbours.
    pub lab: Lab,
    pub anchor: Anchor,
}

impl Photo {
    pub fn w(&self) -> usize {
        self.alpha.w
    }

    pub fn h(&self) -> usize {
        self.alpha.h
    }

    /// `length` reference pixels in pixels.
    pub fn px(&self, length: f32) -> f32 {
        length * self.anchor.unit
    }

    fn noise(&self, seed: u64, cells: &[f32]) -> Plane {
        noise(self.w(), self.h(), self.anchor, seed, cells)
    }
}

/// Neutral paper for graphite and charcoal; warm paper for colour.
const GREY_PAPER: [f32; 3] = [0.89, 0.89, 0.89];
const WARM_PAPER: [f32; 3] = [0.93, 0.9, 0.83];

/// A share of a control.
pub(super) fn share(v: f64) -> f32 {
    // 0 to 100: the cast loses nothing that counts.
    (v / 100.0) as f32
}

pub(super) fn seeded(art: &ImageArt, salt: u64) -> u64 {
    (u64::from(art.seed) << 8) ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// The paper: its colour with its relief, and how much pigment it takes.
struct Paper {
    color: Rgb,
    takes: Plane,
}

fn paper(photo: &Photo, art: &ImageArt, tint: [f32; 3], cells: &[f32]) -> (Paper, Plane) {
    let relief = photo.noise(seeded(art, 1), cells);
    let g = share(art.grain);
    let color = tint.map(|t| relief.map(|n| t * (1.0 - 0.15 * g * (1.0 - n))));
    let takes = relief.map(|n| sat(1.0 - 0.9 * g * (1.0 - n)));
    (Paper { color, takes }, relief)
}

/// A layer of `pigment` over `paper`, `a` of it: optical densities add, so
/// half a layer of a dark pigment is already dark, as on paper.
fn layer(paper: f32, pigment: f32, a: f32) -> f32 {
    let p = paper.max(EPS);
    p * (pigment.clamp(EPS, 1.0) / p).powf(sat(a))
}

/// `pigment` over `paper` with coverage `a`.
fn deposit(paper: &Rgb, pigment: [f32; 3], a: &Plane) -> Rgb {
    let mut out = paper.clone();
    for (c, p) in out.iter_mut().zip(pigment) {
        *c = c.zip(a, |c, a| layer(c, p, a));
    }
    out
}

/// Draws `photo` with the medium of `art`.
pub(super) fn draw(photo: &Photo, art: &ImageArt) -> Rgb {
    match art.medium {
        ImageArtMedium::GraphiteSketch => graphite(photo, art, 0.85, 0.22),
        ImageArtMedium::GraphiteShaded => graphite(photo, art, 0.72, 0.9),
        ImageArtMedium::ColoredPencil => colored_pencil(photo, art),
        ImageArtMedium::Watercolor => watercolor(photo, art),
        ImageArtMedium::Charcoal => charcoal(photo, art),
        ImageArtMedium::ArchitecturalInk => technical::architectural_ink(photo, art),
        ImageArtMedium::TechnicalIllustration => technical::illustration(photo, art),
        ImageArtMedium::Blueprint => technical::blueprint(photo, art),
        ImageArtMedium::TopographicLines => technical::topographic(photo, art),
        ImageArtMedium::MicroStipple => technical::stipple(photo, art),
    }
}

/// Where hatching stops: out of the photo or across a strong edge.
fn stops<'a>(photo: &'a Photo, lines: &'a Plane) -> impl Fn(f32, f32) -> bool + 'a {
    let opaque = photo.alpha.v.iter().all(|a| *a >= 1.0);
    move |x, y| (!opaque && photo.alpha.nearest(x, y) < 0.05) || lines.nearest(x, y) > 0.6
}

/// Graphite (§4.1): lines, a tone and two hatchings over grey paper.
fn graphite(photo: &Photo, art: &ImageArt, stroke: f32, shading: f32) -> Rgb {
    let base = bilateral(&photo.lab, &photo.alpha, photo.px(2.5), 0.07);
    let ls = &base.l;
    let direction = flow(ls, photo.px(3.0).max(1.0), photo.anchor.unit, -0.7);
    let lines = edges(ls, &photo.alpha, photo.px(1.1).max(0.6), &direction.sure);
    let (paper, _) = paper(photo, art, GREY_PAPER, &[7.0, 2.6, 1.1]);
    let k_stroke = stroke * share(art.primary) * 2.0;
    let k_shade = shading * share(art.secondary) * 2.0;
    let dark = ls.map(|l| 1.0 - l);
    let reach = photo.px(12.0).max(2.0);
    let stop = stops(photo, &lines);
    let one = strands(photo.w(), photo.h(), photo.anchor, seeded(art, 2), 1.3);
    let two = strands(photo.w(), photo.h(), photo.anchor, seeded(art, 3), 1.3);
    let h1 = hatch(&one, &direction, 0.0, reach, &stop, &|i| {
        k_shade <= 0.0 || dark.v[i] < 0.18
    });
    let h2 = hatch(&two, &direction, 0.75, reach, &stop, &|i| {
        k_shade <= 0.0 || dark.v[i] < 0.58
    });
    let (lo, hi) = (0.46, 0.57);
    let a = Plane::from_fn(photo.w(), photo.h(), |x, y| {
        let i = y * photo.w() + x;
        let (d, m) = (dark.v[i], paper.takes.v[i]);
        let line = k_stroke * 1.2 * lines.v[i] * (0.82 + 0.18 * m);
        let tone = k_shade * 0.45 * smooth(0.16, 0.94, d).powf(1.35) * m;
        let first = k_shade * 0.62 * smooth(0.18, 0.75, d) * smooth(lo, hi, 1.0 - h1.v[i]) * m;
        let second = k_shade * 0.5 * smooth(0.58, 0.94, d) * smooth(lo, hi, 1.0 - h2.v[i]) * m;
        1.0 - (1.0 - sat(line)) * (1.0 - sat(tone)) * (1.0 - sat(first)) * (1.0 - sat(second))
    });
    deposit(&paper.color, [0.035; 3], &a)
}

/// The size of the change of colour, per reference pixel.
fn chroma_edges(lab: &Lab, unit: f32, also_light: bool) -> Plane {
    let per_ref = unit;
    let (ax, ay) = gradient(&lab.a, per_ref);
    let (bx, by) = gradient(&lab.b, per_ref);
    let (lx, ly) = gradient(&lab.l, per_ref);
    let light = if also_light { 1.0 } else { 0.0 };
    Plane::from_fn(lab.l.w, lab.l.h, |x, y| {
        let i = y * lab.l.w + x;
        (ax.v[i].powi(2)
            + ay.v[i].powi(2)
            + bx.v[i].powi(2)
            + by.v[i].powi(2)
            + light * (lx.v[i].powi(2) + ly.v[i].powi(2)))
        .sqrt()
    })
}

/// Coloured pencil (§4.2): the local colour, lighter and less saturated,
/// hatched over warm paper, with contours in its own colour.
fn colored_pencil(photo: &Photo, art: &ImageArt) -> Rgb {
    let base = bilateral(&photo.lab, &photo.alpha, photo.px(2.5), 0.06);
    let direction = flow(&base.l, photo.px(3.0).max(1.0), photo.anchor.unit, -0.7);
    let lines = edges(
        &base.l,
        &photo.alpha,
        photo.px(1.1).max(0.6),
        &direction.sure,
    );
    let color_lines = chroma_edges(&base, photo.anchor.unit, false).zip(&direction.sure, |m, k| {
        smooth(0.02, 0.08, m) * mix(0.3, 1.0, k)
    });
    let (paper, _) = paper(photo, art, WARM_PAPER, &[6.0, 2.2, 1.0]);
    let strands = strands(photo.w(), photo.h(), photo.anchor, seeded(art, 2), 1.3);
    let stop = stops(photo, &lines);
    let h1 = hatch(
        &strands,
        &direction,
        0.0,
        photo.px(10.0).max(2.0),
        &stop,
        &|_| false,
    );
    let color = share(art.primary) * 2.0;
    let k_stroke = 0.7 * share(art.secondary) * 2.0;
    planes(photo.w(), photo.h(), |i| {
        let (l, a, b) = (base.l.v[i], base.a.v[i], base.b.v[i]);
        let lighter = l + 0.12 * l * (1.0 - l);
        let k_c = sat(0.78 - 0.18 * smooth(0.48, 0.97, l)) * color;
        let pigment = Oklab {
            l: lighter,
            a: a * k_c,
            b: b * k_c,
        }
        .into_gamut()
        .to_linear_srgb();
        let chroma = a.hypot(b);
        let d = 1.0 - l;
        let a_base =
            (0.2 + 0.75 * smooth(0.05, 0.8, d) + 0.3 * smooth(0.02, 0.15, chroma)).min(0.95);
        let a_color = sat(a_base * (0.55 + 0.45 * h1.v[i]) * paper.takes.v[i]);
        let a_edge = sat(k_stroke * lines.v[i].max(color_lines.v[i]) * 0.5);
        let paper = [0, 1, 2].map(|c| paper.color[c].v[i]);
        [0, 1, 2].map(|c| {
            let p = pigment[c].clamp(0.0, 1.0);
            layer(layer(paper[c], p, a_color), 0.76 * p, a_edge)
        })
    })
}

/// Watercolour (§4.3): soft washes with paper left white, pigment gathered
/// on the dark side of the edges, and grain where there is pigment.
fn watercolor(photo: &Photo, art: &ImageArt) -> Rgb {
    let fine = bilateral(&photo.lab, &photo.alpha, photo.px(4.0), 0.09);
    let flood = share(art.primary);
    // More wash: a wider base that leads more, and spreads further.
    let broad = bilateral(&photo.lab, &photo.alpha, photo.px(8.0 + 14.0 * flood), 0.1);
    let wash = flood.powf(0.6);
    let mixed = Lab {
        l: fine.l.zip(&broad.l, |a, b| mix(a, b, wash)),
        a: fine.a.zip(&broad.a, |a, b| mix(a, b, wash)),
        b: fine.b.zip(&broad.b, |a, b| mix(a, b, wash)),
    };
    // The wash spreads a little, less where edges are strong.
    let strong = chroma_edges(&mixed, photo.anchor.unit, true).map(|m| smooth(0.012, 0.055, m));
    let jx = photo.noise(seeded(art, 4), &[24.0, 11.0]);
    let jy = photo.noise(seeded(art, 5), &[24.0, 11.0]);
    let amp = photo.px(1.6) * (1.0 + 4.0 * flood);
    let (w, h) = (photo.w(), photo.h());
    let moved = |p: &Plane| {
        Plane::from_fn(w, h, |x, y| {
            let i = y * w + x;
            let k = amp * (1.0 - strong.v[i]);
            p.sample(
                x as f32 + k * (jx.v[i] - 0.5),
                y as f32 + k * (jy.v[i] - 0.5),
            )
        })
    };
    let spread = Lab {
        l: moved(&mixed.l),
        a: moved(&mixed.a),
        b: moved(&mixed.b),
    };
    let (paper, relief) = paper(photo, art, WARM_PAPER, &[8.0, 3.0, 1.2]);
    let edge = chroma_edges(&spread, photo.anchor.unit, true).map(|m| smooth(0.012, 0.055, m));
    let around = gauss(&spread.l, photo.px(3.0).max(0.8));
    let inside = around.zip(&spread.l, |g, l| smooth(0.002, 0.018, g - l));
    // The edge widened onto both sides, kept on its dark one.
    let edge = gauss(&edge, photo.px(2.5).max(0.8)).map(|e| sat(2.0 * e));
    let rim = gauss(&edge.zip(&inside, |e, i| e * i), photo.px(1.5).max(0.6));
    let k_grain = 0.8 * share(art.grain);
    let k_rim = share(art.secondary);
    planes(w, h, |i| {
        let (l, a, b) = (spread.l.v[i], spread.a.v[i], spread.b.v[i]);
        let keep = smooth(0.7, 0.95, l) * (1.0 - smooth(0.015, 0.11, a.hypot(b)));
        let cover = 0.8 * (1.0 - keep);
        // A wash is lighter than the paint it comes from.
        let pigment = Oklab {
            l: l + 0.18 * l * (1.0 - l),
            a,
            b,
        }
        .into_gamut()
        .to_linear_srgb();
        let shift = k_grain * (relief.v[i] - 0.5) * cover + k_rim * rim.v[i];
        [0, 1, 2].map(|c| {
            let paper = paper.color[c].v[i];
            let washed = layer(paper, pigment[c].clamp(0.0, 1.0), cover);
            let density = (-(washed / paper.max(EPS)).clamp(EPS, 1.0).ln()).min(1.2);
            sat(washed * (-density * shift).exp())
        })
    })
}

/// Charcoal (§4.4): smudged masses, broad broken strokes, matt blacks and
/// lifted lights on grey paper.
fn charcoal(photo: &Photo, art: &ImageArt) -> Rgb {
    let base = bilateral(&photo.lab, &photo.alpha, photo.px(3.0), 0.08);
    let ls = &base.l;
    let (paper, relief) = paper(photo, art, GREY_PAPER, &[9.0, 3.5, 1.6]);
    let contrast = share(art.primary);
    let shift = 0.16 * (0.5 - contrast);
    let (lo, hi) = (0.22 + shift, 0.78 + shift);
    let mass = ls.map(|l| smooth(lo, hi, 1.0 - l).powf(0.8));
    let smudge = share(art.secondary);
    let soft = gauss_by(&mass, &photo.alpha, photo.px(2.5 + 3.5 * smudge));
    let order = flow(ls, photo.px(4.0).max(1.0), photo.anchor.unit, 0.0).sure;
    let lines = broad_edges(ls, &photo.alpha, photo.px(2.5).max(0.8))
        .zip(&order, |e, k| e * mix(0.35, 1.0, k));
    let broken = photo.noise(seeded(art, 6), &[5.0, 2.0]);
    let g = share(art.grain);
    let a = Plane::from_fn(photo.w(), photo.h(), |x, y| {
        let i = y * photo.w() + x;
        let held = mix(mass.v[i], soft.v[i], smudge);
        // Less paper shows where the charcoal is thick.
        let held = held * (1.0 - 0.56 * g * (1.0 - relief.v[i]) * (1.0 - 0.7 * held));
        let n = sat((broken.v[i] - 0.5) * 2.5 + 0.5);
        let stroke = 0.76 * lines.v[i] * (0.45 + 0.55 * n);
        let lifted = smooth(0.76, 0.98, ls.v[i]);
        (1.0 - (1.0 - sat(held)) * (1.0 - sat(stroke))) * (1.0 - 0.65 * lifted)
    });
    deposit(&paper.color, [0.012; 3], &a)
}
