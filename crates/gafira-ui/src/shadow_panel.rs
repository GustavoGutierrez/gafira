//! The page «Sombra» of «Efectos» (spec 121): the fourteen kinds in three
//! groups, their settings in plain words, and the conversion of the shadows
//! of earlier versions.

use egui::{RichText, Vec2};
use gafira_doc::{FinishShadowKind as K, NodeKind, ShadowFinish, ShadowLayer};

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

fn muted(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme.font("body-sm"))
            .color(theme.c("text.muted")),
    );
}

/// How the kinds are grouped in the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Group {
    #[default]
    Basic,
    Inner,
    Special,
    /// The named styles (owner request).
    Styles,
}

impl Group {
    pub(crate) const ALL: [Self; 4] = [Self::Basic, Self::Inner, Self::Special, Self::Styles];

    fn key(self) -> &'static str {
        match self {
            Self::Basic => "finish.sh_group_basic",
            Self::Inner => "finish.sh_group_inner",
            Self::Special => "finish.sh_group_special",
            Self::Styles => "finish.sh_group_styles",
        }
    }

    pub(crate) fn kinds(self) -> &'static [K] {
        match self {
            Self::Basic => &[
                K::Soft,
                K::Directional,
                K::Glow,
                K::Outline,
                K::Echo,
                K::Gradient,
                K::Contact,
            ],
            Self::Inner => &[K::Inset, K::InsetAndOuter],
            Self::Special => &[
                K::Halo,
                K::Cutout,
                K::Knockout,
                K::Perspective,
                K::Ambient,
                K::Layered,
                K::Split,
            ],
            Self::Styles => &[],
        }
    }

    /// The group of `kind`.
    pub(crate) fn of(kind: K) -> Self {
        Self::ALL
            .into_iter()
            .find(|g| g.kinds().contains(&kind))
            .unwrap_or_default()
    }
}

/// The kinds of the home of «Efectos».
pub(crate) const HOME: [K; 3] = [K::Soft, K::Directional, K::Glow];

/// The name of `kind` in the catalogs.
pub(crate) fn kind_key(kind: K) -> &'static str {
    match kind {
        K::Soft => "finish.sh_soft",
        K::Directional => "finish.sh_directional",
        K::Glow => "finish.sh_glow",
        K::Halo => "finish.sh_halo",
        K::Outline => "finish.sh_outline",
        K::Inset => "finish.sh_inset",
        K::Cutout => "finish.sh_cutout",
        K::InsetAndOuter => "finish.sh_inset_outer",
        K::Knockout => "finish.sh_knockout",
        K::Gradient => "finish.sh_gradient",
        K::Contact => "finish.sh_contact",
        K::Perspective => "finish.sh_perspective",
        K::Ambient => "finish.sh_ambient",
        K::Layered => "finish.sh_layered",
        K::Echo => "finish.sh_echo",
        K::Split => "finish.sh_split",
    }
}

/// The shadow of `kind` for an element that has `now`: the values of the
/// kind, keeping its colour and whether it follows the drawing.
#[must_use]
pub(crate) fn with_kind(now: Option<&ShadowFinish>, kind: K) -> ShadowFinish {
    let mut next = ShadowFinish::for_kind(kind);
    if let Some(now) = now {
        next.color = now.color;
        next.follows_artistic = now.follows_artistic;
        next.blend = now.blend;
    }
    next
}

/// Which settings `kind` shows (spec 121, «Controles dinámicos»).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Controls {
    pub(crate) distance: bool,
    pub(crate) angle: bool,
    pub(crate) blur: bool,
    pub(crate) spread: bool,
    pub(crate) elevation: bool,
    pub(crate) curve: bool,
    pub(crate) layers: bool,
}

