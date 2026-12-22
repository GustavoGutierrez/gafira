//! «Acabados» (spec 117, D-132): one panel for shapes, texts, images and
//! lines, never one per kind of element. Since spec 119 it is a panel at the
//! left, like «Editar imagen», and the images show it inside theirs: a home
//! with a row of each finish and «Ver todo», and a page of each finish with
//! its tiles, «Ninguno» first, and its settings. A selection of several
//! shows what they share and «Varios» where they differ. The effects of
//! earlier specs show as «Efectos heredados», read only.

use egui::RichText;
use gafira_doc::{
    ArtisticFinish, FinishStack, Node, NodeId, NodeKind, ReliefFinish, ShadowFinish, TextureFinish,
};

use crate::icons::Icon;
use crate::relief_panel::Preview;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets::IconButton;

/// A finish of the stack, in the order of the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Section {
    Relief,
    Texture,
    Shadow,
    Artistic,
    /// «Contorno» (spec 123).
    Outline,
    /// «Desenfoque» (spec 129).
    Blur,
    /// «Vidrio líquido» (spec 129).
    Glass,
    /// «Reflejo» (spec 158).
    Reflection,
    /// «Fusión» (spec 160).
    Fusion,
}

impl Section {
    pub(crate) const ALL: [Self; 9] = [
        Self::Relief,
        Self::Texture,
        Self::Shadow,
        Self::Artistic,
        Self::Outline,
        Self::Blur,
        Self::Glass,
        Self::Reflection,
        Self::Fusion,
    ];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Relief => "finish.relief",
            Self::Texture => "finish.texture",
            Self::Shadow => "finish.shadow",
            Self::Artistic => "finish.artistic",
            Self::Outline => "finish.outline",
            Self::Blur => "finish.blur",
            Self::Glass => "finish.glass",
            Self::Reflection => "finish.reflection",
            Self::Fusion => "finish.fusion",
        }
    }

    pub(crate) fn is_on(self, stack: &FinishStack) -> bool {
        match self {
            Self::Relief => stack.relief.is_some(),
            Self::Texture => stack.texture.is_some(),
            Self::Shadow => stack.shadow.is_some(),
            Self::Artistic => stack.artistic.is_some(),
            Self::Outline => stack.outline.is_some(),
            Self::Blur => stack.blur.is_some(),
            Self::Glass => stack.glass.is_some(),
            Self::Reflection => stack.reflection.is_some(),
            Self::Fusion => stack.fusion.is_some(),
        }
    }

    /// Relief and texture change the fill, which a light replaces (spec
    /// 065): they do not apply to a shape with a light; nor does glass,
    /// which takes the fill's place (spec 129).
    fn blocked_by_light(self) -> bool {
        matches!(
            self,
            Self::Relief | Self::Texture | Self::Artistic | Self::Glass
        )
    }
}

/// Whether a section is on in every target, in none, or in some.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Off,
    On,
    Mixed,
}

/// The open section, the open family of reliefs and «Avanzado».
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PanelState {
    pub(crate) open: Option<Section>,
    pub(crate) family: crate::relief_panel::Family,
    pub(crate) advanced: bool,
    /// The open group of textures (spec 119).
    pub(crate) group: crate::texture_panel::Group,
    /// What the last «Importar imagen» could not do (S119-12).
    pub(crate) note: Option<&'static str>,
    /// Whether the hands of «Perspectiva» are on the canvas (spec 119).
    pub(crate) perspective: bool,
    /// «Aplicar a toda la página» waits for its confirmation (spec 120).
    pub(crate) confirm_page: bool,
    /// The elements of the page the artistic finish can go to, and whether
    /// the new elements take it; the editor fills them in.
    pub(crate) page_count: usize,
    pub(crate) new_on: bool,
    /// The group of «Sombra» shown (spec 121).
    pub(crate) shadow_group: crate::shadow_panel::Group,
    /// The group of «Contorno» shown (spec 123).
    pub(crate) outline_group: crate::outline_panel::Group,
    /// The brush of «Fusión» (spec 160).
    pub(crate) fusion: crate::fusion_panel::Brush,
}

/// What a click in the panel asks for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ask {
    /// Turn a section on (with its initial values) or off («Quitar»).
    Set(Section, bool),
    /// The relief of every element of the selection (spec 118).
    Relief(ReliefFinish),
    /// Open the page of a finish (spec 119).
    Open(Section),
    /// The texture of every element of the selection (spec 119).
    Texture(TextureFinish),
    /// «Importar imagen» as the texture of the selection (spec 119).
    ImportTexture,
    /// The hands of «Perspectiva» on the canvas, or confirmed (spec 119).
    Perspective(bool),
    /// Open the panel of the letter effects of a text (spec 089).
    OpenLetters,
    /// The artistic finish of the selection (spec 120).
    Artistic(ArtisticFinish),
    /// The artistic finish for the page or the new elements (spec 120).
    ArtisticReach(crate::artistic_panel::Reach, ArtisticFinish),
    /// The shadow of the selection (spec 121).
    Shadow(ShadowFinish),
    /// Convert the shadows of earlier versions of the selection (spec 121).
    ConvertLegacy,
    /// The outline of the selection (spec 123).
    Outline(gafira_doc::OutlineFinish),
    /// The people outline of a photo, or none (spec 125).
    People(Option<gafira_doc::PeopleOutline>),
    /// The blur of the selection (spec 129).
    Blur(gafira_doc::BlurFinish),
    /// The glass of the selection (spec 129).
    Glass(gafira_doc::GlassFinish),
    /// The reflection of the selection (spec 158).
    Reflection(gafira_doc::ReflectionFinish),
    /// The transition of the selection to this kind, with its handles or
    /// its brush ready on the canvas (spec 160).
    FusionKind(gafira_doc::FusionKind),
    /// The fusion of the selection (spec 160).
    Fusion(gafira_doc::FusionFinish),
    /// The handles of the fusion on the canvas (spec 160).
    FusionHandles,
    /// How the colours of the selection mix with what is under it, and how
    /// opaque it is (spec 160).
    Blend(gafira_doc::BlendMode),
    Opacity(f32),
}

