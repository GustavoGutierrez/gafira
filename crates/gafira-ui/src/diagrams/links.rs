//! What of a diagram follows the theme of its page (spec 154): every paint
//! is linked to the role of what it is for (spec 136), never recoloured.
//!
//! A board that carries other shapes is a surface; a white card is the
//! ground; the other colours take the two accents in turn. Words follow
//! what they sit on, so they read in every theme. The bands of a gauge stay
//! as they are, and so do the words on them: their colours say something.

use gafira_color::{Color, ColorSpaceId};
use gafira_doc::{
    ColorLink, ColorRole, GaugeRole, NodeId, NodeKind, Page, PaintSlot, Placement, ShapeGeometry,
    ThemeLinks,
};
use gafira_edit::NodeSpec;
use kurbo::Shape as _;

/// What there is under a paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ground {
    Role(ColorRole),
    /// A colour that follows no theme.
    Fixed,
}

fn rgb(color: Color) -> [f32; 3] {
    match color.convert(ColorSpaceId::Srgb) {
        Color::Srgb(c) => [c.r, c.g, c.b],
        _ => [0.0; 3],
    }
}

/// How far a colour is from a grey.
fn vivid(color: Color) -> bool {
    let c = rgb(color);
    let (low, high) = c
        .iter()
        .fold((1.0f32, 0.0f32), |(l, h), v| (l.min(*v), h.max(*v)));
    high - low > 0.12
}

fn light(color: Color) -> f32 {
    let [r, g, b] = rgb(color);
    0.299 * r + 0.587 * g + 0.114 * b
}

/// The accents, by the colours that take them: each new colour takes the
/// next one, in turn.
#[derive(Default)]
struct Accents(Vec<Color>);

impl Accents {
    fn of(&mut self, color: Color) -> ColorRole {
        let at = self.0.iter().position(|c| *c == color).unwrap_or_else(|| {
            self.0.push(color);
            self.0.len() - 1
        });
        if at % 2 == 0 {
            ColorRole::Accent1
        } else {
            ColorRole::Accent2
        }
    }
}

fn words_on(ground: Ground) -> Option<ColorRole> {
    match ground {
        Ground::Fixed => None,
        Ground::Role(ColorRole::Surface) => Some(ColorRole::TextOnSurface),
        Ground::Role(ColorRole::Accent1) => Some(ColorRole::TextOnAccent1),
        Ground::Role(ColorRole::Accent2) => Some(ColorRole::TextOnAccent2),
        Ground::Role(_) => Some(ColorRole::TextPrimary),
    }
}

/// A part, as the rules read it.
struct Part<'a> {
    kind: &'a NodeKind,
    at: Placement,
    opacity: f32,
}

fn middle(p: &Placement) -> (f64, f64) {
    (p.x + p.w / 2.0, p.y + p.h / 2.0)
}

fn within(p: &Placement, (x, y): (f64, f64)) -> bool {
    x > p.x && x < p.x + p.w && y > p.y && y < p.y + p.h
}

impl Part<'_> {
    /// Whether its shape is under the point, not only its box: the middle of
    /// a ring is not on the ring.
    fn covers(&self, point: (f64, f64)) -> bool {
        if !within(&self.at, point) {
            return false;
        }
        let NodeKind::Shape(shape) = self.kind else {
            return false;
        };
        let local = kurbo::Point::new(point.0 - self.at.x, point.1 - self.at.y);
        match &shape.geometry {
            ShapeGeometry::Path(path) => {
                crate::shapes::bez(path, self.at.w, self.at.h).winding(local) != 0
            }
            ShapeGeometry::Ellipse => {
                let half = (self.at.w / 2.0, self.at.h / 2.0);
                ((local.x - half.0) / half.0).powi(2) + ((local.y - half.1) / half.1).powi(2) < 1.0
            }
            ShapeGeometry::Rect => true,
        }
    }
}

