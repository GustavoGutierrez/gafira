//! Steps of a diagram (spec 154): a new shape after another, or beside its
//! branches, joined by a connector, with the rest moved to make room; and a
//! shape taken out, with the ones around it joined and the room closed.
//!
//! Room is made by a cut across the way the diagram runs, at the edge of
//! the shape: what lies past it moves on, and the boards that go under it
//! grow. Two shapes on the same side keep their distance and two on both
//! sides get farther, so nothing comes to overlap.

use std::collections::BTreeSet;
use std::sync::Arc;

use gafira_doc::msg::MessageKey;
use gafira_doc::{
    Attachment, ElementBase, LineCap, LineEnd, LineNode, LineRoute, Node, NodeId, NodeKind, Page,
    Placement, ShapeText,
};
use gafira_edit::{Command, InsertNodes, Property, RemoveNodes, SetProperty, Transaction};
use kurbo::Rect;

use super::sheet;
use crate::group::{self, Change};

/// What is asked of the shape selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// A shape after it.
    Next,
    /// One more shape that comes out of it.
    Branch,
    /// It goes, and what was around it is joined.
    Remove,
}

/// The way a connector leaves a shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Right,
    Left,
    Down,
    Up,
}

impl Way {
    /// The side of the box the point `at` is on.
    fn side([x, y]: [f64; 2]) -> Self {
        let (dx, dy) = (x - 0.5, y - 0.5);
        if dx.abs() > dy.abs() {
            if dx > 0.0 { Self::Right } else { Self::Left }
        } else if dy >= 0.0 {
            Self::Down
        } else {
            Self::Up
        }
    }

    fn back(self) -> Self {
        match self {
            Self::Right => Self::Left,
            Self::Left => Self::Right,
            Self::Down => Self::Up,
            Self::Up => Self::Down,
        }
    }

    /// Its middle, in the unit box.
    fn spot(self) -> [f64; 2] {
        match self {
            Self::Right => sheet::RIGHT,
            Self::Left => sheet::LEFT,
            Self::Down => sheet::BOTTOM,
            Self::Up => sheet::TOP,
        }
    }

    fn across(self) -> bool {
        matches!(self, Self::Right | Self::Left)
    }

    /// Where a box starts and ends along the way.
    fn span(self, b: &Rect) -> (f64, f64) {
        match self {
            Self::Right => (b.x0, b.x1),
            Self::Left => (-b.x1, -b.x0),
            Self::Down => (b.y0, b.y1),
            Self::Up => (-b.y1, -b.y0),
        }
    }

    /// `d` px along the way.
    fn go(self, d: f64) -> (f64, f64) {
        match self {
            Self::Right => (d, 0.0),
            Self::Left => (-d, 0.0),
            Self::Down => (0.0, d),
            Self::Up => (0.0, -d),
        }
    }
}

/// Px within which two edges are the same.
const SLACK: f64 = 0.5;

/// A connector of the diagram.
#[derive(Clone, Copy, Debug)]
struct Join {
    line: NodeId,
    from: Attachment,
    to: Attachment,
}

/// The diagram around a shape: its siblings in the group, or, out of a
/// group, the shapes its connectors reach.
pub(super) struct Diagram {
    pub(super) page: Page,
    /// The first id of a new node.
    pub(super) next: u64,
    parent: Option<NodeId>,
    pub(super) units: Vec<NodeId>,
    joins: Vec<Join>,
    /// The connectors that are an S, drawn again when their ends move.
    curves: BTreeSet<NodeId>,
}

impl Diagram {
    /// The parts `units` of the group `parent`, with no connectors.
    pub(super) fn plain(page: Page, next: u64, parent: NodeId, units: Vec<NodeId>) -> Self {
        Self {
            page,
            next,
            parent: Some(parent),
            units,
            joins: Vec::new(),
            curves: BTreeSet::new(),
        }
    }