#[must_use]
pub(crate) fn controls(kind: K) -> Controls {
    let layered = kind == K::Layered;
    Controls {
        distance: !matches!(kind, K::Glow | K::Halo | K::Ambient | K::Layered),
        angle: !matches!(
            kind,
            K::Glow | K::Halo | K::Ambient | K::Contact | K::Perspective | K::Layered
        ),
        blur: !matches!(kind, K::Outline | K::Layered),
        spread: !matches!(kind, K::Layered),
        elevation: matches!(kind, K::Directional | K::Perspective),
        curve: kind == K::Directional,
        layers: layered,
    }
}

/// The tiles of `kinds`, «Ninguna» first when `none`; the shadow a click
/// chose, `Some(None)` for «Ninguna».
pub(crate) fn tiles(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    (kinds, none): (&[K], bool),
    now: Option<&ShadowFinish>,
    preview: &mut Preview<'_>,
) -> Option<Option<ShadowFinish>> {
    use crate::image_panel::{GAP, none_mark, picture_tile, tile_side};
    let all: Vec<Option<K>> = none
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
                let on = now.map(|s| s.kind) == *kind;
                let name = plain(texts, kind.map_or("finish.sh_none", kind_key));
                let card = kind.map(|k| with_kind(now, k));
                let picture = card.as_ref().and_then(|card| {
                    let stack = gafira_doc::FinishStack {
                        shadow: Some(card.clone()),
                        ..gafira_doc::FinishStack::default()
                    };
                    preview(&stack, side)
                });
                let response = picture_tile(ui, theme, picture, name, (side, on));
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

/// The groups as chips and their tiles, «Ninguna» first.
pub(crate) fn gallery(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    group: &mut Group,
    now: Option<&ShadowFinish>,
    preview: &mut Preview<'_>,
) -> Option<Option<ShadowFinish>> {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
        for g in Group::ALL {
            if crate::image_panel::chip(ui, theme, plain(texts, g.key()), *group == g).clicked() {
                *group = g;
            }
        }
    });
    ui.add_space(10.0);
    if *group == Group::Styles {
        return styles(ui, (theme, texts), now, preview).map(Some);
    }
    tiles(ui, (theme, texts), (group.kinds(), true), now, preview)
}

/// The tiles of the named styles; the style a click chose.
fn styles(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    now: Option<&ShadowFinish>,
    preview: &mut Preview<'_>,
) -> Option<ShadowFinish> {
    use crate::image_panel::{GAP, picture_tile, tile_side};
    let side = tile_side(ui);
    let mut chosen = None;
    for row in ShadowFinish::STYLES.chunks(3) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (key, style) in row {
                let card = style();
                let on = now == Some(&card);
                let stack = gafira_doc::FinishStack {
                    shadow: Some(card.clone()),
                    ..gafira_doc::FinishStack::default()
                };
                let picture = preview(&stack, side);
                let response = picture_tile(ui, theme, picture, plain(texts, key), (side, on));
                if response.clicked() && !on {
                    chosen = Some(card);
                }
            }
        });
        ui.add_space(6.0);
    }
    chosen
}

/// What the element the panel shows is, for its settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Element {
    /// It has an artistic finish: «Seguir el dibujo» shows.
    pub(crate) drawn: bool,
    pub(crate) mixed: bool,
}

/// Whether the light of a directional shadow is so low its length is cut
/// at 500 (spec 121, risks).
#[must_use]
pub(crate) fn at_the_limit(shadow: &ShadowFinish) -> bool {
    shadow.kind == K::Directional
        && gafira_raster::finish::directional_length(shadow.distance, shadow.elevation_deg) >= 500.0
}

