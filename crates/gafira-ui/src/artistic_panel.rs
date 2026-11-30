//! The page «Acabado artístico» of «Efectos» (spec 120): the twelve
//! mediums as tiles, their settings in plain words, and where the finish
//! goes: the selection, the whole page or the elements made from now on.

use egui::{RichText, Vec2};
use gafira_doc::{
    ArtisticFinish, ArtisticMedium, BuiltinPaper, NodeKind, OutlineColor, PaintKind, PaperSource,
};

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

/// The mediums of the home of «Efectos».
pub(crate) const HOME: [ArtisticMedium; 3] = [
    ArtisticMedium::Pencil,
    ArtisticMedium::Watercolor,
    ArtisticMedium::Ink,
];

/// The name of `medium` in the catalogs.
pub(crate) fn medium_key(medium: ArtisticMedium) -> &'static str {
    use ArtisticMedium::*;
    match medium {
        Pencil => "finish.art_pencil",
        Charcoal => "finish.art_charcoal",
        Watercolor => "finish.art_watercolor",
        Oil => "finish.art_oil",
        Marker => "finish.art_marker",
        Crayon => "finish.art_crayon",
        Ink => "finish.art_ink",
        Engraving => "finish.art_engraving",
        Gouache => "finish.art_gouache",
        ColoredPencil => "finish.art_colored_pencil",
        DryBrush => "finish.art_dry_brush",
        InkWater => "finish.art_ink_water",
    }
}

const PAINTS: [PaintKind; 11] = [
    PaintKind::Wash,
    PaintKind::Marker,
    PaintKind::Watercolor,
    PaintKind::Acrylic,
    PaintKind::Chalk,
    PaintKind::Oil,
    PaintKind::Gouache,
    PaintKind::Pencil,
    PaintKind::ColoredPencil,
    PaintKind::Ink,
    PaintKind::InkWater,
];

fn paint_key(paint: PaintKind) -> &'static str {
    use PaintKind::*;
    match paint {
        Wash => "finish.art_paint_wash",
        Marker => "finish.art_paint_marker",
        Watercolor => "finish.art_paint_watercolor",
        Acrylic => "finish.art_paint_acrylic",
        Chalk => "finish.art_paint_chalk",
        Oil => "finish.art_paint_oil",
        Gouache => "finish.art_paint_gouache",
        Pencil => "finish.art_paint_pencil",
        ColoredPencil => "finish.art_paint_colored_pencil",
        Ink => "finish.art_paint_ink",
        InkWater => "finish.art_paint_ink_water",
    }
}

const PAPERS: [BuiltinPaper; 5] = [
    BuiltinPaper::Smooth,
    BuiltinPaper::Grain,
    BuiltinPaper::Canvas,
    BuiltinPaper::Rough,
    BuiltinPaper::Watercolor,
];

fn paper_key(paper: BuiltinPaper) -> &'static str {
    match paper {
        BuiltinPaper::Smooth => "finish.art_paper_smooth",
        BuiltinPaper::Grain => "finish.art_paper_grain",
        BuiltinPaper::Canvas => "finish.art_paper_canvas",
        BuiltinPaper::Rough => "finish.art_paper_rough",
        BuiltinPaper::Watercolor => "finish.art_paper_watercolor",
    }
}

/// The finish of `medium` for an element that has `now`: the values of the
/// medium, keeping where it goes and its seed (spec 120: the medium sets
/// the initial values).
#[must_use]
pub(crate) fn with_medium(now: Option<&ArtisticFinish>, medium: ArtisticMedium) -> ArtisticFinish {
    let mut next = ArtisticFinish::for_medium(medium);
    if let Some(now) = now {
        next.apply_to_text = now.apply_to_text;
        next.apply_to_images = now.apply_to_images;
        next.small_text = now.small_text;
        next.seed = now.seed;
        next.shadow_wave = now.shadow_wave;
        next.shadow_clamp = now.shadow_clamp;
        next.shadow_texturize = now.shadow_texturize;
    }
    next
}

/// Whether «Aplicar a toda la página» and «Aplicar a los nuevos» give the
/// finish to an element of `kind` (spec 120 §9): texts and images only
/// with their switches.
#[must_use]
pub(crate) fn reaches(finish: &ArtisticFinish, kind: &NodeKind) -> bool {
    match kind {
        NodeKind::Text(_) => finish.apply_to_text,
        NodeKind::Image(_) => finish.apply_to_images,
        _ => true,
    }
}