    fn around(page: &Page, node: NodeId, next: u64) -> Option<Self> {
        let parent = *group::parents(page).get(&node)?;
        if !matches!(page.node(node)?.kind, NodeKind::Shape(_)) {
            return None;
        }
        let list = match parent {
            Some(group) => &page.node(group)?.children,
            None => &page.roots,
        };
        let joins: Vec<Join> = list
            .iter()
            .filter_map(|id| {
                let NodeKind::Line(line) = &page.node(*id)?.kind else {
                    return None;
                };
                let (from, to) = (line.start.attached?, line.end.attached?);
                (list.contains(&from.node) && list.contains(&to.node)).then_some(Join {
                    line: *id,
                    from,
                    to,
                })
            })
            .collect();
        let units = if parent.is_some() {
            list.clone()
        } else {
            let mut reached = BTreeSet::from([node]);
            for _ in 0..joins.len() {
                for join in &joins {
                    if reached.contains(&join.from.node) || reached.contains(&join.to.node) {
                        reached.extend([join.from.node, join.to.node, join.line]);
                    }
                }
            }
            list.iter()
                .copied()
                .filter(|id| reached.contains(id))
                .collect()
        };
        let curves =
            joins
                .iter()
                .filter(|join| {
                    s_of(page, join).is_some_and(|(line, s)| {
                        line.bends.len() == s.len()
                            && line.bends.iter().zip(&s).all(|(a, b)| {
                                (a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3
                            })
                    })
                })
                .map(|join| join.line)
                .collect();
        Some(Self {
            curves,
            page: page.clone(),
            next,
            parent,
            units,
            joins,
        })
    }

    fn rect(&self, id: NodeId) -> Option<Rect> {
        gafira_layout::node_bounds(&self.page, id)
            .ok()
            .map(|b| Rect::new(b.x0, b.y0, b.x1, b.y1))
    }

    fn joined(&self, id: NodeId) -> bool {
        self.joins
            .iter()
            .any(|j| j.from.node == id || j.to.node == id)
    }

    fn is_line(&self, id: NodeId) -> bool {
        self.page
            .node(id)
            .is_some_and(|n| matches!(n.kind, NodeKind::Line(_)))
    }

    /// Whether `id` is a board: under some shape of the diagram, and joined
    /// to none.
    fn is_board(&self, id: NodeId) -> bool {
        let Some(b) = self.rect(id) else {
            return false;
        };
        !self.joined(id)
            && !self.is_line(id)
            && self.units.iter().any(|other| {
                self.joined(*other) && self.rect(*other).is_some_and(|o| b.contains(o.center()))
            })
    }

    fn put(&mut self, placements: Vec<(NodeId, Placement)>) {
        self.page = group::with_placements(&self.page, &placements);
    }

    fn move_by(&mut self, id: NodeId, (dx, dy): (f64, f64)) {
        self.put(group::changed(&self.page, id, Change::Move { dx, dy }));
    }

    /// How many pairs of shapes are one over the other.
    fn overlaps(&self) -> usize {
        let all: Vec<Rect> = self
            .units
            .iter()
            .filter(|id| !self.is_line(**id))
            .filter_map(|id| self.rect(*id))
            .collect();
        all.iter()
            .enumerate()
            .flat_map(|(i, a)| all[i + 1..].iter().map(move |b| a.intersect(*b)))
            .filter(|common| common.width() > SLACK && common.height() > SLACK)
            .count()
    }

    /// Everything past `cut` along `way` moves `d` on (back, below zero) and
    /// the boards that go under the cut grow as much.
    fn room(&mut self, way: Way, cut: f64, d: f64) {
        let mut boards = Vec::new();
        let mut spans = Vec::new();
        for id in self.units.clone() {
            // A connector follows its shapes.
            if self.joins.iter().any(|j| j.line == id) {
                continue;
            }
            let Some(b) = self.rect(id) else { continue };
            let (start, end) = way.span(&b);
            if start >= cut - SLACK {
                self.move_by(id, way.go(d));
            } else if end > cut - SLACK && !self.joined(id) && (d < 0.0 || end > cut + SLACK) {
                if self.is_board(id) {
                    spans.push((start, end));
                }
                boards.push((id, (start, end)));
            }
        }
        // A board, and what is as long as one: the empty lanes beside it.
        for (id, (start, end)) in boards {
            let grows = spans
                .iter()
                .any(|(s, e)| (s - start).abs() < SLACK && (e - end).abs() < SLACK);
            if grows
                && let Some(node) = self.page.node(id)
                && matches!(node.kind, NodeKind::Shape(_))
            {
                let mut p = node.base.placement;
                if way.across() {
                    p.w += d;
                } else {
                    p.h += d;
                }
                if matches!(way, Way::Left | Way::Up) {
                    let (dx, dy) = way.go(d);
                    (p.x, p.y) = (p.x + dx, p.y + dy);
                }
                self.put(vec![(id, p)]);
            }
        }
    }

    fn out_of(&self, node: NodeId) -> Vec<Join> {
        self.joins
            .iter()
            .filter(|j| j.from.node == node && j.to.node != node)
            .copied()
            .collect()
    }

    fn came_to(&self, node: NodeId) -> Vec<Join> {
        self.joins
            .iter()
            .filter(|j| j.to.node == node && j.from.node != node)
            .copied()
            .collect()
    }

    /// The way the diagram runs at `node`, and the connector it goes on by.
    fn onward(&self, node: NodeId) -> (Way, Option<Join>) {
        let came = self
            .came_to(node)
            .first()
            .map(|j| Way::side(j.to.at).back());
        let out = self.out_of(node);
        let main = out
            .iter()
            .find(|j| Some(Way::side(j.from.at)) == came)
            .or(out.first());
        match main {
            Some(join) => (Way::side(join.from.at), Some(*join)),
            None => {
                let on = came.unwrap_or(Way::Down);
                (self.way_out(node, on).unwrap_or(on), None)
            }
        }
    }

    /// The side of `node` nothing comes in by, `on` when it is free.
    fn way_out(&self, node: NodeId, on: Way) -> Option<Way> {
        let came = self.came_to(node);
        [on, Way::Right, Way::Down, Way::Left, Way::Up]
            .into_iter()
            .find(|way| came.iter().all(|j| Way::side(j.to.at) != *way))
    }

    /// The point of `node` a connector sticks to on the side of `way`.
    fn stick(&self, node: NodeId, way: Way) -> Option<Attachment> {
        let NodeKind::Shape(shape) = &self.page.node(node)?.kind else {
            return None;
        };
        Some(Attachment {
            node,
            at: sheet::rim(&shape.geometry, way.spot()),
        })
    }

    /// Adds `node` above `under` in its list.
    pub(super) fn add(&mut self, node: Node, under: NodeId) {
        let id = node.base.id;
        self.page.nodes.insert(id, Arc::new(node));
        match self.parent {
            None => above(&mut self.page.roots, id, under),
            Some(group) => {
                if let Some(owner) = self.page.nodes.get_mut(&group) {
                    above(&mut Arc::make_mut(owner).children, id, under);
                }
            }
        }
        self.units.push(id);
        self.next += 1;
    }

    /// A copy of the shape `model` that says `words`, its middle at
    /// `(x, y)`, put above `under`.
    fn shape(
        &mut self,
        model: NodeId,
        (x, y): (f64, f64),
        words: &str,
        under: NodeId,
    ) -> Option<NodeId> {
        let id = NodeId::new(self.next);
        let mut node = self.page.node(model)?.clone();
        let p = &mut node.base.placement;
        (p.x, p.y) = (x - p.w / 2.0, y - p.h / 2.0);
        node.base = ElementBase {
            id,
            name: None,
            data_link: None,
            show_when: None,
            ..node.base
        };
        if let NodeKind::Shape(shape) = &mut node.kind
            && let Some(text) = &mut shape.text
            && let Some(style) = text.content.first_style()
        {
            text.content = ShapeText::plain(words, style).content;
        }
        self.add(node, under);
        Some(id)
    }

    /// A connector between two points, without words, that looks like `model`,
    /// or like any other of the diagram.
    fn connect(
        &mut self,
        model: Option<NodeId>,
        [from, to]: [Attachment; 2],
        under: NodeId,
    ) -> Option<NodeId> {
        let model = model.or_else(|| self.joins.first().map(|j| j.line));
        let node = model.and_then(|id| self.page.node(id));
        let mut base = match node {
            Some(node) => node.base.clone(),
            None => ElementBase::new(NodeId::new(0), Placement::new(0.0, 0.0, 0.0, 0.0)),
        };
        let mut line = match node.map(|n| &n.kind) {
            Some(NodeKind::Line(line)) => line.clone(),
            _ => {
                let ink = gafira_color::Rgba::new(0.2, 0.25, 0.33, 1.0);
                let mut line = LineNode::new(
                    LineEnd::new([0.0, 0.0], LineCap::None),
                    LineEnd::new([1.0, 1.0], LineCap::Arrow),
                    gafira_color::Color::Srgb(ink),
                    2.0,
                );
                line.route = LineRoute::Elbow;
                line
            }
        };
        line.label = None;
        (line.start.attached, line.end.attached) = (Some(from), Some(to));
        (line.bends, line.shifts) = (Vec::new(), Vec::new());
        let id = NodeId::new(self.next);
        (base.id, base.name) = (id, None);
        if model.is_some_and(|id| self.curves.contains(&id)) {
            self.curves.insert(id);
        }
        self.add(Node::new(base, NodeKind::Line(line)), under);
        self.joins.push(Join { line: id, from, to });
        Some(id)
    }

    /// The connector `line` between these two points instead.
    fn rejoin(&mut self, line: NodeId, [from, to]: [Attachment; 2]) {
        if let Some(node) = self.page.nodes.get_mut(&line)
            && let NodeKind::Line(l) = &mut Arc::make_mut(node).kind
        {
            (l.start.attached, l.end.attached) = (Some(from), Some(to));
            (l.bends, l.shifts) = (Vec::new(), Vec::new());
        }
        if let Some(join) = self.joins.iter_mut().find(|j| j.line == line) {
            (join.from, join.to) = (from, to);
        }
    }

    /// The shape a new step looks like: the one after `node`, or itself,
    /// that one thing comes into and one goes out of; so neither a start,
    /// nor an end, nor a decision.
    fn model(&self, node: NodeId, after: Option<NodeId>) -> NodeId {
        let plain = |id: &NodeId| self.came_to(*id).len() == 1 && self.out_of(*id).len() == 1;
        let near = [Some(node), after].into_iter().flatten().find(plain);
        near.or_else(|| {
            self.units
                .iter()
                .copied()
                .find(|id| self.joined(*id) && plain(id))
        })
        .unwrap_or(node)
    }

    fn next_step(&mut self, node: NodeId, words: &str) -> Option<NodeId> {
        let (way, main) = self.onward(node);
        let after = main.map(|j| j.to.node);
        let here = self.rect(node)?;
        let (start, cut) = way.span(&here);
        let gap = after
            .and_then(|id| self.rect(id))
            .map(|b| way.span(&b).0 - cut)
            .filter(|gap| *gap > 0.0)
            .unwrap_or((cut - start) * 0.5)
            .clamp(16.0, 2.0 * (cut - start).max(16.0));
        // As wide as its model when there is room for it, else as the shape
        // it comes after, whose way is free.
        for model in [self.model(node, after), node] {
            let size = self.rect(model)?;
            let (from, to) = way.span(&size);
            let long = to - from;
            let (dx, dy) = way.go(cut - (start + cut) / 2.0 + gap + long / 2.0);
            let c = here.center();
            let at = (c.x + dx, c.y + dy);
            let before = self.page.clone();
            self.room(way, cut, long + gap);
            let new = Rect::from_center_size(at, (size.width(), size.height()));
            let free = model == node
                || self.units.iter().all(|id| {
                    self.is_line(*id)
                        || self.is_board(*id)
                        || self
                            .rect(*id)
                            .is_none_or(|b| b.intersect(new).area() <= SLACK)
                });
            if !free {
                self.page = before;
                continue;
            }
            let made = self.shape(model, at, words, node)?;
            let into = self.stick(made, way.back())?;
            if let Some(main) = main {
                // The one there was keeps its way out and its words.
                let out = self.stick(made, way)?;
                let beside: Vec<Join> = self
                    .out_of(node)
                    .into_iter()
                    .filter(|j| j.line != main.line && Way::side(j.from.at) == way)
                    .collect();
                self.rejoin(main.line, [main.from, into]);
                self.connect(Some(main.line), [out, main.to], node)?;
                // The others that came out of there come out of it too.
                for join in beside {
                    self.rejoin(join.line, [out, join.to]);
                }
            } else {
                let style = self.came_to(node).first().map(|j| j.line);
                let out = self.stick(node, way)?;
                self.connect(style, [out, into], node)?;
            }
            return Some(made);
        }
        None
    }

    fn branch(&mut self, node: NodeId, words: &str) -> Option<NodeId> {
        let (_, main) = self.onward(node);
        let Some(main) = main else {
            return self.next_step(node, words);
        };
        let side = Way::side(main.from.at);
        // Beside the shapes that come out of the same side: after the last,
        // before the first, or past everything; the first place no other
        // connector runs through.
        let way = if side.across() { Way::Down } else { Way::Right };
        let mut kin: Vec<(Join, Rect)> = self
            .out_of(node)
            .into_iter()
            .filter(|j| Way::side(j.from.at) == side)
            .filter_map(|j| Some((j, self.rect(j.to.node)?)))
            .collect();
        kin.sort_by(|a, b| way.span(&a.1).1.total_cmp(&way.span(&b.1).1));
        let (last, end) = *kin.last()?;
        let (first, start) = *kin.first()?;
        let model = if self.out_of(last.to.node).len() > 1 {
            self.model(node, None)
        } else {
            last.to.node
        };
        let size = self.rect(model)?;
        let gap = kin
            .iter()
            .rev()
            .nth(1)
            .map(|(_, a)| way.span(&end).0 - way.span(a).1)
            .filter(|gap| *gap > 0.0)
            .unwrap_or((way.span(&size).1 - way.span(&size).0) * 0.3)
            .clamp(16.0, (way.span(&size).1 - way.span(&size).0).max(16.0));
        let all = |way: Way| {
            self.units
                .iter()
                .filter(|id| !self.is_line(**id) && !self.is_board(**id))
                .filter_map(|id| self.rect(*id))
                .map(|b| way.span(&b).1)
                .fold(f64::MIN, f64::max)
        };
        let back = way.back();
        let places = [
            (last, end, way, way.span(&end).1),
            (first, start, back, back.span(&start).1),
            (last, end, way, all(way)),
            (first, start, back, all(back)),
        ];
        let before = (
            self.page.clone(),
            self.units.clone(),
            self.joins.clone(),
            self.curves.clone(),
            self.next,
        );
        let mut best: Option<(usize, usize)> = None;
        for at in 0..=places.len() {
            // Tried them all: the one with the fewest.
            let last_try = at == places.len();
            let (join, beside, way, cut) = places[if last_try { best?.1 } else { at }];
            let made = self.sibling((node, model), (join, beside), (way, cut, gap), words)?;
            let crossed = self.crossed(made);
            if crossed == 0 || last_try {
                return Some(made);
            }
            if best.is_none_or(|(least, _)| crossed < least) {
                best = Some((crossed, at));
            }
            let (page, units, joins, curves, next) = before.clone();
            (self.page, self.units, self.joins) = (page, units, joins);
            (self.curves, self.next) = (curves, next);
        }
        None
    }

    /// A shape like `model` that comes out of `node` as `join` does, `gap`
    /// past `cut` along `way` and in line with `beside`.
    fn sibling(
        &mut self,
        (node, model): (NodeId, NodeId),
        (join, beside): (Join, Rect),
        (way, cut, gap): (Way, f64, f64),
        words: &str,
    ) -> Option<NodeId> {
        let (from, to) = way.span(&self.rect(model)?);
        let long = to - from;
        let (start, end) = way.span(&beside);
        let (dx, dy) = way.go(cut + gap + long / 2.0 - (start + end) / 2.0);
        // Its near edge in line with the one beside it, so the connectors
        // of both turn in the same place.
        let side = Way::side(join.from.at);
        let deep = |b: &Rect| side.span(b).1 - side.span(b).0;
        let (ax, ay) = side.go((deep(&self.rect(model)?) - deep(&beside)) / 2.0);
        let c = beside.center();
        let at = (c.x + dx + ax, c.y + dy + ay);
        self.room(way, cut, long + gap);
        let made = self.shape(model, at, words, join.to.node)?;
        let into = self.stick(made, Way::side(join.to.at))?;
        self.connect(Some(join.line), [join.from, into], node)?;
        Some(made)
    }

    /// How many connectors run through the shape `id` without being its own,
    /// and how many shapes its own run through.
    fn crossed(&self, id: NodeId) -> usize {
        let Some(area) = self.rect(id).map(|b| b.inset(-2.0)) else {
            return 0;
        };
        let (own, others): (Vec<Join>, Vec<Join>) = self
            .joins
            .iter()
            .partition(|j| j.from.node == id || j.to.node == id);
        let over = others
            .iter()
            .filter(|j| through(&self.page, j.line, area))
            .count();
        let under = self
            .units
            .iter()
            .filter(|unit| !self.is_line(**unit) && !self.is_board(**unit))
            .filter_map(|unit| Some((*unit, self.rect(*unit)?.inset(-2.0))))
            .filter(|(unit, area)| {
                own.iter().any(|j| {
                    j.from.node != *unit && j.to.node != *unit && through(&self.page, j.line, *area)
                })
            })
            .count();
        over + under
    }

    /// The elbows that ran through the new shape `id` turn beside it.
    fn clear(&mut self, id: NodeId) {
        let Some(area) = self.rect(id) else {
            return;
        };
        let inner = area.inset(-2.0);
        for join in self.joins.clone() {
            if join.from.node == id || join.to.node == id || !through(&self.page, join.line, inner)
            {
                continue;
            }
            let Some(node) = self.page.node(join.line).cloned() else {
                continue;
            };
            let NodeKind::Line(line) = &node.kind else {
                continue;
            };
            if line.route != LineRoute::Elbow {
                continue;
            }
            let points = line.route(&self.page, &node.base.placement).points;
            let of = points.len().saturating_sub(1);
            let aside = gafira_doc::ELBOW_STUB;
            let tries = (1..of.saturating_sub(1)).flat_map(|n| {
                let (a, b) = (points[n], points[n + 1]);
                let (at, low, high) = if (a.x - b.x).abs() < (a.y - b.y).abs() {
                    (a.x, area.x0, area.x1)
                } else {
                    (a.y, area.y0, area.y1)
                };
                [low - aside, high + aside].map(|to| (n, to - at))
            });
            for (n, by) in tries {
                let mut moved = node.clone();
                if let NodeKind::Line(line) = &mut moved.kind {
                    line.shifts = vec![gafira_doc::SegmentShift {
                        segment: n as u32,
                        of: of as u32,
                        by,
                    }];
                }
                self.page.nodes.insert(join.line, Arc::new(moved));
                if !through(&self.page, join.line, inner) {
                    break;
                }
                self.page.nodes.insert(join.line, Arc::new(node.clone()));
            }
        }
    }

    fn remove(&mut self, node: NodeId) -> Option<(NodeId, Vec<NodeId>)> {
        let (way, main) = self.onward(node);
        let here = self.rect(node)?;
        let came = self.came_to(node);
        let mut gone = vec![node];
        let next: Vec<Join> = self
            .out_of(node)
            .into_iter()
            .filter(|out| came.iter().all(|j| j.from.node != out.to.node))
            .collect();
        for join in self.joins.clone() {
            let main = main.filter(|m| m.to.node != join.from.node);
            if join.to.node == node && main.is_some() {
                // What came in goes on to the next one.
                self.rejoin(join.line, [join.from, main?.to]);
            } else if let Some(first) = came.first()
                && main.is_none_or(|m| m.line != join.line)
                && next.iter().any(|out| out.line == join.line)
            {
                // And the others that came out of it, from the one before.
                self.rejoin(join.line, [first.from, join.to]);
            } else if join.from.node == node || join.to.node == node {
                gone.push(join.line);
            }
        }
        for id in &gone {
            self.page.nodes.remove(id);
        }
        self.page.roots.retain(|id| !gone.contains(id));
        if let Some(owner) = self.parent.and_then(|id| self.page.nodes.get_mut(&id)) {
            Arc::make_mut(owner)
                .children
                .retain(|id| !gone.contains(id));
        }
        self.units.retain(|id| !gone.contains(id));
        self.joins.retain(|j| !gone.contains(&j.line));
        // The room it had is closed when nothing else is in it.
        if let Some(b) = main.and_then(|m| self.rect(m.to.node)) {
            // From the edge of the one before, as the room was opened.
            let back = way.span(&b).0 - way.span(&here).0;
            let from = came
                .first()
                .and_then(|j| self.rect(j.from.node))
                .map(|a| way.span(&a).1)
                .filter(|end| *end <= way.span(&here).0)
                .unwrap_or(way.span(&here).0);
            let to = from + back;
            let free = self.units.iter().all(|id| {
                self.is_line(*id)
                    || (came.is_empty() && self.is_board(*id))
                    || self.rect(*id).is_none_or(|b| {
                        let start = way.span(&b).0;
                        // The first of all leaves room only if it was alone.
                        (start <= from + SLACK && !came.is_empty()) || start >= to - SLACK
                    })
            });
            if way.span(&here).1 <= way.span(&b).0 && free {
                let (before, had) = (self.page.clone(), self.overlaps());
                self.room(way, to, -back);
                if self.overlaps() > had {
                    self.page = before;
                }
            }
        }
        let left = came
            .first()
            .map(|j| j.from.node)
            .or(main.map(|m| m.to.node))
            .or(self.units.first().copied())?;
        Some((left, gone))
    }

    /// Its connectors in the box between their ends, and the whole of it on
    /// a page of `size`: moved in, and smaller when it is too large.
    pub(super) fn settle(&mut self, size: (f64, f64)) {
        let around = self
            .units
            .iter()
            .filter(|id| !self.joins.iter().any(|j| j.line == **id))
            .filter_map(|id| self.rect(*id))
            .reduce(|a, b| a.union(b));
        if let Some(b) = around {
            let k = (size.0 * 0.96 / b.width())
                .min(size.1 * 0.96 / b.height())
                .min(1.0);
            let k = if b.width() <= size.0 && b.height() <= size.1 {
                1.0
            } else {
                k
            };
            let keep = |start: f64, side: f64, page: f64| start.min(page - side).max(0.0);
            let grown = |start: f64, was: f64, page: f64| {
                if k < 1.0 {
                    keep(start + was * (1.0 - k) / 2.0, was * k, page).max((page - was * k) * 0.02)
                } else {
                    keep(start, was, page)
                }
            };
            let to = (
                grown(b.x0, b.width(), size.0),
                grown(b.y0, b.height(), size.1),
            );
            if k < 1.0 || to != (b.x0, b.y0) {
                for unit in self.units.clone() {
                    for id in super::links::below(&self.page, unit) {
                        if let Some(node) = self.page.nodes.get_mut(&id) {
                            let node = Arc::make_mut(node);
                            let p = &mut node.base.placement;
                            (p.x, p.y) = (to.0 + (p.x - b.x0) * k, to.1 + (p.y - b.y0) * k);
                            (p.w, p.h) = (p.w * k, p.h * k);
                            if k < 1.0 {
                                sheet::grow(&mut node.kind, k);
                            }
                        }
                    }
                }
            }
        }
        for join in self.joins.clone() {
            let Some(node) = self.page.node(join.line) else {
                continue;
            };
            let NodeKind::Line(line) = &node.kind else {
                continue;
            };
            let bends = s_of(&self.page, &join)
                .filter(|_| self.curves.contains(&join.line))
                .map(|(_, bends)| bends);
            let [a, b] = line.ends(&self.page, &node.base.placement);
            let (placement, ends) = sheet::between((a.x, a.y), (b.x, b.y));
            if let Some(node) = self.page.nodes.get_mut(&join.line) {
                let node = Arc::make_mut(node);
                node.base.placement = placement;
                if let NodeKind::Line(line) = &mut node.kind {
                    (line.start.at, line.end.at) = (ends[0], ends[1]);
                    if let Some(bends) = bends {
                        line.bends = bends;
                    }
                }
            }
        }
        // The groups that hold it are the box around it.
        let parents = group::parents(&self.page);
        let mut at = self.parent;
        for _ in 0..parents.len() {
            let Some(id) = at else { break };
            if let Some(b) = group::item_box(&self.page, id) {
                self.put(vec![(id, b)]);
            }
            at = parents.get(&id).copied().flatten();
        }
    }
}

/// Whether the line `id` runs through `area`.
pub(super) fn through(page: &Page, id: NodeId, area: Rect) -> bool {
    let Some(node) = page.node(id) else {
        return false;
    };
    let NodeKind::Line(line) = &node.kind else {
        return false;
    };
    let points = line.route(page, &node.base.placement).outline(0.0);
    points.windows(2).any(|pair| {
        // Fine enough for the smallest shape a page shows.
        (0..=64).any(|n| {
            let p = pair[0].lerp(pair[1], f64::from(n) / 64.0);
            area.contains(kurbo::Point::new(p.x, p.y))
        })
    })
}

/// The curve `join` and the bends that make it an S.
fn s_of<'a>(page: &'a Page, join: &Join) -> Option<(&'a LineNode, Vec<[f64; 2]>)> {
    let node = page.node(join.line)?;
    let NodeKind::Line(line) = &node.kind else {
        return None;
    };
    if line.route != LineRoute::Curved {
        return None;
    }
    let ends = line.ends(page, &node.base.placement);
    let [a, b] = ends.map(|p| kurbo::Point::new(p.x, p.y));
    let side = Way::side(join.from.at).spot();
    Some((line, sheet::s_curve(a, b, side)))
}

