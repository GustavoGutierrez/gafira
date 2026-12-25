//! A text on a path (spec 171): put on a drawn line or round a shape, its
//! box kept round both, and taken off again.

use gafira_doc::msg::MessageKey;
use gafira_doc::{
    Node, NodeId, NodeKind, Page, Placement, ShapeGeometry, ShapeNode, SpanStyle, TextAlign,
    TextNode, TextPath, TextSizing,
};
use gafira_edit::{
    Command, InsertNodes, NodeSpec, Property, RemoveNodes, SetProperty, Transaction,
};
use gafira_pathops::PathWalk;
use gafira_pathops::vector::{is_closed, subpaths};
use kurbo::{BezPath, Point, Rect, Shape as _};

use super::{Source, VectorOp, letters, local};
use crate::{canvas, group, pen};

/// What a text can be put on, in page px.
struct Guide {
    node: NodeId,
    path: BezPath,
    /// The element itself, when it only shows as a line: it becomes the
    /// path of the text. Any other stays, with the text round it.
    line: Option<gafira_doc::ShapeStroke>,
    replaced: bool,
}

/// How far from a shape that stays its text is put, in hundredths of the
/// size of the letters.
const AWAY: f64 = 15.0;

/// How many points of a contour are looked at to find its top.
const LOOKS: usize = 360;

fn guide(page: &Page, id: NodeId) -> Option<Guide> {
    let node = page.node(id)?;
    if node.base.locked {
        return None;
    }
    let placement = node.base.placement;
    let on_page = |shape: &ShapeNode| placement.to_transform() * local(shape, &placement);
    let (path, line, replaced) = match &node.kind {
        NodeKind::Shape(shape) if shape.effect.is_none() && shape.formula.is_none() => {
            let hollow = shape.fill.is_none()
                && shape.gradient.is_none()
                && shape.pattern.is_none()
                && shape.text.is_none();
            let path = on_page(shape);
            let alone = subpaths(&path).len() == 1;
            (path, shape.stroke, hollow && alone)
        }
        NodeKind::Frame(frame) => {
            let mut shape = ShapeNode::new(frame.clip_shape.clone());
            shape.corner_radius = frame.corner_radius;
            (on_page(&shape), None, false)
        }
        NodeKind::Line(_) => {
            let source = Source::of(page, id, VectorOp::Outline).ok()?;
            (source.path, source.shape.stroke, true)
        }
        _ => return None,
    };
    PathWalk::new(&path)?;
    let path = longest(&path)?;
    Some(Guide {
        node: id,
        path: readable(path),
        line: line.filter(|_| replaced),
        replaced,
    })
}

fn longest(path: &BezPath) -> Option<BezPath> {
    subpaths(path)
        .into_iter()
        .filter_map(|one| Some((PathWalk::new(&one)?.length(), one)))
        .reduce(|a, b| if b.0 > a.0 { b } else { a })
        .map(|(_, one)| one)
}

/// `path` run so that a text on it reads from left to right, and round the
/// outside when it is closed.
fn readable(path: BezPath) -> BezPath {
    let ends = path
        .segments()
        .next()
        .map(|s| kurbo::ParamCurve::eval(&s, 0.0))
        .zip(
            path.segments()
                .last()
                .map(|s| kurbo::ParamCurve::eval(&s, 1.0)),
        );
    let turn = if is_closed(&path) {
        path.area() < 0.0
    } else {
        ends.is_some_and(|(a, b)| b.x < a.x - 1e-6)
    };
    if turn { path.reverse_subpaths() } else { path }
}

/// Whether the contour a text follows goes round.
pub(crate) fn closed(path: &BezPath) -> bool {
    PathWalk::new(path).is_some_and(|walk| walk.is_closed())
}

/// How far along `path` a centred text rests at its top, or at its bottom
/// when it runs the other way; 0 on an open one.
pub(crate) fn resting(path: &BezPath, flip: bool) -> f64 {
    let turned = if flip {
        path.reverse_subpaths()
    } else {
        path.clone()
    };
    let Some(walk) = PathWalk::new(&turned).filter(PathWalk::is_closed) else {
        return 0.0;
    };
    let height = |share: f64| {
        let y = walk.at(share * walk.length()).y;
        if flip { -y } else { y }
    };
    let shares = (0..LOOKS).map(|k| k as f64 / LOOKS as f64);
    let least = shares.clone().map(height).fold(f64::INFINITY, f64::min);
    // The middle of a flat top, not its first corner.
    let near = path.bounding_box().height().max(1.0) * 1e-3;
    let top: Vec<f64> = shares.filter(|s| height(*s) <= least + near).collect();
    let first = top.first().copied().unwrap_or(0.0);
    // A top across the start of the contour comes in two pieces.
    let gap = top
        .windows(2)
        .find(|w| w[1] - w[0] > 1.5 / LOOKS as f64)
        .map(|w| w[1]);
    let last = top.last().copied().unwrap_or(first);
    let middle = match gap {
        Some(again) if first == 0.0 => {
            let before = top[top.partition_point(|s| *s < again) - 1];
            (again - 1.0 + before) / 2.0
        }
        Some(_) => first,
        None => (first + last) / 2.0,
    };
    // The middle of the text is already half way.
    let shift = middle - 0.5;
    shift - shift.round()
}

