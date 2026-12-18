//! The recipes of each medium (spec 137 §4). Each one takes the photo, as
//! planes, and returns the drawing in straight linear RGB.

use gafira_color::Oklab;
use gafira_doc::{ImageArt, ImageArtMedium};

use super::field::{
    Anchor, EPS, Lab, Plane, bilateral, broad_edges, edges, flow, gauss, gauss_by, gradient, hatch,
    mix, noise, planes, sat, smooth, strands,
};
use super::{print, technical};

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

    pub fn noise(&self, seed: u64, cells: &[f32]) -> Plane {
        noise(self.w(), self.h(), self.anchor, seed, cells)
    }
}

/// Light paper for charcoal.
const CHARCOAL_PAPER: [f32; 3] = [0.91, 0.91, 0.9];
/// White drawing paper for graphite and coloured pencil.
const PENCIL_PAPER: [f32; 3] = [0.93, 0.93, 0.92];
/// White watercolour paper.
const WATER_PAPER: [f32; 3] = [0.95, 0.95, 0.93];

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
        ImageArtMedium::GraphiteSketch => graphite(photo, art, 0.9, 0.42),
        ImageArtMedium::GraphiteShaded => graphite(photo, art, 0.75, 1.0),
        ImageArtMedium::ColoredPencil => colored_pencil(photo, art),
        ImageArtMedium::Watercolor => watercolor(photo, art),
        ImageArtMedium::Charcoal => charcoal(photo, art),
        ImageArtMedium::ArchitecturalInk => technical::architectural_ink(photo, art),
        ImageArtMedium::TechnicalIllustration => technical::illustration(photo, art),
        ImageArtMedium::Blueprint => technical::blueprint(photo, art),
        ImageArtMedium::TopographicLines => technical::topographic(photo, art),
        ImageArtMedium::MicroStipple => technical::stipple(photo, art),
        ImageArtMedium::Engraving => print::engraving(photo, art),
        ImageArtMedium::Scratchboard => print::scratchboard(photo, art),
        ImageArtMedium::Woodcut => print::woodcut(photo, art),
        ImageArtMedium::EditorialHalftone => print::halftone(photo, art),
        ImageArtMedium::NoirInk => print::noir(photo, art),
    }
}

/// Where hatching stops: out of the photo or across a strong edge.
fn stops<'a>(photo: &'a Photo, lines: &'a Plane) -> impl Fn(f32, f32) -> bool + 'a {
    let opaque = photo.alpha.v.iter().all(|a| *a >= 1.0);
    move |x, y| (!opaque && photo.alpha.nearest(x, y) < 0.05) || lines.nearest(x, y) > 0.6
}

/// How much the values of a hatching spread around their middle; the
/// pixels left out do not count.
fn spread(h: &Plane) -> f32 {
    let (mut sum, mut n) = (0.0_f64, 0.0_f64);
    for v in &h.v {
        if *v != 0.5 {
            sum += f64::from((v - 0.5) * (v - 0.5));
            n += 1.0;
        }
    }
    // A share of a pixel value: the cast loses nothing that counts.
    ((sum / n.max(1.0)).sqrt() as f32).max(1e-3)
}

/// Pencil strokes from the hatching value `h` (of spread `sd`) that cover
/// about `tone` of the paper: few thin ones in the lights, closing up in
/// the darks. `soft` is how gently a stroke fades at its sides.
fn stroke(h: f32, sd: f32, tone: f32, soft: f32) -> f32 {
    let z = (h - 0.5) / sd;
    // The threshold runs past the fade, so full tone closes the strokes.
    let far = 1.7 + soft;
    smooth(-soft, soft, z - mix(far, -far, tone)) * smooth(0.0, 0.08, tone)
}

