//! «Reflejo» (spec 158) and «Fusión» (spec 160) in «Efectos»: their cards,
//! each the same shape drawn with it, and their settings; and the blend
//! modes, each with what it is for in a few words.

use egui::{RichText, Vec2};
use gafira_doc::{
    BlendMode, FinishStack, FusionFinish, FusionKind, FusionStroke, ReflectionFinish,
    ReflectionSide,
};

use crate::image_panel::{GAP, chip, none_mark, picture_tile, tile_side};
use crate::relief_panel::Preview;
use crate::slider::Slider;
use crate::style::Theme;
use crate::text::Texts;

fn plain(texts: &Texts, key: &'static str) -> String {
    texts.t(&gafira_doc::msg::Message {
        key: gafira_doc::msg::MessageKey(key),
        args: Vec::new(),
    })
}

/// The styles of a reflection, Gafira's own.
pub(crate) fn reflections() -> [(&'static str, ReflectionFinish); 4] {
    let floor = ReflectionFinish::default();
    [
        ("finish.reflection_floor", floor),
        (
            "finish.reflection_soft",
            ReflectionFinish {
                length: 0.6,
                opacity: 0.4,
                blur: 14.0,
                ..floor
            },
        ),
        (
            "finish.reflection_water",
            ReflectionFinish {
                length: 0.85,
                opacity: 0.6,
                fade: 0.8,
                blur: 3.0,
                ripple: 0.6,
                ..floor
            },
        ),
        (
            "finish.reflection_mirror",
            ReflectionFinish {
                length: 1.0,
                opacity: 0.85,
                fade: 0.0,
                ..floor
            },
        ),
    ]
}

/// `style` where `now` already is: the side stays.
fn styled(now: Option<&ReflectionFinish>, style: ReflectionFinish) -> ReflectionFinish {
    ReflectionFinish {
        side: now.map_or(style.side, |n| n.side),
        ..style
    }
}

/// A row of three cards for each three of `items`; the one a click chose.
fn cards<T: Clone>(
    ui: &mut egui::Ui,
    theme: &Theme,
    items: &[(String, Option<T>, bool)],
    preview: &mut Preview<'_>,
    stack: impl Fn(&T) -> FinishStack,
) -> Option<Option<T>> {
    let side = tile_side(ui);
    let mut chosen = None;
    for row in items.chunks(3) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (name, item, on) in row {
                let picture = item.as_ref().and_then(|t| preview(&stack(t), side));
                let tile = picture_tile(ui, theme, picture, name.clone(), (side, *on));
                if item.is_none() {
                    none_mark(ui, theme, &tile, side);
                }
                if tile.clicked() && !on {
                    chosen = Some(item.clone());
                }
            }
        });
        ui.add_space(6.0);
    }
    chosen
}

/// The cards of the reflections, «Ninguno» first when `whole`, else the
/// first three; `Some(None)` for «Ninguno».
pub(crate) fn reflection_tiles(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    whole: bool,
    now: Option<&ReflectionFinish>,
    preview: &mut Preview<'_>,
) -> Option<Option<ReflectionFinish>> {
    let mut items = Vec::new();
    if whole {
        items.push((plain(texts, "finish.reflection_none"), None, now.is_none()));
    }
    for (key, style) in reflections()
        .into_iter()
        .take(if whole { usize::MAX } else { 3 })
    {
        let style = styled(now, style);
        items.push((plain(texts, key), Some(style), now == Some(&style)));
    }
    cards(ui, theme, &items, preview, |r| FinishStack {
        reflection: Some(*r),
        ..FinishStack::default()
    })
}

/// A slider of `value`, a share shown as a percentage.
fn share(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    key: &'static str,
    (value, rest): (&mut f64, f64),
    (low, high): (f64, f64),
) -> bool {
    let mut shown = *value * 100.0;
    let moved = Slider::new(plain(texts, key), &mut shown, (low * 100.0, high * 100.0))
        .rest(rest * 100.0)
        .suffix(crate::slider::percent(texts))
        .show(ui, theme);
    if moved {
        *value = shown / 100.0;
    }
    moved
}