/// The settings of `shadow`; the shadow they make, when they change it. A
/// double click on a slider goes back to the value of its kind.
#[allow(clippy::too_many_lines)]
pub(crate) fn settings(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    shadow: &ShadowFinish,
    element: Element,
) -> Option<ShadowFinish> {
    let mut next = shadow.clone();
    let rest = ShadowFinish::for_kind(shadow.kind);
    let shows = controls(shadow.kind);
    let mut changed = false;
    let percent = crate::slider::percent(texts);
    let degrees = crate::slider::degrees(texts);
    let slider = |ui: &mut egui::Ui,
                  key: &'static str,
                  (value, rest): (&mut f64, f64),
                  range: (f64, f64),
                  (suffix, k): (&str, f64)| {
        let mut shown = *value * k;
        let mut slider = Slider::new(plain(texts, key), &mut shown, (range.0 * k, range.1 * k))
            .rest(rest * k)
            .suffix(suffix.to_owned());
        // A long length from 0: its small values first (owner request).
        if k == 1.0 && range.0 == 0.0 && range.1 >= 50.0 {
            slider = slider.soft();
        }
        let moved = slider.show(ui, theme);
        if moved {
            *value = shown / k;
        }
        moved
    };
    ui.horizontal(|ui| {
        ui.label(plain(texts, "finish.sh_color"));
        let mut rgba = crate::canvas::picker_rgba(Some(next.color));
        if crate::eyedropper::color_edit(ui, &mut rgba).changed() {
            next.color = crate::canvas::picked_color(Some(next.color), rgba);
            changed = true;
        }
    });
    if let Some(second) = next.second {
        ui.horizontal(|ui| {
            ui.label(plain(texts, "finish.sh_second"));
            let mut rgba = crate::canvas::picker_rgba(Some(second));
            if crate::eyedropper::color_edit(ui, &mut rgba).changed() {
                next.second = Some(crate::canvas::picked_color(Some(second), rgba));
                changed = true;
            }
        });
    }
    changed |= slider(
        ui,
        "finish.sh_opacity",
        (&mut next.opacity, rest.opacity),
        (0.0, 1.0),
        (&percent, 100.0),
    );
    if shows.distance {
        changed |= slider(
            ui,
            "finish.sh_distance",
            (&mut next.distance, rest.distance),
            (0.0, 500.0),
            ("px", 1.0),
        );
    }
    if shows.angle {
        ui.horizontal(|ui| {
            ui.label(plain(texts, "finish.sh_angle"));
            if crate::relief_panel::light_dial(ui, theme, texts, &mut next.angle_deg) {
                changed = true;
            }
        });
    }
    if shows.blur {
        changed |= slider(
            ui,
            "finish.sh_blur",
            (&mut next.blur, rest.blur),
            (0.0, 200.0),
            ("px", 1.0),
        );
    }
    if shows.spread {
        // The perspective widens by a share of its width; the others grow
        // by document units.
        let (key, range, unit) = if shadow.kind == K::Perspective {
            ("finish.sh_widen", (0.0, 2.0), (percent.as_str(), 100.0))
        } else {
            ("finish.sh_spread", (0.0, 200.0), ("px", 1.0))
        };
        changed |= slider(ui, key, (&mut next.spread, rest.spread), range, unit);
    }
    if shows.elevation {
        changed |= slider(
            ui,
            "finish.sh_elevation",
            (&mut next.elevation_deg, rest.elevation_deg),
            (5.0, 85.0),
            (&degrees, 1.0),
        );
    }
    if shows.curve {
        changed |= slider(
            ui,
            "finish.sh_curve",
            (&mut next.curve, rest.curve),
            (0.0, 1.0),
            (&percent, 100.0),
        );
    }
    if shows.layers {
        let names = [
            "finish.sh_layer_near",
            "finish.sh_layer_middle",
            "finish.sh_layer_far",
        ];
        let rest_layers = rest.layers.clone();
        for (at, layer) in next.layers.iter_mut().enumerate() {
            let base = rest_layers.get(at).copied().unwrap_or(ShadowLayer {
                distance: 12.0,
                blur: 16.0,
                spread: 0.0,
                opacity: 0.25,
                angle_deg: 45.0,
            });
            let name = names.get(at).copied().unwrap_or(names[2]);
            crate::widgets::subsection_heading(ui, theme, plain(texts, name));
            changed |= slider(
                ui,
                "finish.sh_distance",
                (&mut layer.distance, base.distance),
                (0.0, 500.0),
                ("px", 1.0),
            );
            changed |= slider(
                ui,
                "finish.sh_blur",
                (&mut layer.blur, base.blur),
                (0.0, 200.0),
                ("px", 1.0),
            );
            changed |= slider(
                ui,
                "finish.sh_spread",
                (&mut layer.spread, base.spread),
                (0.0, 200.0),
                ("px", 1.0),
            );
            changed |= slider(
                ui,
                "finish.sh_opacity",
                (&mut layer.opacity, base.opacity),
                (0.0, 1.0),
                (&percent, 100.0),
            );
            ui.horizontal(|ui| {
                ui.label(plain(texts, "finish.sh_angle"));
                if crate::relief_panel::light_dial(ui, theme, texts, &mut layer.angle_deg) {
                    changed = true;
                }
            });
        }
    }
    if element.drawn {
        changed |= ui
            .checkbox(
                &mut next.follows_artistic,
                plain(texts, "finish.sh_follows_drawing"),
            )
            .changed();
    }
    if at_the_limit(&next) {
        muted(ui, theme, &plain(texts, "finish.sh_limit"));
    }
    (changed && next != *shadow).then_some(next)
}

