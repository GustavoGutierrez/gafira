//! The controls of «Textura» (spec 119) inside «Efectos»: the groups as
//! chips, the textures of Gafira (procedural ones and the materials that
//! come with the app, D-134) as tiles drawn by the finish pipeline,
//! «Importar imagen», and the settings in the order of the spec, each shown
//! only where its mode uses it. No words of bitmaps or normals.

use egui::{RichText, Vec2};
use gafira_doc::{
    BuiltinTexture, MaterialTexture, TextureFinish, TextureMode, TextureSource, TextureWrap,
};

use crate::relief_panel::{Preview, light_dial};
use crate::slider::Slider;
use crate::style::Theme;
use crate::text::Texts;

/// A texture of Gafira the panel offers: procedural, or a material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pick {
    Builtin(BuiltinTexture),
    Material(MaterialTexture),
}

impl Pick {
    /// What a texture with it shows.
    pub(crate) fn source(self) -> TextureSource {
        match self {
            Self::Builtin(texture) => TextureSource::Builtin(texture),
            Self::Material(material) => TextureSource::Material(material),
        }
    }

    /// The texture of Gafira `source` shows, if it is one.
    pub(crate) fn of(source: TextureSource) -> Option<Self> {
        match source {
            TextureSource::Builtin(texture) => Some(Self::Builtin(texture)),
            TextureSource::Material(material) => Some(Self::Material(material)),
            TextureSource::Asset(_) => None,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Builtin(texture) => texture_key(texture),
            Self::Material(material) => material_key(material),
        }
    }
}

/// How the textures of Gafira are grouped in the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Group {
    #[default]
    Paper,
    Fabric,
    Stone,
    Wood,
    Metal,
    Nature,
    Shapes,
}

impl Group {
    pub(crate) const ALL: [Self; 7] = [
        Self::Paper,
        Self::Fabric,
        Self::Stone,
        Self::Wood,
        Self::Metal,
        Self::Nature,
        Self::Shapes,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::Paper => "finish.group_paper",
            Self::Fabric => "finish.group_fabric",
            Self::Stone => "finish.group_stone",
            Self::Wood => "finish.group_wood",
            Self::Metal => "finish.group_metal",
            Self::Nature => "finish.group_nature",
            Self::Shapes => "finish.group_shapes",
        }
    }

    /// The textures of the group, in the order of the panel: the
    /// materials first, then the procedural ones.
    pub(crate) fn textures(self) -> &'static [Pick] {
        use BuiltinTexture as B;
        use MaterialTexture as M;
        use Pick::{Builtin as P, Material as T};
        match self {
            Self::Paper => &[T(M::WatercolorPaper), P(B::Paper), P(B::Grain)],
            Self::Fabric => &[T(M::RusticLinen), P(B::Canvas), P(B::Fabric)],
            Self::Stone => &[T(M::CrackedConcrete), P(B::Stone), P(B::Cracks)],
            Self::Wood => &[T(M::AgedOak), P(B::Wood)],
            Self::Metal => &[
                T(M::Gold),
                T(M::Silver),
                T(M::Bronze),
                T(M::Copper),
                T(M::Brass),
                T(M::StainlessSteel),
                T(M::BrushedAluminium),
                P(B::Metal),
            ],
            Self::Nature => &[P(B::Clouds), P(B::Noise)],
            Self::Shapes => &[P(B::Dots), P(B::Lines)],
        }
    }

    /// The group of `pick`.
    pub(crate) fn of(pick: Pick) -> Self {
        Self::ALL
            .into_iter()
            .find(|g| g.textures().contains(&pick))
            .unwrap_or_default()
    }
}

/// The textures the home of «Efectos» shows.
pub(crate) const HOME: [Pick; 3] = [
    Pick::Material(MaterialTexture::WatercolorPaper),
    Pick::Material(MaterialTexture::AgedOak),
    Pick::Material(MaterialTexture::Gold),
];

fn material_key(material: MaterialTexture) -> &'static str {
    use MaterialTexture::*;
    match material {
        WatercolorPaper => "finish.mat_watercolor_paper",
        RusticLinen => "finish.mat_rustic_linen",
        AgedOak => "finish.mat_aged_oak",
        BrushedAluminium => "finish.mat_brushed_aluminium",
        CrackedConcrete => "finish.mat_cracked_concrete",
        Gold => "finish.mat_gold",
        Silver => "finish.mat_silver",
        Bronze => "finish.mat_bronze",
        Copper => "finish.mat_copper",
        Brass => "finish.mat_brass",
        StainlessSteel => "finish.mat_stainless_steel",
    }
}

