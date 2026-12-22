//! Themes (spec 136): a page carries a table of colours and fonts by
//! role, and an element says which of its paints and which of its letters
//! follow a role.
//!
//! Choosing a theme changes the table of the page and nothing else: no
//! element is rewritten. What an element looks like is worked out when the
//! page is read for drawing or export ([`Page::themed`]): a paint that is
//! linked to a role, and still holds the colour it was linked with, takes
//! the colour of the role; any other paint is its own, fixed colour.

use std::collections::BTreeMap;

use gafira_color::Color;
use serde::{Deserialize, Serialize};

use crate::{Node, NodeKind, Page, PageBackground, RichText};

/// The colour of a page without a background.
pub const PAPER: Color = Color::Srgb(gafira_color::Rgba::new(1.0, 1.0, 1.0, 1.0));

/// What a colour is for in a design.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorRole {
    /// The ground of the page.
    Canvas,
    /// Cards, panels and plates.
    Surface,
    /// Titles and body on the ground.
    TextPrimary,
    /// Supporting text on the ground.
    TextSecondary,
    /// Text on a surface.
    TextOnSurface,
    /// Text on the first accent.
    TextOnAccent1,
    /// Text on the second accent.
    TextOnAccent2,
    Accent1,
    Accent2,
    /// Outlines and dividers.
    Border,
}

impl ColorRole {
    pub const ALL: [Self; 10] = [
        Self::Canvas,
        Self::Surface,
        Self::TextPrimary,
        Self::TextSecondary,
        Self::TextOnSurface,
        Self::TextOnAccent1,
        Self::TextOnAccent2,
        Self::Accent1,
        Self::Accent2,
        Self::Border,
    ];
}

/// What a text is in the hierarchy of a design.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextRole {
    Title,
    Subtitle,
    Body,
}

impl TextRole {
    pub const ALL: [Self; 3] = [Self::Title, Self::Subtitle, Self::Body];
}

/// A paint of an element that can follow a role.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaintSlot {
    /// The solid fill of a shape.
    Fill,
    /// The outline of a shape or a frame.
    Stroke,
    /// The letters of a text: those of the colour of its first letters.
    Text,
    /// The letters inside a shape or on a line, likewise.
    InnerText,
    /// A line.
    Line,
}

/// A paint that follows a role: `at` is the colour it had when it was
/// linked, and its colour without a theme. The link holds while the paint
/// still is `at`; a colour set by hand is kept.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColorLink {
    pub slot: PaintSlot,
    pub role: ColorRole,
    pub at: Color,
}

/// The letters of a text follow a role: `at` is the family they had when
/// they were linked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontLink {
    pub role: TextRole,
    pub at: String,
}

/// What of an element follows the theme of its page. Empty by default,
/// and written only when not.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeLinks {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<ColorLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<FontLink>,
}

impl ThemeLinks {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.colors.is_empty() && self.font.is_none()
    }
}

/// The theme of a page: which one it is, and its colours and families as
/// they were when it was chosen, so the page looks the same without the
/// catalogue it came from.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PageTheme {
    /// The id of the theme in its catalogue; empty for one made by hand.
    #[serde(default)]
    pub id: String,
    /// The version of the catalogue it was taken from.
    #[serde(default)]
    pub version: u32,
    /// The variant chosen, if not the base one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub colors: BTreeMap<ColorRole, Color>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fonts: BTreeMap<TextRole, String>,
}

/// The colour of the first letters of `text`.
fn first_color(text: &RichText) -> Option<Color> {
    text.first_style().map(|style| style.color)
}

/// The letters of `text` that are `from` become `to`.
fn recolor(text: &mut RichText, from: Color, to: Color) {
    for span in text.paragraphs.iter_mut().flat_map(|p| p.spans.iter_mut()) {
        if span.style.color == from {
            span.style.color = to;
        }
    }
}