/// The box round the path and the letters of `text`, and the path in it,
/// with both where they were on the page; `None` when it is that box now or
/// there is nothing to draw.
pub(crate) fn fitted(text: &TextNode, placement: &Placement) -> Option<(Placement, TextPath)> {
    let follows = text.path.as_deref()?;
    let own = pen::local_path(&follows.path, placement);
    let mut around = own.bounding_box();
    if let Some(line) = follows.shown() {
        around = around.inflate(line.width / 2.0, line.width / 2.0);
    }
    let size = (placement.w, placement.h);
    if let Some((letters, ..)) = gafira_render::text_outline(text, size, canvas::text_fonts()) {
        around = around.union(letters.bounding_box());
    }
    let now = Rect::new(0.0, 0.0, placement.w, placement.h);
    let far = [
        around.x0 - now.x0,
        around.y0 - now.y0,
        around.x1 - now.x1,
        around.y1 - now.y1,
    ];
    if !around.is_finite() || far.iter().all(|d| d.abs() <= 0.5) {
        return None;
    }
    let (placement, path) = pen::reshape_in(placement, &own, around)?;
    let follows = TextPath {
        path,
        ..follows.clone()
    };
    Some((placement, follows))
}

/// `text` following `guide`, in the box round both.
fn follow(mut text: TextNode, guide: &Guide) -> Option<(Placement, TextNode)> {
    let ((x, y, w, h), unit) = pen::to_shape(&guide.path)?;
    let mut placement = Placement::new(x, y, w, h);
    let mut follows = TextPath::new(unit);
    follows.shift = resting(&guide.path, false);
    follows.line = guide.line;
    if !guide.replaced {
        // Off the edge of what stays under it.
        follows.lift = AWAY;
    }
    text.path = Some(Box::new(follows));
    text.curve = 0.0;
    text.align = TextAlign::Center;
    text.sizing = TextSizing::Fixed;
    if let Some((around, follows)) = fitted(&text, &placement) {
        placement = around;
        text.path = Some(Box::new(follows));
    }
    Some((placement, text))
}

/// The line or shape and, when there is one, the text among `nodes`.
fn pair(page: &Page, nodes: &[NodeId]) -> Option<(NodeId, Option<NodeId>)> {
    if page.locked {
        return None;
    }
    let is_text = |id: NodeId| {
        page.node(id)
            .is_some_and(|n| matches!(&n.kind, NodeKind::Text(_)) && !n.base.locked)
    };
    match *nodes {
        [one] if !is_text(one) => Some((one, None)),
        [a, b] if is_text(a) && !is_text(b) => Some((b, Some(a))),
        [a, b] if is_text(b) && !is_text(a) => Some((a, Some(b))),
        _ => None,
    }
}

/// Whether a text can be put on what is selected.
pub(crate) fn can_attach(page: &Page, nodes: &[NodeId]) -> bool {
    pair(page, nodes).is_some_and(|(on, _)| guide(page, on).is_some())
        && group::siblings(page, nodes).is_some()
}

