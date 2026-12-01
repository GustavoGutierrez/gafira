//! The controls of «Relieve» (spec 118) inside «Acabados»: the families,
//! the kinds as tiles drawn by the finish pipeline, like the shadows of
//! «Editar imagen» (spec 119), and the settings in the order of the spec.
//! Everything it changes comes back as one relief, which the editor writes
//! to every element of the selection.

use egui::{Pos2, RichText, Sense, Stroke, Vec2};
use gafira_doc::{DEFAULT_LIGHT_AZIMUTH_DEG, ReliefFinish, ReliefKind, ReliefProfile};

use crate::slider::Slider;
use crate::style::Theme;
use crate::text::Texts;

/// Draws a finish on the tile of the previews `side` points wide: its
/// texture and its size.
pub(crate) type Preview<'a> =
    dyn FnMut(&gafira_doc::FinishStack, f32) -> Option<(egui::TextureId, Vec2)> + 'a;

/// How the kinds are grouped in the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Family {
    #[default]
    Edges,
    Solid,
    Motion,
    Light,
}

impl Family {
    pub(crate) const ALL: [Self; 4] = [Self::Edges, Self::Solid, Self::Motion, Self::Light];

    fn key(self) -> &'static str {
        match self {
            Self::Edges => "finish.family_edges",
            Self::Solid => "finish.family_3d",
            Self::Motion => "finish.family_motion",
            Self::Light => "finish.family_light",
        }
    }

    /// The kinds of the family, in the order of the panel.
    pub(crate) fn kinds(self) -> &'static [ReliefKind] {
        use ReliefKind::*;
        match self {
            Self::Edges => &[
                Rounded,
                Chamfered,
                Frame,
                Edge,
                ReliefOnly,
                SoftEdge,
                Sunken,
                InnerFrame,
                Noise,
                TexturedRelief,
            ],
            Self::Solid => &[Sphere, Block, Bulged, Glass, Gem, GemStep],
            Self::Motion => &[Trail, Zoom, Backlight, Blur],
            Self::Light => &[GradientLight, SpotHighlight],
        }
    }

    /// The family of `kind`.
    pub(crate) fn of(kind: ReliefKind) -> Self {
        Self::ALL
            .into_iter()
            .find(|f| f.kinds().contains(&kind))
            .unwrap_or_default()
    }
}

fn kind_key(kind: ReliefKind) -> &'static str {
    use ReliefKind::*;
    match kind {
        Rounded => "finish.kind_rounded",
        Chamfered => "finish.kind_chamfered",
        Frame => "finish.kind_frame",
        Edge => "finish.kind_edge",
        ReliefOnly => "finish.kind_relief_only",
        SoftEdge => "finish.kind_soft_edge",
        Sunken => "finish.kind_sunken",
        InnerFrame => "finish.kind_inner_frame",
        Sphere => "finish.kind_sphere",
        Block => "finish.kind_block",
        Bulged => "finish.kind_bulged",
        Glass => "finish.kind_glass",
        Trail => "finish.kind_trail",
        Zoom => "finish.kind_zoom",
        Backlight => "finish.kind_backlight",
        Blur => "finish.kind_blur",
        GradientLight => "finish.kind_gradient_light",
        Noise => "finish.kind_noise",
        TexturedRelief => "finish.kind_textured",
        SpotHighlight => "finish.kind_spot",
        Gem => "finish.kind_gem",
        GemStep => "finish.kind_gem_step",
    }
}

fn profile_key(profile: ReliefProfile) -> &'static str {
    match profile {
        ReliefProfile::Rounded => "finish.profile_rounded",
        ReliefProfile::Linear => "finish.profile_linear",
        ReliefProfile::Quadratic => "finish.profile_quadratic",
        ReliefProfile::Quartic => "finish.profile_quartic",
        ReliefProfile::Hyperbolic => "finish.profile_soft",
        ReliefProfile::V => "finish.profile_v",
    }
}

const PROFILES: [ReliefProfile; 6] = [
    ReliefProfile::Rounded,
    ReliefProfile::Linear,
    ReliefProfile::Quadratic,
    ReliefProfile::Quartic,
    ReliefProfile::Hyperbolic,
    ReliefProfile::V,
];

/// Whether «Invertir» means something for `kind`: the kinds with a height.
pub(crate) fn inverts(kind: ReliefKind) -> bool {
    use ReliefKind::*;
    !matches!(
        kind,
        Edge | SoftEdge
            | Sphere
            | Block
            | Trail
            | Zoom
            | Backlight
            | Blur
            | GradientLight
            | Gem
            | GemStep
    )
}

/// Whether «Ruido» applies to `kind`.
pub(crate) fn noisy(kind: ReliefKind) -> bool {
    matches!(kind, ReliefKind::Noise | ReliefKind::TexturedRelief)
}

/// What the panel knows of the element it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Element {
    /// The shorter side of its box, document units.
    pub(crate) shorter_side: f64,
    /// Whether it has a texture (spec 119).
    pub(crate) textured: bool,
    /// Whether the elements of the selection have other reliefs.
    pub(crate) mixed: bool,
}