fn above(list: &mut Vec<NodeId>, id: NodeId, under: NodeId) {
    let at = list
        .iter()
        .position(|x| *x == under)
        .map_or(list.len(), |i| i + 1);
    list.insert(at, id);
}

/// Whether `step` makes sense for `node`: it is a shape with a connector, or
/// one of a group with a diagram.
pub(crate) fn can(page: &Page, node: NodeId, step: Step) -> bool {
    // The spine of a fish is a long bar: neither a step nor beside one.
    let bar = |b: Rect| b.width().max(b.height()) >= 8.0 * b.width().min(b.height());
    Diagram::around(page, node, u64::MAX / 2).is_some_and(|d| {
        let main = d.onward(node).1;
        // An end with something coming in by every side has no way on.
        let on = !d.rect(node).is_some_and(bar)
            && (main.is_some() || d.way_out(node, Way::Right).is_some());
        d.joined(node)
            && match step {
                Step::Next => on,
                Step::Branch => on && !main.and_then(|j| d.rect(j.to.node)).is_some_and(bar),
                Step::Remove => d.units.len() > 2,
            }
    })
}

/// The page after `step`, the shape to select in it and what went.
fn stepped(
    page: &Page,
    node: NodeId,
    step: Step,
    (size, next, words): ((f64, f64), u64, &str),
) -> Option<(Page, NodeId, Vec<NodeId>)> {
    let mut diagram = Diagram::around(page, node, next)?;
    let (select, gone) = match step {
        Step::Next => (diagram.next_step(node, words)?, Vec::new()),
        Step::Branch => (diagram.branch(node, words)?, Vec::new()),
        Step::Remove => diagram.remove(node)?,
    };
    diagram.settle(size);
    if step != Step::Remove {
        diagram.clear(select);
    }
    Some((diagram.page, select, gone))
}