/// Whether elements of this kind take finishes, and whether a light blocks
/// the surface ones.
pub(crate) fn takes_finish(kind: &NodeKind) -> bool {
    FinishStack::supports(kind)
}

fn has_light(kind: &NodeKind) -> bool {
    matches!(kind, NodeKind::Shape(shape) if shape.effect.is_some())
}

/// The state of `section` over `stacks`.
pub(crate) fn state(stacks: &[&FinishStack], section: Section) -> State {
    let on = stacks.iter().filter(|s| section.is_on(s)).count();
    match on {
        0 => State::Off,
        n if n == stacks.len() => State::On,
        _ => State::Mixed,
    }
}

/// `stack` with `section` turned on or off. Turning on keeps a value the
/// element already has; a new one starts with the initial values.
pub(crate) fn edited(stack: &FinishStack, section: Section, on: bool) -> FinishStack {
    let mut out = stack.clone();
    match (section, on) {
        (Section::Relief, true) => {
            out.relief.get_or_insert_with(ReliefFinish::default);
        }
        (Section::Texture, true) => {
            out.texture.get_or_insert_with(TextureFinish::default);
        }
        (Section::Shadow, true) => {
            out.shadow.get_or_insert_with(ShadowFinish::default);
        }
        (Section::Artistic, true) => {
            out.artistic.get_or_insert_with(ArtisticFinish::default);
        }
        (Section::Relief, false) => out.relief = None,
        (Section::Texture, false) => out.texture = None,
        (Section::Shadow, false) => out.shadow = None,
        (Section::Artistic, false) => out.artistic = None,
        (Section::Outline, true) => {
            out.outline
                .get_or_insert_with(gafira_doc::OutlineFinish::default);
        }
        (Section::Outline, false) => out.outline = None,
        (Section::Blur, true) => {
            out.blur.get_or_insert_with(gafira_doc::BlurFinish::default);
        }
        (Section::Blur, false) => out.blur = None,
        (Section::Glass, true) => {
            out.glass
                .get_or_insert_with(gafira_doc::GlassFinish::default);
        }
        (Section::Glass, false) => out.glass = None,
        (Section::Reflection, true) => {
            out.reflection
                .get_or_insert_with(gafira_doc::ReflectionFinish::default);
        }
        (Section::Reflection, false) => out.reflection = None,
        (Section::Fusion, true) => {
            out.fusion
                .get_or_insert_with(gafira_doc::FusionFinish::default);
        }
        (Section::Fusion, false) => out.fusion = None,
    }
    out
}

/// The stack each of `targets` gets with `change` made to it, for the
/// elements that take finishes and, when `surface`, not a shape with a
/// light; an element that would not change is left out (spec 129).
pub(crate) fn with_change(
    targets: &[(NodeId, &Node)],
    surface: bool,
    change: impl Fn(&mut FinishStack),
) -> Vec<(NodeId, FinishStack)> {
    targets
        .iter()
        .filter(|(_, node)| takes_finish(&node.kind) && !(surface && has_light(&node.kind)))
        .filter_map(|(id, node)| {
            let mut next = node.base.finish.clone();
            change(&mut next);
            (next != node.base.finish).then_some((*id, next))
        })
        .collect()
}

/// The stack each of `targets` gets from `ask`: only the elements that take
/// finishes, and no surface finish on a shape with a light; an element that
/// would not change is left out.
pub(crate) fn changes(
    targets: &[(NodeId, &Node)],
    section: Section,
    on: bool,
) -> Vec<(NodeId, FinishStack)> {
    targets
        .iter()
        .filter(|(_, node)| takes_finish(&node.kind))
        .filter(|(_, node)| !(on && section.blocked_by_light() && has_light(&node.kind)))
        .filter_map(|(id, node)| {
            let next = edited(&node.base.finish, section, on);
            (next != node.base.finish).then_some((*id, next))
        })
        .collect()
}

/// The stack each of `targets` gets with `relief`: the elements that take
/// it, not a shape with a light.
pub(crate) fn with_relief(
    targets: &[(NodeId, &Node)],
    relief: &ReliefFinish,
) -> Vec<(NodeId, FinishStack)> {
    targets
        .iter()
        .filter(|(_, node)| takes_finish(&node.kind) && !has_light(&node.kind))
        .filter_map(|(id, node)| {
            let mut next = node.base.finish.clone();
            next.relief = Some(relief.clone());
            (next != node.base.finish).then_some((*id, next))
        })
        .collect()
}

/// The longest side of an image a texture takes (S119-12).
/// `outline` for every element of `targets` that takes it, keeping its
/// other finishes (spec 123).
pub(crate) fn with_outline(
    targets: &[(NodeId, &Node)],
    outline: &gafira_doc::OutlineFinish,
) -> Vec<(NodeId, FinishStack)> {
    targets
        .iter()
        .filter(|(_, node)| takes_finish(&node.kind))
        .filter_map(|(id, node)| {
            let mut next = node.base.finish.clone();
            next.outline = Some(outline.clone());
            (next != node.base.finish).then_some((*id, next))
        })
        .collect()
}

