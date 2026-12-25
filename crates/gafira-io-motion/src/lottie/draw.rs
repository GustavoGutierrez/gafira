//! Lottie layers drawn on a picture.

use kurbo::{Affine, BezPath, Shape};
use tiny_skia::{
    FillRule, GradientStop, Mask, MaskType, Pixmap, PixmapPaint, Point, Shader, SpreadMode,
    Transform,
};

use super::prop::Prop;
use super::read::{Comp, Embedded, Layer, MaskMode, Matte, Paint, Style, What};
use super::shapes::{Painted, painted, path_at, skia};

pub(crate) struct Stage<'a> {
    pub(crate) comps: &'a [Comp],
    pub(crate) pictures: &'a [Embedded],
    pub(crate) rate: f64,
}

/// The place of a drawing: an f32 is enough for it.
fn transform(place: Affine) -> Transform {
    let c = place.as_coeffs().map(|v| v as f32);
    Transform::from_row(c[0], c[1], c[2], c[3], c[4], c[5])
}

fn share(v: f64) -> f32 {
    (v / 100.0).clamp(0.0, 1.0) as f32
}

fn color(numbers: &[f64], opacity: f64) -> tiny_skia::Color {
    // Some old files write their colours up to 255.
    let top = if numbers.iter().take(3).any(|v| *v > 1.0) {
        255.0
    } else {
        1.0
    };
    let at = |i: usize| (numbers.get(i).copied().unwrap_or(0.0) / top).clamp(0.0, 1.0) as f32;
    tiny_skia::Color::from_rgba(at(0), at(1), at(2), opacity.clamp(0.0, 1.0) as f32)
        .unwrap_or(tiny_skia::Color::TRANSPARENT)
}

impl Stage<'_> {
    /// The layers of a composition at its frame `f`, the last at the bottom.
    pub(crate) fn comp(
        &self,
        layers: &[Layer],
        f: f64,
        place: Affine,
        target: &mut Pixmap,
        clip: Option<&Mask>,
    ) {
        for layer in layers.iter().rev().filter(|layer| !layer.unseen) {
            self.layer(layers, layer, (f, place), target, clip);
        }
    }

    fn layer(
        &self,
        layers: &[Layer],
        layer: &Layer,
        (f, place): (f64, Affine),
        target: &mut Pixmap,
        clip: Option<&Mask>,
    ) {
        if f < layer.first || f >= layer.last || matches!(layer.what, What::Nothing) {
            return;
        }
        let opacity = share(layer.place.opacity.one(f));
        if opacity <= 0.0 {
            return;
        }
        let place = place * placed(layers, layer, f);
        let plain = layer.masks.is_empty()
            && layer.matte.is_none()
            && layer.blend == tiny_skia::BlendMode::SourceOver;
        if plain && opacity >= 1.0 {
            self.inside(layer, f, place, target, clip);
            return;
        }
        // Drawn apart, then cut, faded and mixed as a whole.
        let Some(mut apart) = Pixmap::new(target.width(), target.height()) else {
            return;
        };
        self.inside(layer, f, place, &mut apart, clip);
        if !layer.masks.is_empty()
            && let Some(mask) = masked(layer, f, place, (target.width(), target.height()))
        {
            apart.apply_mask(&mask);
        }
        if let Some(matte) = &layer.matte {
            self.cut(layers, matte, (f, place), layer, &mut apart);
        }
        let paint = PixmapPaint {
            opacity,
            blend_mode: layer.blend,
            quality: tiny_skia::FilterQuality::Nearest,
        };
        target.draw_pixmap(0, 0, apart.as_ref(), &paint, Transform::identity(), None);
    }

    /// Keeps of `apart` what the layer of `matte` lets through.
    fn cut(
        &self,
        layers: &[Layer],
        matte: &Matte,
        (f, place): (f64, Affine),
        cut: &Layer,
        apart: &mut Pixmap,
    ) {
        let Some(mut by) = Pixmap::new(apart.width(), apart.height()) else {
            return;
        };
        // `place` is that of the layer that is cut: back to its composition.
        let own = placed(layers, cut, f);
        if own.determinant().abs() > 1e-12 {
            let layer = &layers[matte.layer];
            // A matte of a matte is left as it is, so this always ends.
            let lone = Layer {
                matte: None,
                blend: tiny_skia::BlendMode::SourceOver,
                ..layer.clone()
            };
            self.layer(layers, &lone, (f, place * own.inverse()), &mut by, None);
        }
        let kind = if matte.luma {
            MaskType::Luminance
        } else {
            MaskType::Alpha
        };
        let mut mask = Mask::from_pixmap(by.as_ref(), kind);
        if matte.inverted {
            mask.invert();
        }
        apart.apply_mask(&mask);
    }

    /// What the layer shows, without its opacity, masks nor matte.
    fn inside(
        &self,
        layer: &Layer,
        f: f64,
        place: Affine,
        target: &mut Pixmap,
        clip: Option<&Mask>,
    ) {
        match &layer.what {
            What::Nothing => {}
            What::Solid { size, color: c } => {
                let mut paint = tiny_skia::Paint::default();
                paint.set_color(color(c, 1.0));
                if let Some(path) = skia(&area(*size)) {
                    let place = transform(place);
                    target.fill_path(&path, &paint, FillRule::Winding, place, clip);
                }
            }
            What::Shapes(items) => {
                for one in painted(items, f) {
                    shape(&one, f, place, target, clip);
                }
            }
            What::Picture(index) => {
                let picture = &self.pictures[*index];
                let (w, h) = (picture.pixels.width(), picture.pixels.height());
                let fit = Affine::scale_non_uniform(
                    picture.size.0 / f64::from(w),
                    picture.size.1 / f64::from(h),
                );
                let paint = PixmapPaint {
                    quality: tiny_skia::FilterQuality::Bilinear,
                    ..PixmapPaint::default()
                };
                let place = transform(place * fit);
                target.draw_pixmap(0, 0, picture.pixels.as_ref(), &paint, place, clip);
            }
            What::Comp { comp, size, time } => {
                let inner = match time {
                    Some(time) => time.one(f) * self.rate,
                    None => (f - layer.start) / layer.stretch,
                };
                let layers = &self.comps[*comp].layers;
                // It is cut by its box, unless its box covers all there is.
                let edge = place * area(*size);
                let whole = kurbo::Rect::new(
                    0.0,
                    0.0,
                    f64::from(target.width()),
                    f64::from(target.height()),
                );
                let c = place.as_coeffs();
                let straight = c[1].abs() < 1e-9 && c[2].abs() < 1e-9;
                let covers = edge.bounding_box().inflate(0.01, 0.01).contains_rect(whole);
                if straight && covers {
                    self.comp(layers, inner, place, target, clip);
                    return;
                }
                let Some(path) = skia(&edge) else { return };
                let mut cut = clip.cloned();
                match &mut cut {
                    Some(cut) => {
                        cut.intersect_path(&path, FillRule::Winding, true, Transform::identity())
                    }
                    none => {
                        let made = Mask::new(target.width(), target.height());
                        *none = made.map(|mut mask| {
                            let still = Transform::identity();
                            mask.fill_path(&path, FillRule::Winding, true, still);
                            mask
                        });
                    }
                }
                self.comp(layers, inner, place, target, cut.as_ref());
            }
        }
    }
}

