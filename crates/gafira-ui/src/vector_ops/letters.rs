//! The letters of a text as shapes (spec 170): the outlines the export
//! draws, in the colours and the place they had.

use gafira_color::Color;
use gafira_doc::{
    FinishStack, Gradient, GroupNode, LineNode, Node, NodeId, NodeKind, Page, PaintSlot,
    ShapeGeometry, ShapeNode, ShapePath, TextNode, ThemeLinks,
};
use gafira_edit::{Command, NodeSpec, Property, SetProperty};
use gafira_pathops::{BooleanOp, DEFAULT_TOLERANCE, FillRule, Path};
use gafira_render::TextPiece;
use kurbo::{BezPath, Rect, Shape as _};

use super::{Piece, Reason, Source};
use crate::canvas::text_fonts;

/// The longest name a layer takes from its words, in characters.
const NAME: usize = 40;

/// Letters, or what an effect draws, in one paint.
type Ink = (BezPath, Color, Option<Gradient>);

/// The text `node` as an element to work on. Nothing is laid out here: this
/// runs with every change of the selection.
pub(super) fn source(page: &Page, node: &Node) -> Result<Source, Reason> {
    let mut node = node.clone();
    // The theme of the page may show other letters than the text has. Its
    // colours go on through the links of the shapes.
    let shown = page.theme.as_ref().and_then(|theme| node.themed(theme));
    if let Some(family) = shown.as_ref().and_then(gafira_doc::text_family) {
        gafira_doc::set_text_family(&mut node, family);
    }
    let NodeKind::Text(text) = &node.kind else {
        return Err(Reason::NeedsText);
    };
    if text.content.plain_text().trim().is_empty() {
        return Err(Reason::NoWords);
    }
    let placement = node.base.placement;
    let to_page = placement.to_transform();
    if !(to_page.is_finite() && to_page.determinant().abs() > 1e-9) {
        return Err(Reason::Failed);
    }
    let outline = Rect::new(0.0, 0.0, placement.w, placement.h).to_path(0.1);
    Ok(Source {
        replaced: true,
        placement,
        shape: ShapeNode::new(ShapeGeometry::Rect),
        path: to_page * outline,
        node,
    })
}

/// The shapes that look like the text `source`, back to front.
pub(super) fn shapes(source: &Source) -> Result<Vec<Piece>, Reason> {
    let NodeKind::Text(text) = &source.node.kind else {
        return Err(Reason::NeedsText);
    };
    let base = &source.node.base;
    let to_page = source.placement.to_transform();
    let (levels, shaded) = levels(text, (source.placement.w, source.placement.h))?;
    let soft = gafira_render::text_shadow(text);
    let mut out = Vec::new();
    for (at, inks) in levels.into_iter().enumerate() {
        let mut finish: FinishStack = base.finish.clone();
        if at > 0 {
            // Around the whole, not around each layer.
            finish.shadow = None;
            finish.outline = None;
            finish.reflection = None;
        }
        if at == shaded && finish.shadow.is_none() {
            finish.shadow.clone_from(&soft);
        }
        for (path, color, gradient) in inks {
            let mut theme = ThemeLinks::default();
            for link in &base.theme.colors {
                if link.slot == PaintSlot::Text && link.at == color && gradient.is_none() {
                    let mut link = *link;
                    link.slot = PaintSlot::Fill;
                    theme.colors.push(link);
                }
            }
            let mut painted = source.clone();
            painted.shape.fill = Some(color);
            painted.shape.gradient = gradient;
            for path in fitting(&path) {
                let mut piece = painted.piece(&(to_page * path))?;
                piece.look = Some(Box::new((finish.clone(), theme.clone())));
                out.push(piece);
            }
        }
    }
    if out.is_empty() {
        return Err(Reason::NoWords);
    }
    Ok(out)
}

/// What the text draws in its box, by layers, back to front, and the layer
/// a soft shadow is of.
fn levels(text: &TextNode, size: (f64, f64)) -> Result<(Vec<Vec<Ink>>, usize), Reason> {
    let fonts = text_fonts();
    let (letters, color, _) =
        gafira_render::text_outline(text, size, fonts).ok_or(Reason::Failed)?;
    // What is out of focus comes as pixels, which are not used: a few do.
    let pieces = gafira_render::text_pieces(text, size, fonts, 0.05).ok_or(Reason::Failed)?;
    let ringed = text
        .effects
        .iter()
        .any(|effect| effect.kind == gafira_doc::TextEffectKind::Outline && effect.thickness > 0.0);
    let mut levels: Vec<Vec<Ink>> = Vec::new();
    let mut shaded = 0;
    for piece in pieces {
        match piece {
            TextPiece::Soft { .. } => {}
            TextPiece::Fill { path, color } => levels.push(vec![(path, color, None)]),
            TextPiece::Letters(other) => {
                // The line around the letters is just behind them.
                shaded = levels.len() - usize::from(ringed && !levels.is_empty());
                match other {
                    Some(color) if color.alpha() <= 0.0 => {}
                    Some(color) => levels.push(vec![(letters.clone(), color, None)]),
                    None if text.gradient.is_some() => {
                        levels.push(vec![(letters.clone(), color, text.gradient.clone())]);
                    }
                    None => levels
                        .push(gafira_render::text_parts(text, size, fonts).ok_or(Reason::Failed)?),
                }
            }
        }
    }
    Ok((levels, shaded))
}