/// The settings of `now`; the reflection they make, when they change it.
pub(crate) fn reflection_settings(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    now: &ReflectionFinish,
) -> Option<ReflectionFinish> {
    let mut next = *now;
    let rest = ReflectionFinish::default();
    let view = (theme, texts);
    ui.horizontal_wrapped(|ui| {
        for (side, key) in ReflectionSide::ALL.into_iter().zip([
            "finish.reflection_below",
            "finish.reflection_above",
            "finish.reflection_left",
            "finish.reflection_right",
        ]) {
            if chip(ui, theme, plain(texts, key), next.side == side).clicked() {
                next.side = side;
            }
        }
    });
    ui.add_space(6.0);
    let least = ReflectionFinish::MIN_LENGTH;
    share(
        ui,
        view,
        "finish.reflection_length",
        (&mut next.length, rest.length),
        (least, 1.0),
    );
    let unit = (0.0, 1.0);
    share(
        ui,
        view,
        "finish.reflection_opacity",
        (&mut next.opacity, rest.opacity),
        unit,
    );
    share(
        ui,
        view,
        "finish.reflection_fade",
        (&mut next.fade, rest.fade),
        unit,
    );
    Slider::new(
        plain(texts, "finish.reflection_gap"),
        &mut next.gap,
        (-100.0, ReflectionFinish::MAX_GAP),
    )
    .rest(0.0)
    .suffix(" px")
    .show(ui, theme);
    Slider::new(
        plain(texts, "finish.reflection_blur"),
        &mut next.blur,
        (0.0, ReflectionFinish::MAX_BLUR),
    )
    .rest(0.0)
    .suffix(" px")
    .show(ui, theme);
    share(
        ui,
        view,
        "finish.reflection_ripple",
        (&mut next.ripple, 0.0),
        unit,
    );
    (next != *now).then_some(next)
}

/// The brush of «Fusión»: how it paints, and whether it is in hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Brush {
    pub(crate) on: bool,
    /// Whether its page was shown this frame: it paints only then. The
    /// canvas takes it back.
    pub(crate) shown: bool,
    /// Whether the handles of the transition are on the canvas instead.
    pub(crate) handles: bool,
    /// Its width, a share of the element's shorter side.
    pub(crate) size: f64,
    pub(crate) hardness: f64,
    pub(crate) strength: f64,
    pub(crate) restore: bool,
}

impl Default for Brush {
    fn default() -> Self {
        Self {
            on: false,
            shown: false,
            handles: false,
            size: 0.25,
            hardness: 0.3,
            strength: 1.0,
            restore: false,
        }
    }
}

/// The transitions, in the order of their cards.
const KINDS: [(FusionKind, &str); 3] = [
    (FusionKind::Linear, "finish.fusion_linear"),
    (FusionKind::Radial, "finish.fusion_radial"),
    (FusionKind::Brush, "finish.fusion_brush"),
];

/// `now` as a transition of `kind`: its strokes and handles stay.
pub(crate) fn fusion_of(now: Option<&FusionFinish>, kind: FusionKind) -> FusionFinish {
    FusionFinish {
        kind,
        ..now.cloned().unwrap_or_default()
    }
}

/// `fusion` for an element of `size`: the first circle is round and inside
/// it, not an ellipse of its proportions.
pub(crate) fn rounded(mut fusion: FusionFinish, (w, h): (f64, f64)) -> FusionFinish {
    if fusion.kind == FusionKind::Radial
        && fusion.radii == FusionFinish::default().radii
        && w > 0.0
        && h > 0.0
    {
        let r = 0.48 * w.min(h);
        fusion.radii = [r / w, r / h];
        // Whole in its middle, so most of the photo stays.
        fusion.softness = 0.6;
    }
    fusion
}

/// What the card of the brush shows: a wave across the tile.
fn sample_stroke() -> FusionStroke {
    FusionStroke {
        points: (0..=12)
            .map(|i| {
                let t = f64::from(i) / 12.0;
                [t, 0.5 + 0.18 * (t * std::f64::consts::TAU).sin()]
            })
            .collect(),
        size: 0.3,
        hardness: 0.2,
        strength: 1.0,
        restore: false,
    }
}