/// `shadow` for every element of `targets` that takes it, keeping its
/// other finishes (spec 121).
pub(crate) fn with_shadow(
    targets: &[(NodeId, &Node)],
    shadow: &ShadowFinish,
) -> Vec<(NodeId, FinishStack)> {
    targets
        .iter()
        .filter(|(_, node)| takes_finish(&node.kind))
        .filter_map(|(id, node)| {
            let mut next = node.base.finish.clone();
            next.shadow = Some(shadow.clone());
            (next != node.base.finish).then_some((*id, next))
        })
        .collect()
}

/// `artistic` for every element of `targets` that takes it, keeping its
/// other finishes; not on a shape with a light (spec 120).
pub(crate) fn with_artistic(
    targets: &[(NodeId, &Node)],
    artistic: &ArtisticFinish,
) -> Vec<(NodeId, FinishStack)> {
    targets
        .iter()
        .filter(|(_, node)| takes_finish(&node.kind) && !has_light(&node.kind))
        .filter_map(|(id, node)| {
            let mut next = node.base.finish.clone();
            next.artistic = Some(artistic.clone());
            (next != node.base.finish).then_some((*id, next))
        })
        .collect()
}

pub(crate) const TEXTURE_MOST: u32 = 8192;

/// Whether an image of `size` px may be a texture (S119-12).
pub(crate) fn texture_fits((w, h): (u32, u32)) -> bool {
    w > 0 && h > 0 && w <= TEXTURE_MOST && h <= TEXTURE_MOST
}

/// The stack each of `targets` gets with `texture`: the elements that take
/// it, not a shape with a light (spec 119).
pub(crate) fn with_texture(
    targets: &[(NodeId, &Node)],
    texture: &TextureFinish,
) -> Vec<(NodeId, FinishStack)> {
    targets
        .iter()
        .filter(|(_, node)| takes_finish(&node.kind) && !has_light(&node.kind))
        .filter_map(|(id, node)| {
            let mut next = node.base.finish.clone();
            next.texture = Some(texture.clone());
            (next != node.base.finish).then_some((*id, next))
        })
        .collect()
}

/// The stack `from` pastes on `to` (copy style, spec 105) and the sections
/// left out: none on an element that takes no finishes, no surface finish
/// on a shape with a light.
pub(crate) fn pasted(from: &FinishStack, to: &NodeKind) -> (Option<FinishStack>, Vec<Section>) {
    let given: Vec<Section> = Section::ALL.into_iter().filter(|s| s.is_on(from)).collect();
    if !takes_finish(to) {
        return (None, given);
    }
    let mut out = from.clone();
    let mut skipped = Vec::new();
    if has_light(to) {
        for section in given.iter().copied().filter(|s| s.blocked_by_light()) {
            out = edited(&out, section, false);
            skipped.push(section);
        }
    }
    (Some(out), skipped)
}

/// The names of `sections`, «Relieve, Textura».
pub(crate) fn names(texts: &Texts, sections: &[Section]) -> String {
    sections
        .iter()
        .map(|s| plain(texts, s.key()))
        .collect::<Vec<_>>()
        .join(", ")
}

fn plain(texts: &Texts, key: &'static str) -> String {
    texts.t(&gafira_doc::msg::Message {
        key: gafira_doc::msg::MessageKey(key),
        args: Vec::new(),
    })
}

/// The effects of earlier specs on the targets, shown read only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Legacy {
    pub(crate) light: bool,
    pub(crate) letters: bool,
    pub(crate) image_shadow: bool,
}

impl Legacy {
    pub(crate) fn of(nodes: &[&Node]) -> Self {
        let mut out = Self::default();
        for node in nodes {
            match &node.kind {
                NodeKind::Shape(shape) => out.light |= shape.effect.is_some(),
                NodeKind::Text(text) => out.letters |= !text.effects.is_empty(),
                NodeKind::Image(image) => {
                    out.image_shadow |= image.look.as_ref().is_some_and(|l| l.shadow.is_some());
                }
                _ => {}
            }
        }
        out
    }

    fn any(self) -> bool {
        self.light || self.letters || self.image_shadow
    }
}

/// The note shown for an element that takes no finishes yet.
pub(crate) fn unsupported(ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
    ui.add_space(12.0);
    title(ui, theme, texts);
    muted(ui, theme, &plain(texts, "finish.unsupported"));
}

fn title(ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
    ui.label(
        RichText::new(plain(texts, "finish.title"))
            .font(theme.font("ui-label"))
            .color(theme.c("text")),
    );
    ui.add_space(6.0);
}

fn muted(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme.font("body-sm"))
            .color(theme.c("text.muted")),
    );
}