/// The tiles of `mediums`, «Ninguno» first when `none`; the finish a
/// click chose, `Some(None)` for «Ninguno».
pub(crate) fn tiles(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    (mediums, none): (&[ArtisticMedium], bool),
    now: Option<&ArtisticFinish>,
    preview: &mut Preview<'_>,
) -> Option<Option<ArtisticFinish>> {
    use crate::image_panel::{GAP, none_mark, picture_tile, tile_side};
    let all: Vec<Option<ArtisticMedium>> = none
        .then_some(None)
        .into_iter()
        .chain(mediums.iter().copied().map(Some))
        .collect();
    let side = tile_side(ui);
    let mut chosen = None;
    for row in all.chunks(3) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for medium in row {
                let on = now.map(|a| a.medium) == *medium;
                let name = plain(texts, medium.map_or("finish.none", medium_key));
                let card = medium.map(|m| with_medium(now, m));
                let picture = card.as_ref().and_then(|card| {
                    let stack = gafira_doc::FinishStack {
                        artistic: Some(card.clone()),
                        ..gafira_doc::FinishStack::default()
                    };
                    preview(&stack, side)
                });
                let response = picture_tile(ui, theme, picture, name, (side, on));
                if medium.is_none() {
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

/// What the element the panel shows is, for its notes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Element {
    pub(crate) image: bool,
    /// A text with letters under the small size (spec 120 §8).
    pub(crate) small_text: bool,
    pub(crate) mixed: bool,
}

/// The notes under the settings of `finish` on `element`.
pub(crate) fn notes(finish: &ArtisticFinish, element: Element) -> Vec<&'static str> {
    let mut out = Vec::new();
    if finish.wave_strength > WAVE_REAL {
        out.push("finish.art_waviness_warn");
    }
    if element.small_text && !finish.small_text {
        out.push("finish.art_small_warn");
    }
    if element.image
        && !matches!(
            finish.medium,
            ArtisticMedium::Ink | ArtisticMedium::Engraving
        )
    {
        out.push("finish.art_image_note");
    }
    out
}

/// The «Ondulación» above which the wave stops looking real: 100 of 200.
const WAVE_REAL: f64 = 0.5;

/// What the header of the page asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reach {
    /// The whole page, after its confirmation.
    Page,
    /// The elements made from now on, or no more.
    New(bool),
}

/// The header of the page: «Aplicar a toda la página» with its
/// confirmation of `count` elements, and «Aplicar a los nuevos» with
/// whether it is on.
pub(crate) fn header(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    confirm: &mut bool,
    (count, new_on): (usize, bool),
) -> Option<Reach> {
    let mut ask = None;
    if *confirm {
        let text = texts.t(&gafira_doc::msg!(
            "finish.art_apply_page_confirm",
            count = Count(count as u64)
        ));
        muted(ui, theme, &text);
        ui.horizontal(|ui| {
            if ui.button(plain(texts, "finish.art_confirm")).clicked() {
                ask = Some(Reach::Page);
                *confirm = false;
            }
            if ui.button(plain(texts, "finish.art_cancel")).clicked() {
                *confirm = false;
            }
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            if ui
                .add_enabled(
                    count > 0,
                    egui::Button::new(plain(texts, "finish.art_apply_page")),
                )
                .clicked()
            {
                *confirm = true;
            }
            let label = plain(texts, "finish.art_apply_new");
            if ui
                .add(egui::Button::new(label).selected(new_on))
                .on_hover_text(plain(
                    texts,
                    if new_on {
                        "finish.art_apply_new_on"
                    } else {
                        "finish.art_apply_new_off"
                    },
                ))
                .clicked()
            {
                ask = Some(Reach::New(!new_on));
            }
        });
    }
    ui.add_space(8.0);
    ask
}