/// The cards of «Fusión», «Ninguna» first when `whole`; `Some(None)` for
/// «Ninguna».
pub(crate) fn fusion_tiles(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    whole: bool,
    now: Option<&FusionFinish>,
    preview: &mut Preview<'_>,
) -> Option<Option<FusionKind>> {
    let mut items = Vec::new();
    if whole {
        items.push((plain(texts, "finish.fusion_none"), None, now.is_none()));
    }
    for (kind, key) in KINDS {
        let on = now.is_some_and(|f| f.kind == kind);
        items.push((plain(texts, key), Some(kind), on));
    }
    cards(ui, theme, &items, preview, |kind| {
        let mut sample = fusion_of(None, *kind);
        if *kind == FusionKind::Brush {
            sample.strokes.push(sample_stroke());
        }
        FinishStack {
            fusion: Some(sample),
            ..FinishStack::default()
        }
    })
}

/// The settings of `now`: how soft, turned over, and the brush; the fusion
/// they make when they change it, and whether to show its handles.
pub(crate) fn fusion_settings(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    brush: &mut Brush,
    now: &FusionFinish,
    one: bool,
) -> (Option<FusionFinish>, bool) {
    let mut next = now.clone();
    let mut handles = false;
    let view = (theme, texts);
    let unit = (0.0, 1.0);
    if now.kind != FusionKind::Brush {
        hint(ui, theme, &plain(texts, "finish.fusion_handles"));
        ui.horizontal_wrapped(|ui| {
            let move_it = chip(
                ui,
                theme,
                plain(texts, "finish.fusion_adjust"),
                brush.handles,
            );
            if one && move_it.clicked() {
                brush.on = false;
                handles = true;
            }
            if chip(ui, theme, plain(texts, "finish.fusion_invert"), next.invert).clicked() {
                next.invert = !next.invert;
            }
        });
        ui.add_space(6.0);
        share(
            ui,
            view,
            "finish.fusion_softness",
            (&mut next.softness, 1.0),
            unit,
        );
    }
    crate::image_panel::heading(ui, theme, plain(texts, "finish.fusion_brush"));
    if !one {
        hint(ui, theme, &plain(texts, "finish.fusion_one"));
        brush.on = false;
        return ((next != *now).then_some(next), handles);
    }
    hint(ui, theme, &plain(texts, "finish.fusion_brush_hint"));
    ui.horizontal_wrapped(|ui| {
        for (restore, key) in [
            (false, "finish.fusion_hide"),
            (true, "finish.fusion_restore"),
        ] {
            let on = brush.on && brush.restore == restore;
            if chip(ui, theme, plain(texts, key), on).clicked() {
                // A click on the one in hand puts it down.
                brush.on = !on;
                brush.restore = restore;
            }
        }
        if !next.strokes.is_empty()
            && chip(ui, theme, plain(texts, "finish.fusion_clear"), false).clicked()
        {
            next.strokes.clear();
        }
    });
    ui.add_space(6.0);
    let rest = Brush::default();
    share(
        ui,
        view,
        "finish.fusion_size",
        (&mut brush.size, rest.size),
        (0.02, 1.0),
    );
    share(
        ui,
        view,
        "finish.fusion_hardness",
        (&mut brush.hardness, rest.hardness),
        unit,
    );
    share(
        ui,
        view,
        "finish.fusion_strength",
        (&mut brush.strength, rest.strength),
        (0.05, 1.0),
    );
    ((next != *now).then_some(next), handles)
}

fn hint(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme.font("body-sm"))
            .color(theme.c("text.muted")),
    );
    ui.add_space(6.0);
}