impl PaintSlot {
    /// The colour `node` has in this paint; `None` when it has no such
    /// paint, or it is not a plain colour.
    #[must_use]
    pub fn color(self, node: &Node) -> Option<Color> {
        match (self, &node.kind) {
            (Self::Fill, NodeKind::Shape(shape)) if shape.gradient.is_none() => shape.fill,
            // An outline painted by a gradient is not a plain colour (spec 147).
            (Self::Stroke, NodeKind::Shape(shape)) if shape.stroke_gradient.is_none() => {
                shape.stroke.map(|s| s.color)
            }
            (Self::Stroke, NodeKind::Frame(frame)) => frame.stroke.map(|s| s.color),
            (Self::Text, NodeKind::Text(text)) if text.gradient.is_none() => {
                first_color(&text.content)
            }
            (Self::InnerText, NodeKind::Shape(shape)) => {
                shape.text.as_ref().and_then(|t| first_color(&t.content))
            }
            (Self::InnerText, NodeKind::Line(line)) => {
                line.label.as_ref().and_then(|t| first_color(&t.content))
            }
            (Self::Line, NodeKind::Line(line)) if line.stroke_gradient.is_none() => {
                Some(line.color)
            }
            _ => None,
        }
    }

    /// Puts `to` in this paint of `node`, where it has it.
    pub fn set_color(self, node: &mut Node, to: Color) {
        let Some(from) = self.color(node) else {
            return;
        };
        match (self, &mut node.kind) {
            (Self::Fill, NodeKind::Shape(shape)) => shape.fill = Some(to),
            (Self::Stroke, NodeKind::Shape(shape)) => {
                if let Some(stroke) = &mut shape.stroke {
                    stroke.color = to;
                }
            }
            (Self::Stroke, NodeKind::Frame(frame)) => {
                if let Some(stroke) = &mut frame.stroke {
                    stroke.color = to;
                }
            }
            (Self::Text, NodeKind::Text(text)) => recolor(&mut text.content, from, to),
            (Self::InnerText, NodeKind::Shape(shape)) => {
                if let Some(text) = &mut shape.text {
                    recolor(&mut text.content, from, to);
                }
            }
            (Self::InnerText, NodeKind::Line(line)) => {
                if let Some(text) = &mut line.label {
                    recolor(&mut text.content, from, to);
                }
            }
            (Self::Line, NodeKind::Line(line)) => line.color = to,
            _ => {}
        }
    }
}

/// The family of the first letters of a text element.
#[must_use]
pub fn text_family(node: &Node) -> Option<&str> {
    match &node.kind {
        NodeKind::Text(text) => text.content.first_style().map(|style| style.font.as_str()),
        _ => None,
    }
}

/// The letters of a text element that are of the family of its first
/// letters become of `to`.
pub fn set_text_family(node: &mut Node, to: &str) {
    let Some(from) = text_family(node).map(str::to_owned) else {
        return;
    };
    if let NodeKind::Text(text) = &mut node.kind {
        for span in text
            .content
            .paragraphs
            .iter_mut()
            .flat_map(|p| p.spans.iter_mut())
        {
            if span.style.font == from {
                to.clone_into(&mut span.style.font);
            }
        }
    }
}

impl Node {
    /// The node as the theme `theme` shows it, or `None` when it is the
    /// same: every linked paint that still holds its linked colour takes
    /// the colour of its role, and its linked letters the family of
    /// theirs. The links stay as they are.
    #[must_use]
    pub fn themed(&self, theme: &PageTheme) -> Option<Self> {
        let links = &self.base.theme;
        let mut out: Option<Self> = None;
        for link in &links.colors {
            let Some(&to) = theme.colors.get(&link.role) else {
                continue;
            };
            let node = out.as_ref().unwrap_or(self);
            if link.slot.color(node) == Some(link.at) && to != link.at {
                link.slot
                    .set_color(out.get_or_insert_with(|| self.clone()), to);
            }
        }
        if let Some(link) = &links.font
            && let Some(to) = theme.fonts.get(&link.role)
            && text_family(self) == Some(link.at.as_str())
            && *to != link.at
        {
            set_text_family(out.get_or_insert_with(|| self.clone()), to);
        }
        out
    }
}

impl Page {
    /// The plain colour under everything on the page: its solid background,
    /// or the white of a page without one.
    #[must_use]
    pub fn ground(&self) -> Option<Color> {
        match self.background {
            None => Some(PAPER),
            Some(PageBackground::Solid(color)) => Some(color),
            _ => None,
        }
    }

