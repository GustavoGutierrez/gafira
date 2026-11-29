//! The controls of «Textura» (spec 119) inside «Acabados»: the groups as
//! chips, the procedural textures of Gafira as tiles drawn by the finish
//! pipeline, «Importar imagen», and the settings in the order of the spec,
//! each shown only where its mode uses it. No words of bitmaps or normals.

use egui::{RichText, Vec2};
use gafira_doc::{BuiltinTexture, TextureFinish, TextureMode, TextureSource, TextureWrap};

use crate::relief_panel::{Preview, light_dial};
use crate::slider::Slider;
use crate::style::Theme;
use crate::text::Texts;

/// How the procedural textures are grouped in the panel.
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

    /// The textures of the group, in the order of the panel.
    pub(crate) fn textures(self) -> &'static [BuiltinTexture] {
        use BuiltinTexture::*;
        match self {
            Self::Paper => &[Paper, Grain],
            Self::Fabric => &[Canvas, Fabric],
            Self::Stone => &[Stone, Cracks],
            Self::Wood => &[Wood],
            Self::Metal => &[Metal],
            Self::Nature => &[Clouds, Noise],
            Self::Shapes => &[Dots, Lines],
        }
    }

    /// The group of `texture`.
    pub(crate) fn of(texture: BuiltinTexture) -> Self {
        Self::ALL
            .into_iter()
            .find(|g| g.textures().contains(&texture))
            .unwrap_or_default()
    }
}

/// The textures the home of «Acabados» shows.
pub(crate) const HOME: [BuiltinTexture; 3] = [
    BuiltinTexture::Paper,
    BuiltinTexture::Canvas,
    BuiltinTexture::Wood,
];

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
    Builtin(BuiltinTexture),
    /// «Importar imagen».
    Import,
}

/// The texture `now` becomes with `texture` chosen: the same settings with
/// another source, or the settings of a new texture.
pub(crate) fn with_source(now: Option<&TextureFinish>, texture: BuiltinTexture) -> TextureFinish {
    let mut next = now.cloned().unwrap_or_default();
    next.source = TextureSource::Builtin(texture);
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
    (list, none, import): (&[BuiltinTexture], bool, bool),
    now: Option<&TextureFinish>,
    preview: &mut Preview<'_>,
) -> Option<Chosen> {
    use crate::image_panel::{GAP, none_mark, picture_tile, tile_side};
    let all: Vec<Chosen> = none
        .then_some(Chosen::None)
        .into_iter()
        .chain(list.iter().copied().map(Chosen::Builtin))
        .chain(import.then_some(Chosen::Import))
        .collect();
    let current = match now.map(|t| t.source) {
        None => Chosen::None,
        Some(TextureSource::Builtin(texture)) => Chosen::Builtin(texture),
        Some(TextureSource::Asset(_)) => Chosen::Import,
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
                    Chosen::Builtin(texture) => {
                        let stack = gafira_doc::FinishStack {
                            texture: Some(with_source(now, *texture)),
                            ..gafira_doc::FinishStack::default()
                        };
                        (plain(texts, texture_key(*texture)), preview(&stack, side))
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
                    Chosen::Builtin(_) => {}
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
        let moved = Slider::new(plain(texts, key), &mut shown, (range.0 * k, range.1 * k))
            .rest(rest * k)
            .suffix(suffix.to_owned())
            .show(ui, theme);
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

    // S119-01 (panel): every procedural texture belongs to one group, the
    // twelve of the spec; the home shows three of them.
    #[test]
    fn s119_groups_hold_the_twelve_textures() {
        let all: Vec<BuiltinTexture> = Group::ALL
            .iter()
            .flat_map(|g| g.textures().iter().copied())
            .collect();
        assert_eq!(all.len(), 12);
        for texture in &all {
            assert!(Group::of(*texture).textures().contains(texture));
            assert_ne!(texture_key(*texture), "");
        }
        let mut keys: Vec<&str> = all.iter().map(|t| texture_key(*t)).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 12, "a name of its own each");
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
        let first = with_source(None, BuiltinTexture::Wood);
        assert_eq!(first.source, TextureSource::Builtin(BuiltinTexture::Wood));
        assert_eq!(first.scale, TextureFinish::default().scale);
        let mut now = first.clone();
        now.scale = 3.0;
        now.mode = TextureMode::Relief;
        let next = with_source(Some(&now), BuiltinTexture::Stone);
        assert_eq!(next.source, TextureSource::Builtin(BuiltinTexture::Stone));
        assert_eq!((next.scale, next.mode), (3.0, TextureMode::Relief));
        let text = Element {
            text: true,
            mixed: false,
        };
        assert_eq!(notes(&next, text), vec!["finish.texture_text_relief"]);
        assert!(notes(&first, text).is_empty());
    }
}