/// What puts a text on the line or round the shape among `nodes`: the text
/// among them, or a new one of `words` in `style`, as large as the path
/// allows. With the element to go on with and whether it is new.
pub(crate) fn attach(
    page: &Page,
    nodes: &[NodeId],
    next: u64,
    (words, style): (&str, &SpanStyle),
) -> Option<(Box<dyn Command>, NodeId, bool)> {
    let (on, written) = pair(page, nodes)?;
    let guide = guide(page, on)?;
    let mut commands: Vec<Box<dyn Command>> = Vec::new();
    let id = if let Some(id) = written {
        let NodeKind::Text(text) = &page.node(id)?.kind else {
            return None;
        };
        let (placement, made) = follow(text.clone(), &guide)?;
        for property in [
            Property::TextCurve(0.0),
            Property::TextAlign(made.align),
            Property::TextSizing(made.sizing),
            Property::TextPath(placement, made.path),
        ] {
            commands.push(Box::new(SetProperty::new(
                page.id,
                vec![id],
                property,
                None,
            )));
        }
        id
    } else {
        let mut style = style.clone();
        let long = PathWalk::new(&guide.path)?.length();
        let letters = words.chars().count().max(1) as f64;
        // A letter is about half as wide as it is tall. Round a ring the
        // words take its upper part.
        let part = if closed(&guide.path) { 0.4 } else { 0.6 };
        style.size = (part * long / (0.55 * letters)).clamp(14.0, 72.0).round();
        let text = TextNode::plain(words, &style);
        let (placement, made) = follow(text, &guide)?;
        let (parent, list) = group::siblings(page, &[on])?;
        let at = list.iter().position(|other| *other == on)? + 1;
        let spec = NodeSpec::new(NodeKind::Text(made), placement);
        commands.push(Box::new(InsertNodes::new(page.id, parent, at, vec![spec])));
        NodeId::new(next)
    };
    if guide.replaced {
        commands.extend(letters::reconnect(page, guide.node, id));
        commands.push(Box::new(RemoveNodes::new(page.id, vec![guide.node])));
    }
    let command = Transaction::new(MessageKey("textpath.add"), commands);
    Some((Box::new(command), id, written.is_none()))
}

/// What takes the text `node` off its path: a straight text in the same
/// place and, under it, the line it had.
pub(crate) fn detach(page: &Page, node: &Node) -> Option<Box<dyn Command>> {
    let NodeKind::Text(text) = &node.kind else {
        return None;
    };
    let follows = text.path.as_deref()?;
    let id = node.base.id;
    let placement = node.base.placement;
    let mut straight = text.clone();
    straight.path = None;
    let size = text.content.first_style()?.size;
    let w = canvas::natural_width(&straight).unwrap_or(size);
    let h = canvas::curved_height(&straight, w, size * 1.4).unwrap_or(size * 1.4);
    let centre = placement.to_transform() * Point::new(placement.w / 2.0, placement.h / 2.0);
    let mut at = placement;
    (at.w, at.h) = (w, h);
    (at.x, at.y) = (centre.x - w / 2.0, centre.y - h / 2.0);
    let set = |property| {
        Box::new(SetProperty::new(page.id, vec![id], property, None)) as Box<dyn Command>
    };
    let mut commands = vec![
        set(Property::TextPath(at, None)),
        set(Property::TextSizing(TextSizing::AutoWidth)),
    ];
    if let Some(line) = follows.line {
        let own = pen::local_path(&follows.path, &placement);
        let (at, path) = pen::reshape(&placement, &own)?;
        let mut shape = ShapeNode::new(ShapeGeometry::Path(path));
        shape.stroke = Some(line);
        let (parent, list) = group::siblings(page, &[id])?;
        let below = list.iter().position(|other| *other == id)?;
        let spec = NodeSpec::new(NodeKind::Shape(shape), at);
        commands.push(Box::new(InsertNodes::new(
            page.id,
            parent,
            below,
            vec![spec],
        )));
    }
    Some(Box::new(Transaction::new(
        MessageKey("textpath.detach"),
        commands,
    )))
}

/// `document` with every text on a path as shapes, for a format that has no
/// such text; `None` when it has none or they cannot be made.
pub(crate) fn as_shapes(document: &gafira_doc::Document) -> Option<gafira_doc::Document> {
    let of = |page: &Page| -> Vec<NodeId> {
        page.nodes
            .iter()
            .filter(|(_, n)| {
                matches!(&n.kind, NodeKind::Text(t)
                    if t.path.is_some() && !t.content.plain_text().trim().is_empty())
            })
            .map(|(id, _)| *id)
            .collect()
    };
    if document.pages().iter().all(|page| of(page).is_empty()) {
        return None;
    }
    let mut history = gafira_edit::History::new(document.clone()).ok()?;
    for at in 0..document.pages().len() {
        for id in of(&document.pages()[at]) {
            let now = history.document().clone();
            let page = &now.pages()[at];
            // A lock is about editing, not about what goes out.
            let mut open = page.as_ref().clone();
            open.locked = false;
            for node in open.nodes.values_mut() {
                std::sync::Arc::make_mut(node).base.locked = false;
            }
            let Ok(plan) = super::plan(&open, &[id], VectorOp::Letters) else {
                continue;
            };
            let (command, _) = plan.command(&open, now.next_id())?;
            history.execute(command, std::time::Duration::ZERO).ok()?;
        }
    }
    Some(history.document().as_ref().clone())
}