/// What turns `old` into `new`, the same kind of node, one value at a time.
fn changes(old: &Node, new: &Node) -> Vec<Property> {
    let mut out = Vec::new();
    if old.base.placement != new.base.placement {
        out.push(Property::Placement(new.base.placement));
    }
    match (&old.kind, &new.kind) {
        (NodeKind::Shape(a), NodeKind::Shape(b)) => {
            if a.stroke != b.stroke {
                out.push(Property::Stroke(b.stroke));
            }
            if a.corner_radius.to_bits() != b.corner_radius.to_bits() {
                out.push(Property::CornerRadius(b.corner_radius));
            }
            if a.text != b.text {
                out.push(Property::ShapeText(b.text.clone()));
            }
        }
        (NodeKind::Text(a), NodeKind::Text(b)) if a.content != b.content => {
            out.push(Property::TextContent(b.content.clone()));
        }
        (NodeKind::Line(a), NodeKind::Line(b)) if a != b => {
            out.push(Property::Line(Box::new(b.clone())));
        }
        _ => {}
    }
    out
}

/// The one-step command of `step` on `node` of `page`, `size` px large, and
/// the shape to select after it. `next` is the document's next id and
/// `words` what a new shape says.
pub(crate) fn command(
    page: &Page,
    node: NodeId,
    step: Step,
    (size, next, words): ((f64, f64), u64, &str),
) -> Option<(Box<dyn Command>, NodeId)> {
    let (after, select, gone) = stepped(page, node, step, (size, next, words))?;
    let parent = *group::parents(page).get(&node)?;
    let label = MessageKey("edit.set_property");
    Some((difference(page, &after, parent, gone, label)?, select))
}

