//! The sections of a tall page (spec 177 I4): one under the other, each as
//! tall as what it holds. When one grows, the ones after it move down with
//! what they hold and the page grows with them.

use std::collections::BTreeSet;
use std::sync::Arc;

use gafira_geom::{Length, Unit};
use serde::{Deserialize, Serialize};

use crate::{Dpi, NodeId, Page, PageSize};

/// A section: what it holds is on the page as anything else, and its
/// background is a shape of the page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Where it is, in px of page, since the last time it was laid out.
    pub top: f64,
    pub height: f64,
    /// It is never less tall than this.
    pub min_height: f64,
    /// The room under what it holds.
    #[serde(default)]
    pub margin: f64,
    /// The room between it and the next one.
    #[serde(default)]
    pub gap: f64,
    /// The shape that is its background: as wide as the page and as tall as
    /// the section.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground: Option<NodeId>,
    /// The elements it holds, of the top level of the page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<NodeId>,
}

impl Section {
    /// An empty section `height` px tall.
    #[must_use]
    pub fn new(name: String, height: f64) -> Self {
        Self {
            name,
            top: 0.0,
            height,
            min_height: height,
            margin: 0.0,
            gap: 0.0,
            ground: None,
            nodes: Vec::new(),
        }
    }

    /// The end of the room it takes.
    fn end(&self) -> f64 {
        self.top + self.height + self.gap
    }

    /// Its background and what it holds.
    pub fn members(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.ground.iter().chain(&self.nodes).copied()
    }

    fn is_valid(&self) -> bool {
        let side = |v: f64| v.is_finite() && (0.0..=PageSize::MAX_PX).contains(&v);
        self.name.len() <= Flow::MAX_NAME
            && [self.height, self.min_height, self.margin, self.gap]
                .into_iter()
                .all(side)
            && self.min_height >= Flow::LEAST
            && self.top.is_finite()
    }
}

/// The sections of a page, from the top.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Flow {
    pub sections: Vec<Section>,
    /// What stays where it is, whatever the sections do.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub free: Vec<NodeId>,
}

impl Flow {
    pub const MAX_SECTIONS: usize = 100;
    pub const MAX_NAME: usize = 200;
    /// The least a section is tall, in px.
    pub const LEAST: f64 = 8.0;