/// Where `layer` is in its composition, hanging from its parents.
fn placed(layers: &[Layer], layer: &Layer, f: f64) -> Affine {
    let mut place = layer.place.at(f);
    // Checked on reading: no layer hangs from itself.
    let mut parent = layer.parent;
    while let Some(i) = parent {
        place = layers[i].place.at(f) * place;
        parent = layers[i].parent;
    }
    place
}

fn area((w, h): (f64, f64)) -> BezPath {
    kurbo::Rect::new(0.0, 0.0, w, h).to_path(0.1)
}

/// What the masks of `layer` let through, on a picture of `size`.
fn masked(layer: &Layer, f: f64, place: Affine, (w, h): (u32, u32)) -> Option<Mask> {
    let mut all = Mask::new(w, h)?;
    // The first one that takes away does it from the whole.
    let takes = |mode| !matches!(mode, MaskMode::Add | MaskMode::Lighten);
    if layer.masks.first().is_some_and(|mask| takes(mask.mode)) {
        all.data_mut().fill(255);
    }
    for mask in &layer.masks {
        let mut one = Mask::new(w, h)?;
        if let Some(path) = skia(&path_at(&mask.path, f)) {
            one.fill_path(&path, FillRule::Winding, true, transform(place));
        }
        if mask.inverted {
            one.invert();
        }
        let opacity = share(mask.opacity.one(f));
        for (to, by) in all.data_mut().iter_mut().zip(one.data()) {
            let was = f32::from(*to) / 255.0;
            let by = f32::from(*by) / 255.0 * opacity;
            let now = match mask.mode {
                MaskMode::Add => was + by - was * by,
                MaskMode::Subtract => was * (1.0 - by),
                MaskMode::Intersect => was * by,
                MaskMode::Lighten => was.max(by),
                MaskMode::Darken => was.min(by),
            };
            // Within [0, 1].
            *to = (now * 255.0).round() as u8;
        }
    }
    Some(all)
}