/// The links of every part, in the order of `parts`, back to front.
fn links(parts: &[Part]) -> Vec<ThemeLinks> {
    let fill = |part: &Part| match part.kind {
        NodeKind::Shape(shape) if shape.gradient.is_none() => shape.fill,
        _ => None,
    };
    let banded = |part: &Part| {
        matches!(part.kind, NodeKind::Shape(shape)
            if shape.gauge.as_ref().is_some_and(|g| g.role == GaugeRole::Band))
    };
    let mut accents = Accents::default();
    let mut grounds: Vec<Option<Ground>> = Vec::with_capacity(parts.len());
    // The topmost thing under a point, of the parts before `end`.
    let under = |grounds: &[Option<Ground>], point: (f64, f64)| {
        grounds
            .iter()
            .zip(parts)
            .rev()
            .find_map(|(ground, part)| ground.filter(|_| part.covers(point)))
            .unwrap_or(Ground::Role(ColorRole::Canvas))
    };
    for (i, part) in parts.iter().enumerate() {
        let NodeKind::Shape(shape) = part.kind else {
            grounds.push(None);
            continue;
        };
        if shape.gradient.is_some() || banded(part) {
            grounds.push(Some(Ground::Fixed));
            continue;
        }
        let Some(color) = shape.fill else {
            grounds.push(None);
            continue;
        };
        let holds = parts[i + 1..]
            .iter()
            .filter(|other| matches!(other.kind, NodeKind::Shape(_)))
            .filter(|other| {
                other.at.w * other.at.h < 0.5 * part.at.w * part.at.h
                    && within(&part.at, middle(&other.at))
            })
            .count();
        let rest = shape
            .gauge
            .as_ref()
            .is_some_and(|g| g.role == GaugeRole::Rest);
        let role = if rest {
            // The track of a dial is quiet: the other of the two grounds.
            match under(&grounds, middle(&part.at)) {
                Ground::Role(ColorRole::Surface) => ColorRole::Canvas,
                _ => ColorRole::Surface,
            }
        } else if holds >= 2 && shape.gauge.is_none() && part.opacity >= 1.0 {
            ColorRole::Surface
        } else if (vivid(color) && light(color) < 0.85) || light(color) < 0.45 {
            accents.of(color)
        } else if light(color) > 0.97 {
            ColorRole::Canvas
        } else {
            ColorRole::Surface
        };
        grounds.push(Some(Ground::Role(role)));
    }
    parts
        .iter()
        .enumerate()
        .map(|(i, part)| {
            let mut out = ThemeLinks::default();
            let mut link = |slot, role: Option<ColorRole>, at: Option<Color>| {
                if let (Some(role), Some(at)) = (role, at) {
                    out.colors.push(ColorLink { slot, role, at });
                }
            };
            let below = under(&grounds[..i], middle(&part.at));
            // A line on the ground or on a board: the ink of its place, or
            // the accent of its colour on the ground.
            let mut drawn = |color: Color, below: Ground| match below {
                Ground::Fixed => None,
                Ground::Role(ColorRole::Canvas) if vivid(color) => Some(accents.of(color)),
                Ground::Role(ColorRole::Canvas) if light(color) > 0.6 => Some(ColorRole::Border),
                _ => words_on(below),
            };
            let ink = |text: &gafira_doc::RichText| text.first_style().map(|s| s.color);
            match part.kind {
                NodeKind::Shape(shape) => {
                    let own = grounds[i];
                    if let Some(Ground::Role(role)) = own {
                        link(PaintSlot::Fill, Some(role), fill(part));
                    }
                    if let Some(stroke) = shape.stroke.filter(|_| shape.stroke_gradient.is_none())
                        && own != Some(Ground::Fixed)
                    {
                        link(
                            PaintSlot::Stroke,
                            drawn(stroke.color, below),
                            Some(stroke.color),
                        );
                    }
                    if let Some(text) = &shape.text {
                        // Seen through, a shape is as much what is under it.
                        let on = own.filter(|_| part.opacity >= 1.0).unwrap_or(below);
                        link(PaintSlot::InnerText, words_on(on), ink(&text.content));
                    }
                }
                NodeKind::Text(text) if text.gradient.is_none() => {
                    // Over shapes seen through, the ground is under them.
                    let below = (0..i)
                        .rev()
                        .find_map(|k| {
                            grounds[k].filter(|_| {
                                parts[k].opacity >= 1.0 && parts[k].covers(middle(&part.at))
                            })
                        })
                        .unwrap_or(Ground::Role(ColorRole::Canvas));
                    link(PaintSlot::Text, words_on(below), ink(&text.content));
                }
                NodeKind::Line(line) => {
                    if line.stroke_gradient.is_none() {
                        link(PaintSlot::Line, drawn(line.color, below), Some(line.color));
                    }
                    if let Some(label) = &line.label {
                        link(PaintSlot::InnerText, words_on(below), ink(&label.content));
                    }
                }
                _ => {}
            }
            out
        })
        .collect()
}