/// The notes under the controls, for `relief` on `element`.
pub(crate) fn notes(relief: &ReliefFinish, element: Element) -> Vec<&'static str> {
    let mut out = Vec::new();
    let sized = !matches!(relief.kind, ReliefKind::ReliefOnly | ReliefKind::SoftEdge);
    if element.shorter_side < 8.0 && sized {
        out.push("finish.relief_tiny");
    } else if gafira_raster::finish::relief_is_clamped(
        relief.width,
        element.shorter_side,
        element.shorter_side,
    ) {
        out.push("finish.relief_clamped");
    }
    if relief.kind == ReliefKind::TexturedRelief && !element.textured {
        out.push("finish.relief_needs_texture");
    }
    out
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

/// A choice of the gallery: a relief, or «Ninguno».
pub(crate) type Chosen = Option<ReliefFinish>;

/// The kinds the home of «Acabados» shows, one of each family.
pub(crate) const HOME: [ReliefKind; 3] =
    [ReliefKind::Rounded, ReliefKind::Sphere, ReliefKind::Trail];

/// `kinds` as tiles drawn by the pipeline, in rows of three, after
/// «Ninguno» when `none`; what was chosen, when a tile was pressed (spec
/// 119: like the shadows of «Editar imagen»).
pub(crate) fn tiles(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    (kinds, none): (&[ReliefKind], bool),
    now: Option<&ReliefFinish>,
    preview: &mut Preview<'_>,
) -> Option<Chosen> {
    use crate::image_panel::{GAP, none_mark, picture_tile, tile_side};
    let all: Vec<Option<ReliefKind>> = none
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
                let on = now.map(|r| r.kind) == *kind;
                let name = plain(texts, kind.map_or("finish.none", kind_key));
                let card = kind.map(ReliefFinish::for_kind);
                let picture = card.as_ref().and_then(|card| {
                    let stack = gafira_doc::FinishStack {
                        relief: Some(card.clone()),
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

/// The families as chips and the kinds of the open one as tiles, after
/// «Ninguno»; what was chosen.
pub(crate) fn gallery(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    family: &mut Family,
    now: Option<&ReliefFinish>,
    preview: &mut Preview<'_>,
) -> Option<Chosen> {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
        for f in Family::ALL {
            if crate::image_panel::chip(ui, theme, plain(texts, f.key()), *family == f).clicked() {
                *family = f;
            }
        }
    });
    ui.add_space(10.0);
    tiles(ui, (theme, texts), (family.kinds(), true), now, preview)
}

/// The settings of `relief`, in the order of the spec; the relief they
/// make, when they change it. A double click on a slider goes back to the
/// value of its kind.
pub(crate) fn settings(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    advanced: &mut bool,
    relief: &ReliefFinish,
    element: Element,
) -> Option<ReliefFinish> {
    let mut next = relief.clone();
    let rest = ReliefFinish::for_kind(relief.kind);
    let mut changed = false;
    let percent = crate::slider::percent(texts);
    let degrees = crate::slider::degrees(texts);
    let slider = |ui: &mut egui::Ui,
                  key: &'static str,
                  (value, rest): (&mut f64, f64),
                  range: (f64, f64),
                  suffix: &str,
                  as_percent: bool| {
        let k = if as_percent { 100.0 } else { 1.0 };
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
    changed |= slider(
        ui,
        "finish.width",
        (&mut next.width, rest.width),
        (0.0, 200.0),
        "px",
        false,
    );
    changed |= slider(
        ui,
        "finish.depth",
        (&mut next.depth, rest.depth),
        (0.0, 100.0),
        "",
        false,
    );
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
        &degrees,
        false,
    );
    changed |= slider(
        ui,
        "finish.intensity",
        (&mut next.intensity, rest.intensity),
        (0.0, 1.0),
        &percent,
        true,
    );
    changed |= slider(
        ui,
        "finish.softness",
        (&mut next.softness, rest.softness),
        (0.0, 1.0),
        &percent,
        true,
    );
    if noisy(next.kind) {
        changed |= slider(
            ui,
            "finish.noise",
            (&mut next.noise, rest.noise),
            (0.0, 1.0),
            &percent,
            true,
        );
    }
    if inverts(next.kind)
        && ui
            .checkbox(&mut next.invert, plain(texts, "finish.invert"))
            .changed()
    {
        changed = true;
    }
    ui.checkbox(advanced, plain(texts, "finish.advanced"));
    if *advanced {
        egui::ComboBox::from_label(plain(texts, "finish.profile"))
            .selected_text(plain(texts, profile_key(next.profile)))
            .show_ui(ui, |ui| {
                for p in PROFILES {
                    if ui
                        .selectable_value(&mut next.profile, p, plain(texts, profile_key(p)))
                        .changed()
                    {
                        changed = true;
                    }
                }
            });
        changed |= optional_color(ui, texts, "finish.light_color", &mut next.light_color);
        changed |= optional_color(ui, texts, "finish.shade_color", &mut next.shade_color);
    }
    for note in notes(&next, element) {
        muted(ui, theme, &plain(texts, note));
    }
    changed.then_some(next)
}

/// A colour that may be none: its picker and «Ninguno».
fn optional_color(
    ui: &mut egui::Ui,
    texts: &Texts,
    key: &'static str,
    color: &mut Option<gafira_color::Color>,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(plain(texts, key));
        let mut rgba = crate::canvas::picker_rgba(*color);
        if crate::eyedropper::color_edit(ui, &mut rgba).changed() {
            *color = Some(crate::canvas::picked_color(*color, rgba));
            changed = true;
        }
        if color.is_some() && ui.small_button(plain(texts, "finish.none")).clicked() {
            *color = None;
            changed = true;
        }
    });
    changed
}

