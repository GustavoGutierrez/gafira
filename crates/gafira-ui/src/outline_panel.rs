//! The page «Contorno» of «Efectos» (spec 123): the kinds of outline in
//! three groups, and their settings in plain words.

use egui::Vec2;
use gafira_doc::{OutlineFinish, OutlineKind as K, OutlinePosition, OutlineShape};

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

/// How the kinds are grouped in the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Group {
    #[default]
    Basic,
    Lines,
    Creative,
}

impl Group {
    pub(crate) const ALL: [Self; 3] = [Self::Basic, Self::Lines, Self::Creative];

    fn key(self) -> &'static str {
        match self {
            Self::Basic => "finish.ol_group_basic",
            Self::Lines => "finish.ol_group_lines",
            Self::Creative => "finish.ol_group_creative",
        }
    }

    pub(crate) fn kinds(self) -> &'static [K] {
        match self {
            Self::Basic => &[K::Solid, K::Double, K::Inner, K::Offset],
            Self::Lines => &[K::Dashed, K::Dotted, K::Stitched],
            Self::Creative => &[K::Wavy, K::Zigzag, K::Shapes, K::Sticker, K::Bands, K::Neon],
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
pub(crate) const HOME: [K; 3] = [K::Solid, K::Double, K::Sticker];

/// The name of `kind` in the catalogs.
pub(crate) fn kind_key(kind: K) -> &'static str {
    match kind {
        K::Solid => "finish.ol_solid",
        K::Double => "finish.ol_double",
        K::Inner => "finish.ol_inner",
        K::Offset => "finish.ol_offset",
        K::Dashed => "finish.ol_dashed",
        K::Dotted => "finish.ol_dotted",
        K::Stitched => "finish.ol_stitched",
        K::Wavy => "finish.ol_wavy",
        K::Zigzag => "finish.ol_zigzag",
        K::Shapes => "finish.ol_shapes",
        K::Sticker => "finish.ol_sticker",
        K::Bands => "finish.ol_bands",
        K::Neon => "finish.ol_neon",
    }
}

fn shape_key(shape: OutlineShape) -> &'static str {
    match shape {
        OutlineShape::Star => "finish.ol_shape_star",
        OutlineShape::Square => "finish.ol_shape_square",
        OutlineShape::Triangle => "finish.ol_shape_triangle",
        OutlineShape::Circle => "finish.ol_shape_circle",
        OutlineShape::Heart => "finish.ol_shape_heart",
    }
}

const SHAPES: [OutlineShape; 5] = [
    OutlineShape::Star,
    OutlineShape::Square,
    OutlineShape::Triangle,
    OutlineShape::Circle,
    OutlineShape::Heart,
];

/// The outline of `kind` for an element that has `now`: the values of the
/// kind, keeping its colour, its gradient and its opacity.
#[must_use]
pub(crate) fn with_kind(now: Option<&OutlineFinish>, kind: K) -> OutlineFinish {
    let mut next = OutlineFinish::for_kind(kind);
    if let Some(now) = now
        && !matches!(kind, K::Sticker | K::Neon)
        && !matches!(now.kind, K::Sticker | K::Neon)
    {
        next.color = now.color;
        next.gradient = now.gradient;
        next.gradient_angle_deg = now.gradient_angle_deg;
        next.opacity = now.opacity;
    }
    next
}

/// Which settings `kind` shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Controls {
    pub(crate) gap: bool,
    pub(crate) count: bool,
    pub(crate) step: bool,
    pub(crate) wave: bool,
    pub(crate) shape: bool,
    pub(crate) second: bool,
}

#[must_use]
pub(crate) fn controls(kind: K) -> Controls {
    Controls {
        gap: matches!(kind, K::Double | K::Bands),
        count: kind == K::Bands,
        step: matches!(kind, K::Dashed | K::Dotted | K::Stitched | K::Shapes),
        wave: matches!(kind, K::Wavy | K::Zigzag),
        shape: kind == K::Shapes,
        second: matches!(kind, K::Sticker | K::Bands),
    }
}

/// The tiles of `kinds`, «Ninguno» first when `none`; the outline a click
/// chose, `Some(None)` for «Ninguno».
pub(crate) fn tiles(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    (kinds, none): (&[K], bool),
    now: Option<&OutlineFinish>,
    preview: &mut Preview<'_>,
) -> Option<Option<OutlineFinish>> {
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
                let on = now.map(|o| o.kind) == *kind;
                let name = plain(texts, kind.map_or("finish.none", kind_key));
                let card = kind.map(|k| with_kind(now, k));
                let picture = card.as_ref().and_then(|card| {
                    let stack = gafira_doc::FinishStack {
                        outline: Some(card.clone()),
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

/// The groups as chips and their tiles, «Ninguno» first.
pub(crate) fn gallery(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    group: &mut Group,
    now: Option<&OutlineFinish>,
    preview: &mut Preview<'_>,
) -> Option<Option<OutlineFinish>> {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
        for g in Group::ALL {
            if crate::image_panel::chip(ui, theme, plain(texts, g.key()), *group == g).clicked() {
                *group = g;
            }
        }
    });
    ui.add_space(10.0);
    tiles(ui, (theme, texts), (group.kinds(), true), now, preview)
}

/// A colour picker in a row with its name; whether it changed `color`.
pub(crate) fn color_row(
    ui: &mut egui::Ui,
    texts: &Texts,
    key: &'static str,
    color: &mut gafira_color::Color,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(plain(texts, key));
        let mut rgba = crate::canvas::picker_rgba(Some(*color));
        if crate::eyedropper::color_edit(ui, &mut rgba).changed() {
            *color = crate::canvas::picked_color(Some(*color), rgba);
            changed = true;
        }
    });
    changed
}