/// The settings of `finish`, in the order of the spec; the finish they
/// make, when they change it. A double click on a slider goes back to the
/// value of its medium.
#[allow(clippy::too_many_lines)]
pub(crate) fn settings(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    finish: &ArtisticFinish,
    element: Element,
) -> Option<ArtisticFinish> {
    let mut next = finish.clone();
    let rest = ArtisticFinish::for_medium(finish.medium);
    let mut changed = false;
    let percent = crate::slider::percent(texts);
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
    let heading = |ui: &mut egui::Ui, key: &'static str| {
        crate::widgets::subsection_heading(ui, theme, plain(texts, key));
    };
    changed |= slider(
        ui,
        "finish.art_strength",
        (&mut next.intensity, rest.intensity),
        (0.0, 1.0),
        (&percent, 100.0),
    );
    // «Trazo».
    heading(ui, "finish.art_stroke");
    changed |= slider(
        ui,
        "finish.art_stroke_width",
        (&mut next.outline_width, rest.outline_width),
        (0.0, 100.0),
        ("px", 1.0),
    );
    changed |= slider(
        ui,
        "finish.art_hardness",
        (&mut next.outline_hardness, rest.outline_hardness),
        (0.0, 1.0),
        (&percent, 100.0),
    );
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(plain(texts, "finish.art_color"))
                .font(theme.font("ui-label"))
                .color(theme.c("text.secondary")),
        );
        let choices = [
            ("finish.art_color_object", OutlineColor::Object),
            ("finish.art_color_darker", OutlineColor::Darker),
        ];
        for (key, color) in choices {
            if ui
                .selectable_label(next.outline_color == color, plain(texts, key))
                .clicked()
            {
                next.outline_color = color;
                changed = true;
            }
        }
        let fixed = matches!(next.outline_color, OutlineColor::Fixed(_));
        if ui
            .selectable_label(fixed, plain(texts, "finish.art_color_fixed"))
            .clicked()
            && !fixed
        {
            next.outline_color = OutlineColor::Fixed(gafira_color::Color::Srgb(
                gafira_color::Rgba::new(0.08, 0.08, 0.09, 1.0),
            ));
            changed = true;
        }
    });
    if let OutlineColor::Fixed(color) = next.outline_color {
        let mut rgba = crate::canvas::picker_rgba(Some(color));
        if crate::eyedropper::color_edit(ui, &mut rgba).changed() {
            next.outline_color =
                OutlineColor::Fixed(crate::canvas::picked_color(Some(color), rgba));
            changed = true;
        }
    }
    changed |= ui
        .checkbox(&mut next.overlap, plain(texts, "finish.art_overlap"))
        .changed();
    // «Relleno».
    heading(ui, "finish.art_fill");
    changed |= slider(
        ui,
        "finish.art_fill_intensity",
        (&mut next.fill_intensity, rest.fill_intensity),
        (0.0, 1.0),
        (&percent, 100.0),
    );
    changed |= ui
        .checkbox(
            &mut next.multisample,
            plain(texts, "finish.art_multisample"),
        )
        .changed();
    // «Color».
    heading(ui, "finish.art_load");
    changed |= slider(
        ui,
        "finish.art_thinning",
        (&mut next.thinning, rest.thinning),
        (0.0, 1.0),
        (&percent, 100.0),
    );
    changed |= slider(
        ui,
        "finish.art_smear",
        (&mut next.smear, rest.smear),
        (0.0, 1.0),
        (&percent, 100.0),
    );
    changed |= slider(
        ui,
        "finish.art_wave",
        (&mut next.wave, rest.wave),
        (0.0, 200.0),
        ("px", 1.0),
    );
    // «Papel».
    heading(ui, "finish.art_paper");
    let paper = match next.paper {
        PaperSource::Builtin(kind) => kind,
        PaperSource::Asset(_) => BuiltinPaper::Grain,
    };
    egui::ComboBox::from_id_salt("finish.art_paper")
        .selected_text(plain(texts, paper_key(paper)))
        .show_ui(ui, |ui| {
            for kind in PAPERS {
                if ui
                    .selectable_label(paper == kind, plain(texts, paper_key(kind)))
                    .clicked()
                {
                    next.paper = PaperSource::Builtin(kind);
                    changed = true;
                }
            }
        });
    changed |= slider(
        ui,
        "finish.art_paper_strength",
        (&mut next.paper_strength, rest.paper_strength),
        (0.0, 1.0),
        (&percent, 100.0),
    );
    // «Ondulación», 0 to 200 (spec 120 §7).
    changed |= slider(
        ui,
        "finish.art_waviness",
        (&mut next.wave_strength, rest.wave_strength),
        (0.0, 1.0),
        ("", 200.0),
    );
    // «Sombra dibujada», folded: it shows when the element has a shadow.
    let title = plain(texts, "finish.art_shadow");
    let folded = crate::widgets::folded_subsection(ui, theme, ("finish.art_shadow", title), |ui| {
        let mut moved = false;
        ui.horizontal_wrapped(|ui| {
            moved |= ui
                .checkbox(
                    &mut next.shadow_wave,
                    plain(texts, "finish.art_shadow_wave"),
                )
                .changed();
            moved |= ui
                .checkbox(
                    &mut next.shadow_clamp,
                    plain(texts, "finish.art_shadow_clamp"),
                )
                .changed();
            moved |= ui
                .checkbox(
                    &mut next.shadow_texturize,
                    plain(texts, "finish.art_shadow_texturize"),
                )
                .changed();
        });
        muted(ui, theme, &plain(texts, "finish.art_shadow_note"));
        moved
    });
    changed |= folded.unwrap_or(false);
    // Where it goes.
    ui.add_space(6.0);
    changed |= ui
        .checkbox(&mut next.apply_to_text, plain(texts, "finish.art_to_text"))
        .changed();
    changed |= ui
        .checkbox(
            &mut next.apply_to_images,
            plain(texts, "finish.art_to_images"),
        )
        .changed();
    changed |= ui
        .checkbox(&mut next.small_text, plain(texts, "finish.art_small_text"))
        .changed();
    // «Avanzado», folded.
    let title = plain(texts, "finish.advanced");
    let folded =
        crate::widgets::folded_subsection(ui, theme, ("finish.art_advanced", title), |ui| {
            let mut moved = false;
            egui::ComboBox::from_label(plain(texts, "finish.art_paint"))
                .selected_text(plain(texts, paint_key(next.paint)))
                .show_ui(ui, |ui| {
                    for p in PAINTS {
                        if ui
                            .selectable_value(&mut next.paint, p, plain(texts, paint_key(p)))
                            .changed()
                        {
                            moved = true;
                        }
                    }
                });
            moved |= ui
                .checkbox(
                    &mut next.size_relative,
                    plain(texts, "finish.art_size_relative"),
                )
                .changed();
            moved |= ui
                .checkbox(
                    &mut next.use_layer_alpha,
                    plain(texts, "finish.art_layer_alpha"),
                )
                .changed();
            moved
        });
    changed |= folded.unwrap_or(false);
    for note in notes(&next, element) {
        muted(ui, theme, &plain(texts, note));
    }
    ui.add_space(6.0);
    if ui.button(plain(texts, "finish.art_reset")).clicked() {
        next = with_medium(Some(finish), finish.medium);
        changed = true;
    }
    (changed && next != *finish).then_some(next)
}