/// The shadows of earlier versions on the selection (spec 121 §6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Legacy {
    /// An image with the shadow of «Editar imagen».
    pub(crate) image: bool,
    /// A text with a letter shadow or glow.
    pub(crate) letters: bool,
}

impl Legacy {
    pub(crate) fn of(nodes: &[&gafira_doc::Node]) -> Self {
        let mut out = Self::default();
        for node in nodes {
            match &node.kind {
                NodeKind::Image(image) => {
                    out.image |= image.look.as_ref().is_some_and(|l| l.shadow.is_some());
                }
                NodeKind::Text(text) => {
                    out.letters |= text
                        .effects
                        .iter()
                        .any(|e| ShadowFinish::from_letters(e, 1.0).is_some());
                }
                _ => {}
            }
        }
        out
    }
}

/// The notice and the buttons of the shadows of earlier versions; whether
/// «Convertir» was clicked.
pub(crate) fn legacy(ui: &mut egui::Ui, (theme, texts): (&Theme, &Texts), legacy: Legacy) -> bool {
    let mut convert = false;
    if legacy.image {
        muted(ui, theme, &plain(texts, "finish.sh_legacy_image"));
        if ui.button(plain(texts, "finish.convert")).clicked() {
            convert = true;
        }
        ui.add_space(6.0);
    }
    if legacy.letters {
        muted(ui, theme, &plain(texts, "finish.sh_legacy_letters"));
        if ui
            .button(plain(texts, "finish.sh_convert_letters"))
            .clicked()
        {
            convert = true;
        }
        ui.add_space(6.0);
    }
    convert
}