/// The settings of `outline`; the outline they make, when they change it.
/// A double click on a slider goes back to the value of its kind.
#[allow(clippy::too_many_lines)]
pub(crate) fn settings(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    outline: &OutlineFinish,
) -> Option<OutlineFinish> {
    let mut next = outline.clone();
    let rest = OutlineFinish::for_kind(outline.kind);
    let shows = controls(outline.kind);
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
        if k == 1.0 && range.0 >= 0.0 && range.1 >= 50.0 {
            slider = slider.soft();
        }
        let moved = slider.show(ui, theme);
        if moved {
            *value = shown / k;
        }
        moved
    };
    // The colour, or a gradient of two.
    changed |= color_row(ui, texts, "finish.ol_color", &mut next.color);
    let mut gradient = next.gradient.is_some();
    if ui
        .checkbox(&mut gradient, plain(texts, "finish.ol_gradient"))
        .changed()
    {
        next.gradient = gradient
            .then(|| gafira_color::Color::Srgb(gafira_color::Rgba::new(1.0, 0.42, 0.34, 1.0)));
        changed = true;
    }
    if let Some(mut to) = next.gradient {
        if color_row(ui, texts, "finish.ol_gradient_to", &mut to) {
            next.gradient = Some(to);
            changed = true;
        }
        changed |= slider(
            ui,
            "finish.ol_gradient_angle",
            (&mut next.gradient_angle_deg, 0.0),
            (-180.0, 180.0),
            (&degrees, 1.0),
        );
    }
    if shows.second
        && let Some(mut second) = next.second
        && color_row(ui, texts, "finish.ol_second", &mut second)
    {
        next.second = Some(second);
        changed = true;
    }
    changed |= slider(
        ui,
        "finish.ol_opacity",
        (&mut next.opacity, rest.opacity),
        (0.0, 1.0),
        (&percent, 100.0),
    );
    changed |= slider(
        ui,
        "finish.ol_width",
        (&mut next.width, rest.width),
        (0.5, 100.0),
        ("px", 1.0),
    );
    // Where the line sits on the edge.
    ui.horizontal(|ui| {
        ui.label(plain(texts, "finish.ol_position"));
        for (key, position) in [
            ("finish.ol_outside", OutlinePosition::Outside),
            ("finish.ol_center", OutlinePosition::Center),
            ("finish.ol_inside", OutlinePosition::Inside),
        ] {
            if ui
                .selectable_label(next.position == position, plain(texts, key))
                .clicked()
            {
                next.position = position;
                changed = true;
            }
        }
    });
    changed |= slider(
        ui,
        "finish.ol_distance",
        (&mut next.distance, rest.distance),
        (-200.0, 200.0),
        ("px", 1.0),
    );
    if shows.gap {
        changed |= slider(
            ui,
            "finish.ol_gap",
            (&mut next.gap, rest.gap),
            (0.0, 100.0),
            ("px", 1.0),
        );
    }
    if shows.count {
        let mut count = f64::from(next.count);
        if slider(
            ui,
            "finish.ol_count",
            (&mut count, f64::from(rest.count)),
            (2.0, 6.0),
            ("", 1.0),
        ) {
            next.count = count.round().clamp(2.0, 6.0) as u32;
            changed = true;
        }
    }
    if shows.step {
        changed |= slider(
            ui,
            "finish.ol_step",
            (&mut next.dash, rest.dash),
            (1.0, 200.0),
            ("px", 1.0),
        );
    }
    if shows.wave {
        changed |= slider(
            ui,
            "finish.ol_amplitude",
            (&mut next.amplitude, rest.amplitude),
            (0.0, 100.0),
            ("px", 1.0),
        );
        changed |= slider(
            ui,
            "finish.ol_wavelength",
            (&mut next.wavelength, rest.wavelength),
            (2.0, 400.0),
            ("px", 1.0),
        );
    }
    if shows.shape {
        egui::ComboBox::from_label(plain(texts, "finish.ol_shape"))
            .selected_text(plain(texts, shape_key(next.shape)))
            .show_ui(ui, |ui| {
                for shape in SHAPES {
                    if ui
                        .selectable_value(&mut next.shape, shape, plain(texts, shape_key(shape)))
                        .changed()
                    {
                        changed = true;
                    }
                }
            });
        changed |= slider(
            ui,
            "finish.ol_size",
            (&mut next.size, rest.size),
            (1.0, 200.0),
            ("px", 1.0),
        );
    }
    (changed && next != *outline).then_some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    // S123-07: every kind is in one group; the settings change with it; a
    // new kind keeps the colour.
    #[test]
    fn s123_07_groups_and_controls_follow_the_kind() {
        let all: Vec<K> = Group::ALL.iter().flat_map(|g| g.kinds()).copied().collect();
        assert_eq!(all.len(), OutlineFinish::KINDS.len());
        for k in OutlineFinish::KINDS {
            assert!(all.contains(&k), "{k:?}");
            assert!(Group::of(k).kinds().contains(&k));
            assert!(kind_key(k).starts_with("finish.ol_"));
        }
        assert!(controls(K::Wavy).wave && !controls(K::Solid).wave);
        assert!(controls(K::Bands).count && controls(K::Bands).second);
        assert!(controls(K::Shapes).shape && controls(K::Shapes).step);
        let red = gafira_color::Color::Srgb(gafira_color::Rgba::new(1.0, 0.0, 0.0, 1.0));
        let now = OutlineFinish {
            color: red,
            ..OutlineFinish::default()
        };
        assert_eq!(with_kind(Some(&now), K::Dashed).color, red);
        assert_ne!(
            with_kind(Some(&now), K::Sticker).color,
            red,
            "a sticker is white"
        );
    }
}