/// «Acabados» for `nodes`, with `open` the section unfolded and `notice`
/// what the last paste left out (dismissed with its ✕).
pub(crate) fn panel(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    panel_state: &mut PanelState,
    notice: &mut Option<Vec<Section>>,
    nodes: &[&Node],
    preview: &mut Preview<'_>,
) -> Option<Ask> {
    let takers: Vec<&Node> = nodes
        .iter()
        .copied()
        .filter(|n| takes_finish(&n.kind))
        .collect();
    if takers.is_empty() {
        unsupported(ui, theme, texts);
        return None;
    }
    if let Some(skipped) = notice.clone() {
        let text = texts.t(&gafira_doc::msg!(
            "finish.skipped",
            list = Text(names(texts, &skipped))
        ));
        ui.horizontal(|ui| {
            muted(ui, theme, &text);
            let close = IconButton::new(Icon::Close, plain(texts, "finish.dismiss")).small();
            if close.show(ui, theme).clicked() {
                *notice = None;
            }
        });
    }
    let light = takers.iter().any(|n| has_light(&n.kind));
    let ask = match panel_state.open {
        None => home(ui, (theme, texts), &takers, light, preview),
        Some(section) => page(
            ui,
            (theme, texts),
            panel_state,
            section,
            (&takers, light),
            preview,
        ),
    };
    if panel_state.open.is_some() {
        return ask;
    }
    let mut ask = ask;
    let legacy = Legacy::of(nodes);
    if legacy.any() {
        ui.add_space(8.0);
        muted(ui, theme, &plain(texts, "finish.legacy"));
        if legacy.light {
            muted(
                ui,
                theme,
                &format!("· {}", plain(texts, "finish.legacy_light")),
            );
        }
        if legacy.letters {
            ui.horizontal(|ui| {
                muted(
                    ui,
                    theme,
                    &format!("· {}", plain(texts, "finish.legacy_letters")),
                );
                if nodes.len() == 1 && ui.small_button(plain(texts, "finish.open")).clicked() {
                    ask = Some(Ask::OpenLetters);
                }
            });
        }
        if legacy.image_shadow {
            ui.horizontal(|ui| {
                muted(
                    ui,
                    theme,
                    &format!("· {}", plain(texts, "finish.legacy_image_shadow")),
                );
                if ui.small_button(plain(texts, "finish.convert")).clicked() {
                    ask = Some(Ask::ConvertLegacy);
                }
            });
        }
    }
    ask
}

/// The finishes the panel offers, in its order; the others come with
/// their specs.
pub(crate) const SHOWN: [Section; 9] = [
    Section::Relief,
    Section::Texture,
    Section::Outline,
    Section::Artistic,
    Section::Shadow,
    Section::Reflection,
    Section::Fusion,
    Section::Blur,
    Section::Glass,
];

/// The title of the panel on `open`: «Acabados» or the finish.
pub(crate) fn title_key(open: Option<Section>) -> &'static str {
    open.map_or("finish.title", Section::key)
}

/// Whether «Quitar» of `section` has something to take off `nodes`.
pub(crate) fn removable(nodes: &[&Node], section: Section) -> bool {
    nodes.iter().any(|n| section.is_on(&n.base.finish))
}

/// The relief the first element with one shows, and what the panel knows
/// of that element.
fn shown_relief<'n>(
    takers: &[&'n Node],
) -> Option<(&'n ReliefFinish, crate::relief_panel::Element)> {
    let reliefs: Vec<&ReliefFinish> = takers
        .iter()
        .filter_map(|n| n.base.finish.relief.as_ref())
        .collect();
    let relief = *reliefs.first()?;
    let primary = takers.iter().find(|n| n.base.finish.relief.is_some())?;
    let element = crate::relief_panel::Element {
        shorter_side: primary.base.placement.w.min(primary.base.placement.h),
        textured: primary.base.finish.texture.is_some(),
        mixed: reliefs.iter().any(|r| *r != relief),
    };
    Some((relief, element))
}

/// The texture the first element with one shows, and what the panel knows
/// of that element.
fn shown_texture<'n>(
    takers: &[&'n Node],
) -> Option<(&'n TextureFinish, crate::texture_panel::Element)> {
    let textures: Vec<&TextureFinish> = takers
        .iter()
        .filter_map(|n| n.base.finish.texture.as_ref())
        .collect();
    let texture = *textures.first()?;
    let primary = takers.iter().find(|n| n.base.finish.texture.is_some())?;
    let element = crate::texture_panel::Element {
        text: matches!(primary.kind, NodeKind::Text(_)),
        mixed: textures.iter().any(|t| *t != texture),
    };
    Some((texture, element))
}

/// The artistic finish the first element with one shows, and what the
/// panel knows of that element.
fn shown_artistic<'n>(
    takers: &[&'n Node],
) -> Option<(&'n ArtisticFinish, crate::artistic_panel::Element)> {
    let all: Vec<&ArtisticFinish> = takers
        .iter()
        .filter_map(|n| n.base.finish.artistic.as_ref())
        .collect();
    let artistic = *all.first()?;
    let primary = takers.iter().find(|n| n.base.finish.artistic.is_some())?;
    let small_text = match &primary.kind {
        NodeKind::Text(text) => text
            .content
            .spans()
            .filter(|s| !s.text.trim().is_empty())
            .any(|s| (s.style.size * 0.7) < f64::from(gafira_raster::finish::SMALL_GLYPH_PX)),
        _ => false,
    };
    let element = crate::artistic_panel::Element {
        image: matches!(primary.kind, NodeKind::Image(_)),
        small_text,
        mixed: all.iter().any(|a| *a != artistic),
    };
    Some((artistic, element))
}

/// The shadow the first element with one shows, and what the panel knows
/// of that element.
fn shown_shadow<'n>(
    takers: &[&'n Node],
) -> Option<(&'n ShadowFinish, crate::shadow_panel::Element)> {
    let all: Vec<&ShadowFinish> = takers
        .iter()
        .filter_map(|n| n.base.finish.shadow.as_ref())
        .collect();
    let shadow = *all.first()?;
    let primary = takers.iter().find(|n| n.base.finish.shadow.is_some())?;
    let element = crate::shadow_panel::Element {
        drawn: primary.base.finish.artistic.is_some(),
        mixed: all.iter().any(|s| *s != shadow),
    };
    Some((shadow, element))
}