/// Links the parts of a diagram that is about to be inserted. One that
/// brings links of its own keeps them.
pub(crate) fn link(group: &mut NodeSpec) {
    fn each<'a>(spec: &'a NodeSpec, out: &mut Vec<Part<'a>>) {
        out.push(Part {
            kind: &spec.kind,
            at: spec.placement,
            opacity: spec.opacity,
        });
        spec.children.iter().for_each(|child| each(child, out));
    }
    fn write(spec: &mut NodeSpec, links: &mut impl Iterator<Item = ThemeLinks>) {
        if let Some(found) = links.next() {
            spec.theme = found;
        }
        for child in &mut spec.children {
            write(child, links);
        }
    }
    fn linked(spec: &NodeSpec) -> bool {
        !spec.theme.is_empty() || spec.children.iter().any(linked)
    }
    if linked(group) {
        return;
    }
    let mut parts = Vec::new();
    each(group, &mut parts);
    let mut found = links(&parts).into_iter();
    write(group, &mut found);
}

/// The diagram `group` in its own colours, following no role.
pub(crate) fn unlink(group: &mut NodeSpec) {
    group.theme = ThemeLinks::default();
    group.children.iter_mut().for_each(unlink);
}

/// The nodes below `root`, itself included, back to front.
pub(crate) fn below(page: &Page, root: NodeId) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if out.len() > page.nodes.len() {
            break;
        }
        if let Some(node) = page.node(id) {
            out.push(id);
            stack.extend(node.children.iter().rev());
        }
    }
    out
}

/// Whether anything below `root` follows the theme.
pub(crate) fn follows(page: &Page, root: NodeId) -> bool {
    below(page, root)
        .into_iter()
        .filter_map(|id| page.node(id))
        .any(|node| !node.base.theme.is_empty())
}

/// The links that make what is below `root` follow the theme, or, with `on`
/// off, that make it keep its own colours. `page` is the page as it is
/// stored, not as its theme shows it.
pub(crate) fn follow(page: &Page, root: NodeId, on: bool) -> Vec<(NodeId, ThemeLinks)> {
    let ids = below(page, root);
    let nodes: Vec<_> = ids.iter().filter_map(|id| page.node(*id)).collect();
    let parts: Vec<Part> = nodes
        .iter()
        .map(|node| Part {
            kind: &node.kind,
            at: node.base.placement,
            opacity: node.base.opacity,
        })
        .collect();
    let made = if on {
        links(&parts)
    } else {
        vec![ThemeLinks::default(); parts.len()]
    };
    ids.into_iter()
        .zip(made)
        .filter(|(id, links)| page.node(*id).is_some_and(|n| n.base.theme != *links))
        .collect()
}

/// Whether what is below `root` is a diagram: shapes joined by connectors,
/// or a gauge.
pub(crate) fn is_diagram(page: &Page, root: NodeId) -> bool {
    below(page, root)
        .into_iter()
        .filter_map(|id| page.node(id))
        .any(|node| match &node.kind {
            NodeKind::Line(line) => line.start.attached.is_some() && line.end.attached.is_some(),
            NodeKind::Shape(shape) => shape.gauge.is_some(),
            _ => false,
        })
}