    /// Whether a document holds it: a node is in one place. One that is no
    /// longer on the page is let go the next time it is laid out.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let mut seen = BTreeSet::new();
        let members = self.sections.iter().flat_map(Section::members);
        (1..=Self::MAX_SECTIONS).contains(&self.sections.len())
            && self.sections.iter().all(Section::is_valid)
            && members
                .chain(self.free.iter().copied())
                .all(|id| seen.insert(id))
    }

    /// The height of the page they make.
    #[must_use]
    pub fn height(&self) -> f64 {
        self.sections.last().map_or(0.0, |s| s.top + s.height)
    }

    /// The section `y` is in; the first over them and the last under them.
    #[must_use]
    pub fn at(&self, y: f64) -> usize {
        let last = self.sections.len().saturating_sub(1);
        self.sections
            .iter()
            .position(|s| y < s.end())
            .unwrap_or(last)
    }

    /// The section that holds `node`.
    #[must_use]
    pub fn of(&self, node: NodeId) -> Option<usize> {
        self.sections
            .iter()
            .position(|s| s.members().any(|id| id == node))
    }

    /// The same sections of a page whose nodes have other ids.
    #[must_use]
    pub fn renumbered(&self, id: &dyn Fn(&NodeId) -> NodeId) -> Self {
        let mut next = self.clone();
        for section in &mut next.sections {
            section.ground = section.ground.as_ref().map(id);
            section.nodes = section.nodes.iter().map(id).collect();
        }
        next.free = next.free.iter().map(id).collect();
        next
    }

    /// The same sections of a page `tall` px tall, with all it holds `k`
    /// times as large and then `dy` px lower. The first and the last take
    /// the room that is over.
    #[must_use]
    pub fn fitted(&self, k: f64, dy: f64, tall: f64) -> Self {
        let mut next = self.clone();
        for s in &mut next.sections {
            for side in [&mut s.height, &mut s.margin, &mut s.gap] {
                *side *= k;
            }
            s.min_height = (s.min_height * k).max(Self::LEAST);
            s.top = s.top * k + dy;
        }
        let more = |s: &mut Section, by: f64| {
            s.height = (s.height + by).max(Self::LEAST);
            s.min_height = (s.min_height + by).max(Self::LEAST);
        };
        if let Some(first) = next.sections.first_mut() {
            first.top = 0.0;
            more(first, dy);
        }
        let over = tall - next.height();
        if let Some(last) = next.sections.last_mut() {
            more(last, over);
        }
        next
    }

    /// Where to cut the page to make pieces no taller than `most`, never
    /// inside a section: the y of each cut. A section that is taller goes
    /// alone.
    #[must_use]
    pub fn cuts(&self, most: f64) -> Vec<f64> {
        let mut cuts = Vec::new();
        let mut start = 0.0;
        for pair in self.sections.windows(2) {
            let (last, next) = (&pair[0], &pair[1]);
            // Half of the gap goes with each side.
            let between = f64::midpoint(last.top + last.height, next.top);
            if next.top + next.height - start > most {
                cuts.push(between);
                start = between;
            }
        }
        cuts
    }

    /// [`Self::cuts`], with the sections that are taller cut as well, every
    /// `most` px.
    #[must_use]
    pub fn parted(&self, most: f64) -> Vec<f64> {
        let mut cuts = self.cuts(most);
        if most < Self::LEAST {
            return cuts;
        }
        let mut edges = vec![0.0];
        edges.extend(&cuts);
        edges.push(self.height());
        for pair in edges.windows(2) {
            let mut y = pair[0] + most;
            while y < pair[1] - 0.5 {
                cuts.push(y);
                y += most;
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts
    }

    /// The sections taller than `most`.
    #[must_use]
    pub fn taller(&self, most: f64) -> Vec<usize> {
        let tall = |s: &Section| s.height > most;
        let all = self.sections.iter().enumerate();
        all.filter(|(_, s)| tall(s)).map(|(i, _)| i).collect()
    }
}

/// The top and the bottom of the element `id` on `page`, as it is turned.
#[must_use]
pub fn span(page: &Page, id: NodeId) -> Option<(f64, f64)> {
    let p = &page.node(id)?.base.placement;
    let to_page = p.to_transform();
    let corners = [(0.0, 0.0), (p.w, 0.0), (0.0, p.h), (p.w, p.h)];
    let ys = corners.map(|c| (to_page * gafira_geom::Point::from(c)).y);
    let top = ys.iter().copied().fold(f64::INFINITY, f64::min);
    let bottom = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (top.is_finite() && bottom.is_finite()).then_some((top, bottom))
}

/// The free elements of `page` that a section begins or ends across.
#[must_use]
pub fn crossings(page: &Page) -> Vec<NodeId> {
    let Some(flow) = &page.flow else {
        return Vec::new();
    };
    let crosses = |id: &&NodeId| {
        span(page, **id).is_some_and(|(top, bottom)| {
            let mut edges = flow.sections.iter().skip(1).map(|s| s.top);
            edges.any(|y| top < y - 0.5 && bottom > y + 0.5)
        })
    };
    flow.free.iter().filter(crosses).copied().collect()
}

/// Moves `id` and all it holds down `dy` px.
fn lower(page: &mut Page, id: NodeId, dy: f64) {
    let mut left = vec![id];
    while let Some(id) = left.pop() {
        if let Some(node) = page.nodes.get_mut(&id) {
            let node = Arc::make_mut(node);
            node.base.placement.y += dy;
            left.extend(&node.children);
        }
    }
}

/// Lays the sections of `page` out again after an edit: takes in what is new
/// and lets go what is gone, moves to its section what was moved since
/// `before`, and puts each section under the one before it. Whether anything
/// changed.
///
/// Laying out twice changes nothing.
pub fn settle(page: &mut Page, before: Option<&Page>, dpi: Dpi) -> bool {
    let Some(mut flow) = page.flow.take() else {
        return false;
    };
    let was = flow.clone();
    let roots: BTreeSet<NodeId> = page.roots.iter().copied().collect();
    flow.free.retain(|id| roots.contains(id));
    for section in &mut flow.sections {
        section.ground = section.ground.filter(|id| roots.contains(id));
        section.nodes.retain(|id| roots.contains(id));
    }
    // Another width is another size of the design, not something moved.
    let before = before.filter(|b| b.size.width == page.size.width);
    take_in(page, before, &mut flow);
    let mut changed = false;
    let mut top = 0.0;
    let width = page.size.to_px(dpi).map_or(0.0, |s| s.width());
    for section in &mut flow.sections {
        let bottoms = section.nodes.iter().filter_map(|id| span(page, *id));
        let bottom = bottoms.map(|(_, b)| b).fold(f64::NEG_INFINITY, f64::max);
        let content = bottom - section.top + section.margin;
        let mut height = section.min_height.max(content);
        // What the sums lose is not a change.
        if (height - section.height).abs() < 1e-6 {
            height = section.height;
        }
        let dy = top - section.top;
        if dy.abs() > 1e-6 {
            for id in &section.nodes {
                lower(page, *id, dy);
            }
            section.top = top;
            changed = true;
        }
        changed |= height != section.height;
        section.height = height;
        if let Some(node) = section.ground.and_then(|id| page.nodes.get_mut(&id)) {
            let p = crate::Placement::new(0.0, section.top, width, section.height);
            if node.base.placement != p {
                Arc::make_mut(node).base.placement = p;
                changed = true;
            }
        }
        top = section.end();
    }
    let tall = flow.height();
    let now = page.size.to_px(dpi).map_or(0.0, |s| s.height());
    if (now - tall).abs() > 1e-6 {
        page.size.height = Length::new(tall, Unit::Px);
        changed = true;
    }
    changed |= flow != was;
    page.flow = Some(flow);
    changed
}

/// Gives a section to what has none, and to what was moved the one where it
/// begins now.
fn take_in(page: &Page, before: Option<&Page>, flow: &mut Flow) {
    let y = |page: &Page, id: NodeId| page.node(id).map(|n| n.base.placement.y);
    for id in &page.roots {
        if flow.free.contains(id) || flow.sections.iter().any(|s| s.ground == Some(*id)) {
            continue;
        }
        let of = flow.of(*id);
        let was = before.and_then(|was| y(was, *id));
        let moved = was.is_some() && was != y(page, *id);
        if of.is_some() && !moved {
            continue;
        }
        let Some((top, _)) = span(page, *id) else {
            continue;
        };
        let to = flow.at(top);
        if of == Some(to) {
            continue;
        }
        if let Some(of) = of {
            flow.sections[of].nodes.retain(|n| n != id);
        }
        flow.sections[to].nodes.push(*id);
    }
}

/// The sections `page` makes at first: cut where nothing is, in the
/// `heights` given or whole. What crosses a cut stays free.
#[must_use]
pub fn divided(page: &Page, cuts: &[f64], names: &dyn Fn(usize) -> String, dpi: Dpi) -> Flow {
    let tall = page.size.to_px(dpi).map_or(0.0, |s| s.height());
    let mut edges: Vec<f64> = cuts
        .iter()
        .copied()
        .filter(|y| *y >= Flow::LEAST && *y <= tall - Flow::LEAST)
        .collect();
    edges.sort_by(f64::total_cmp);
    edges.dedup_by(|b, a| *b - *a < Flow::LEAST);
    edges.truncate(Flow::MAX_SECTIONS - 1);
    edges.push(tall);
    let mut flow = Flow::default();
    let mut top = 0.0;
    for (i, end) in edges.into_iter().enumerate() {
        let mut section = Section::new(names(i), end - top);
        section.top = top;
        flow.sections.push(section);
        top = end;
    }
    for id in &page.roots {
        let Some((from, to)) = span(page, *id) else {
            continue;
        };
        let at = flow.at(from);
        let section = &mut flow.sections[at];
        // What goes past the page at the end does not make it grow.
        let last = section.end() >= tall - 1e-6;
        if to <= section.end() + 0.5 || (last && to <= tall + 0.5) {
            section.nodes.push(*id);
        } else {
            flow.free.push(*id);
        }
    }
    flow
}

/// The ys between the elements of `page` where nothing is: where it can be
/// cut into sections without parting anything, but for what takes more than
/// half of the page.
#[must_use]
pub fn clear_cuts(page: &Page, dpi: Dpi) -> Vec<f64> {
    let tall = page.size.to_px(dpi).map_or(0.0, |s| s.height());
    let mut spans: Vec<(f64, f64)> = page
        .roots
        .iter()
        .filter_map(|id| span(page, *id))
        .filter(|(a, b)| b - a <= tall / 2.0)
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut cuts = Vec::new();
    let mut end: Option<f64> = None;
    for (from, to) in spans {
        if let Some(end) = end
            && from - end >= tall * 0.02
        {
            cuts.push(f64::midpoint(end, from));
        }
        end = Some(end.map_or(to, |e| e.max(to)));
    }
    cuts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ElementBase, Node, NodeKind, PageId, Placement, ShapeGeometry, ShapeNode};

    fn page(tall: f64, boxes: &[(u64, f64, f64)]) -> Page {
        let px = |v| Length::new(v, Unit::Px);
        let size = PageSize {
            width: px(800.0),
            height: px(tall),
        };
        let mut page = Page::new(PageId::new(1), String::new(), size);
        for (id, y, h) in boxes {
            let id = NodeId::new(*id);
            let base = ElementBase::new(id, Placement::new(10.0, *y, 100.0, *h));
            let shape = NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect));
            page.nodes.insert(id, Arc::new(Node::new(base, shape)));
            page.roots.push(id);
        }
        page
    }

    fn y(page: &Page, id: u64) -> f64 {
        page.node(NodeId::new(id)).expect("a node").base.placement.y
    }

    fn tall(page: &Page) -> f64 {
        page.size.height.value()
    }

    fn place(page: &mut Page, id: u64, change: impl FnOnce(&mut Placement)) {
        let node = page.nodes.get_mut(&NodeId::new(id)).expect("a node");
        change(&mut Arc::make_mut(node).base.placement);
    }

    /// 300, 400 and 200, with a box in each and one that spans the first two.
    fn three() -> Page {
        let boxes = [
            (2, 50.0, 250.0),
            (3, 350.0, 100.0),
            (4, 720.0, 100.0),
            (5, 200.0, 300.0),
        ];
        let mut page = page(900.0, &boxes);
        let name = |i: usize| i.to_string();
        page.flow = Some(divided(&page, &[700.0, 300.0], &name, Dpi::DEFAULT));
        page
    }

    // S177-14: the example of the specification.
    #[test]
    fn s177_14_what_grows_pushes_what_comes_after() {
        let mut page = three();
        let flow = page.flow.clone().expect("sections");
        assert!(flow.is_valid());
        let sizes: Vec<f64> = flow.sections.iter().map(|s| s.height).collect();
        assert_eq!(sizes, [300.0, 400.0, 200.0]);
        assert_eq!(flow.free, [NodeId::new(5)], "it spans two");
        assert!(!settle(&mut page, None, Dpi::DEFAULT), "nothing to do");
        let before = page.clone();
        place(&mut page, 2, |p| p.h = 300.0);
        assert!(settle(&mut page, Some(&before), Dpi::DEFAULT));
        let flow = page.flow.as_ref().expect("sections");
        assert_eq!((flow.sections[2].top, tall(&page)), (750.0, 950.0));
        assert_eq!(
            (y(&page, 2), y(&page, 3), y(&page, 4)),
            (50.0, 400.0, 770.0)
        );
        assert_eq!(y(&page, 5), 200.0, "what is free stays");
        assert_eq!(crossings(&page), [NodeId::new(5)]);
        // It shrinks back as well.
        let grown = page.clone();
        place(&mut page, 2, |p| p.h = 250.0);
        settle(&mut page, Some(&grown), Dpi::DEFAULT);
        assert_eq!(page, before);
    }

    #[test]
    fn s177_14_what_is_moved_changes_section_and_what_is_new_has_one() {
        let mut page = three();
        let before = page.clone();
        place(&mut page, 3, |p| p.y = 10.0);
        page.nodes.remove(&NodeId::new(4));
        page.roots.retain(|id| *id != NodeId::new(4));
        settle(&mut page, Some(&before), Dpi::DEFAULT);
        let flow = page.flow.as_ref().expect("sections");
        assert_eq!(flow.sections[0].nodes, [NodeId::new(2), NodeId::new(3)]);
        assert!(flow.sections[1].nodes.is_empty() && flow.sections[2].nodes.is_empty());
        assert_eq!(tall(&page), 900.0, "empty sections keep their height");
    }

    #[test]
    fn s177_14_another_size_keeps_the_sections() {
        let flow = three().flow.expect("sections");
        let next = flow.fitted(0.5, 25.0, 500.0);
        let tops: Vec<f64> = next.sections.iter().map(|s| s.top).collect();
        assert_eq!((tops, next.height()), (vec![0.0, 175.0, 375.0], 500.0));
    }

    // S177-15: no cut inside a section, and each one is in one piece.
    #[test]
    fn s177_15_the_cuts_part_no_section() {
        let page = three();
        let flow = page.flow.expect("sections");
        assert_eq!(flow.cuts(1000.0), [0.0; 0]);
        assert_eq!(flow.cuts(700.0), [700.0]);
        assert_eq!(flow.cuts(500.0), [300.0, 700.0]);
        assert_eq!(flow.taller(350.0), [1], "someone has to say");
        assert_eq!(flow.parted(350.0), [300.0, 650.0, 700.0]);
    }

    #[test]
    fn s177_14_a_page_is_cut_where_nothing_is() {
        let page = page(
            900.0,
            &[
                (2, 50.0, 200.0),
                (3, 350.0, 100.0),
                (4, 460.0, 10.0),
                (5, 0.0, 900.0),
            ],
        );
        assert_eq!(clear_cuts(&page, Dpi::DEFAULT), [300.0]);
    }
}
