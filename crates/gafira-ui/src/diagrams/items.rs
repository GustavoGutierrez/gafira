//! The items of a list (spec 177): one more, or one less, of a block that
//! repeats down, across or in lines.
//!
//! A list is not marked in the document: it is a group whose last parts are
//! the same block at even distances. One whose blocks were moved apart or
//! changed is a drawing like any other, and is left alone.

use std::sync::Arc;

use gafira_doc::msg::MessageKey;
use gafira_doc::{Node, NodeId, NodeKind, Page, Placement, ShapeText, TextNode};
use gafira_edit::Command;

use super::steps::{Diagram, difference};
use crate::group;

/// The words of a new item: its title and what it says.
pub(crate) type Said<'a> = (&'a str, &'a str);

/// A list: the parts of each item, and how they lie.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct List {
    items: Vec<Vec<NodeId>>,
    /// Items of a line.
    across: usize,
    /// From an item to the next one of its line, and from a line to the next.
    step: (f64, f64),
}

fn middle(p: &Placement) -> (f64, f64) {
    (p.x + p.w / 2.0, p.y + p.h / 2.0)
}

fn close(a: f64, b: f64, slack: f64) -> bool {
    (a - b).abs() <= slack
}

/// Whether two parts are the same one of two items: words may differ, and
/// take one line or two.
fn alike(a: &Node, b: &Node) -> bool {
    let (p, q) = (&a.base.placement, &b.base.placement);
    let slack = 0.02 * p.w.max(p.h);
    match (&a.kind, &b.kind) {
        (NodeKind::Text(_), NodeKind::Text(_)) => close(p.w, q.w, slack),
        // The longer side: an icon may be wide and the next one tall.
        (NodeKind::Shape(s), NodeKind::Shape(t)) => {
            s.gauge.is_none()
                && t.gauge.is_none()
                && (s.text.is_some() == t.text.is_some())
                && close(p.w.max(p.h), q.w.max(q.h), slack)
        }
        _ => false,
    }
}

impl List {
    /// The list the group `root` is, if it is one.
    pub(super) fn of(page: &Page, root: NodeId) -> Option<Self> {
        let group = page.node(root)?;
        if !matches!(group.kind, NodeKind::Group(_)) {
            return None;
        }
        let parts: Vec<(NodeId, &Node)> = group
            .children
            .iter()
            .map(|id| page.node(*id).map(|node| (*id, node)))
            .collect::<Option<_>>()?;
        let turned = |p: &Placement| p.rotation_deg != 0.0 || p.skew != 0.0;
        if turned(&group.base.placement) || parts.iter().any(|(_, n)| turned(&n.base.placement)) {
            return None;
        }
        (2..=parts.len() / 2).find_map(|size| Self::every(&parts, size))
    }

    /// The list of items of `size` parts at the end of `parts`; what is
    /// before them, such as a heading, is less than an item.
    fn every(parts: &[(NodeId, &Node)], size: usize) -> Option<Self> {
        let items: Vec<&[(NodeId, &Node)]> = parts[parts.len() % size..].chunks(size).collect();
        let first = items[0];
        let at = |item: &[(NodeId, &Node)]| middle(&item[0].1.base.placement);
        let (x0, y0) = at(first);
        let whole = first
            .iter()
            .map(|(_, n)| n.base.placement.w.max(n.base.placement.h))
            .fold(0.0, f64::max);
        let slack = 0.02 * whole;
        for item in &items[1..] {
            let (dx, dy) = (at(item).0 - x0, at(item).1 - y0);
            for ((_, a), (_, b)) in first.iter().zip(*item) {
                let (p, q) = (&a.base.placement, &b.base.placement);
                let down = if matches!(a.kind, NodeKind::Text(_)) {
                    p.h.max(q.h)
                } else {
                    slack
                };
                if !alike(a, b)
                    || !close(middle(q).0 - middle(p).0, dx, slack)
                    || !close(middle(q).1 - middle(p).1, dy, down)
                {
                    return None;
                }
            }
        }
        let line = items.iter().take_while(|i| close(at(i).1, y0, slack));
        let across = line.count();
        let step = (
            if across > 1 { at(items[1]).0 - x0 } else { 0.0 },
            if across < items.len() {
                at(items[across]).1 - y0
            } else {
                0.0
            },
        );
        let even = items.iter().enumerate().all(|(i, item)| {
            let (x, y) = at(item);
            close(x, x0 + step.0 * (i % across) as f64, slack)
                && close(y, y0 + step.1 * (i / across) as f64, slack)
        });
        let apart = (across == 1 || step.0 > slack) && (across == items.len() || step.1 > slack);
        (even && apart).then(|| Self {
            items: items
                .iter()
                .map(|item| item.iter().map(|(id, _)| *id).collect())
                .collect(),
            across,
            step,
        })
    }

    pub(super) fn len(&self) -> usize {
        self.items.len()
    }