/// The point of the dial for `degrees` (clockwise from the right, y down).
pub(crate) fn dial_point(centre: Pos2, radius: f32, degrees: f64) -> Pos2 {
    let (sin, cos) = (degrees as f32).to_radians().sin_cos();
    centre + Vec2::new(cos, sin) * radius
}

/// The angle of `at` around `centre`, 0 to 360, clockwise from the right.
pub(crate) fn dial_angle(centre: Pos2, at: Pos2) -> f64 {
    let d = at - centre;
    f64::from(d.y.atan2(d.x).to_degrees()).rem_euclid(360.0)
}

/// The light dial: drag the point round it; a double click goes back to the
/// upper left; with the focus, the arrows turn it 15°. It names its angle.
pub(crate) fn light_dial(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    degrees: &mut f64,
) -> bool {
    let size = Vec2::splat(44.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let centre = rect.center();
    let radius = size.x / 2.0 - 5.0;
    let mut changed = false;
    if response.double_clicked() {
        *degrees = DEFAULT_LIGHT_AZIMUTH_DEG;
        changed = true;
    } else if (response.dragged() || response.clicked())
        && let Some(at) = response.interact_pointer_pos()
    {
        *degrees = dial_angle(centre, at).round();
        changed = true;
    }
    if response.has_focus() {
        let step = ui.input(|i| {
            if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::ArrowDown) {
                15.0
            } else if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowUp) {
                -15.0
            } else {
                0.0
            }
        });
        if step != 0.0 {
            *degrees = (*degrees + step).rem_euclid(360.0);
            changed = true;
        }
    }
    let name = format!("{} {:.0}°", plain(texts, "finish.light"), degrees);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, &name));
    let painter = ui.painter_at(rect.expand(2.0));
    let line = theme.c("border");
    painter.circle_stroke(centre, radius, Stroke::new(1.5, line));
    let point = dial_point(centre, radius, *degrees);
    painter.line_segment([centre, point], Stroke::new(1.0, line));
    let accent = if response.has_focus() {
        theme.c("primary.bg")
    } else {
        theme.c("text")
    };
    painter.circle_filled(point, 4.0, accent);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    // S118-02: the dial: its point for an angle and the angle of a point
    // agree, clockwise from the right with y down: 225° is the upper left.
    #[test]
    fn s118_02_the_dial_reads_and_draws_the_same_angle() {
        let c = Pos2::new(50.0, 50.0);
        let p = dial_point(c, 10.0, 225.0);
        assert!(p.x < c.x && p.y < c.y, "upper left: {p:?}");
        for deg in [0.0, 45.0, 90.0, 180.0, 225.0, 300.0] {
            let back = dial_angle(c, dial_point(c, 10.0, deg));
            assert!((back - deg).abs() < 1e-3, "{deg} -> {back}");
        }
    }

    // S118-10: every kind belongs to one family; «Invertir» and «Ruido» only
    // where they mean something; small elements are told.
    #[test]
    fn s118_10_families_options_and_notes() {
        use ReliefKind::*;
        let all: Vec<ReliefKind> = Family::ALL
            .iter()
            .flat_map(|f| f.kinds().iter().copied())
            .collect();
        assert_eq!(all.len(), 22);
        for kind in &all {
            assert!(Family::of(*kind).kinds().contains(kind));
        }
        assert_eq!(Family::of(Sphere), Family::Solid);
        assert_eq!(Family::of(Trail), Family::Motion);
        assert!(inverts(Rounded) && !inverts(Trail) && !inverts(Edge));
        assert!(noisy(Noise) && !noisy(Rounded));
        let element = |side| Element {
            shorter_side: side,
            textured: false,
            mixed: false,
        };
        let r = ReliefFinish::for_kind(Rounded);
        assert_eq!(notes(&r, element(100.0)), Vec::<&str>::new());
        assert_eq!(notes(&r, element(30.0)), vec!["finish.relief_clamped"]);
        assert_eq!(notes(&r, element(6.0)), vec!["finish.relief_tiny"]);
        // «Borde suave» suits a tiny element; its width is still limited.
        assert_eq!(
            notes(&ReliefFinish::for_kind(SoftEdge), element(6.0)),
            vec!["finish.relief_clamped"]
        );
        assert_eq!(
            notes(&ReliefFinish::for_kind(TexturedRelief), element(200.0)),
            vec!["finish.relief_needs_texture"]
        );
    }
}
