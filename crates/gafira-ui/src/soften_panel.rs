//! «Desenfoque» and «Vidrio líquido» in «Efectos» (spec 129): their cards,
//! each the same shape drawn with it, and their settings.

use egui::Vec2;
use gafira_color::{Color, Rgba};
use gafira_doc::{BlurEdge, BlurFinish, BlurKind, FinishStack, GlassFinish};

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

/// The kinds of blur, in the order of their cards.
pub(crate) const BLURS: [(BlurKind, &str); 6] = [
    (BlurKind::Uniform, "finish.blur_uniform"),
    (BlurKind::Linear, "finish.blur_linear"),
    (BlurKind::Radial, "finish.blur_radial"),
    (BlurKind::Motion, "finish.blur_motion"),
    (BlurKind::Spin, "finish.blur_spin"),
    (BlurKind::Zoom, "finish.blur_zoom"),
];

/// The three on the home of «Efectos».
pub(crate) const BLUR_HOME: [BlurKind; 3] = [BlurKind::Uniform, BlurKind::Linear, BlurKind::Radial];

/// A blur of `kind`, keeping what `now` has that still means something.
fn blur_of(now: Option<&BlurFinish>, kind: BlurKind) -> BlurFinish {
    let mut out = now.cloned().unwrap_or_default();
    out.kind = kind;
    out.amount = match kind {
        BlurKind::Spin => 12.0,
        BlurKind::Zoom => 20.0,
        BlurKind::Motion => 30.0,
        _ => out.amount.min(BlurFinish::max_amount(kind)).max(4.0),
    };
    out
}

/// The glass of each preset: «Cristal claro», «Vidrio esmerilado», «Vidrio
/// tintado», «Gota de agua» and «Vidrio ahumado», Gafira's own.
pub(crate) fn glass_presets() -> [(&'static str, GlassFinish); 5] {
    let base = GlassFinish::default();
    [
        (
            "finish.glass_clear",
            GlassFinish {
                frost: 1.5,
                tint: Color::Srgb(Rgba::new(1.0, 1.0, 1.0, 0.06)),
                ..base.clone()
            },
        ),
        (
            "finish.glass_frosted",
            GlassFinish {
                frost: 14.0,
                distortion: 30.0,
                tint: Color::Srgb(Rgba::new(1.0, 1.0, 1.0, 0.25)),
                ..base.clone()
            },
        ),
        (
            "finish.glass_tinted",
            GlassFinish {
                frost: 4.0,
                tint: Color::Srgb(Rgba::new(0.35, 0.65, 1.0, 0.3)),
                ..base.clone()
            },
        ),
        // A drop: a wide, steep bevel that bends a lot, nothing frosted.
        (
            "finish.glass_drop",
            GlassFinish {
                distortion: 90.0,
                edge_width: 90.0,
                frost: 0.0,
                edge_light: 1.0,
                tint: Color::Srgb(Rgba::new(1.0, 1.0, 1.0, 0.03)),
                ..base.clone()
            },
        ),
        // Smoked: a dark tint over a slightly frosted view.
        (
            "finish.glass_smoked",
            GlassFinish {
                frost: 6.0,
                edge_light: 0.7,
                tint: Color::Srgb(Rgba::new(0.08, 0.09, 0.12, 0.5)),
                ..base
            },
        ),
    ]
}

/// The blur cards of `kinds`, «Ninguno» first when `none`; the blur a click
/// chose, `Some(None)` for «Ninguno».
pub(crate) fn blur_tiles(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    (kinds, none): (&[BlurKind], bool),
    now: Option<&BlurFinish>,
    preview: &mut Preview<'_>,
) -> Option<Option<BlurFinish>> {
    use crate::image_panel::{GAP, none_mark, picture_tile, tile_side};
    let all: Vec<Option<BlurKind>> = none
        .then_some(None)
        .into_iter()
        .chain(kinds.iter().copied().map(Some))
        .collect();
    let side = tile_side(ui);
    let mut chosen = None;
    for row in all.chunks(3) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for kind in row {
                let on = now.map(|b| b.kind) == *kind;
                let key = kind.map_or("finish.blur_none", |k| {
                    BLURS
                        .iter()
                        .find(|(b, _)| *b == k)
                        .map_or("", |(_, key)| key)
                });
                let card = kind.map(|k| blur_of(now, k));
                let picture = card.as_ref().and_then(|card| {
                    preview(
                        &FinishStack {
                            blur: Some(card.clone()),
                            ..FinishStack::default()
                        },
                        side,
                    )
                });
                let response = picture_tile(ui, theme, picture, plain(texts, key), (side, on));
                if kind.is_none() {
                    none_mark(ui, theme, &response, side);
                }
                if response.clicked() && !on {
                    chosen = Some(card);
                }
            }
        });
        ui.add_space(6.0);
    }
    chosen
}