/// Graphite (§4.1): thin contours and strokes that follow the form over
/// white paper. A sketch (`shading` under a half) keeps the lights open
/// and builds its shadows from strokes; a shaded drawing blends the tone
/// down to deep blacks and keeps the detail of the photo.
fn graphite(photo: &Photo, art: &ImageArt, stroke_k: f32, shading: f32) -> Rgb {
    let sketch = shading < 0.5;
    let base = bilateral(&photo.lab, &photo.alpha, photo.px(2.5), 0.07);
    let ls = &base.l;
    let direction = flow(ls, photo.px(3.0).max(1.0), photo.anchor.unit, -0.7);
    let soft = edges(ls, &photo.alpha, photo.px(0.8).max(0.5), &direction.sure);
    let (paper, _) = paper(photo, art, PENCIL_PAPER, &[7.0, 2.6, 1.1]);
    let k_stroke = stroke_k * share(art.primary) * 2.0;
    let k_shade = shading * share(art.secondary) * 2.0;
    let traced = technical::pencil_lines(photo, ls, 1.0);
    // A shaded drawing follows the photo closely; a sketch its masses.
    let seen = if sketch {
        ls.clone()
    } else {
        gauss_by(&photo.lab.l, &photo.alpha, photo.px(0.7).max(0.5))
    };
    let tone = seen.map(|l| smooth(0.08, 0.92, 1.0 - l).powf(1.15));
    let deep = seen.map(|l| smooth(0.45, 0.95, 1.0 - l));
    let reach = photo.px(15.0).max(3.0);
    let stop = stops(photo, &soft);
    let one = strands(photo.w(), photo.h(), photo.anchor, seeded(art, 2), 1.3);
    let two = strands(photo.w(), photo.h(), photo.anchor, seeded(art, 3), 1.3);
    let h1 = hatch(&one, &direction, 0.0, reach, &stop, &|i| {
        k_shade <= 0.0 || tone.v[i] < 0.02
    });
    let h2 = hatch(&two, &direction, 0.75, reach, &stop, &|i| {
        k_shade <= 0.0 || deep.v[i] < 0.02
    });
    let (sd1, sd2) = (spread(&h1), spread(&h2));
    let blend = if sketch { 0.15 } else { 0.72 };
    let a = Plane::from_fn(photo.w(), photo.h(), |x, y| {
        let i = y * photo.w() + x;
        let (t, d, m) = (tone.v[i], deep.v[i], paper.takes.v[i]);
        let line = k_stroke * (traced.v[i].max(0.55 * soft.v[i])) * (0.8 + 0.2 * m);
        let s1 = stroke(h1.v[i], sd1, t, 0.6);
        let s2 = stroke(h2.v[i], sd2, d, 0.6);
        let first = k_shade * t * (blend + (1.0 - blend) * s1) * mix(1.0, m, 0.8);
        let second = k_shade * 0.6 * (1.0 - blend) * d * s2 * m;
        1.0 - (1.0 - sat(line)) * (1.0 - sat(first)) * (1.0 - sat(second))
    });
    deposit(&paper.color, [0.03; 3], &a)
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

/// Coloured pencil (§4.2): the local colour, vivid, laid in strokes that
/// follow the form and leave the white of the paper between them, a darker
/// layer crossed over the shadows, and thin contours in a darker shade of
/// the colour under them.
fn colored_pencil(photo: &Photo, art: &ImageArt) -> Rgb {
    let base = bilateral(&photo.lab, &photo.alpha, photo.px(3.5), 0.09);
    let direction = flow(&base.l, photo.px(3.0).max(1.0), photo.anchor.unit, -0.7);
    let soft = edges(
        &base.l,
        &photo.alpha,
        photo.px(0.8).max(0.5),
        &direction.sure,
    );
    let color_lines = chroma_edges(&base, photo.anchor.unit, false).zip(&direction.sure, |m, k| {
        smooth(0.02, 0.08, m) * mix(0.3, 1.0, k)
    });
    let traced = technical::pencil_lines(photo, &base.l, 1.0);
    let (paper, _) = paper(photo, art, PENCIL_PAPER, &[6.0, 2.2, 1.0]);
    let stop = stops(photo, &soft);
    let reach = photo.px(11.0).max(2.5);
    let (w, h) = (photo.w(), photo.h());
    let one = strands(w, h, photo.anchor, seeded(art, 2), 1.5);
    let two = strands(w, h, photo.anchor, seeded(art, 3), 1.5);
    // How much pencil a place asks for: its darkness or its colour.
    let need = Plane::from_fn(w, h, |x, y| {
        let i = y * w + x;
        let chroma = base.a.v[i].hypot(base.b.v[i]);
        smooth(0.04, 0.7, 1.0 - base.l.v[i]).max(smooth(0.015, 0.1, chroma))
    });
    let deep = base.l.map(|l| smooth(0.4, 0.9, 1.0 - l));
    let h1 = hatch(&one, &direction, 0.0, reach, &stop, &|i| need.v[i] < 0.02);
    let h2 = hatch(&two, &direction, 0.6, reach, &stop, &|i| deep.v[i] < 0.02);
    let (sd1, sd2) = (spread(&h1), spread(&h2));
    let color = share(art.primary) * 2.0;
    let k_stroke = 0.8 * share(art.secondary) * 2.0;
    planes(w, h, |i| {
        let (l, a, b) = (base.l.v[i], base.a.v[i], base.b.v[i]);
        let k_c = 1.2 * color;
        let lab = |l: f32, k: f32| {
            Oklab {
                l,
                a: a * k,
                b: b * k,
            }
            .into_gamut()
            .to_linear_srgb()
        };
        // A pencil never reaches black: the darks are lifted.
        let pigment = lab(0.22 + 0.78 * l, k_c);
        let shadow = lab(0.12 + 0.6 * l, 1.1 * k_c);
        let (n, d, m) = (need.v[i], deep.v[i], paper.takes.v[i]);
        let a_color = sat(n.powf(0.7) * (0.5 + 0.5 * stroke(h1.v[i], sd1, n, 0.9)) * m);
        let a_deep = sat(0.7 * d * stroke(h2.v[i], sd2, d, 0.7) * m);
        let a_edge = sat(k_stroke * traced.v[i].max(0.4 * soft.v[i].max(color_lines.v[i])));
        let paper = [0, 1, 2].map(|c| paper.color[c].v[i]);
        [0, 1, 2].map(|c| {
            let p = pigment[c].clamp(0.0, 1.0);
            let under = layer(
                layer(paper[c], p, a_color),
                shadow[c].clamp(0.0, 1.0),
                a_deep,
            );
            layer(under, 0.45 * p, a_edge)
        })
    })
}

/// Watercolour (§4.3): vivid, luminous washes laid in flat layers with
/// uneven edges over white paper, the lights left as paper, pigment
/// gathered on the dark side of the edge of each wash, and density and hue
/// that drift inside it.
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
    // Layers of wash: the lightness in steps, their borders made uneven by
    // a slow noise; fewer steps with more wash.
    let steps = mix(8.0, 4.5, flood);
    let wobble = photo.noise(seeded(art, 6), &[44.0, 18.0]);
    let even = gauss(&spread.l, photo.px(2.2).max(0.8));
    let layers = even.zip(&wobble, |l, n| {
        let v = l * steps + 0.6 * (n - 0.5);
        let whole = v.floor();
        sat((whole + smooth(0.3, 0.7, v - whole)) / steps)
    });
    let layers = gauss(&layers, photo.px(0.7).max(0.5));
    let (paper, relief) = paper(photo, art, WATER_PAPER, &[8.0, 3.0, 1.2]);
    // Where a layer ends, widened onto both sides and kept on its dark one.
    let (gx, gy) = gradient(&layers, photo.anchor.unit);
    let border = gx.zip(&gy, |x, y| smooth(0.008, 0.05, x.hypot(y)));
    let border = border.zip(&strong, f32::max);
    let around = gauss(&layers, photo.px(3.0).max(0.8));
    let inside = around.zip(&layers, |g, l| smooth(0.002, 0.018, g - l));
    let border = gauss(&border, photo.px(2.0).max(0.8)).map(|e| sat(2.0 * e));
    let rim = gauss(&border.zip(&inside, |e, i| e * i), photo.px(1.2).max(0.6));
    // Slow drifts of density and of hue inside a wash.
    let bloom = photo.noise(seeded(art, 7), &[60.0, 22.0]);
    let warm = photo.noise(seeded(art, 8), &[90.0, 35.0]);
    let k_grain = 0.8 * share(art.grain);
    let k_rim = 1.4 * share(art.secondary);
    planes(w, h, |i| {
        let (l, a, b) = (layers.v[i], spread.a.v[i], spread.b.v[i]);
        let chroma = a.hypot(b);
        let keep = smooth(0.74, 0.93, l) * (1.0 - smooth(0.02, 0.1, chroma));
        let cover = sat(0.92 * (1.0 - keep) * (1.0 + 0.3 * (bloom.v[i] - 0.5)));
        // A wash is lighter and purer than the paint it comes from.
        let drift = 0.035 * (warm.v[i] - 0.5);
        let pigment = Oklab {
            l: l + 0.3 * l * (1.0 - l),
            a: 1.35 * a + drift,
            b: 1.35 * b - drift,
        }
        .into_gamut()
        .to_linear_srgb();
        let shift = k_grain * (relief.v[i] - 0.5) * cover
            + k_rim * rim.v[i]
            + 0.35 * (bloom.v[i] - 0.5) * cover;
        [0, 1, 2].map(|c| {
            let paper = paper.color[c].v[i];
            let washed = layer(paper, pigment[c].clamp(0.0, 1.0), cover);
            let density = (-(washed / paper.max(EPS)).clamp(EPS, 1.0).ln()).min(1.2);
            sat(washed * (-density * shift).exp())
        })
    })
}