fn texture_key(texture: BuiltinTexture) -> &'static str {
    use BuiltinTexture::*;
    match texture {
        Paper => "finish.tex_paper",
        Canvas => "finish.tex_canvas",
        Fabric => "finish.tex_fabric",
        Stone => "finish.tex_stone",
        Wood => "finish.tex_wood",
        Metal => "finish.tex_metal",
        Clouds => "finish.tex_clouds",
        Grain => "finish.tex_grain",
        Dots => "finish.tex_dots",
        Lines => "finish.tex_lines",
        Cracks => "finish.tex_cracks",
        Noise => "finish.tex_noise",
    }
}

/// The modes, in the order of the list.
pub(crate) const MODES: [TextureMode; 8] = [
    TextureMode::Color,
    TextureMode::Relief,
    TextureMode::ReliefColor,
    TextureMode::ReliefSoft,
    TextureMode::Height,
    TextureMode::ImageRelief,
    TextureMode::ImageReliefSoft,
    TextureMode::Transparency,
];

fn mode_key(mode: TextureMode) -> &'static str {
    use TextureMode::*;
    match mode {
        Color => "finish.mode_color",
        Relief => "finish.mode_relief",
        ReliefColor => "finish.mode_relief_color",
        ReliefSoft => "finish.mode_relief_soft",
        Height => "finish.mode_height",
        ImageRelief => "finish.mode_image_relief",
        ImageReliefSoft => "finish.mode_image_relief_soft",
        Transparency => "finish.mode_transparency",
    }
}

fn mode_help(mode: TextureMode) -> &'static str {
    use TextureMode::*;
    match mode {
        Color => "finish.help_color",
        Relief => "finish.help_relief",
        ReliefColor => "finish.help_relief_color",
        ReliefSoft => "finish.help_relief_soft",
        Height => "finish.help_height",
        ImageRelief | ImageReliefSoft => "finish.help_image_relief",
        Transparency => "finish.help_transparency",
    }
}

fn wrap_key(wrap: TextureWrap) -> &'static str {
    match wrap {
        TextureWrap::Repeat => "finish.wrap_repeat",
        TextureWrap::Mirror => "finish.wrap_mirror",
        TextureWrap::Clamp => "finish.wrap_clamp",
    }
}

/// Whether `mode` lights the surface: «Luz» and «Inclinación».
pub(crate) fn lit(mode: TextureMode) -> bool {
    use TextureMode::*;
    matches!(
        mode,
        Relief | ReliefColor | ReliefSoft | ImageRelief | ImageReliefSoft
    )
}

/// Whether «Altura» means something for `mode`.
pub(crate) fn deep(mode: TextureMode) -> bool {
    lit(mode) || mode == TextureMode::Height
}

/// Whether «Mezcla» means something for `mode`: the relief alone only
/// lights the base colour.
pub(crate) fn mixes(mode: TextureMode) -> bool {
    use TextureMode::*;
    !matches!(mode, Relief | ReliefSoft | Height)
}

/// Whether «Invertir» means something for `mode`: a height or a
/// transparency.
pub(crate) fn inverts(mode: TextureMode) -> bool {
    use TextureMode::*;
    matches!(
        mode,
        Relief | ReliefColor | ReliefSoft | Height | Transparency
    )
}

/// Whether «Voltear verde» means something for `mode`.
pub(crate) fn flips(mode: TextureMode) -> bool {
    matches!(
        mode,
        TextureMode::ImageRelief | TextureMode::ImageReliefSoft
    )
}

/// What the panel knows of the element it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Element {
    /// Whether it is a text: a fine relief loses detail when small.
    pub(crate) text: bool,
    /// Whether the elements of the selection have other textures.
    pub(crate) mixed: bool,
}

/// The notes under the controls, for `texture` on `element`.
pub(crate) fn notes(texture: &TextureFinish, element: Element) -> Vec<&'static str> {
    let mut out = Vec::new();
    if element.text && deep(texture.mode) {
        out.push("finish.texture_text_relief");
    }
    out
}

/// A choice of the gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Chosen {
    /// «Ninguna»: the texture off.
    None,
    Pick(Pick),
    /// «Importar imagen».
    Import,
}

/// The texture `now` becomes with `texture` chosen: the same settings with
/// another source, or the settings of a new texture.
pub(crate) fn with_source(now: Option<&TextureFinish>, source: TextureSource) -> TextureFinish {
    let mut next = now.cloned().unwrap_or_default();
    next.source = source;
    next
}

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

