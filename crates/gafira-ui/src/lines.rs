//! Lines on the canvas (spec 058, D-98): where a dragged end sticks, the
//! line with one end moved, and its length and angle. Pure, so it is
//! tested without a window.

use gafira_doc::{
    Anchor, Attachment, LineNode, LinePath, LineRoute, NodeId, NodeKind, Page, Placement,
    SegmentShift, ShapeGeometry,
};
use gafira_geom::Point;

/// How near, in screen px, a dragged end must come to a shape's outline or
/// one of its five points to stick to it.
pub(crate) const SNAP_PX: f64 = 12.0;

/// How near, in screen px, a dragged end must come to a shape to show its
/// five points.
pub(crate) const REACH_PX: f64 = 40.0;

/// Where a dragged end sticks: the shape, the point in its unit box and
/// the point on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stick {
    pub(crate) node: NodeId,
    pub(crate) at: [f64; 2],
    pub(crate) point: Point,
}

/// The elements a line end may stick to: everything drawn on `page` but
/// lines and `exclude`, front first. The many parts of a drawing, such as
/// an icon of several colours, count as the one thing they look like: their
/// group.
fn targets(page: &Page, exclude: NodeId) -> Vec<NodeId> {
    let drawings = drawings(page);
    let mut seen = std::collections::BTreeSet::new();
    crate::canvas::shapes(page)
        .into_iter()
        .rev()
        .filter(|shape| shape.line.is_none())
        .map(|shape| drawings.get(&shape.node).copied().unwrap_or(shape.node))
        .filter(|id| *id != exclude && seen.insert(*id))
        .collect()
}

/// Every part of a drawing on `page` with the group that is the drawing: the
/// outermost one with nothing but outlines without words.
fn drawings(page: &Page) -> std::collections::BTreeMap<NodeId, NodeId> {
    let mut found = std::collections::BTreeMap::new();
    let mut left: Vec<NodeId> = page.roots.clone();
    while let Some(id) = left.pop() {
        let Some(node) = page.node(id) else { continue };
        if !matches!(node.kind, NodeKind::Group(_)) {
            continue;
        }
        let below = crate::diagrams::below(page, id);
        let drawn = below.iter().all(|part| {
            page.node(*part).is_some_and(|part| match &part.kind {
                NodeKind::Group(_) => true,
                NodeKind::Shape(shape) => {
                    matches!(shape.geometry, ShapeGeometry::Path(_)) && shape.text.is_none()
                }
                _ => false,
            })
        });
        if drawn {
            found.extend(below.into_iter().map(|part| (part, id)));
        } else {
            left.extend(node.children.iter().copied());
        }
    }
    found
}

/// The box of `node` on the page, upright around its turned box.
fn page_box(page: &Page, node: NodeId) -> Option<kurbo::Rect> {
    let p = LineNode::target_box(page, node)?;
    Some(
        p.to_transform()
            .transform_rect_bbox(kurbo::Rect::new(0.0, 0.0, p.w, p.h)),
    )
}

/// The elements whose box comes within `reach` page px of `p`, front
/// first: those that show their five points.
pub(crate) fn near(page: &Page, p: Point, reach: f64, exclude: NodeId) -> Vec<NodeId> {
    targets(page, exclude)
        .into_iter()
        .filter(|id| {
            page_box(page, *id).is_some_and(|b| {
                let dx = (b.x0 - p.x).max(p.x - b.x1).max(0.0);
                let dy = (b.y0 - p.y).max(p.y - b.y1).max(0.0);
                dx.hypot(dy) <= reach
            })
        })
        .collect()
}