/// The name of a blend mode and what it is for.
pub(crate) fn blend_keys(mode: BlendMode) -> (&'static str, &'static str) {
    match mode {
        BlendMode::Normal => ("blend.normal", "blend.normal_hint"),
        BlendMode::Multiply => ("blend.multiply", "blend.multiply_hint"),
        BlendMode::Screen => ("blend.screen", "blend.screen_hint"),
        BlendMode::Overlay => ("blend.overlay", "blend.overlay_hint"),
        BlendMode::Darken => ("blend.darken", "blend.darken_hint"),
        BlendMode::Lighten => ("blend.lighten", "blend.lighten_hint"),
        BlendMode::ColorDodge => ("blend.color_dodge", "blend.color_dodge_hint"),
        BlendMode::ColorBurn => ("blend.color_burn", "blend.color_burn_hint"),
        BlendMode::HardLight => ("blend.hard_light", "blend.hard_light_hint"),
        BlendMode::SoftLight => ("blend.soft_light", "blend.soft_light_hint"),
        BlendMode::Difference => ("blend.difference", "blend.difference_hint"),
        BlendMode::Exclusion => ("blend.exclusion", "blend.exclusion_hint"),
        BlendMode::Hue => ("blend.hue", "blend.hue_hint"),
        BlendMode::Saturation => ("blend.saturation", "blend.saturation_hint"),
        BlendMode::Color => ("blend.color", "blend.color_hint"),
        BlendMode::Luminosity => ("blend.luminosity", "blend.luminosity_hint"),
    }
}

/// «Mezcla de colores»: every mode, what the one on does, and the opacity.
pub(crate) fn blending(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    (mode, opacity): (BlendMode, f32),
) -> (Option<BlendMode>, Option<f32>) {
    let mut chosen = None;
    crate::image_panel::heading(ui, theme, plain(texts, "blend.title"));
    hint(ui, theme, &plain(texts, "blend.under"));
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0);
        ui.horizontal_wrapped(|ui| {
            for each in BlendMode::ALL {
                let (name, what) = blend_keys(each);
                let tile = chip(ui, theme, plain(texts, name), each == mode)
                    .on_hover_text(plain(texts, what));
                if tile.clicked() && each != mode {
                    chosen = Some(each);
                }
            }
        });
    });
    ui.add_space(6.0);
    hint(ui, theme, &plain(texts, blend_keys(mode).1));
    let mut shown = f64::from(opacity);
    let moved = share(
        ui,
        (theme, texts),
        "blend.opacity",
        (&mut shown, 1.0),
        (0.0, 1.0),
    );
    (chosen, moved.then_some(shown as f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s158_06_every_style_is_a_valid_finish() {
        for (key, style) in reflections() {
            let stack = FinishStack {
                reflection: Some(style),
                ..FinishStack::default()
            };
            assert_eq!(stack.value_problem(), None, "{key}");
        }
        // Another style keeps the side.
        let left = ReflectionFinish {
            side: ReflectionSide::Left,
            ..ReflectionFinish::default()
        };
        assert_eq!(
            styled(Some(&left), reflections()[2].1).side,
            ReflectionSide::Left
        );
    }

    #[test]
    fn s160_05_a_first_circle_is_round() {
        let f = rounded(fusion_of(None, FusionKind::Radial), (400.0, 200.0));
        assert!((f.radii[0] * 400.0 - f.radii[1] * 200.0).abs() < 1e-9);
        assert!(f.radii[1] < 0.5);
        // One already moved stays.
        let moved = FusionFinish {
            radii: [0.2, 0.9],
            ..f
        };
        assert_eq!(rounded(moved.clone(), (400.0, 200.0)), moved);
        // From one transition to another the strokes stay.
        let brushed = FusionFinish {
            strokes: vec![sample_stroke()],
            ..FusionFinish::default()
        };
        assert_eq!(
            fusion_of(Some(&brushed), FusionKind::Radial).strokes.len(),
            1
        );
    }

    #[test]
    fn s160_06_every_mode_has_its_own_name() {
        let names: std::collections::BTreeSet<&str> =
            BlendMode::ALL.iter().map(|m| blend_keys(*m).0).collect();
        assert_eq!(names.len(), BlendMode::ALL.len());
    }
}