    /// The item a new one looks like: the one after the last that has the
    /// colours of the last one, so the colours go on in turn; or the first.
    fn model(&self, page: &Page) -> usize {
        let paint = |item: &[NodeId]| -> Vec<_> {
            item.iter()
                .filter_map(|id| match &page.node(*id)?.kind {
                    NodeKind::Shape(shape) => Some(shape.fill),
                    _ => None,
                })
                .collect()
        };
        let last = self.len() - 1;
        let of = paint(&self.items[last]);
        (0..last)
            .rev()
            .find(|i| paint(&self.items[*i]) == of)
            .map_or(0, |i| i + 1)
    }
}

/// The number after `said`, written like it («04» → «05»), when it is one.
fn next_number(said: &str) -> Option<String> {
    let digits = said.trim();
    let number: u32 = digits.parse().ok()?;
    Some(format!(
        "{:0width$}",
        number.checked_add(1)?,
        width = digits.len()
    ))
}

fn said(node: &Node) -> Option<String> {
    match &node.kind {
        NodeKind::Shape(shape) => shape.text.as_ref().map(|t| t.content.plain_text()),
        NodeKind::Text(text) => Some(text.content.plain_text()),
        _ => None,
    }
}

/// `node` with `words` in the style it has; loose words keep their middle.
fn say(node: &mut Node, words: &str) {
    match &mut node.kind {
        NodeKind::Shape(shape) => {
            if let Some(text) = &mut shape.text
                && let Some(style) = text.content.first_style()
            {
                text.content = ShapeText::plain(words, style).content;
            }
        }
        NodeKind::Text(text) => {
            if let Some(style) = text.content.first_style() {
                text.content = TextNode::plain(words, style).content;
            }
            let p = &mut node.base.placement;
            let fonts = crate::canvas::text_fonts();
            if let Some((_, _, h)) = gafira_render::text_outline(text, (p.w, 1.0), fonts) {
                p.y += (p.h - h) / 2.0;
                p.h = h;
            }
        }
        _ => {}
    }
}

/// How many items the list `root` has; none when it is not a list.
pub(crate) fn count(page: &Page, root: NodeId) -> Option<usize> {
    List::of(page, root).map(|list| list.len())
}

/// The page with one item more at the end of the list `root`, or without the
/// last one, on a page of `size`; and what went.
pub(super) fn changed(
    page: &Page,
    root: NodeId,
    more: bool,
    (size, next, words): ((f64, f64), u64, Said),
) -> Option<(Page, Vec<NodeId>)> {
    let list = List::of(page, root)?;
    let mut diagram = Diagram::loose(page, root, next)?;
    let last = list.items.last()?;
    if !more {
        // With fewer than two there is nothing to tell a list by.
        if list.len() <= 2 {
            return None;
        }
        diagram.drop_parts(last);
        diagram.settle(size);
        return Some((diagram.page, last.clone()));
    }
    let model = list.model(page);
    let place = |n: usize| {
        // A single line goes on; lines fill up and then start another.
        let across = if list.across == list.len() {
            usize::MAX
        } else {
            list.across
        };
        (
            list.step.0 * (n % across) as f64,
            list.step.1 * (n / across) as f64,
        )
    };
    let (from, to) = (place(model), place(list.len()));
    let mut title = true;
    let mut under = *last.last()?;
    for (part, latest) in list.items[model].iter().zip(last) {
        let mut node = page.node(*part)?.clone();
        node.base.placement.x += to.0 - from.0;
        node.base.placement.y += to.1 - from.1;
        if said(&node).is_some_and(|s| !s.is_empty()) {
            let number = page.node(*latest).and_then(said);
            if let Some(number) = number.and_then(|s| next_number(&s)) {
                say(&mut node, &number);
            } else {
                say(&mut node, if title { words.0 } else { words.1 });
                title = false;
            }
        }
        under = diagram.add_copy(node, under);
    }
    diagram.settle(size);
    Some((diagram.page, Vec::new()))
}

/// The one-step command of [`changed`].
pub(crate) fn command(
    page: &Page,
    root: NodeId,
    more: bool,
    around: ((f64, f64), u64, Said),
) -> Option<Box<dyn Command>> {
    let (after, gone) = changed(page, root, more, around)?;
    difference(
        page,
        &after,
        Some(root),
        gone,
        MessageKey("edit.set_property"),
    )
}

impl Diagram {
    /// The parts of the group `root`, without connectors.
    fn loose(page: &Page, root: NodeId, next: u64) -> Option<Self> {
        let units = page.node(root)?.children.clone();
        Some(Self::plain(page.clone(), next, root, units))
    }

    /// Adds a copy of a part above `under`; its id.
    fn add_copy(&mut self, mut node: Node, under: NodeId) -> NodeId {
        let id = NodeId::new(self.next);
        node.base = gafira_doc::ElementBase {
            id,
            name: None,
            data_link: None,
            show_when: None,
            ..node.base
        };
        self.add(node, under);
        id
    }

    fn drop_parts(&mut self, gone: &[NodeId]) {
        let parents = group::parents(&self.page);
        for id in gone {
            if let Some(Some(owner)) = parents.get(id)
                && let Some(owner) = self.page.nodes.get_mut(owner)
            {
                Arc::make_mut(owner).children.retain(|child| child != id);
            }
            self.page.nodes.remove(id);
        }
        self.units.retain(|id| !gone.contains(id));
    }
}