/// Where an end dragged to `p` sticks, within `snap` page px: one of the
/// five points of a shape first, else the nearest point of an outline.
/// `None` when nothing is that near.
pub(crate) fn stick(page: &Page, p: Point, snap: f64, exclude: NodeId) -> Option<Stick> {
    let targets = targets(page, exclude);
    // The five points win over the rest of the outline.
    let anchor = targets
        .iter()
        .flat_map(|id| {
            Anchor::ALL.into_iter().filter_map(move |anchor| {
                let point = LineNode::anchor_point(page, *id, anchor.unit())?;
                Some(Stick {
                    node: *id,
                    at: anchor.unit(),
                    point,
                })
            })
        })
        .filter(|s| (s.point - p).hypot() <= snap)
        .min_by(|a, b| (a.point - p).hypot().total_cmp(&(b.point - p).hypot()));
    if anchor.is_some() {
        return anchor;
    }
    targets
        .iter()
        .filter_map(|id| {
            let (at, point) = outline_point(page, *id, p)?;
            Some(Stick {
                node: *id,
                at,
                point,
            })
        })
        .filter(|s| (s.point - p).hypot() <= snap)
        .min_by(|a, b| (a.point - p).hypot().total_cmp(&(b.point - p).hypot()))
}

/// Where a connector drawn out of a shape ends when let go at `p` (spec
/// 152): where [`stick`] puts it, else, inside another shape, the nearest
/// point of that shape's outline, so a drop anywhere on a shape connects.
pub(crate) fn connect_target(page: &Page, p: Point, snap: f64, exclude: NodeId) -> Option<Stick> {
    if let Some(stuck) = stick(page, p, snap, exclude) {
        return Some(stuck);
    }
    // The smallest shape around `p`: a shape on another one wins.
    targets(page, exclude)
        .into_iter()
        .filter_map(|id| {
            let b = page_box(page, id)?;
            b.contains(p).then_some((b.area(), id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .and_then(|(_, id)| {
            let (at, point) = outline_point(page, id, p)?;
            Some(Stick {
                node: id,
                at,
                point,
            })
        })
}

/// The point of `node`'s outline nearest to `p`, as a point of its unit
/// box and on the page; the outline of a path is followed point by point.
pub(crate) fn outline_point(page: &Page, node: NodeId, p: Point) -> Option<([f64; 2], Point)> {
    let target = page.node(node)?;
    let placement = LineNode::target_box(page, node)?;
    let (w, h) = (placement.w, placement.h);
    if !(w > 0.0 || h > 0.0) {
        return None;
    }
    let transform = placement.to_transform();
    let local = transform.inverse() * p;
    let nearest = match &target.kind {
        NodeKind::Line(_) | NodeKind::Extension(_) => return None,
        NodeKind::Shape(shape) => match &shape.geometry {
            ShapeGeometry::Ellipse => {
                // Along the ray from the centre: on the ellipse.
                let (rx, ry) = (w / 2.0, h / 2.0);
                let d = local - Point::new(rx, ry);
                let scale = ((d.x / rx).powi(2) + (d.y / ry).powi(2)).sqrt();
                if scale <= f64::EPSILON {
                    Point::new(rx, 0.0)
                } else {
                    Point::new(rx, ry) + d / scale
                }
            }
            ShapeGeometry::Path(path) => {
                let mut best: Option<Point> = None;
                let mut last = Point::ZERO;
                let mut start = Point::ZERO;
                let mut consider = |a: Point, b: Point| {
                    let q = nearest_on_segment(local, a, b);
                    if best.is_none_or(|n| (n - local).hypot() > (q - local).hypot()) {
                        best = Some(q);
                    }
                };
                let outline = crate::shapes::bez(path, w, h);
                kurbo::flatten(outline.elements().iter().copied(), 0.25, |el| match el {
                    kurbo::PathEl::MoveTo(p) => {
                        last = p;
                        start = p;
                    }
                    kurbo::PathEl::LineTo(p) => {
                        consider(last, p);
                        last = p;
                    }
                    kurbo::PathEl::ClosePath => {
                        consider(last, start);
                        last = start;
                    }
                    _ => {}
                });
                best?
            }
            ShapeGeometry::Rect => box_point(local, w, h),
        },
        NodeKind::Group(_)
        | NodeKind::Text(_)
        | NodeKind::Image(_)
        | NodeKind::Frame(_)
        | NodeKind::Qr(_)
        | NodeKind::Table(_)
        | NodeKind::Chart(_)
        | NodeKind::Model3d(_)
        | NodeKind::Mockup(_) => box_point(local, w, h),
    };
    let unit = |v: f64, side: f64| if side > 0.0 { v / side } else { 0.5 };
    Some((
        [unit(nearest.x, w), unit(nearest.y, h)],
        transform * nearest,
    ))
}

/// The outline of `node` on the page, as closed rings of page px: what is
/// lit while a line end sticks to it.
pub(crate) fn outline(page: &Page, node: NodeId) -> Vec<Vec<Point>> {
    let Some(target) = page.node(node) else {
        return Vec::new();
    };
    let Some(p) = LineNode::target_box(page, node) else {
        return Vec::new();
    };
    let (w, h) = (p.w, p.h);
    let transform = p.to_transform();
    let path = match &target.kind {
        NodeKind::Shape(shape) => match &shape.geometry {
            ShapeGeometry::Ellipse => kurbo::Shape::to_path(
                &kurbo::Ellipse::from_rect(kurbo::Rect::new(0.0, 0.0, w, h)),
                0.1,
            ),
            ShapeGeometry::Path(path) => crate::shapes::bez(path, w, h),
            ShapeGeometry::Rect => kurbo::Shape::to_path(&kurbo::Rect::new(0.0, 0.0, w, h), 0.1),
        },
        // A frame is lit along its shape (spec 066).
        NodeKind::Frame(frame) => match &frame.clip_shape {
            ShapeGeometry::Ellipse => kurbo::Shape::to_path(
                &kurbo::Ellipse::from_rect(kurbo::Rect::new(0.0, 0.0, w, h)),
                0.1,
            ),
            ShapeGeometry::Path(path) => crate::shapes::bez(path, w, h),
            ShapeGeometry::Rect => {
                let r = frame.corner_radius.max(0.0).min(w.min(h) / 2.0);
                kurbo::Shape::to_path(&kurbo::RoundedRect::new(0.0, 0.0, w, h, r), 0.1)
            }
        },
        NodeKind::Text(_) | NodeKind::Image(_) | NodeKind::Group(_) => {
            kurbo::Shape::to_path(&kurbo::Rect::new(0.0, 0.0, w, h), 0.1)
        }
        _ => return Vec::new(),
    };
    let mut rings: Vec<Vec<Point>> = Vec::new();
    kurbo::flatten(path.elements().iter().copied(), 0.25, |el| match el {
        kurbo::PathEl::MoveTo(q) => rings.push(vec![transform * q]),
        kurbo::PathEl::LineTo(q) => {
            if let Some(ring) = rings.last_mut() {
                ring.push(transform * q);
            }
        }
        _ => {}
    });
    rings
}

/// The point of the edge of a `w` × `h` box nearest to `p`.
fn box_point(p: Point, w: f64, h: f64) -> Point {
    let corners = [
        (Point::new(0.0, 0.0), Point::new(w, 0.0)),
        (Point::new(w, 0.0), Point::new(w, h)),
        (Point::new(w, h), Point::new(0.0, h)),
        (Point::new(0.0, h), Point::new(0.0, 0.0)),
    ];
    corners
        .into_iter()
        .map(|(a, b)| nearest_on_segment(p, a, b))
        .min_by(|a, b| (*a - p).hypot().total_cmp(&(*b - p).hypot()))
        .unwrap_or(p)
}

/// The point of the segment from `a` to `b` nearest to `p`.
pub(crate) fn nearest_on_segment(p: Point, a: Point, b: Point) -> Point {
    let ab = b - a;
    let len = ab.hypot2();
    if len <= f64::EPSILON {
        return a;
    }
    let t = ((p - a).dot(ab) / len).clamp(0.0, 1.0);
    a + ab * t
}

/// `line` placed at `placement` on `page` with end `which` (0 the start,
/// 1 the end) moved to `point`, stuck to `attach` or loose: the new line
/// and the box around its two ends, upright.
pub(crate) fn with_end(
    line: &LineNode,
    placement: &Placement,
    page: &Page,
    which: usize,
    point: Point,
    attach: Option<Attachment>,
) -> (LineNode, Placement) {
    let mut ends = line.ends(page, placement);
    ends[which.min(1)] = point;
    let [a, b] = ends;
    let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
    let (w, h) = ((a.x - b.x).abs(), (a.y - b.y).abs());
    let unit = |p: Point| {
        [
            if w > 0.0 { (p.x - x0) / w } else { 0.5 },
            if h > 0.0 { (p.y - y0) / h } else { 0.5 },
        ]
    };
    let mut next = line.clone();
    next.start.at = unit(a);
    next.end.at = unit(b);
    if which == 0 {
        next.start.attached = attach;
    } else {
        next.end.attached = attach;
    }
    (next, Placement::new(x0, y0, w, h))
}

/// A handle of a selected line that bends it (spec 152).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Handle {
    /// The middle of a segment of a straight or curved line: dragged, it
    /// adds a bend there.
    Mid(usize),
    /// A bend, by its place among the bends.
    Bend(usize),
    /// A middle segment of an elbow, moved across itself.
    Segment(usize),
}

/// The handles `line` offers along its `route`, in page px: its bends and
/// the middle of each segment, or the middle segments of an elbow.
pub(crate) fn handles(line: &LineNode, route: &LinePath) -> Vec<(Handle, Point)> {
    let segments = route.points.len().saturating_sub(1);
    if line.route == LineRoute::Elbow {
        return route
            .handles()
            .into_iter()
            .enumerate()
            .filter(|(i, _)| *i > 0 && i + 1 < segments)
            .map(|(i, p)| (Handle::Segment(i), p))
            .collect();
    }
    let bends = route
        .points
        .iter()
        .skip(1)
        .take(segments.saturating_sub(1))
        .enumerate()
        .map(|(i, p)| (Handle::Bend(i), *p));
    let mids = route
        .handles()
        .into_iter()
        .enumerate()
        .map(|(i, p)| (Handle::Mid(i), p));
    bends.chain(mids).collect()
}

/// `line` placed at `placement` on `page` with `handle` dragged by `moved`
/// page px: a bend added or moved, or an elbow segment moved across
/// itself. `None` when the handle is not one of the line's.
pub(crate) fn bent(
    line: &LineNode,
    page: &Page,
    placement: &Placement,
    handle: Handle,
    moved: gafira_geom::Vec2,
) -> Option<LineNode> {
    let route = line.route(page, placement);
    let ends = line.ends(page, placement);
    let elbow = line.route == LineRoute::Elbow;
    let mut next = line.clone();
    match handle {
        Handle::Mid(i) if !elbow => {
            let p = *route.handles().get(i)? + moved;
            next.bends
                .insert(i.min(next.bends.len()), gafira_doc::bend_of(ends, p));
        }
        Handle::Bend(i) if !elbow => {
            let p = *route.points.get(i + 1)? + moved;
            *next.bends.get_mut(i)? = gafira_doc::bend_of(ends, p);
        }
        Handle::Segment(i) if elbow => {
            let segments = route.points.len().saturating_sub(1);
            if i == 0 || i + 1 >= segments {
                return None;
            }
            let across = if (route.points[i].y - route.points[i + 1].y).abs() < 1e-9 {
                moved.y
            } else {
                moved.x
            };
            let of = u32::try_from(segments).ok()?;
            let segment = u32::try_from(i).ok()?;
            let by = line
                .shifts
                .iter()
                .find(|s| s.segment == segment && s.of == of)
                .map_or(0.0, |s| s.by);
            next.shifts.retain(|s| s.of == of && s.segment != segment);
            next.shifts.push(SegmentShift {
                segment,
                of,
                by: by + across,
            });
        }
        _ => return None,
    }
    Some(next)
}

/// `line` with `handle` put back: a bend removed, an elbow segment back in
/// its own place. `None` for the middle of a segment.
pub(crate) fn unbent(line: &LineNode, handle: Handle) -> Option<LineNode> {
    let mut next = line.clone();
    match handle {
        Handle::Bend(i) if i < next.bends.len() => {
            next.bends.remove(i);
        }
        Handle::Segment(i) => {
            let segment = u32::try_from(i).ok()?;
            next.shifts.retain(|s| s.segment != segment);
        }
        _ => return None,
    }
    Some(next)
}

/// How far out of a side the handle that starts a connector sits, in
/// screen px (spec 152).
pub(crate) const CONNECT_GAP_PX: f64 = 18.0;

/// Where the handle that starts a connector from `anchor` of `node` sits,
/// in page px, `gap` page px out of the side; `None` for the middle or
/// when the node is not drawn.
pub(crate) fn connect_handle(page: &Page, node: NodeId, anchor: Anchor, gap: f64) -> Option<Point> {
    if anchor == Anchor::Center {
        return None;
    }
    let side = LineNode::anchor_point(page, node, anchor.unit())?;
    let centre = LineNode::anchor_point(page, node, Anchor::Center.unit())?;
    let out = side - centre;
    let len = out.hypot();
    (len > f64::EPSILON).then(|| side + out * (gap / len))
}

/// The connector a drag from `anchor` of `from` to `to` (page px) makes
/// (spec 152): an elbow arrow stuck to that side and, when its end sticks
/// to a shape (`stuck`), to that one too; its box around its two ends.
pub(crate) fn connector(
    page: &Page,
    from: NodeId,
    anchor: Anchor,
    to: Point,
    stuck: Option<Stick>,
) -> Option<(LineNode, Placement)> {
    let start = LineNode::anchor_point(page, from, anchor.unit())?;
    let mut line = LineNode::new(
        gafira_doc::LineEnd::new([0.0, 0.0], gafira_doc::LineCap::None),
        gafira_doc::LineEnd::new([1.0, 1.0], gafira_doc::LineCap::Arrow),
        gafira_color::Color::Srgb(gafira_color::Rgba::new(0.1, 0.1, 0.1, 1.0)),
        2.0,
    );
    line.route = LineRoute::Elbow;
    line.start.attached = Some(Attachment::anchor(from, anchor));
    let base = Placement::new(start.x, start.y, 0.0, 0.0);
    let end = stuck.map_or(to, |s| s.point);
    let attach = stuck.map(|s| Attachment {
        node: s.node,
        at: s.at,
    });
    Some(with_end(&line, &base, page, 1, end, attach))
}

/// The lines of `page` stuck to `node` let go of it where they are now, as
/// the new line and its box: what is left when a group is ungrouped.
pub(crate) fn let_go(page: &Page, node: NodeId) -> Vec<(NodeId, LineNode, Placement)> {
    page.nodes
        .iter()
        .filter_map(|(id, on)| {
            let NodeKind::Line(line) = &on.kind else {
                return None;
            };
            let ends = line.ends(page, &on.base.placement);
            let mut now = (line.clone(), on.base.placement);
            let mut any = false;
            for (which, end) in [line.start, line.end].into_iter().enumerate() {
                if end.attached.is_some_and(|a| a.node == node) {
                    now = with_end(&now.0, &now.1, page, which, ends[which], None);
                    any = true;
                }
            }
            any.then_some((*id, now.0, now.1))
        })
        .collect()
}

/// The length of the segment from `a` to `b` and its angle in degrees,
/// clockwise from the right, in `[0, 360)`.
pub(crate) fn length_and_angle(a: Point, b: Point) -> (f64, f64) {
    let d = b - a;
    let angle = d.y.atan2(d.x).to_degrees();
    (d.hypot(), if angle < 0.0 { angle + 360.0 } else { angle })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gafira_color::{Color, Rgba};
    use gafira_doc::{ElementBase, LineCap, LineEnd, Node, PageId, PageSize, ShapeNode};
    use gafira_geom::{Length, Unit};

    use super::*;

    const RECT: NodeId = NodeId::new(2);
    const CIRCLE: NodeId = NodeId::new(3);
    const LINE: NodeId = NodeId::new(4);

    fn line() -> LineNode {
        LineNode {
            stroke_gradient: None,
            start: LineEnd::new([0.0, 0.0], LineCap::None),
            end: LineEnd::new([1.0, 1.0], LineCap::Arrow),
            color: Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0)),
            width: 2.0,
            dash: Default::default(),
            route: Default::default(),
            bends: Vec::new(),
            shifts: Vec::new(),
            label: None,
        }
    }

    /// A 200 × 100 rectangle at (100, 50), a circle of 100 at (400, 50)
    /// and a line in the box (10, 10)–(60, 40).
    fn page() -> Page {
        let size = PageSize {
            width: Length::new(600.0, Unit::Px),
            height: Length::new(400.0, Unit::Px),
        };
        let mut page = Page::new(PageId::new(1), String::new(), size);
        let shape = |id, at, geometry| {
            Node::new(
                ElementBase::new(id, at),
                NodeKind::Shape(ShapeNode::new(geometry)),
            )
        };
        page.nodes.insert(
            RECT,
            Arc::new(shape(
                RECT,
                Placement::new(100.0, 50.0, 200.0, 100.0),
                ShapeGeometry::Rect,
            )),
        );
        page.nodes.insert(
            CIRCLE,
            Arc::new(shape(
                CIRCLE,
                Placement::new(400.0, 50.0, 100.0, 100.0),
                ShapeGeometry::Ellipse,
            )),
        );
        page.nodes.insert(
            LINE,
            Arc::new(Node::new(
                ElementBase::new(LINE, Placement::new(10.0, 10.0, 50.0, 30.0)),
                NodeKind::Line(line()),
            )),
        );
        page.roots = vec![RECT, CIRCLE, LINE];
        page
    }

    fn near_point(a: Point, b: Point) -> bool {
        (a - b).hypot() < 1e-6
    }

    // S58-04: near one of the five points the end sticks to it; near the
    // outline elsewhere, to the nearest point of the outline (a circle's
    // too); far away, to nothing; never to the line itself.
    #[test]
    fn s58_04_nearest_anchor() {
        let page = page();
        let right = stick(&page, Point::new(305.0, 104.0), 12.0, LINE).expect("sticks");
        assert_eq!((right.node, right.at), (RECT, Anchor::Right.unit()));
        assert!(near_point(right.point, Point::new(300.0, 100.0)));
        let edge = stick(&page, Point::new(150.0, 45.0), 12.0, LINE).expect("sticks");
        assert_eq!(edge.node, RECT);
        assert!(
            near_point(edge.point, Point::new(150.0, 50.0)),
            "{:?}",
            edge.point
        );
        assert!((edge.at[0] - 0.25).abs() < 1e-9 && edge.at[1].abs() < 1e-9);
        let round =
            stick(&page, Point::new(450.0 + 36.0, 100.0 + 36.0), 12.0, LINE).expect("sticks");
        assert_eq!(round.node, CIRCLE);
        let on = round.point - Point::new(450.0, 100.0);
        assert!((on.hypot() - 50.0).abs() < 1.0, "on the circle: {on:?}");
        assert_eq!(stick(&page, Point::new(350.0, 250.0), 12.0, LINE), None);
        assert_eq!(near(&page, Point::new(330.0, 100.0), 40.0, LINE), [RECT]);
        assert!(near(&page, Point::new(20.0, 300.0), 40.0, LINE).is_empty());
        assert_eq!(
            outline_point(&page, LINE, Point::new(0.0, 0.0)),
            None,
            "not a line"
        );
    }

    // S58-04: moving one end keeps the other where it is, and the box is
    // the upright box of both ends; a stuck end keeps its connection.
    #[test]
    fn s58_04_with_end() {
        let page = page();
        let at = Placement::new(10.0, 10.0, 50.0, 30.0);
        let (moved, placement) = with_end(&line(), &at, &page, 1, Point::new(110.0, 0.0), None);
        assert_eq!(placement, Placement::new(10.0, 0.0, 100.0, 10.0));
        let ends = moved.ends(&page, &placement);
        assert!(
            near_point(ends[0], Point::new(10.0, 10.0))
                && near_point(ends[1], Point::new(110.0, 0.0))
        );
        let stuck = Attachment::anchor(RECT, Anchor::Left);
        let (moved, placement) = with_end(
            &line(),
            &at,
            &page,
            1,
            Point::new(100.0, 100.0),
            Some(stuck),
        );
        assert_eq!(moved.end.attached, Some(stuck));
        assert_eq!(moved.start.attached, None);
        assert!(near_point(
            moved.ends(&page, &placement)[1],
            Point::new(100.0, 100.0)
        ));
        assert_eq!(moved.end.cap, LineCap::Arrow, "the caps stay");
    }

    // S58-04: the label shows the length and the angle, clockwise.
    #[test]
    fn s58_04_length_and_angle() {
        let (len, angle) = length_and_angle(Point::new(0.0, 0.0), Point::new(30.0, 40.0));
        assert!((len - 50.0).abs() < 1e-9);
        assert!((angle - 53.130_102_354).abs() < 1e-6);
        let (_, up) = length_and_angle(Point::new(0.0, 0.0), Point::new(0.0, -10.0));
        assert!((up - 270.0).abs() < 1e-9);
    }

    // S152-06: a straight line offers the middle of its segment; dragging
    // it adds a bend there, which then moves on its own and goes away with
    // a double click.
    #[test]
    fn s152_06_bends_are_added_moved_and_removed() {
        let page = page();
        let placement = Placement::new(10.0, 10.0, 50.0, 30.0);
        let line = line();
        let offered = handles(&line, &line.route(&page, &placement));
        assert_eq!(offered, vec![(Handle::Mid(0), Point::new(35.0, 25.0))]);
        let one = bent(
            &line,
            &page,
            &placement,
            Handle::Mid(0),
            gafira_geom::Vec2::new(0.0, 40.0),
        )
        .expect("bent");
        let route = one.route(&page, &placement);
        assert!(
            near_point(route.points[1], Point::new(35.0, 65.0)),
            "{route:?}"
        );
        // Now the bend and the middle of each of its two segments.
        let offered = handles(&one, &route);
        assert!(offered.contains(&(Handle::Bend(0), route.points[1])));
        assert_eq!(
            offered
                .iter()
                .filter(|h| matches!(h.0, Handle::Mid(_)))
                .count(),
            2
        );
        let moved = bent(
            &one,
            &page,
            &placement,
            Handle::Bend(0),
            gafira_geom::Vec2::new(10.0, 0.0),
        )
        .expect("moved");
        let p = moved.route(&page, &placement).points[1];
        assert!(near_point(p, Point::new(45.0, 65.0)), "{p:?}");
        let flat = unbent(&moved, Handle::Bend(0)).expect("removed");
        assert!(flat.bends.is_empty());
    }

    // S152-06: an elbow offers its middle segments; dragging one moves it
    // across itself, and a double click puts it back.
    #[test]
    fn s152_06_an_elbow_segment_moves_across() {
        use gafira_doc::{Anchor, Attachment, LineRoute};
        let page = page();
        let placement = Placement::new(10.0, 10.0, 50.0, 30.0);
        let mut line = line();
        line.route = LineRoute::Elbow;
        line.start.attached = Some(Attachment::anchor(RECT, Anchor::Bottom));
        line.end.attached = Some(Attachment::anchor(CIRCLE, Anchor::Top));
        // Down out of the rectangle at (200, 150), up into the circle at
        // (450, 50): around, with a middle segment to move.
        let route = line.route(&page, &placement);
        let offered = handles(&line, &route);
        let segments: Vec<usize> = offered
            .iter()
            .filter_map(|h| match h.0 {
                Handle::Segment(i) => Some(i),
                _ => None,
            })
            .collect();
        assert!(!segments.is_empty(), "{route:?}");
        assert!(
            !offered
                .iter()
                .any(|h| matches!(h.0, Handle::Mid(_) | Handle::Bend(_)))
        );
        let i = segments[0];
        let horizontal = (route.points[i].y - route.points[i + 1].y).abs() < 1e-9;
        let moved = bent(
            &line,
            &page,
            &placement,
            Handle::Segment(i),
            gafira_geom::Vec2::new(25.0, 25.0),
        )
        .expect("moved");
        let after = moved.route(&page, &placement);
        if horizontal {
            assert!((after.points[i].y - route.points[i].y - 25.0).abs() < 1e-9);
        } else {
            assert!((after.points[i].x - route.points[i].x - 25.0).abs() < 1e-9);
        }
        let back = unbent(&moved, Handle::Segment(i)).expect("put back");
        assert_eq!(back.route(&page, &placement).points, route.points);
    }

    // S152-07: the handle out of a side starts a connector: an elbow arrow
    // stuck to that side and, dropped on another shape, to it as well.
    #[test]
    fn s152_07_a_connector_from_a_side() {
        use gafira_doc::LineRoute;
        let page = page();
        let handle = connect_handle(&page, RECT, Anchor::Right, 20.0).expect("a handle");
        assert!(near_point(handle, Point::new(320.0, 100.0)), "{handle:?}");
        assert_eq!(connect_handle(&page, RECT, Anchor::Center, 20.0), None);
        let target = stick(&page, Point::new(402.0, 98.0), 12.0, RECT);
        let (line, placement) =
            connector(&page, RECT, Anchor::Right, Point::new(402.0, 98.0), target).expect("made");
        assert_eq!(line.route, LineRoute::Elbow);
        assert_eq!(line.start.attached.map(|a| a.node), Some(RECT));
        assert_eq!(line.end.attached.map(|a| a.node), Some(CIRCLE));
        let route = line.route(&page, &placement);
        assert!(near_point(route.points[0], Point::new(300.0, 100.0)));
        assert!(near_point(
            *route.points.last().expect("end"),
            Point::new(400.0, 100.0)
        ));
        // Dropped on nothing, its end stays loose where it was let go.
        let (loose, at) =
            connector(&page, RECT, Anchor::Bottom, Point::new(200.0, 300.0), None).expect("made");
        assert!(loose.end.attached.is_none());
        let ends = loose.ends(&page, &at);
        assert!(near_point(ends[1], Point::new(200.0, 300.0)), "{ends:?}");
        // Let go inside a shape, far from its outline, it still connects:
        // to the nearest point of the outline.
        let inside = connect_target(&page, Point::new(450.0, 70.0), 4.0, RECT).expect("inside");
        assert_eq!(inside.node, CIRCLE);
        assert!(
            near_point(inside.point, Point::new(450.0, 50.0)),
            "{inside:?}"
        );
        assert_eq!(
            connect_target(&page, Point::new(200.0, 300.0), 4.0, RECT),
            None
        );
    }
}