    /// The page as its theme shows it, or `None` when it has no theme or
    /// the theme changes nothing. The table, the links and everything
    /// else stay as they are: only the colours and families shown differ.
    #[must_use]
    pub fn themed(&self) -> Option<Self> {
        let theme = self.theme.as_ref()?;
        let mut out: Option<Self> = None;
        if let Some(at) = self.ground_link
            && let Some(&to) = theme.colors.get(&ColorRole::Canvas)
            && self.ground() == Some(at)
            && to != at
        {
            out.get_or_insert_with(|| self.clone()).background = Some(PageBackground::Solid(to));
        }
        for (id, node) in &self.nodes {
            if node.base.theme.is_empty() {
                continue;
            }
            if let Some(shown) = node.themed(theme) {
                out.get_or_insert_with(|| self.clone())
                    .nodes
                    .insert(*id, std::sync::Arc::new(shown));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gafira_color::Rgba;
    use gafira_geom::{Length, Unit};

    use super::*;
    use crate::{
        Document, Dpi, ElementBase, NodeId, PageId, PageSize, Placement, ShapeGeometry, ShapeNode,
        SpanStyle, TextNode,
    };

    fn rgb(r: f32, g: f32, b: f32) -> Color {
        Color::Srgb(Rgba::new(r, g, b, 1.0))
    }

    const RED: (f32, f32, f32) = (1.0, 0.0, 0.0);
    const BLUE: (f32, f32, f32) = (0.0, 0.0, 1.0);

    fn color((r, g, b): (f32, f32, f32)) -> Color {
        rgb(r, g, b)
    }

    /// A page with a red rectangle (2) linked as the first accent and a
    /// text (3) in red and blue letters, its red ones linked as text and
    /// its family as the title; the background, red too, is the ground.
    fn page() -> Page {
        let size = PageSize {
            width: Length::new(100.0, Unit::Px),
            height: Length::new(100.0, Unit::Px),
        };
        let mut page = Page::new(PageId::new(1), String::new(), size);
        page.background = Some(PageBackground::Solid(color(RED)));
        page.ground_link = Some(color(RED));
        let mut shape = ShapeNode::new(ShapeGeometry::Rect);
        shape.fill = Some(color(RED));
        let mut base = ElementBase::new(NodeId::new(2), Placement::new(0.0, 0.0, 10.0, 10.0));
        base.theme.colors.push(ColorLink {
            slot: PaintSlot::Fill,
            role: ColorRole::Accent1,
            at: color(RED),
        });
        page.nodes.insert(
            NodeId::new(2),
            Arc::new(Node::new(base, NodeKind::Shape(shape))),
        );
        let style = SpanStyle {
            font: "Lato".to_owned(),
            size: 20.0,
            color: color(RED),
            bold: false,
            italic: false,
            gradient: None,
        };
        let mut text = TextNode::plain("Hola", &style);
        let mut other = text.content.paragraphs[0].spans[0].clone();
        other.style.color = color(BLUE);
        other.style.font = "Inter".to_owned();
        text.content.paragraphs[0].spans.push(other);
        let mut base = ElementBase::new(NodeId::new(3), Placement::new(0.0, 20.0, 50.0, 20.0));
        base.theme.colors.push(ColorLink {
            slot: PaintSlot::Text,
            role: ColorRole::TextPrimary,
            at: color(RED),
        });
        base.theme.font = Some(FontLink {
            role: TextRole::Title,
            at: "Lato".to_owned(),
        });
        page.nodes.insert(
            NodeId::new(3),
            Arc::new(Node::new(base, NodeKind::Text(text))),
        );
        page.roots = vec![NodeId::new(2), NodeId::new(3)];
        page
    }

    fn theme() -> PageTheme {
        PageTheme {
            id: "test".to_owned(),
            version: 1,
            variant: None,
            colors: [
                (ColorRole::Canvas, rgb(0.1, 0.1, 0.1)),
                (ColorRole::Accent1, rgb(0.0, 1.0, 0.0)),
                (ColorRole::TextPrimary, rgb(1.0, 1.0, 1.0)),
            ]
            .into_iter()
            .collect(),
            fonts: [(TextRole::Title, "Anton".to_owned())]
                .into_iter()
                .collect(),
        }
    }

    // CA-01, CA-02: a theme shows each linked paint in the colour of its
    // role, three paints of the same red in three colours; what is not
    // linked, and the links themselves, stay.
    #[test]
    fn s136_07_a_page_is_shown_as_its_theme_says() {
        let mut page = page();
        assert!(page.themed().is_none(), "no theme, the page as it is");
        page.theme = Some(theme());
        let shown = page.themed().expect("shown");
        assert_eq!(
            shown.background,
            Some(PageBackground::Solid(rgb(0.1, 0.1, 0.1)))
        );
        let shape = shown.node(NodeId::new(2)).expect("shape");
        assert_eq!(PaintSlot::Fill.color(shape), Some(rgb(0.0, 1.0, 0.0)));
        let NodeKind::Text(text) = &shown.node(NodeId::new(3)).expect("text").kind else {
            panic!("a text");
        };
        let spans = &text.content.paragraphs[0].spans;
        assert_eq!(spans[0].style.color, rgb(1.0, 1.0, 1.0));
        assert_eq!(spans[0].style.font, "Anton");
        assert_eq!(spans[1].style.color, color(BLUE), "the other letters");
        assert_eq!(spans[1].style.font, "Inter");
        // Nothing but colours and families differs.
        assert_eq!(shown.theme, page.theme);
        assert_eq!(
            shape.base.theme,
            page.node(NodeId::new(2)).expect("s").base.theme
        );
        assert_eq!(shown.roots, page.roots);
        // A role the table lacks leaves the paint as it is.
        page.theme = Some(PageTheme::default());
        assert!(page.themed().is_none());
    }

    // §3.1: a colour or a family set by hand is kept: the link holds only
    // while the paint is what it was linked with.
    #[test]
    fn s136_08_a_colour_set_by_hand_is_kept() {
        let mut page = page();
        page.theme = Some(theme());
        let shape = Arc::make_mut(page.nodes.get_mut(&NodeId::new(2)).expect("shape"));
        PaintSlot::Fill.set_color(shape, color(BLUE));
        page.background = Some(PageBackground::Solid(color(BLUE)));
        let text = Arc::make_mut(page.nodes.get_mut(&NodeId::new(3)).expect("text"));
        set_text_family(text, "Poppins");
        let shown = page.themed().expect("the letters still follow");
        assert_eq!(shown.background, Some(PageBackground::Solid(color(BLUE))));
        let shape = shown.node(NodeId::new(2)).expect("shape");
        assert_eq!(PaintSlot::Fill.color(shape), Some(color(BLUE)));
        let text = shown.node(NodeId::new(3)).expect("text");
        assert_eq!(text_family(text), Some("Poppins"));
        assert_eq!(PaintSlot::Text.color(text), Some(rgb(1.0, 1.0, 1.0)));
    }

    // S154-03: a page without a background is white, and its white follows
    // the theme as a solid one does.
    #[test]
    fn s154_03_the_white_of_a_page_follows_the_theme() {
        let mut page = page();
        page.background = None;
        page.theme = Some(theme());
        page.ground_link = None;
        assert_eq!(page.themed().expect("the letters").background, None);
        page.ground_link = Some(PAPER);
        let canvas = theme().colors[&ColorRole::Canvas];
        let shown = page.themed().expect("a theme");
        assert_eq!(shown.background, Some(PageBackground::Solid(canvas)));
        // Linked with another colour, taken away by hand.
        page.ground_link = Some(color(RED));
        assert_eq!(page.themed().expect("the letters").background, None);
    }

    // RF-12, CA-14: the theme and the links are written with the design
    // and read back the same; a design without them is written as before.
    #[test]
    fn s136_09_themes_are_saved_with_the_design() {
        let mut page = page();
        page.theme = Some(theme());
        let doc = Document::from_parts(10, Dpi::new(96), vec![Arc::new(page)]).expect("valid");
        let json = doc.to_json().expect("json");
        assert!(json.contains("\"ground_link\"") && json.contains("\"accent1\""));
        let back = Document::from_json(json.as_bytes()).expect("reads");
        assert_eq!(back.pages(), doc.pages());
        let shown = Arc::new(back).themed();
        let shape = shown.pages()[0].node(NodeId::new(2)).expect("shape");
        assert_eq!(PaintSlot::Fill.color(shape), Some(rgb(0.0, 1.0, 0.0)));
        // Without a theme or links nothing new is written.
        let size = PageSize {
            width: Length::new(100.0, Unit::Px),
            height: Length::new(100.0, Unit::Px),
        };
        let plain = Page::new(PageId::new(1), String::new(), size);
        let doc =
            Arc::new(Document::from_parts(2, Dpi::new(96), vec![Arc::new(plain)]).expect("ok"));
        let json = doc.to_json().expect("json");
        assert!(!json.contains("theme") && !json.contains("ground_link"));
        assert!(Arc::ptr_eq(&doc.themed(), &doc), "the same document");
    }
}