/// `list` as tiles drawn by the pipeline, in rows of three, after
/// «Ninguna» when `none` and before «Importar imagen» when `import`; what
/// was chosen, when a tile was pressed.
pub(crate) fn tiles(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    (list, none, import): (&[Pick], bool, bool),
    now: Option<&TextureFinish>,
    preview: &mut Preview<'_>,
) -> Option<Chosen> {
    use crate::image_panel::{GAP, none_mark, picture_tile, tile_side};
    let all: Vec<Chosen> = none
        .then_some(Chosen::None)
        .into_iter()
        .chain(list.iter().copied().map(Chosen::Pick))
        .chain(import.then_some(Chosen::Import))
        .collect();
    let current = match now.map(|t| t.source) {
        None => Chosen::None,
        Some(source) => Pick::of(source).map_or(Chosen::Import, Chosen::Pick),
    };
    let side = tile_side(ui);
    let mut chosen = None;
    for row in all.chunks(3) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for choice in row {
                let on = current == *choice;
                let (name, picture) = match choice {
                    Chosen::None => (plain(texts, "finish.none_texture"), None),
                    Chosen::Import => (plain(texts, "finish.import_image"), None),
                    Chosen::Pick(pick) => {
                        let stack = gafira_doc::FinishStack {
                            texture: Some(with_source(now, pick.source())),
                            ..gafira_doc::FinishStack::default()
                        };
                        (plain(texts, pick.key()), preview(&stack, side))
                    }
                };
                let response = picture_tile(ui, theme, picture, name, (side, on));
                match choice {
                    Chosen::None => none_mark(ui, theme, &response, side),
                    Chosen::Import => {
                        let square =
                            egui::Rect::from_min_size(response.rect.min, Vec2::splat(side));
                        let at = egui::Rect::from_center_size(square.center(), Vec2::splat(28.0));
                        let ink = theme.c("text.secondary");
                        crate::icons::paint(
                            ui.painter(),
                            at,
                            crate::icons::Icon::Library,
                            crate::icons::Weight::Regular,
                            ink,
                        );
                    }
                    Chosen::Pick(_) => {}
                }
                // «Importar imagen» asks again even when an image is shown:
                // it changes the image.
                if response.clicked() && (!on || *choice == Chosen::Import) {
                    chosen = Some(*choice);
                }
            }
        });
        ui.add_space(6.0);
    }
    chosen
}

/// The groups as chips and the textures of the open one as tiles, after
/// «Ninguna» and before «Importar imagen»; what was chosen.
pub(crate) fn gallery(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    group: &mut Group,
    now: Option<&TextureFinish>,
    preview: &mut Preview<'_>,
) -> Option<Chosen> {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
        for g in Group::ALL {
            if crate::image_panel::chip(ui, theme, plain(texts, g.key()), *group == g).clicked() {
                *group = g;
            }
        }
    });
    ui.add_space(10.0);
    tiles(
        ui,
        (theme, texts),
        (group.textures(), true, true),
        now,
        preview,
    )
}