/// `path` as silhouettes that fit in a shape each: contours that may touch
/// are joined and never parted, so no letter loses its holes.
fn fitting(path: &BezPath) -> Vec<BezPath> {
    let mut out: Vec<BezPath> = Vec::new();
    for cluster in clusters(path) {
        let one = silhouette(cluster);
        let elements = one.as_bez_path().elements();
        match out.last_mut() {
            Some(last) if last.elements().len() + elements.len() <= ShapePath::MAX_COMMANDS => {
                last.extend(elements.iter().copied());
            }
            _ => out.push(one.as_bez_path().clone()),
        }
    }
    out
}

/// `path` as one silhouette with its holes, or as it is, which looks the
/// same, when it cannot be put together. The boolean library may panic on
/// contours that run along each other, as those of a thick line do; a
/// little coarser, a two-thousandth of its size, most of them pass.
fn silhouette(path: BezPath) -> Path {
    let bounds = path.bounding_box();
    let coarse = bounds.width().min(bounds.height()) / 2000.0;
    let area = Path::new(path, FillRule::NonZero).close_subpaths();
    [DEFAULT_TOLERANCE, coarse.max(10.0 * DEFAULT_TOLERANCE)]
        .into_iter()
        .find_map(|tolerance| {
            let join = || area.boolean_op(&area, BooleanOp::Union, tolerance);
            std::panic::catch_unwind(join).ok()?.ok()
        })
        .filter(|one| !one.is_empty())
        .unwrap_or(area)
}

/// The contours of `path` whose boxes touch, together, in their order.
fn clusters(path: &BezPath) -> Vec<BezPath> {
    let mut found: Vec<(Rect, usize, BezPath)> = Vec::new();
    for (order, contour) in super::subpaths(path).into_iter().enumerate() {
        let mut now = (contour.bounding_box(), order, contour);
        // A box that grew may touch others.
        while let Some(at) = found.iter().position(|(rect, ..)| touch(*rect, now.0)) {
            let (rect, first, mut before) = found.swap_remove(at);
            before.extend(now.2.elements().iter().copied());
            now = (rect.union(now.0), first.min(now.1), before);
        }
        found.push(now);
    }
    found.sort_by_key(|(_, order, _)| *order);
    found.into_iter().map(|(.., path)| path).collect()
}

fn touch(a: Rect, b: Rect) -> bool {
    a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1
}

/// The words of a text, for the name of what it becomes.
pub(super) fn name(node: &Node) -> Option<String> {
    let NodeKind::Text(text) = &node.kind else {
        return None;
    };
    let words = text.content.plain_text();
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let name: String = words.chars().take(NAME).collect();
    Some(name.trim_end().to_owned()).filter(|name| !name.is_empty())
}

/// The shapes of one text in a group.
pub(super) fn together(parts: Vec<NodeSpec>, name: Option<String>) -> NodeSpec {
    let around = parts
        .iter()
        .map(|part| {
            let at = part.placement;
            let own = Rect::new(0.0, 0.0, at.w, at.h).to_path(0.1);
            (at.to_transform() * own).bounding_box()
        })
        .reduce(|all, rect| all.union(rect))
        .unwrap_or_default();
    let at = gafira_doc::Placement::new(around.x0, around.y0, around.width(), around.height());
    NodeSpec {
        name,
        ..NodeSpec::new(NodeKind::Group(GroupNode::default()), at)
    }
    .with_children(parts)
}

/// The lines stuck to `was` stick to `now`.
pub(super) fn reconnect(page: &Page, was: NodeId, now: NodeId) -> Vec<Box<dyn Command>> {
    let moved = |line: &LineNode| {
        let mut line = line.clone();
        let mut any = false;
        for end in [&mut line.start, &mut line.end] {
            if let Some(attached) = end.attached.as_mut().filter(|a| a.node == was) {
                attached.node = now;
                any = true;
            }
        }
        any.then_some(line)
    };
    page.nodes
        .iter()
        .filter_map(|(id, node)| {
            let NodeKind::Line(line) = &node.kind else {
                return None;
            };
            let property = Property::Line(Box::new(moved(line)?));
            let command = SetProperty::new(page.id, vec![*id], property, None);
            Some(Box::new(command) as Box<dyn Command>)
        })
        .collect()
}