/// The outline the first element with one shows.
fn shown_outline<'n>(takers: &[&'n Node]) -> Option<&'n gafira_doc::OutlineFinish> {
    takers.iter().find_map(|n| n.base.finish.outline.as_ref())
}

/// What a tile of the outlines asks for.
fn outline_ask(chosen: Option<gafira_doc::OutlineFinish>) -> Ask {
    chosen.map_or(Ask::Set(Section::Outline, false), Ask::Outline)
}

/// What a tile of the shadows asks for.
fn shadow_ask(chosen: Option<ShadowFinish>) -> Ask {
    chosen.map_or(Ask::Set(Section::Shadow, false), Ask::Shadow)
}

/// What a tile of the mediums asks for.
fn artistic_ask(chosen: Option<ArtisticFinish>) -> Ask {
    chosen.map_or(Ask::Set(Section::Artistic, false), Ask::Artistic)
}

/// What a tile of the textures asks for.
fn texture_ask(chosen: crate::texture_panel::Chosen, now: Option<&TextureFinish>) -> Ask {
    use crate::texture_panel::Chosen;
    match chosen {
        Chosen::None => Ask::Set(Section::Texture, false),
        Chosen::Pick(pick) => Ask::Texture(crate::texture_panel::with_source(now, pick.source())),
        Chosen::Import => Ask::ImportTexture,
    }
}

/// The home: a row of each finish, with «Ver todo»; a tile applies its
/// finish at once, like the filters of «Editar imagen».
pub(crate) fn home(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    takers: &[&Node],
    light: bool,
    preview: &mut Preview<'_>,
) -> Option<Ask> {
    let mut ask = None;
    for section in SHOWN {
        let blocked = light && section.blocked_by_light();
        let link = (plain(texts, section.key()), plain(texts, "finish.see_all"));
        if crate::image_panel::heading_with(ui, theme, link, !blocked) {
            ask = Some(Ask::Open(section));
        }
        if blocked {
            muted(ui, theme, &plain(texts, "finish.light_blocks"));
            continue;
        }
        match section {
            Section::Relief => {
                let now = shown_relief(takers).map(|(r, _)| r);
                let kinds = (&crate::relief_panel::HOME[..], false);
                if let Some(Some(relief)) =
                    crate::relief_panel::tiles(ui, (theme, texts), kinds, now, preview)
                {
                    ask = Some(Ask::Relief(relief));
                }
            }
            Section::Texture => {
                let now = shown_texture(takers).map(|(t, _)| t);
                let list = (&crate::texture_panel::HOME[..], false, false);
                if let Some(chosen) =
                    crate::texture_panel::tiles(ui, (theme, texts), list, now, preview)
                {
                    ask = Some(texture_ask(chosen, now));
                }
            }
            Section::Artistic => {
                let now = shown_artistic(takers).map(|(a, _)| a);
                let mediums = (&crate::artistic_panel::HOME[..], false);
                if let Some(chosen) =
                    crate::artistic_panel::tiles(ui, (theme, texts), mediums, now, preview)
                {
                    ask = Some(artistic_ask(chosen));
                }
            }
            Section::Outline => {
                let now = shown_outline(takers);
                let kinds = (&crate::outline_panel::HOME[..], false);
                if let Some(chosen) =
                    crate::outline_panel::tiles(ui, (theme, texts), kinds, now, preview)
                {
                    ask = Some(outline_ask(chosen));
                }
            }
            Section::Shadow => {
                let now = shown_shadow(takers).map(|(s, _)| s);
                let kinds = (&crate::shadow_panel::HOME[..], false);
                if let Some(chosen) =
                    crate::shadow_panel::tiles(ui, (theme, texts), kinds, now, preview)
                {
                    ask = Some(shadow_ask(chosen));
                }
            }
            Section::Blur => {
                let now = takers.first().and_then(|n| n.base.finish.blur.as_ref());
                let kinds = (&crate::soften_panel::BLUR_HOME[..], false);
                if let Some(chosen) =
                    crate::soften_panel::blur_tiles(ui, (theme, texts), kinds, now, preview)
                {
                    ask = Some(chosen.map_or(Ask::Set(Section::Blur, false), Ask::Blur));
                }
            }
            Section::Glass => {
                let now = takers.first().and_then(|n| n.base.finish.glass.as_ref());
                if let Some(chosen) =
                    crate::soften_panel::glass_tiles(ui, (theme, texts), false, now, preview)
                {
                    ask = Some(chosen.map_or(Ask::Set(Section::Glass, false), Ask::Glass));
                }
            }
            Section::Reflection => {
                let now = shown_reflection(takers);
                let chosen =
                    crate::fusion_panel::reflection_tiles(ui, (theme, texts), false, now, preview);
                if let Some(Some(reflection)) = chosen {
                    ask = Some(Ask::Reflection(reflection));
                }
            }
            Section::Fusion => {
                let now = shown_fusion(takers);
                let chosen =
                    crate::fusion_panel::fusion_tiles(ui, (theme, texts), false, now, preview);
                if let Some(Some(kind)) = chosen {
                    ask = Some(Ask::FusionKind(kind));
                }
            }
        }
    }
    ask
}

/// The reflection the first element with one shows.
fn shown_reflection<'n>(takers: &[&'n Node]) -> Option<&'n gafira_doc::ReflectionFinish> {
    takers
        .iter()
        .find_map(|n| n.base.finish.reflection.as_ref())
}