fn shape(one: &Painted<'_>, f: f64, place: Affine, target: &mut Pixmap, clip: Option<&Mask>) {
    let Some(path) = skia(&one.path) else { return };
    let Some(shader) = shader(one.style, f, one.opacity) else {
        return;
    };
    let paint = tiny_skia::Paint {
        shader,
        anti_alias: true,
        ..tiny_skia::Paint::default()
    };
    let place = transform(place * one.place);
    let Some(pen) = &one.style.pen else {
        let rule = if one.style.even_odd {
            FillRule::EvenOdd
        } else {
            FillRule::Winding
        };
        target.fill_path(&path, &paint, rule, place, clip);
        return;
    };
    let width = pen.width.one(f) as f32;
    if width <= 0.0 {
        return;
    }
    let mut dashes: Vec<f32> = pen
        .dashes
        .iter()
        .map(|d| d.one(f).max(0.0) as f32)
        .collect();
    if dashes.len() % 2 == 1 {
        dashes.extend_from_within(..);
    }
    let from = pen.dash_from.as_ref().map_or(0.0, |d| d.one(f)) as f32;
    let stroke = tiny_skia::Stroke {
        width,
        miter_limit: pen.miter.max(1.0) as f32,
        line_cap: pen.cap,
        line_join: pen.join,
        // None when they add up to nothing: a whole line.
        dash: tiny_skia::StrokeDash::new(dashes, from),
    };
    target.stroke_path(&path, &paint, &stroke, place, clip);
}

fn shader(style: &Style, f: f64, opacity: f64) -> Option<Shader<'static>> {
    let (radial, from, to, bright, way, colors, stops) = match &style.paint {
        Paint::Color(c) => return Some(Shader::SolidColor(color(&c.at(f), opacity))),
        Paint::Gradient {
            radial,
            from,
            to,
            bright,
            bright_way,
            colors,
            stops,
        } => (*radial, from, to, bright, bright_way, *colors, stops),
    };
    let point = |p: &Prop| {
        let (x, y) = p.two(f);
        kurbo::Point::new(x, y)
    };
    let (a, b) = (point(from), point(to));
    let stops = stops_of(&stops.at(f), colors, opacity);
    let skia_point = |p: kurbo::Point| Point::from_xy(p.x as f32, p.y as f32);
    let end = stops.last()?.1;
    let made: Vec<GradientStop> = stops
        .into_iter()
        .map(|(at, color)| GradientStop::new(at, color))
        .collect();
    let still = Transform::identity();
    let radius = (b - a).hypot();
    // With no length, all of it is past its end.
    if radius < 1e-6 {
        return Some(Shader::SolidColor(end));
    }
    if !radial {
        return tiny_skia::LinearGradient::new(
            skia_point(a),
            skia_point(b),
            made,
            SpreadMode::Pad,
            still,
        );
    }
    let off = (bright.one(f) / 100.0).clamp(-0.99, 0.99) * radius;
    let angle = (b - a).atan2() + way.one(f).to_radians();
    let focus = a + kurbo::Vec2::from_angle(angle) * off;
    tiny_skia::RadialGradient::new(
        skia_point(focus),
        0.0,
        skia_point(a),
        radius as f32,
        made,
        SpreadMode::Pad,
        still,
    )
}

/// The stops of a gradient: `colors` of `[place, r, g, b]`, then as many as
/// there are of `[place, opacity]`, which may be at other places.
fn stops_of(all: &[f64], colors: usize, opacity: f64) -> Vec<(f32, tiny_skia::Color)> {
    let (solid, clear) = all.split_at((colors * 4).min(all.len()));
    let solid: Vec<&[f64]> = solid.chunks_exact(4).collect();
    let clear: Vec<&[f64]> = clear.chunks_exact(2).collect();
    let mut places: Vec<f64> = solid.iter().map(|s| s[0]).collect();
    places.extend(clear.iter().map(|s| s[0]));
    places.sort_by(f64::total_cmp);
    places.dedup();
    let mixed = |list: &[&[f64]], at: f64| -> Option<Vec<f64>> {
        let next = list.partition_point(|s| s[0] <= at);
        let (Some(a), b) = (list.get(next.saturating_sub(1))?.get(1..), list.get(next)) else {
            return None;
        };
        let start = list[next.saturating_sub(1)][0];
        Some(match b.filter(|b| next > 0 && b[0] > start) {
            Some(b) => {
                let u = (at - start) / (b[0] - start);
                a.iter()
                    .zip(&b[1..])
                    .map(|(a, b)| a + (b - a) * u)
                    .collect()
            }
            None => a.to_vec(),
        })
    };
    places
        .into_iter()
        .filter_map(|at| {
            let alpha = mixed(&clear, at).map_or(1.0, |a| a[0]);
            Some((
                at.clamp(0.0, 1.0) as f32,
                color(&mixed(&solid, at)?, alpha * opacity),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // The clear stops of a gradient go between its colours.
    #[test]
    fn s173_p1_clear_stops_mix_with_the_colours() {
        let all = [
            0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.5, 0.0, 1.0, 1.0,
        ];
        let stops = stops_of(&all, 2, 1.0);
        assert_eq!(stops.len(), 3);
        let (at, middle) = stops[1];
        assert!((at - 0.5).abs() < 1e-6 && middle.alpha() < 1e-6);
        assert!((middle.red() - 0.5).abs() < 1e-6 && (middle.blue() - 0.5).abs() < 1e-6);
        assert!((stops[2].1.alpha() - 1.0).abs() < 1e-6);
    }
}