/// The settings of `texture`, in the order of the spec, each only where its
/// mode uses it; the texture they make, when they change it. A double click
/// on a slider goes back to its first value.
pub(crate) fn settings(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    texture: &TextureFinish,
    element: Element,
) -> Option<TextureFinish> {
    let mut next = texture.clone();
    let rest = TextureFinish::default();
    let mut changed = false;
    egui::ComboBox::from_label(plain(texts, "finish.mode"))
        .selected_text(plain(texts, mode_key(next.mode)))
        .show_ui(ui, |ui| {
            for mode in MODES {
                if ui
                    .selectable_value(&mut next.mode, mode, plain(texts, mode_key(mode)))
                    .changed()
                {
                    changed = true;
                }
            }
        });
    muted(ui, theme, &plain(texts, mode_help(next.mode)));
    ui.add_space(6.0);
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
    if mixes(next.mode) {
        changed |= slider(
            ui,
            "finish.mix",
            (&mut next.mix, rest.mix),
            (0.0, 1.0),
            (&percent, 100.0),
        );
    }
    if next.mode == TextureMode::Color
        && ui
            .checkbox(&mut next.screen, plain(texts, "finish.screen"))
            .changed()
    {
        changed = true;
    }
    // The scale goes by ratios: as much room from 0.5× to 1× as from 1× to 2×.
    changed |= Slider::new(plain(texts, "finish.scale"), &mut next.scale, (0.05, 20.0))
        .rest(rest.scale)
        .logarithmic()
        .step(0.01, 2)
        .suffix("×")
        .show(ui, theme);
    changed |= slider(
        ui,
        "finish.rotation",
        (&mut next.rotation_deg, rest.rotation_deg),
        (0.0, 360.0),
        (&degrees, 1.0),
    );
    changed |= slider(
        ui,
        "finish.offset_x",
        (&mut next.offset_x, rest.offset_x),
        (-500.0, 500.0),
        ("px", 1.0),
    );
    changed |= slider(
        ui,
        "finish.offset_y",
        (&mut next.offset_y, rest.offset_y),
        (-500.0, 500.0),
        ("px", 1.0),
    );
    if lit(next.mode) {
        ui.horizontal(|ui| {
            ui.label(plain(texts, "finish.light"));
            if light_dial(ui, theme, texts, &mut next.light_azimuth_deg) {
                changed = true;
            }
        });
        changed |= slider(
            ui,
            "finish.elevation",
            (&mut next.light_elevation_deg, rest.light_elevation_deg),
            (0.0, 90.0),
            (&degrees, 1.0),
        );
    }
    if deep(next.mode) {
        changed |= slider(
            ui,
            "finish.depth",
            (&mut next.depth, rest.depth),
            (0.0, 100.0),
            ("", 1.0),
        );
    }
    if inverts(next.mode)
        && ui
            .checkbox(&mut next.invert, plain(texts, "finish.invert"))
            .changed()
    {
        changed = true;
    }
    if flips(next.mode)
        && ui
            .checkbox(&mut next.flip_y, plain(texts, "finish.flip_green"))
            .changed()
    {
        changed = true;
    }
    crate::image_panel::heading(ui, theme, plain(texts, "finish.wrap"));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
        for wrap in [TextureWrap::Repeat, TextureWrap::Mirror, TextureWrap::Clamp] {
            let on = next.wrap == wrap;
            if crate::image_panel::chip(ui, theme, plain(texts, wrap_key(wrap)), on).clicked()
                && !on
            {
                next.wrap = wrap;
                changed = true;
            }
        }
    });
    for note in notes(&next, element) {
        muted(ui, theme, &plain(texts, note));
    }
    changed.then_some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    // S119-01 (panel), D-134: every procedural texture and every material
    // belongs to one group, each once, with a name of its own; the home
    // shows three of them.
    #[test]
    fn s119_groups_hold_every_texture() {
        let all: Vec<Pick> = Group::ALL
            .iter()
            .flat_map(|g| g.textures().iter().copied())
            .collect();
        assert_eq!(all.len(), 12 + MaterialTexture::ALL.len());
        for pick in &all {
            assert!(Group::of(*pick).textures().contains(pick));
            assert_eq!(Pick::of(pick.source()), Some(*pick));
        }
        for material in MaterialTexture::ALL {
            assert!(all.contains(&Pick::Material(material)), "{material:?}");
        }
        let mut keys: Vec<&str> = all.iter().map(|t| t.key()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), all.len(), "a name of its own each");
        assert!(HOME.iter().all(|t| all.contains(t)));
    }

    // S119-03 to S119-08 (panel): each control only where its mode uses it.
    #[test]
    fn s119_controls_follow_the_mode() {
        use TextureMode::*;
        assert!(mixes(Color) && !lit(Color) && !deep(Color) && !inverts(Color));
        assert!(lit(Relief) && deep(Relief) && !mixes(Relief) && inverts(Relief));
        assert!(lit(ReliefColor) && mixes(ReliefColor));
        assert!(deep(Height) && !lit(Height) && !mixes(Height));
        assert!(flips(ImageRelief) && flips(ImageReliefSoft) && !flips(Relief));
        assert!(mixes(Transparency) && inverts(Transparency) && !deep(Transparency));
        assert_eq!(MODES.len(), 8);
    }

    // Choosing another texture keeps the settings; the first one starts
    // from the initial values; a text with a relief is told.
    #[test]
    fn s119_choosing_a_texture_keeps_the_settings() {
        let first = with_source(None, TextureSource::Builtin(BuiltinTexture::Wood));
        assert_eq!(first.source, TextureSource::Builtin(BuiltinTexture::Wood));
        assert_eq!(first.scale, TextureFinish::default().scale);
        let mut now = first.clone();
        now.scale = 3.0;
        now.mode = TextureMode::Relief;
        let gold = TextureSource::Material(MaterialTexture::Gold);
        let next = with_source(Some(&now), gold);
        assert_eq!(next.source, gold);
        assert_eq!((next.scale, next.mode), (3.0, TextureMode::Relief));
        let text = Element {
            text: true,
            mixed: false,
        };
        assert_eq!(notes(&next, text), vec!["finish.texture_text_relief"]);
        assert!(notes(&first, text).is_empty());
    }
}