/// The fusion the first element with one shows.
fn shown_fusion<'n>(takers: &[&'n Node]) -> Option<&'n gafira_doc::FusionFinish> {
    takers.iter().find_map(|n| n.base.finish.fusion.as_ref())
}

/// The page of `section`: its tiles, «Ninguno» first, and its settings.
fn page(
    ui: &mut egui::Ui,
    (theme, texts): (&Theme, &Texts),
    panel_state: &mut PanelState,
    section: Section,
    (takers, light): (&[&Node], bool),
    preview: &mut Preview<'_>,
) -> Option<Ask> {
    if light && section.blocked_by_light() {
        muted(ui, theme, &plain(texts, "finish.light_blocks"));
        return None;
    }
    // Some of the selection have it and some do not (S117-05).
    let stacks: Vec<&FinishStack> = takers.iter().map(|n| &n.base.finish).collect();
    if state(&stacks, section) == State::Mixed {
        muted(ui, theme, &plain(texts, "finish.some_have_it"));
    }
    let mut ask = None;
    match section {
        Section::Relief => {
            let shown = shown_relief(takers);
            if shown.is_some_and(|(_, e)| e.mixed) {
                muted(ui, theme, &plain(texts, "finish.mixed_values"));
            }
            let now = shown.map(|(r, _)| r);
            let family = &mut panel_state.family;
            match crate::relief_panel::gallery(ui, (theme, texts), family, now, preview) {
                Some(Some(relief)) => ask = Some(Ask::Relief(relief)),
                Some(None) => ask = Some(Ask::Set(Section::Relief, false)),
                None => {}
            }
            if let Some((relief, element)) = shown {
                crate::image_panel::heading(ui, theme, plain(texts, "finish.settings"));
                let advanced = &mut panel_state.advanced;
                if let Some(next) =
                    crate::relief_panel::settings(ui, (theme, texts), advanced, relief, element)
                {
                    ask = Some(Ask::Relief(next));
                }
            }
        }
        Section::Texture => {
            let shown = shown_texture(takers);
            if shown.is_some_and(|(_, e)| e.mixed) {
                muted(ui, theme, &plain(texts, "finish.mixed_values"));
            }
            if let Some(note) = panel_state.note {
                muted(ui, theme, &plain(texts, note));
            }
            let now = shown.map(|(t, _)| t);
            let group = &mut panel_state.group;
            if let Some(chosen) =
                crate::texture_panel::gallery(ui, (theme, texts), group, now, preview)
            {
                ask = Some(texture_ask(chosen, now));
            }
            if let Some((texture, element)) = shown {
                crate::image_panel::heading(ui, theme, plain(texts, "finish.settings"));
                if let Some(next) =
                    crate::texture_panel::settings(ui, (theme, texts), texture, element)
                {
                    ask = Some(Ask::Texture(next));
                }
                // «Perspectiva»: the hands on the canvas, for one element.
                crate::image_panel::heading(ui, theme, plain(texts, "finish.perspective"));
                let one = takers.len() == 1;
                // What the hands do, above the buttons so it is in sight.
                if panel_state.perspective {
                    muted(ui, theme, &plain(texts, "finish.perspective_hint"));
                } else if !one {
                    muted(ui, theme, &plain(texts, "finish.perspective_one"));
                }
                ui.horizontal(|ui| {
                    let on = panel_state.perspective;
                    let label = plain(
                        texts,
                        if on {
                            "finish.perspective_done"
                        } else {
                            "finish.perspective"
                        },
                    );
                    if ui
                        .add_enabled(one, egui::Button::new(label).selected(on))
                        .clicked()
                    {
                        ask = Some(Ask::Perspective(!on));
                    }
                    if texture.perspective.is_some()
                        && ui
                            .button(plain(texts, "finish.perspective_reset"))
                            .clicked()
                    {
                        let flat =
                            crate::perspective::with_corners(texture, crate::perspective::IDENTITY);
                        ask = Some(Ask::Texture(flat));
                    }
                });
            }
        }
        Section::Artistic => {
            let shown = shown_artistic(takers);
            let now = shown.map(|(a, _)| a);
            // Where it goes: the page, after its confirmation, or the new
            // elements; the selection takes every change.
            let current = now.cloned().unwrap_or_default();
            let counts = (panel_state.page_count, panel_state.new_on);
            let confirm = &mut panel_state.confirm_page;
            if let Some(reach) = crate::artistic_panel::header(ui, (theme, texts), confirm, counts)
            {
                ask = Some(Ask::ArtisticReach(reach, current));
            }
            if shown.is_some_and(|(_, e)| e.mixed) {
                muted(ui, theme, &plain(texts, "finish.mixed_values"));
            }
            let all = (&gafira_doc::ArtisticFinish::MEDIUMS[..], true);
            if let Some(chosen) =
                crate::artistic_panel::tiles(ui, (theme, texts), all, now, preview)
            {
                ask = Some(artistic_ask(chosen));
            }
            if let Some((artistic, element)) = shown {
                crate::image_panel::heading(ui, theme, plain(texts, "finish.settings"));
                if let Some(next) =
                    crate::artistic_panel::settings(ui, (theme, texts), artistic, element)
                {
                    ask = Some(Ask::Artistic(next));
                }
            }
        }
        Section::Outline => {
            let now = shown_outline(takers);
            let group = &mut panel_state.outline_group;
            if let Some(chosen) =
                crate::outline_panel::gallery(ui, (theme, texts), group, now, preview)
            {
                ask = Some(outline_ask(chosen));
            }
            if let Some(outline) = now {
                crate::image_panel::heading(ui, theme, plain(texts, "finish.settings"));
                if let Some(next) = crate::outline_panel::settings(ui, (theme, texts), outline) {
                    ask = Some(Ask::Outline(next));
                }
            }
        }
        Section::Shadow => {
            // The shadows of earlier versions first, with «Convertir».
            let old = crate::shadow_panel::Legacy::of(takers);
            if crate::shadow_panel::legacy(ui, (theme, texts), old) {
                ask = Some(Ask::ConvertLegacy);
            }
            let shown = shown_shadow(takers);
            if shown.is_some_and(|(_, e)| e.mixed) {
                muted(ui, theme, &plain(texts, "finish.mixed_values"));
            }
            let now = shown.map(|(s, _)| s);
            let group = &mut panel_state.shadow_group;
            if let Some(chosen) =
                crate::shadow_panel::gallery(ui, (theme, texts), group, now, preview)
            {
                ask = Some(shadow_ask(chosen));
            }
            if let Some((shadow, element)) = shown {
                crate::image_panel::heading(ui, theme, plain(texts, "finish.settings"));
                if let Some(next) =
                    crate::shadow_panel::settings(ui, (theme, texts), shadow, element)
                {
                    ask = Some(Ask::Shadow(next));
                }
            }
        }
        Section::Blur => {
            let now = takers.first().and_then(|n| n.base.finish.blur.as_ref());
            let all: Vec<gafira_doc::BlurKind> =
                crate::soften_panel::BLURS.iter().map(|(k, _)| *k).collect();
            if let Some(chosen) =
                crate::soften_panel::blur_tiles(ui, (theme, texts), (&all, true), now, preview)
            {
                ask = Some(chosen.map_or(Ask::Set(Section::Blur, false), Ask::Blur));
            }
            if let Some(blur) = now {
                crate::image_panel::heading(ui, theme, plain(texts, "finish.settings"));
                if let Some(next) = crate::soften_panel::blur_settings(ui, (theme, texts), blur) {
                    ask = Some(Ask::Blur(next));
                }
            }
        }
        Section::Glass => {
            let now = takers.first().and_then(|n| n.base.finish.glass.as_ref());
            if let Some(chosen) =
                crate::soften_panel::glass_tiles(ui, (theme, texts), true, now, preview)
            {
                ask = Some(chosen.map_or(Ask::Set(Section::Glass, false), Ask::Glass));
            }
            if let Some(glass) = now {
                crate::image_panel::heading(ui, theme, plain(texts, "finish.settings"));
                let advanced = &mut panel_state.advanced;
                if let Some(next) =
                    crate::soften_panel::glass_settings(ui, (theme, texts), advanced, glass)
                {
                    ask = Some(Ask::Glass(next));
                }
            }
        }
        Section::Reflection => {
            let now = shown_reflection(takers);
            if let Some(chosen) =
                crate::fusion_panel::reflection_tiles(ui, (theme, texts), true, now, preview)
            {
                ask = Some(chosen.map_or(Ask::Set(Section::Reflection, false), Ask::Reflection));
            }
            if let Some(now) = now {
                crate::image_panel::heading(ui, theme, plain(texts, "finish.settings"));
                if let Some(next) =
                    crate::fusion_panel::reflection_settings(ui, (theme, texts), now)
                {
                    ask = Some(Ask::Reflection(next));
                }
            }
        }
        Section::Fusion => {
            panel_state.fusion.shown = true;
            let now = shown_fusion(takers);
            if let Some(chosen) =
                crate::fusion_panel::fusion_tiles(ui, (theme, texts), true, now, preview)
            {
                ask = Some(chosen.map_or(Ask::Set(Section::Fusion, false), Ask::FusionKind));
            }
            if let Some(now) = now {
                let brush = &mut panel_state.fusion;
                let one = takers.len() == 1;
                let (next, handles) =
                    crate::fusion_panel::fusion_settings(ui, (theme, texts), brush, now, one);
                if handles {
                    ask = Some(Ask::FusionHandles);
                }
                if let Some(next) = next {
                    ask = Some(Ask::Fusion(next));
                }
            }
            if let Some(first) = takers.first() {
                let how = (first.base.blend, first.base.opacity);
                let (mode, opacity) = crate::fusion_panel::blending(ui, (theme, texts), how);
                if let Some(mode) = mode {
                    ask = Some(Ask::Blend(mode));
                }
                if let Some(opacity) = opacity {
                    ask = Some(Ask::Opacity(opacity));
                }
            }
        }
    }
    ask
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gafira_doc::{
        ElementBase, GroupNode, ImageNode, Light, Placement, ShapeEffect, ShapeGeometry, ShapeNode,
    };

    use super::*;

    fn node(id: u64, kind: NodeKind) -> Node {
        Node::new(
            ElementBase::new(NodeId::new(id), Placement::new(0.0, 0.0, 10.0, 10.0)),
            kind,
        )
    }

    fn shape(id: u64) -> Node {
        node(id, NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect)))
    }

    fn light(id: u64) -> Node {
        let mut s = ShapeNode::new(ShapeGeometry::Rect);
        s.effect = Some(ShapeEffect::Sparkle(Light::SPARKLE));
        node(id, NodeKind::Shape(s))
    }

    fn with(mut n: Node, stack: FinishStack) -> Node {
        n.base.finish = stack;
        n
    }

    fn shadow() -> FinishStack {
        FinishStack {
            shadow: Some(ShadowFinish::default()),
            ..FinishStack::default()
        }
    }

    // S117-05: several elements: «On» when all have it, «Varios» when some
    // do; one change gives each element its own stack, and leaves out the
    // ones it would not change.
    #[test]
    fn s117_05_mixed_state_and_one_change_for_all() {
        let a = with(shape(1), shadow());
        let b = shape(2);
        let c = with(shape(3), shadow());
        let stacks = [&a.base.finish, &b.base.finish, &c.base.finish];
        assert_eq!(state(&stacks, Section::Shadow), State::Mixed);
        assert_eq!(state(&stacks[..1], Section::Shadow), State::On);
        assert_eq!(state(&stacks, Section::Relief), State::Off);
        let targets = [
            (NodeId::new(1), &a),
            (NodeId::new(2), &b),
            (NodeId::new(3), &c),
        ];
        let on = changes(&targets, Section::Shadow, true);
        assert_eq!(on.len(), 1, "only the one without a shadow changes");
        assert_eq!(on[0].0, NodeId::new(2));
        let off = changes(&targets, Section::Shadow, false);
        assert_eq!(
            off.iter().map(|(id, _)| id.get()).collect::<Vec<_>>(),
            vec![1, 3]
        );
        assert!(off.iter().all(|(_, s)| s.is_empty()));
        // Turning on keeps what an element already has.
        let mut kept = shadow();
        if let Some(s) = kept.shadow.as_mut() {
            s.blur = 40.0;
        }
        assert_eq!(edited(&kept, Section::Shadow, true), kept);
        let relief = edited(&kept, Section::Relief, true);
        assert!(relief.relief.is_some() && relief.shadow == kept.shadow);
    }

    // S117-04: shapes, texts, images and lines take finishes; groups and
    // the others do not, and a light keeps relief and texture off.
    #[test]
    fn s117_04_which_elements_take_finishes() {
        assert!(takes_finish(&shape(1).kind));
        assert!(takes_finish(
            &node(
                2,
                NodeKind::Image(ImageNode::new(gafira_doc::AssetRef::new(
                    gafira_doc::ContentHash([1; 32])
                )))
            )
            .kind
        ));
        assert!(!takes_finish(&NodeKind::Group(GroupNode::default())));
        let lit = light(4);
        let group = node(5, NodeKind::Group(GroupNode::default()));
        let targets = [(NodeId::new(4), &lit), (NodeId::new(5), &group)];
        assert!(changes(&targets, Section::Relief, true).is_empty());
        assert_eq!(changes(&targets, Section::Shadow, true).len(), 1);
        let legacy = Legacy::of(&[&lit]);
        assert!(legacy.light && !legacy.letters && !legacy.image_shadow);
    }

    // S118-10: a change of the relief goes to every element of the
    // selection that takes it, keeping their other finishes; not to a shape
    // with a light nor to a group.
    #[test]
    fn s118_10_one_relief_for_the_whole_selection() {
        let a = with(shape(1), shadow());
        let lit = light(2);
        let group = node(3, NodeKind::Group(GroupNode::default()));
        let targets = [
            (NodeId::new(1), &a),
            (NodeId::new(2), &lit),
            (NodeId::new(3), &group),
        ];
        let relief = ReliefFinish::for_kind(gafira_doc::ReliefKind::Sphere);
        let out = with_relief(&targets, &relief);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].1.relief.as_ref(), Some(&relief));
        assert!(out[0].1.shadow.is_some(), "the shadow stays");
    }

    // S117-07: pasting finishes keeps what the target takes and names the
    // rest: no surface finish on a light, nothing on a group.
    #[test]
    fn s117_07_paste_keeps_what_fits_and_names_the_rest() {
        let full = FinishStack {
            relief: Some(ReliefFinish::default()),
            texture: Some(TextureFinish::default()),
            shadow: Some(ShadowFinish::default()),
            ..FinishStack::default()
        };
        assert_eq!(
            pasted(&full, &shape(1).kind),
            (Some(full.clone()), Vec::new())
        );
        let (on_light, skipped) = pasted(&full, &light(2).kind);
        assert_eq!(skipped, vec![Section::Relief, Section::Texture]);
        assert_eq!(on_light, Some(shadow()));
        let (on_group, skipped) = pasted(&full, &NodeKind::Group(GroupNode::default()));
        assert_eq!(on_group, None);
        assert_eq!(skipped.len(), 3);
        let _ = Arc::new(());
    }

    // S119-12: an image of more than 8192 px a side is no texture; one
    // texture for the whole selection, not on a shape with a light.
    #[test]
    fn s119_12_texture_limits_and_one_texture_for_all() {
        assert!(texture_fits((8192, 10)) && texture_fits((1, 1)));
        assert!(!texture_fits((8193, 10)) && !texture_fits((10, 9000)));
        assert!(!texture_fits((0, 10)));
        let (a, b, c) = (shape(1), shape(2), light(3));
        let targets = [(a.base.id, &a), (b.base.id, &b), (c.base.id, &c)];
        let wood = crate::texture_panel::with_source(
            None,
            gafira_doc::TextureSource::Builtin(gafira_doc::BuiltinTexture::Wood),
        );
        let stacks = with_texture(&targets, &wood);
        let ids: Vec<NodeId> = stacks.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, vec![a.base.id, b.base.id]);
        assert!(
            stacks
                .iter()
                .all(|(_, s)| s.texture.as_ref() == Some(&wood))
        );
    }
}