/// The finish and the look of `node` once its shadow of an earlier version
/// is converted (spec 121 §6): the new shadow in its stack and the old one
/// gone, so it is not drawn twice; none when it has none.
pub(crate) fn converted(node: &gafira_doc::Node) -> Option<(gafira_doc::FinishStack, NodeKind)> {
    let mut stack = node.base.finish.clone();
    match &node.kind {
        NodeKind::Image(image) => {
            let look = image.look.as_deref()?;
            let old = look.shadow?;
            let side = node.base.placement.w.min(node.base.placement.h);
            stack.shadow = Some(ShadowFinish::from_image(&old, side));
            let mut look = look.clone();
            look.shadow = None;
            Some((stack, NodeKind::Image(image.looking(look))))
        }
        NodeKind::Text(text) => {
            let size = text.content.first_style().map_or(16.0, |s| s.size);
            let shadow = text
                .effects
                .iter()
                .find_map(|e| ShadowFinish::from_letters(e, size))?;
            stack.shadow = Some(shadow);
            let mut text = text.clone();
            // The letter effects that became the shadow: the first one.
            if let Some(at) = text
                .effects
                .iter()
                .position(|e| ShadowFinish::from_letters(e, size).is_some())
            {
                text.effects.remove(at);
            }
            Some((stack, NodeKind::Text(text)))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gafira_doc::{
        ElementBase, ImageLook, ImageNode, ImageShadow, Node, NodeId, Placement, ShadowKind,
        TextEffect, TextEffectKind,
    };

    use super::*;

    // S121-09: every kind is in one group; the settings change with it.
    #[test]
    fn s121_09_groups_and_controls_follow_the_kind() {
        let all: Vec<K> = Group::ALL.iter().flat_map(|g| g.kinds()).copied().collect();
        assert_eq!(all.len(), ShadowFinish::KINDS.len());
        for k in ShadowFinish::KINDS {
            assert!(all.contains(&k), "{k:?}");
            assert!(Group::of(k).kinds().contains(&k));
            assert!(kind_key(k).starts_with("finish.sh_"));
        }
        assert!(controls(K::Directional).elevation && controls(K::Directional).curve);
        assert!(!controls(K::Glow).distance && !controls(K::Glow).angle);
        assert!(controls(K::Layered).layers && !controls(K::Layered).blur);
        assert!(!controls(K::Outline).blur);
        let red = gafira_color::Color::Srgb(gafira_color::Rgba::new(1.0, 0.0, 0.0, 1.0));
        let now = ShadowFinish {
            color: red,
            ..ShadowFinish::default()
        };
        assert_eq!(with_kind(Some(&now), K::Halo).color, red);
        assert_eq!(with_kind(Some(&now), K::Halo).spread, 12.0);
    }

    // S121-06, S121-07: converting takes the old shadow off, so it is not
    // drawn twice; a text keeps its other letter effects.
    #[test]
    fn s121_06_converting_takes_the_old_shadow_off() {
        let look = ImageLook {
            shadow: Some(ImageShadow::new(ShadowKind::Drop)),
            ..ImageLook::default()
        };
        let image = ImageNode::new(gafira_doc::AssetRef::new(gafira_doc::ContentHash([1; 32])))
            .looking(look);
        let node = Node::new(
            ElementBase::new(NodeId::new(2), Placement::new(0.0, 0.0, 100.0, 80.0)),
            NodeKind::Image(image),
        );
        assert_eq!(
            Legacy::of(&[&node]),
            Legacy {
                image: true,
                letters: false
            }
        );
        let (stack, kind) = converted(&node).expect("converted");
        assert_eq!(stack.shadow.map(|s| s.kind), Some(K::Soft));
        let NodeKind::Image(image) = kind else {
            panic!("an image");
        };
        assert!(image.look.as_ref().is_none_or(|l| l.shadow.is_none()));
        let style = gafira_doc::SpanStyle {
            font: "Inter".to_owned(),
            size: 48.0,
            color: gafira_color::Color::Srgb(gafira_color::Rgba::new(0.0, 0.0, 0.0, 1.0)),
            bold: false,
            italic: false,
            gradient: None,
        };
        let mut text = gafira_doc::TextNode::plain("Hola", &style);
        text.effects = vec![
            TextEffect::new(TextEffectKind::Drop),
            TextEffect::new(TextEffectKind::Outline),
        ];
        let node = Node::new(
            ElementBase::new(NodeId::new(3), Placement::new(0.0, 0.0, 100.0, 40.0)),
            NodeKind::Text(text),
        );
        let (_, kind) = converted(&node).expect("converted");
        let NodeKind::Text(text) = kind else {
            panic!("a text");
        };
        assert_eq!(text.effects.len(), 1);
        assert_eq!(text.effects[0].kind, TextEffectKind::Outline);
        assert!(
            converted(&Node::new(
                ElementBase::new(NodeId::new(4), Placement::new(0.0, 0.0, 1.0, 1.0)),
                NodeKind::Image(ImageNode::new(gafira_doc::AssetRef::new(
                    gafira_doc::ContentHash([1; 32])
                ))),
            ))
            .is_none()
        );
        let _ = Arc::new(());
    }
}