/// Charcoal (§4.4): velvety masses laid in broad strokes that follow the
/// form, crossed in the darks, smudged as far as its control says, with the
/// tooth of the paper in the half tones, heavy broken contours and the
/// lights lifted back to the paper.
fn charcoal(photo: &Photo, art: &ImageArt) -> Rgb {
    let base = bilateral(&photo.lab, &photo.alpha, photo.px(3.0), 0.08);
    let ls = &base.l;
    let (w, h) = (photo.w(), photo.h());
    let (paper, relief) = paper(photo, art, CHARCOAL_PAPER, &[9.0, 3.5, 1.6]);
    let contrast = share(art.primary);
    let shift = 0.16 * (0.5 - contrast);
    let (lo, hi) = (0.16 + shift, 0.8 + shift);
    // The masses follow the photo a little closer than its flat base.
    let seen = gauss_by(&photo.lab.l, &photo.alpha, photo.px(1.2).max(0.6))
        .zip(ls, |fine, flat| mix(flat, fine, 0.5));
    let mass = seen.map(|l| smooth(lo, hi, 1.0 - l).powf(0.85));
    let smudge = share(art.secondary);
    let soft = gauss_by(&mass, &photo.alpha, photo.px(2.5 + 3.5 * smudge));
    let direction = flow(ls, photo.px(4.0).max(1.0), photo.anchor.unit, -0.9);
    let broad = broad_edges(ls, &photo.alpha, photo.px(2.5).max(0.8))
        .zip(&direction.sure, |e, k| e * mix(0.35, 1.0, k));
    // Heavy contours with the soft side of a stick.
    let traced = gauss(
        &technical::pencil_lines(photo, ls, 2.6),
        photo.px(0.9).max(0.5),
    );
    let deep = mass.map(|m| smooth(0.5, 0.95, m));
    // Broad strokes: thick strands, drawn a long way.
    let reach = photo.px(26.0).max(4.0);
    let stop = stops(photo, &broad);
    let one = strands(w, h, photo.anchor, seeded(art, 7), 5.0);
    let two = strands(w, h, photo.anchor, seeded(art, 8), 4.0);
    let h1 = hatch(&one, &direction, 0.0, reach, &stop, &|i| mass.v[i] < 0.02);
    let h2 = hatch(&two, &direction, 0.9, reach, &stop, &|i| deep.v[i] < 0.02);
    let (sd1, sd2) = (spread(&h1), spread(&h2));
    let broken = photo.noise(seeded(art, 6), &[5.0, 2.0]);
    let tooth = photo.noise(seeded(art, 9), &[2.4, 1.2]);
    let g = share(art.grain);
    // How much of the tone is rubbed smooth rather than left as strokes.
    let rubbed = mix(0.5, 0.9, smudge);
    let a = Plane::from_fn(w, h, |x, y| {
        let i = y * w + x;
        let t = mix(mass.v[i], soft.v[i], smudge);
        let s1 = stroke(h1.v[i], sd1, t, 1.5);
        let s2 = stroke(h2.v[i], sd2, deep.v[i], 1.3);
        let held = t * (rubbed + (1.0 - rubbed) * s1);
        let crossed = 0.55 * (1.0 - rubbed) * deep.v[i] * s2;
        let held = 1.0 - (1.0 - sat(held)) * (1.0 - sat(crossed));
        // The tooth of the paper shows in the half tones, not in the
        // thick blacks.
        let open = 1.0 - smooth(0.55, 0.95, held);
        let grain = (1.0 - relief.v[i]) * 1.1 + (1.0 - tooth.v[i]) * 0.9;
        let held = held * (1.0 - sat(g * grain * open));
        let n = sat((broken.v[i] - 0.5) * 2.5 + 0.5);
        let line = (1.3 * traced.v[i]).max(0.7 * broad.v[i]) * (0.4 + 0.6 * n);
        let lifted = smooth(0.78, 0.98, ls.v[i]);
        (1.0 - (1.0 - sat(held)) * (1.0 - sat(line))) * (1.0 - 0.75 * lifted)
    });
    deposit(&paper.color, [0.008; 3], &a)
}