/// The glass cards, «Ninguno» first when `none`; the glass a click chose,
/// `Some(None)` for «Ninguno».
pub(crate) fn glass_tiles(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    none: bool,
    now: Option<&GlassFinish>,
    preview: &mut Preview<'_>,
) -> Option<Option<GlassFinish>> {
    use crate::image_panel::{GAP, none_mark, picture_tile, tile_side};
    let presets = glass_presets();
    let all: Vec<Option<(&str, GlassFinish)>> = none
        .then_some(None)
        .into_iter()
        // The home shows three, as every section; its page, all of them.
        .chain(
            presets
                .iter()
                .take(if none { presets.len() } else { 3 })
                .cloned()
                .map(Some),
        )
        .collect();
    let side = tile_side(ui);
    let mut chosen = None;
    for row in all.chunks(3) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for item in row {
                let on = match item {
                    None => now.is_none(),
                    Some((_, glass)) => now == Some(glass),
                };
                let key = item.as_ref().map_or("finish.glass_none", |(k, _)| *k);
                let picture = item.as_ref().and_then(|(_, glass)| {
                    preview(
                        &FinishStack {
                            glass: Some(glass.clone()),
                            ..FinishStack::default()
                        },
                        side,
                    )
                });
                let response = picture_tile(ui, theme, picture, plain(texts, key), (side, on));
                if item.is_none() {
                    none_mark(ui, theme, &response, side);
                }
                if response.clicked() && !on {
                    chosen = Some(item.as_ref().map(|(_, g)| g.clone()));
                }
            }
        });
        ui.add_space(6.0);
    }
    chosen
}

/// A slider of `value` with its rest; whether it moved.
fn slider(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    key: &'static str,
    (value, rest): (&mut f64, f64),
    range: (f64, f64),
    suffix: &str,
) -> bool {
    Slider::new(plain(texts, key), value, range)
        .rest(rest)
        .suffix(suffix.to_owned())
        .show(ui, theme)
}

/// The settings of `blur`; the blur they make, when they change it.
pub(crate) fn blur_settings(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    blur: &BlurFinish,
) -> Option<BlurFinish> {
    let mut next = blur.clone();
    let mut changed = false;
    let rest = blur_of(None, blur.kind);
    let (name, suffix) = match blur.kind {
        BlurKind::Spin => ("finish.blur_turn", "°".to_owned()),
        BlurKind::Zoom => ("finish.blur_pull", crate::slider::percent(texts)),
        BlurKind::Motion => ("finish.blur_distance", " px".to_owned()),
        _ => ("finish.blur_amount", " px".to_owned()),
    };
    changed |= slider(
        ui,
        (theme, texts),
        name,
        (&mut next.amount, rest.amount),
        (0.0, BlurFinish::max_amount(blur.kind)),
        &suffix,
    );
    if matches!(blur.kind, BlurKind::Motion | BlurKind::Radial) {
        changed |= slider(
            ui,
            (theme, texts),
            if blur.kind == BlurKind::Motion {
                "finish.blur_direction"
            } else {
                "finish.blur_turn_ellipse"
            },
            (&mut next.angle_deg, 0.0),
            (-180.0, 180.0),
            &crate::slider::degrees(texts),
        );
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        for (edge, key) in [
            (BlurEdge::Extend, "finish.blur_extend"),
            (BlurEdge::Clip, "finish.blur_clip"),
        ] {
            if ui
                .selectable_label(next.edge == edge, plain(texts, key))
                .clicked()
                && next.edge != edge
            {
                next.edge = edge;
                changed = true;
            }
        }
    });
    if matches!(blur.kind, BlurKind::Linear | BlurKind::Radial) {
        // How much of the ellipse stays sharp (spec 129, more control).
        if blur.kind == BlurKind::Radial {
            let mut inner = next.inner * 100.0;
            if slider(
                ui,
                (theme, texts),
                "finish.blur_inner",
                (&mut inner, 50.0),
                (0.0, 95.0),
                &crate::slider::percent(texts),
            ) {
                next.inner = inner / 100.0;
                changed = true;
            }
        }
        // The blur the sharp zone keeps, and fading out where it is soft.
        let most = next.amount.max(0.0);
        let mut base = next.base.min(most);
        if slider(
            ui,
            (theme, texts),
            "finish.blur_base",
            (&mut base, 0.0),
            (0.0, most.max(1.0)),
            " px",
        ) {
            next.base = base.min(most);
            changed = true;
        }
        let mut fade = next.fade * 100.0;
        if slider(
            ui,
            (theme, texts),
            "finish.blur_fade",
            (&mut fade, 0.0),
            (0.0, 100.0),
            &crate::slider::percent(texts),
        ) {
            next.fade = fade / 100.0;
            changed = true;
        }
        if ui
            .checkbox(&mut next.invert, plain(texts, "finish.blur_invert"))
            .changed()
        {
            changed = true;
        }
    }
    if blur.kind != BlurKind::Uniform {
        ui.label(
            egui::RichText::new(plain(texts, "finish.blur_handles"))
                .font(theme.font("caption"))
                .color(theme.c("text.secondary")),
        );
    }
    next.base = next.base.min(next.amount.max(0.0));
    changed.then_some(next)
}