#[cfg(test)]
mod tests {
    use gafira_doc::{GroupNode, ShapeGeometry, ShapeNode};

    use super::*;

    // S120-05: a tile sets the values of its medium and keeps where the
    // finish goes; «Restablecer» is the same as choosing the medium again.
    #[test]
    fn s120_05_a_medium_sets_its_values_and_keeps_where_it_goes() {
        let mut now = ArtisticFinish::for_medium(ArtisticMedium::Oil);
        now.apply_to_images = true;
        now.seed = 9;
        now.outline_width = 40.0;
        let ink = with_medium(Some(&now), ArtisticMedium::Ink);
        assert_eq!(ink.outline_width, 3.0);
        assert_eq!(ink.medium, ArtisticMedium::Ink);
        assert!(ink.apply_to_images && ink.seed == 9);
        assert_eq!(
            with_medium(None, ArtisticMedium::Ink),
            ArtisticFinish::for_medium(ArtisticMedium::Ink)
        );
        for m in ArtisticFinish::MEDIUMS {
            assert!(medium_key(m).starts_with("finish.art_"));
        }
    }

    // S120-09: the page and the new elements take texts and images only
    // with their switches; the other kinds always.
    #[test]
    fn s120_09_texts_and_images_follow_their_switches() {
        let a = ArtisticFinish::default();
        let shape = NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect));
        let image = NodeKind::Image(gafira_doc::ImageNode::new(gafira_doc::AssetRef::new(
            gafira_doc::ContentHash([1; 32]),
        )));
        assert!(reaches(&a, &shape));
        assert!(!reaches(&a, &image), "images are off by default");
        let on = ArtisticFinish {
            apply_to_images: true,
            apply_to_text: false,
            ..a
        };
        assert!(reaches(&on, &image));
        assert!(reaches(&on, &NodeKind::Group(GroupNode::default())));
    }

    // S120-10: the warnings: a wave past 100, a small text with its
    // legibility off, a photo with a medium other than the inks.
    #[test]
    fn s120_10_the_notes_of_the_settings() {
        let mut a = ArtisticFinish::default();
        assert!(notes(&a, Element::default()).is_empty());
        a.wave_strength = 0.6;
        a.small_text = false;
        let small = Element {
            small_text: true,
            ..Element::default()
        };
        assert_eq!(
            notes(&a, small),
            vec!["finish.art_waviness_warn", "finish.art_small_warn"]
        );
        let photo = Element {
            image: true,
            ..Element::default()
        };
        assert_eq!(notes(&a, photo).len(), 2);
        let ink = ArtisticFinish::for_medium(ArtisticMedium::Ink);
        assert!(notes(&ink, photo).is_empty());
    }
}