/// The one-step command that turns `page` into `after`, whose new nodes are
/// in `parent` and which lost the ones of `gone`.
pub(super) fn difference(
    page: &Page,
    after: &Page,
    parent: Option<NodeId>,
    gone: Vec<NodeId>,
    label: MessageKey,
) -> Option<Box<dyn Command>> {
    let list = |page: &Page| match parent {
        None => Some(page.roots.clone()),
        Some(group) => page.node(group).map(|n| n.children.clone()),
    };
    let mut commands: Vec<Box<dyn Command>> = Vec::new();
    // The new ones in the order of their ids, each at its place then.
    let made: Vec<NodeId> = after
        .nodes
        .keys()
        .copied()
        .filter(|id| page.node(*id).is_none())
        .collect();
    let order = list(after)?;
    for (n, id) in made.iter().enumerate() {
        let index = order
            .iter()
            .take_while(|x| *x != id)
            .filter(|x| !made[n..].contains(x))
            .count();
        let spec = group::spec_of(after, *id)?;
        commands.push(Box::new(InsertNodes::new(
            page.id,
            parent,
            index,
            vec![spec],
        )));
    }
    for (id, new) in &after.nodes {
        if let Some(old) = page.node(*id) {
            for value in changes(old, new) {
                commands.push(Box::new(SetProperty::new(page.id, vec![*id], value, None)));
            }
        }
    }
    if !gone.is_empty() {
        commands.push(Box::new(RemoveNodes::new(page.id, gone)));
    }
    Some(Box::new(Transaction::new(label, commands)))
}

#[cfg(test)]
pub(super) fn after(
    page: &Page,
    node: NodeId,
    step: Step,
    size: (f64, f64),
) -> Option<(Page, NodeId)> {
    let next = page.nodes.keys().map(|id| id.get()).max()? + 1;
    stepped(page, node, step, (size, next, "Paso")).map(|(page, select, _)| (page, select))
}