/// The settings of `glass`; the glass they make, when they change it.
pub(crate) fn glass_settings(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    advanced: &mut bool,
    glass: &GlassFinish,
) -> Option<GlassFinish> {
    let mut next = glass.clone();
    let rest = GlassFinish::default();
    let mut changed = false;
    let px = " px";
    changed |= slider(
        ui,
        (theme, texts),
        "finish.glass_distortion",
        (&mut next.distortion, rest.distortion),
        (0.0, 100.0),
        px,
    );
    changed |= slider(
        ui,
        (theme, texts),
        "finish.glass_frost",
        (&mut next.frost, rest.frost),
        (0.0, 60.0),
        px,
    );
    let mut light = next.edge_light * 100.0;
    if slider(
        ui,
        (theme, texts),
        "finish.glass_light",
        (&mut light, rest.edge_light * 100.0),
        (0.0, 100.0),
        &crate::slider::percent(texts),
    ) {
        next.edge_light = light / 100.0;
        changed = true;
    }
    // The tint: its colour from a few, how much with its slider.
    let tint = match next.tint.convert(gafira_color::ColorSpaceId::Srgb) {
        Color::Srgb(c) => c,
        _ => Rgba::new(1.0, 1.0, 1.0, 0.0),
    };
    let mut strength = f64::from(tint.a) * 100.0;
    if slider(
        ui,
        (theme, texts),
        "finish.glass_tint",
        (&mut strength, 12.0),
        (0.0, 100.0),
        &crate::slider::percent(texts),
    ) {
        next.tint = Color::Srgb(Rgba::new(tint.r, tint.g, tint.b, (strength / 100.0) as f32));
        changed = true;
    }
    ui.horizontal(|ui| {
        for rgb in [
            [1.0, 1.0, 1.0],
            [0.35, 0.65, 1.0],
            [0.55, 0.9, 0.75],
            [1.0, 0.75, 0.45],
            [0.95, 0.55, 0.75],
            [0.15, 0.15, 0.2],
        ] {
            let colour = egui::Color32::from_rgb(
                (rgb[0] * 255.0) as u8,
                (rgb[1] * 255.0) as u8,
                (rgb[2] * 255.0) as u8,
            );
            let (rect, swatch) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::click());
            let on = (tint.r - rgb[0]).abs() < 0.01 && (tint.g - rgb[1]).abs() < 0.01;
            ui.painter().circle(
                rect.center(),
                9.0,
                colour,
                egui::Stroke::new(if on { 2.0 } else { 1.0 }, theme.c("border.strong")),
            );
            if swatch.clicked() {
                next.tint = Color::Srgb(Rgba::new(rgb[0], rgb[1], rgb[2], tint.a.max(0.1)));
                changed = true;
            }
        }
    });
    ui.add_space(4.0);
    ui.checkbox(advanced, plain(texts, "finish.advanced"));
    if *advanced {
        changed |= slider(
            ui,
            (theme, texts),
            "finish.glass_edge",
            (&mut next.edge_width, rest.edge_width),
            (1.0, 200.0),
            px,
        );
        changed |= slider(
            ui,
            (theme, texts),
            "finish.glass_light_angle",
            (&mut next.light_angle_deg, rest.light_angle_deg),
            (-360.0, 360.0),
            &crate::slider::degrees(texts),
        );
    }
    changed.then_some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s129_06_every_card_is_a_valid_finish() {
        for (kind, _) in BLURS {
            let stack = FinishStack {
                blur: Some(blur_of(None, kind)),
                ..FinishStack::default()
            };
            assert_eq!(stack.value_problem(), None, "{kind:?}");
        }
        for (_, glass) in glass_presets() {
            let stack = FinishStack {
                glass: Some(glass),
                ..FinishStack::default()
            };
            assert_eq!(stack.value_problem(), None);
        }
        // Changing kind keeps a strength that fits the new one.
        let strong = BlurFinish {
            amount: 150.0,
            ..BlurFinish::default()
        };
        assert!(
            blur_of(Some(&strong), BlurKind::Spin).amount <= BlurFinish::max_amount(BlurKind::Spin)
        );
    }
}
