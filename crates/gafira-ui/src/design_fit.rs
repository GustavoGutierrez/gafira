//! A page fitted to a new size (spec 135, «Redimensionar»): the plan that
//! says where every element goes, and the page that follows it.
//!
//! Three ways to treat the content:
//!
//! - [`Mode::PageOnly`]: the page changes and the content keeps its size;
//!   the anchor says which part of the page stays in place.
//! - [`Mode::Scale`]: the content is scaled as one piece by the largest
//!   factor that keeps the old page whole, and set by the anchor. What
//!   covered the whole page still covers it.
//! - [`Mode::Adapt`]: with other proportions, what covered the page or
//!   crossed it from edge to edge still does, and the rest is moved in
//!   blocks: elements that touch or sit close and in line travel together,
//!   at one scale for the whole page, each block keeping its share of the
//!   free room around it. A bounded number of scales is tried, largest
//!   first; one that pushes a block out of the page or over another is
//!   dropped. When none stands, the content is scaled as one piece.
//!
//! The plan is pure: the same page and request give the same page and the
//! same notices, in the same order.

use std::collections::BTreeMap;
use std::sync::Arc;

use gafira_doc::{
    Dpi, Guide, GuideAxis, LineNode, Node, NodeId, NodeKind, Page, PageId, PageSize, Placement,
    ShapeGeometry, TableNode, TextNode,
};
use gafira_geom::{Length, Point, Unit};

use crate::textbox;

/// How the content follows the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mode {
    /// «Solo página».
    PageOnly,
    /// «Escalar contenido».
    Scale,
    /// «Adaptar composición».
    #[default]
    Adapt,
}

/// Which part of the page stays in place: 0, 0.5 or 1 on each axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub x: f64,
    pub y: f64,
}

impl Anchor {
    pub const CENTRE: Self = Self { x: 0.5, y: 0.5 };
}

impl Default for Anchor {
    fn default() -> Self {
        Self::CENTRE
    }
}

/// What is asked of a page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Request {
    pub size: PageSize,
    pub mode: Mode,
    pub anchor: Anchor,
}

/// What a notice is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NoticeKind {
    /// The composition could not be adapted without pushing elements out
    /// or over each other: the content was scaled as one piece.
    Uniform,
    /// An element that was inside the page is now partly or wholly out.
    Outside,
    /// Letters that were readable are now under [`SMALL_TEXT`] px.
    SmallText,
}

/// Something of the result the person should look at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notice {
    pub kind: NoticeKind,
    pub page: PageId,
    pub node: Option<NodeId>,
}

/// A page at its new size and what to look at in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Fitted {
    pub page: Page,
    pub notices: Vec<Notice>,
}

/// Letters under this size, in px, are hard to read.
pub const SMALL_TEXT: f64 = 6.0;

/// Proportions closer than this, as a factor, are the same proportion.
const SAME_PROPORTION: f64 = 1.005;
/// How close to an edge of the page touches it, as a share of its shorter
/// side.
const EDGE: f64 = 0.01;
/// How close two elements are neighbours, as a share of the shorter side.
const NEAR: f64 = 0.04;
/// A band at least this share of the page deep grows with the page; a
/// thinner one, a bar, grows with the content.
const THICK: f64 = 0.3;
/// The most of its host a block may take, unless it took more before.
const ROOM: f64 = 0.88;
/// Two elements travel together when one covers this share of the other.
const JOINED: f64 = 0.2;
/// Blocks share a row or a column when this share of the shorter one
/// faces the other.
const IN_LINE: f64 = 0.25;
/// Two blocks are over each other when the share one covers of the other
/// grows by more than this.
const OVER: f64 = 0.03;
/// How many scales are tried for a page.
const CANDIDATES: usize = 6;

/// A box along the axes of the page.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bx {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

impl Bx {
    fn w(&self) -> f64 {
        self.x1 - self.x0
    }

    fn h(&self) -> f64 {
        self.y1 - self.y0
    }

    fn area(&self) -> f64 {
        self.w().max(0.0) * self.h().max(0.0)
    }

    fn union(&self, other: &Self) -> Self {
        Self {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }

    /// How much of each axis the two share; negative is the gap.
    fn shared(&self, other: &Self) -> (f64, f64) {
        (
            self.x1.min(other.x1) - self.x0.max(other.x0),
            self.y1.min(other.y1) - self.y0.max(other.y0),
        )
    }

    /// Whether `other` lies wholly in it.
    fn contains(&self, other: &Self) -> bool {
        other.x0 >= self.x0 && other.y0 >= self.y0 && other.x1 <= self.x1 && other.y1 <= self.y1
    }

    fn overlap(&self, other: &Self) -> f64 {
        let (x, y) = self.shared(other);
        x.max(0.0) * y.max(0.0)
    }

    /// Whether it lies in a `w` × `h` page, `slack` allowed.
    fn inside(&self, w: f64, h: f64, slack: f64) -> bool {
        self.x0 >= -slack && self.y0 >= -slack && self.x1 <= w + slack && self.y1 <= h + slack
    }
}

/// The box around `placement` as it is drawn: turned, sheared and all.
fn bounds(placement: &Placement) -> Bx {
    let transform = placement.to_transform();
    let corners = [
        (0.0, 0.0),
        (placement.w, 0.0),
        (placement.w, placement.h),
        (0.0, placement.h),
    ]
    .map(|(x, y)| transform * Point::new(x, y));
    let mut out = Bx {
        x0: f64::INFINITY,
        y0: f64::INFINITY,
        x1: f64::NEG_INFINITY,
        y1: f64::NEG_INFINITY,
    };
    for corner in corners {
        out.x0 = out.x0.min(corner.x);
        out.y0 = out.y0.min(corner.y);
        out.x1 = out.x1.max(corner.x);
        out.y1 = out.y1.max(corner.y);
    }
    out
}

/// Where an element goes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Map {
    /// Scaled by `s` and moved: its shape is kept.
    Uniform { s: f64, dx: f64, dy: f64 },
    /// Its box stretched by `sx` and `sy` and moved; its outline, corners
    /// and letters scaled by `s`.
    Stretch {
        sx: f64,
        sy: f64,
        dx: f64,
        dy: f64,
        s: f64,
    },
}

impl Map {
    fn of(&self, b: &Bx) -> Bx {
        let (sx, sy, dx, dy) = match *self {
            Self::Uniform { s, dx, dy } => (s, s, dx, dy),
            Self::Stretch { sx, sy, dx, dy, .. } => (sx, sy, dx, dy),
        };
        Bx {
            x0: b.x0 * sx + dx,
            y0: b.y0 * sy + dy,
            x1: b.x1 * sx + dx,
            y1: b.y1 * sy + dy,
        }
    }

    fn apply(&self, node: &mut Node) {
        let p = &mut node.base.placement;
        match *self {
            Self::Uniform { s, dx, dy } => {
                p.x = p.x * s + dx;
                p.y = p.y * s + dy;
                p.w *= s;
                p.h *= s;
                scale_lengths(node, s);
            }
            Self::Stretch { sx, sy, dx, dy, s } => {
                p.x = p.x * sx + dx;
                p.y = p.y * sy + dy;
                p.w *= sx;
                p.h *= sy;
                scale_lengths(node, s);
            }
        }
    }
}

/// Every length of `node` that is in px of the document, `s` times as
/// long: letters, outlines, corners, the rows and columns of a table and
/// the lengths of its finishes. Its box is not touched.
fn scale_lengths(node: &mut Node, s: f64) {
    if s == 1.0 {
        return;
    }
    match &mut node.kind {
        NodeKind::Text(text) => text.content = textbox::scaled(&text.content, s),
        NodeKind::Shape(shape) => {
            shape.corner_radius *= s;
            if let Some(stroke) = &mut shape.stroke {
                stroke.width *= s;
            }
            if let Some(text) = &mut shape.text {
                text.content = textbox::scaled(&text.content, s);
            }
        }
        NodeKind::Line(line) => line.width = (line.width * s).min(LineNode::MAX_WIDTH),
        NodeKind::Frame(frame) => {
            frame.corner_radius *= s;
            if let Some(stroke) = &mut frame.stroke {
                stroke.width *= s;
            }
        }
        NodeKind::Table(table) => {
            for side in table.columns.iter_mut().chain(table.rows.iter_mut()) {
                *side *= s;
            }
            table.spacing = (table.spacing * s).min(TableNode::MAX_SPACING);
            table.padding = (table.padding * s).min(TableNode::MAX_SPACING);
            for cell in &mut table.cells {
                let style = &mut cell.style;
                style.size = (style.size * s).clamp(1.0, TextNode::MAX_SIZE);
                let b = &mut style.borders;
                for stroke in [&mut b.top, &mut b.right, &mut b.bottom, &mut b.left]
                    .into_iter()
                    .flatten()
                {
                    stroke.width *= s;
                }
            }
        }
        _ => {}
    }
    node.base.finish.scale_lengths(s);
}

/// What an element is to the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    /// It covers the page.
    Background,
    /// It crosses the page from left to right.
    BandX,
    /// It crosses the page from top to bottom.
    BandY,
    /// The rest.
    Content,
}

/// A root of the page with everything under it: it moves as one piece.
struct Piece {
    root: NodeId,
    bx: Bx,
    class: Class,
    /// Its box may change proportions: a rectangle, a path or a frame, not
    /// turned.
    stretches: bool,
    visible: bool,
    /// Its smallest letters, in px, when it has any.
    letters: Option<f64>,
}

/// The ids under `root`, itself first, back to front.
pub(crate) fn members(page: &Page, root: NodeId) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        // A node met twice is a broken tree: it is taken once.
        if out.contains(&id) {
            continue;
        }
        if let Some(node) = page.node(id) {
            out.push(id);
            stack.extend(node.children.iter().rev().copied());
        }
    }
    out
}

/// The smallest letters of `node`, in px.
fn letters(node: &Node) -> Option<f64> {
    let smallest = |text: &gafira_doc::RichText| {
        text.paragraphs
            .iter()
            .flat_map(|p| p.spans.iter())
            .filter(|span| !span.text.trim().is_empty())
            .map(|span| span.style.size)
            .fold(None, |least: Option<f64>, size| {
                Some(least.map_or(size, |l| l.min(size)))
            })
    };
    match &node.kind {
        NodeKind::Text(text) => smallest(&text.content),
        NodeKind::Shape(shape) => shape.text.as_ref().and_then(|t| smallest(&t.content)),
        NodeKind::Table(table) => table
            .cells
            .iter()
            .filter(|cell| !cell.text.trim().is_empty())
            .map(|cell| cell.style.size)
            .fold(None, |least: Option<f64>, size| {
                Some(least.map_or(size, |l| l.min(size)))
            }),
        _ => None,
    }
}

/// The pieces of `page`, back to front, on a `w` × `h` page.
fn pieces(page: &Page, w: f64, h: f64) -> Vec<Piece> {
    let edge = (EDGE * w.min(h)).max(0.5);
    page.roots
        .iter()
        .filter_map(|&root| {
            let node = page.node(root)?;
            let ids = members(page, root);
            let mut bx: Option<Bx> = None;
            let mut small: Option<f64> = None;
            for id in &ids {
                let Some(member) = page.node(*id) else {
                    continue;
                };
                if let Some(size) = letters(member) {
                    small = Some(small.map_or(size, |s| s.min(size)));
                }
                // A group is as large as what it holds.
                if matches!(member.kind, NodeKind::Group(_)) && !member.children.is_empty() {
                    continue;
                }
                let b = bounds(&member.base.placement);
                bx = Some(bx.map_or(b, |all| all.union(&b)));
            }
            let bx = bx?;
            if ![bx.x0, bx.y0, bx.x1, bx.y1].iter().all(|v| v.is_finite()) {
                return None;
            }
            let p = &node.base.placement;
            let straight = p.rotation_deg == 0.0 && p.skew == 0.0 && p.skew_y == 0.0;
            let single = node.children.is_empty();
            // What may be a background or a band: a shape, a frame or an
            // image on its own. An ellipse or a turned shape is not: it
            // would have to lose its form to follow the page.
            let (structural, stretches) = match &node.kind {
                NodeKind::Shape(shape) => {
                    let ok = single && straight && shape.geometry != ShapeGeometry::Ellipse;
                    (ok, ok)
                }
                NodeKind::Frame(frame) => {
                    let ok = single && straight && frame.clip_shape != ShapeGeometry::Ellipse;
                    (ok, ok)
                }
                NodeKind::Image(_) => (single && straight, false),
                _ => (false, false),
            };
            let left = bx.x0 <= edge;
            let right = bx.x1 >= w - edge;
            let top = bx.y0 <= edge;
            let bottom = bx.y1 >= h - edge;
            let class = if !structural {
                Class::Content
            } else if left && right && top && bottom {
                Class::Background
            } else if left && right {
                Class::BandX
            } else if top && bottom {
                Class::BandY
            } else {
                Class::Content
            };
            Some(Piece {
                root,
                bx,
                class,
                stretches,
                visible: node.base.visible,
                letters: small,
            })
        })
        .collect()
}

/// Where a length of `len` that sat at `pos` in a host from `h0` of `l0`
/// goes when it is `len1` long, `s` times as long, in a host from `h1` of
/// `l1`. `edge` is how close to an end touches it.
///
/// Clear of both ends, its middle keeps its place along the host, so the
/// room before and after it grows alike and what was centred stays
/// centred; it is not pushed out of a host it fits in. Touching an end,
/// it still touches it. Sticking out of one end, it sticks out as much,
/// at its new scale: an ornament cut by the edge of the page stays cut
/// the same.
fn placed(
    (pos, len): (f64, f64),
    (h0, l0): (f64, f64),
    (len1, s): (f64, f64),
    (h1, l1): (f64, f64),
    edge: f64,
) -> f64 {
    let before = pos - h0;
    let after = h0 + l0 - (pos + len);
    let middle = || {
        let share = if l0 > 0.0 {
            (pos + len / 2.0 - h0) / l0
        } else {
            0.5
        };
        h1 + share * l1 - len1 / 2.0
    };
    match (before >= -edge, after >= -edge) {
        (true, true) if before <= edge && after <= edge => h1 + (l1 - len1) / 2.0,
        (true, true) if before <= edge => h1 + before * s,
        (true, true) if after <= edge => h1 + l1 - len1 - after * s,
        (true, true) => {
            let at = middle();
            if l1 >= len1 {
                at.clamp(h1, h1 + l1 - len1)
            } else {
                at
            }
        }
        (false, true) => h1 + before * s,
        (true, false) => h1 + l1 - len1 - after * s,
        (false, false) => middle(),
    }
}

/// The sizes of a fit.
#[derive(Clone, Copy)]
struct Sizes {
    w0: f64,
    h0: f64,
    w1: f64,
    h1: f64,
}

impl Sizes {
    fn kx(&self) -> f64 {
        self.w1 / self.w0
    }

    fn ky(&self) -> f64 {
        self.h1 / self.h0
    }

    fn least(&self) -> f64 {
        self.kx().min(self.ky())
    }

    fn most(&self) -> f64 {
        self.kx().max(self.ky())
    }

    fn same_proportion(&self) -> bool {
        (self.kx() / self.ky()).ln().abs() <= SAME_PROPORTION.ln()
    }

    /// How close to an edge of the new page touches it.
    fn edge1(&self) -> f64 {
        (EDGE * self.w1.min(self.h1)).max(0.5)
    }

    /// How close to an edge of the old page touches it.
    fn edge0(&self) -> f64 {
        (EDGE * self.w0.min(self.h0)).max(0.5)
    }

    fn page0(&self) -> Bx {
        Bx {
            x0: 0.0,
            y0: 0.0,
            x1: self.w0,
            y1: self.h0,
        }
    }

    fn page1(&self) -> Bx {
        Bx {
            x0: 0.0,
            y0: 0.0,
            x1: self.w1,
            y1: self.h1,
        }
    }
}

/// Where a background goes: over the whole new page. A box that may
/// stretch follows the page side by side; an image grows until it covers
/// it, about its own middle.
fn cover(piece: &Piece, z: Sizes, s: f64) -> Map {
    if piece.stretches {
        return Map::Stretch {
            sx: z.kx(),
            sy: z.ky(),
            dx: 0.0,
            dy: 0.0,
            s,
        };
    }
    let k = z.most();
    let (cx, cy) = (
        (piece.bx.x0 + piece.bx.x1) / 2.0,
        (piece.bx.y0 + piece.bx.y1) / 2.0,
    );
    Map::Uniform {
        s: k,
        dx: cx * z.kx() - cx * k,
        dy: cy * z.ky() - cy * k,
    }
}

/// Where a band goes: still from edge to edge. Along the page it follows
/// it; across, a thick band grows with the page and a bar with the
/// content, `s`, and it keeps its place between the two edges.
fn band(piece: &Piece, z: Sizes, s: f64) -> Map {
    let b = &piece.bx;
    let along_x = piece.class == Class::BandX;
    let edge = z.edge1();
    let (along, share, page) = if along_x {
        (z.kx(), b.h() / z.h0, z.ky())
    } else {
        (z.ky(), b.w() / z.w0, z.kx())
    };
    // An image keeps its proportions: as long as the page.
    let across = if !piece.stretches {
        along
    } else if share >= THICK {
        page
    } else {
        s
    };
    let (dx, dy) = if along_x {
        let y = placed(
            (b.y0, b.h()),
            (0.0, z.h0),
            (b.h() * across, across),
            (0.0, z.h1),
            edge,
        );
        (0.0, y - b.y0 * across)
    } else {
        let x = placed(
            (b.x0, b.w()),
            (0.0, z.w0),
            (b.w() * across, across),
            (0.0, z.w1),
            edge,
        );
        (x - b.x0 * across, 0.0)
    };
    if !piece.stretches {
        return Map::Uniform { s: along, dx, dy };
    }
    let (sx, sy) = if along_x {
        (along, across)
    } else {
        (across, along)
    };
    Map::Stretch { sx, sy, dx, dy, s }
}

/// Elements that travel together, and the band they sit on, if any.
struct Block {
    /// Indices into the pieces.
    pieces: Vec<usize>,
    bx: Bx,
    /// The index of the band that holds it.
    host: Option<usize>,
    visible: bool,
}

/// The band that holds `piece`: the smallest one with most of it inside.
fn host_of(at: usize, all: &[Piece]) -> Option<usize> {
    let piece = &all[at];
    let mut best: Option<(usize, f64)> = None;
    for (i, band) in all.iter().enumerate() {
        if i == at || !matches!(band.class, Class::BandX | Class::BandY) || !band.visible {
            continue;
        }
        let held = if piece.bx.area() > 0.0 {
            piece.bx.overlap(&band.bx) >= 0.85 * piece.bx.area()
        } else {
            let (cx, cy) = (
                (piece.bx.x0 + piece.bx.x1) / 2.0,
                (piece.bx.y0 + piece.bx.y1) / 2.0,
            );
            cx >= band.bx.x0 && cx <= band.bx.x1 && cy >= band.bx.y0 && cy <= band.bx.y1
        };
        if held && best.is_none_or(|(_, area)| band.bx.area() < area) {
            best = Some((i, band.bx.area()));
        }
    }
    best.map(|(i, _)| i)
}

/// How much of the smaller of two boxes the other covers, 0 to 1.
fn covered(a: &Bx, b: &Bx) -> f64 {
    let least = a.area().min(b.area());
    if least > 0.0 {
        a.overlap(b) / least
    } else {
        0.0
    }
}

/// Whether two elements travel together: one covers a good part of the
/// other, or they sit close and in line (most of the shorter one faces
/// the other). An ornament cut by the edge of the page, `pinned`, belongs
/// to that edge: it takes with it only what lies on it.
fn together(a: &Bx, b: &Bx, near: f64, pinned: bool) -> bool {
    if covered(a, b) >= JOINED {
        return true;
    }
    if pinned {
        return false;
    }
    let (x, y) = a.shared(b);
    let facing_x = x >= 0.5 * a.w().min(b.w()) && x > 0.0;
    let facing_y = y >= 0.5 * a.h().min(b.h()) && y > 0.0;
    (facing_x && y >= -near) || (facing_y && x >= -near)
}

/// The content of the page in blocks, in the order of their first piece.
fn blocks(all: &[Piece], near: f64, page: &Bx) -> Vec<Block> {
    let content: Vec<usize> = (0..all.len())
        .filter(|&i| all[i].class == Class::Content)
        .collect();
    let hosts: Vec<Option<usize>> = content.iter().map(|&i| host_of(i, all)).collect();
    // Union-find over the content, joined only on the same host.
    let mut parent: Vec<usize> = (0..content.len()).collect();
    fn find(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    for a in 0..content.len() {
        for b in a + 1..content.len() {
            let (pa, pb) = (&all[content[a]], &all[content[b]]);
            let pinned = !page.contains(&pa.bx) || !page.contains(&pb.bx);
            if hosts[a] == hosts[b] && together(&pa.bx, &pb.bx, near, pinned) {
                let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
                if ra != rb {
                    parent[ra.max(rb)] = ra.min(rb);
                }
            }
        }
    }
    let mut out: BTreeMap<usize, Block> = BTreeMap::new();
    for (at, &piece) in content.iter().enumerate() {
        let root = find(&mut parent, at);
        let entry = out.entry(root).or_insert_with(|| Block {
            pieces: Vec::new(),
            bx: all[piece].bx,
            host: hosts[at],
            visible: false,
        });
        entry.pieces.push(piece);
        entry.bx = entry.bx.union(&all[piece].bx);
        entry.visible |= all[piece].visible;
    }
    out.into_values().collect()
}

/// The room a block that no band holds has: the page, short of the bands
/// it sits beside. A block left of a panel stays left of it; one under a
/// header stays under it. As it was, and as it is with `maps`.
fn room(block: &Bx, all: &[Piece], maps: &[Map], z: Sizes) -> (Bx, Bx) {
    let (mut r0, mut r1) = (z.page0(), z.page1());
    for (piece, map) in all.iter().zip(maps) {
        if !piece.visible {
            continue;
        }
        let band = &piece.bx;
        let now = map.of(band);
        let (x, y) = block.shared(band);
        match piece.class {
            Class::BandY if x <= 0.15 * block.w() => {
                if block.x0 + block.x1 < band.x0 + band.x1 {
                    if band.x0 > r0.x0 && now.x0 > r1.x0 {
                        r0.x1 = r0.x1.min(band.x0);
                        r1.x1 = r1.x1.min(now.x0);
                    }
                } else if band.x1 < r0.x1 && now.x1 < r1.x1 {
                    r0.x0 = r0.x0.max(band.x1);
                    r1.x0 = r1.x0.max(now.x1);
                }
            }
            Class::BandX if y <= 0.15 * block.h() => {
                if block.y0 + block.y1 < band.y0 + band.y1 {
                    if band.y0 > r0.y0 && now.y0 > r1.y0 {
                        r0.y1 = r0.y1.min(band.y0);
                        r1.y1 = r1.y1.min(now.y0);
                    }
                } else if band.y1 < r0.y1 && now.y1 < r1.y1 {
                    r0.y0 = r0.y0.max(band.y1);
                    r1.y0 = r1.y0.max(now.y1);
                }
            }
            _ => {}
        }
    }
    (r0, r1)
}

/// The maps of every piece for the content at scale `s`, and how many
/// blocks it leaves out of place: out of the page, too large for their
/// host, or over something they were clear of.
fn layout(all: &[Piece], groups: &[Block], z: Sizes, s: f64) -> (Vec<Map>, usize) {
    let mut maps: Vec<Map> = all
        .iter()
        .map(|piece| match piece.class {
            Class::Background => cover(piece, z, s),
            Class::BandX | Class::BandY => band(piece, z, s),
            Class::Content => Map::Uniform {
                s,
                dx: 0.0,
                dy: 0.0,
            },
        })
        .collect();
    let slack = z.edge1();
    let edge = z.edge0();
    let mut wrong = 0;
    // The room of each block, as it was and as it is.
    let rooms: Vec<(Bx, Bx)> = groups
        .iter()
        .map(|block| match block.host {
            Some(host) => (all[host].bx, maps[host].of(&all[host].bx)),
            None => room(&block.bx, all, &maps, z),
        })
        .collect();
    // Along each axis the blocks that face each other move as one: a
    // column keeps its left edges in line, a row its tops.
    let page = z.page0();
    let along = |x_axis: bool| -> Vec<f64> {
        let span = |b: &Bx| if x_axis { (b.x0, b.x1) } else { (b.y0, b.y1) };
        let mut order: Vec<usize> = (0..groups.len()).collect();
        order.sort_by(|&a, &b| {
            let (ra, rb) = (span(&rooms[a].0), span(&rooms[b].0));
            let (sa, sb) = (span(&groups[a].bx), span(&groups[b].bx));
            ra.0.total_cmp(&rb.0)
                .then(ra.1.total_cmp(&rb.1))
                .then(sa.0.total_cmp(&sb.0))
                .then(a.cmp(&b))
        });
        let mut out = vec![0.0; groups.len()];
        let mut at = 0;
        while at < order.len() {
            let first = order[at];
            let host = span(&rooms[first].0);
            let (mut lo, mut hi) = span(&groups[first].bx);
            let mut end = at + 1;
            while end < order.len() {
                let next = order[end];
                let (a, b) = span(&groups[next].bx);
                let facing = hi.min(b) - lo.max(a);
                // What the edge of the page cuts belongs to that edge and
                // takes nothing along.
                let cut = !page.contains(&groups[first].bx) || !page.contains(&groups[next].bx);
                if cut || span(&rooms[next].0) != host || facing < IN_LINE * (hi - lo).min(b - a) {
                    break;
                }
                lo = lo.min(a);
                hi = hi.max(b);
                end += 1;
            }
            let now = span(&rooms[first].1);
            let start = placed(
                (lo, hi - lo),
                (host.0, host.1 - host.0),
                ((hi - lo) * s, s),
                (now.0, now.1 - now.0),
                edge,
            );
            for &block in &order[at..end] {
                out[block] = start + (span(&groups[block].bx).0 - lo) * s;
            }
            at = end;
        }
        out
    };
    let (xs, ys) = (along(true), along(false));
    let mut placed_blocks: Vec<Bx> = Vec::with_capacity(groups.len());
    for (at, block) in groups.iter().enumerate() {
        let b = &block.bx;
        let (h0, h1) = rooms[at];
        let (w, h) = (b.w() * s, b.h() * s);
        let (x, y) = (xs[at], ys[at]);
        let (dx, dy) = (x - b.x0 * s, y - b.y0 * s);
        for &piece in &block.pieces {
            maps[piece] = Map::Uniform { s, dx, dy };
        }
        let now = Bx {
            x0: x,
            y0: y,
            x1: x + w,
            y1: y + h,
        };
        placed_blocks.push(now);
        if !block.visible {
            continue;
        }
        // Too large for its room: more of it than before, and more than
        // leaves a margin.
        let crowded = |len0: f64, host0: f64, len1: f64, host1: f64| {
            host0 > 0.0 && len1 > (len0 / host0).max(ROOM) * host1 + slack
        };
        if crowded(b.w(), h0.w(), w, h1.w()) || crowded(b.h(), h0.h(), h, h1.h()) {
            wrong += 1;
            continue;
        }
        if b.inside(z.w0, z.h0, edge) && !now.inside(z.w1, z.h1, slack) {
            wrong += 1;
        }
    }
    // Blocks over each other, or over a band that does not hold them,
    // more than they were.
    let over = |a0: &Bx, b0: &Bx, a1: &Bx, b1: &Bx| covered(a1, b1) > covered(a0, b0) + OVER;
    for (i, a) in groups.iter().enumerate() {
        if !a.visible {
            continue;
        }
        for (j, b) in groups.iter().enumerate().skip(i + 1) {
            if b.visible && over(&a.bx, &b.bx, &placed_blocks[i], &placed_blocks[j]) {
                wrong += 1;
            }
        }
        for (k, piece) in all.iter().enumerate() {
            let is_band = matches!(piece.class, Class::BandX | Class::BandY);
            if is_band
                && piece.visible
                && a.host != Some(k)
                && over(&a.bx, &piece.bx, &placed_blocks[i], &maps[k].of(&piece.bx))
            {
                wrong += 1;
            }
        }
    }
    (maps, wrong)
}

/// The maps of «Adaptar composición» when the proportions change, and
/// whether the content had to be scaled as one piece.
fn adapted(all: &[Piece], z: Sizes, anchor: Anchor) -> (Vec<Map>, bool) {
    let near = NEAR * z.w0.min(z.h0);
    let groups = blocks(all, near, &z.page0());
    let (low, high) = (z.least(), (z.kx() * z.ky()).sqrt());
    for step in 0..CANDIDATES {
        let t = step as f64 / (CANDIDATES - 1) as f64;
        let s = high * (low / high).powf(t);
        let (maps, wrong) = layout(all, &groups, z, s);
        if wrong == 0 {
            return (maps, false);
        }
    }
    // Nothing stood: the content as one piece, what covers the page still
    // covering it.
    (uniform(all, z, anchor, true), true)
}

/// The maps of «Escalar contenido»: everything by the same factor and set
/// by the anchor; what covers the page still covers it. With `bands`,
/// what crosses the page still crosses it.
fn uniform(all: &[Piece], z: Sizes, anchor: Anchor, bands: bool) -> Vec<Map> {
    let s = z.least();
    let dx = anchor.x * (z.w1 - s * z.w0);
    let dy = anchor.y * (z.h1 - s * z.h0);
    all.iter()
        .map(|piece| match piece.class {
            Class::Background => cover(piece, z, s),
            Class::BandX | Class::BandY if bands => band(piece, z, s),
            _ => Map::Uniform { s, dx, dy },
        })
        .collect()
}

/// `page` as `request` asks, with what to look at in the result. `None`
/// when either size cannot be measured.
///
/// The ids, the order of the layers, the groups and what is locked or
/// hidden stay as they were. Margins, bleed, background and grid are kept;
/// the guides follow the page.
#[must_use]
pub fn fit_page(page: &Page, dpi: Dpi, request: &Request) -> Option<Fitted> {
    let from = page.size.to_px(dpi).ok()?;
    let into = request.size.to_px(dpi).ok()?;
    let z = Sizes {
        w0: from.width(),
        h0: from.height(),
        w1: into.width(),
        h1: into.height(),
    };
    if ![z.w0, z.h0, z.w1, z.h1]
        .iter()
        .all(|v| v.is_finite() && *v > 0.0)
    {
        return None;
    }
    let all = pieces(page, z.w0, z.h0);
    let mut one_piece = false;
    // How a guide moves: scale and shift on each axis.
    let (maps, guide) = match request.mode {
        Mode::PageOnly => {
            let dx = request.anchor.x * (z.w1 - z.w0);
            let dy = request.anchor.y * (z.h1 - z.h0);
            let map = Map::Uniform { s: 1.0, dx, dy };
            (vec![map; all.len()], (1.0, 1.0, dx, dy))
        }
        Mode::Adapt if !z.same_proportion() => {
            let (maps, fell_back) = adapted(&all, z, request.anchor);
            one_piece = fell_back;
            (maps, (z.kx(), z.ky(), 0.0, 0.0))
        }
        Mode::Scale | Mode::Adapt => {
            let s = z.least();
            let dx = request.anchor.x * (z.w1 - s * z.w0);
            let dy = request.anchor.y * (z.h1 - s * z.h0);
            (uniform(&all, z, request.anchor, false), (s, s, dx, dy))
        }
    };

    let mut out = page.clone();
    out.size = request.size;
    let mut notices = Vec::new();
    if one_piece {
        notices.push(Notice {
            kind: NoticeKind::Uniform,
            page: page.id,
            node: None,
        });
    }
    let (slack0, slack1) = (z.edge0(), z.edge1());
    for (piece, map) in all.iter().zip(&maps) {
        for id in members(page, piece.root) {
            if let Some(node) = out.nodes.get_mut(&id) {
                map.apply(Arc::make_mut(node));
            }
        }
        if !piece.visible {
            continue;
        }
        let now = map.of(&piece.bx);
        // A background or a band is made to reach the edges, and past
        // them when it bled.
        if piece.class == Class::Content
            && piece.bx.inside(z.w0, z.h0, slack0)
            && !now.inside(z.w1, z.h1, slack1)
        {
            notices.push(Notice {
                kind: NoticeKind::Outside,
                page: page.id,
                node: Some(piece.root),
            });
        }
        let s = match *map {
            Map::Uniform { s, .. } | Map::Stretch { s, .. } => s,
        };
        if piece
            .letters
            .is_some_and(|size| size >= SMALL_TEXT && size * s < SMALL_TEXT)
        {
            notices.push(Notice {
                kind: NoticeKind::SmallText,
                page: page.id,
                node: Some(piece.root),
            });
        }
    }
    let ppi = f64::from(dpi.get());
    let (gx, gy, dx, dy) = guide;
    out.flow = page.flow.as_ref().map(|flow| flow.fitted(gy, dy, z.h1));
    for guide in &mut out.guides.0 {
        let at = guide.position.to_px(ppi).ok()?;
        let at = match guide.axis {
            GuideAxis::Vertical => at * gx + dx,
            GuideAxis::Horizontal => at * gy + dy,
        };
        *guide = Guide {
            position: Length::new(at, Unit::Px),
            ..*guide
        };
    }
    Some(Fitted { page: out, notices })
}

/// The box of `nodes`, the page size it gives and that size in px; `None`
/// when [`fit_to_nodes`] cannot fit. Cheap: nothing is copied, so the
/// menus can ask it every frame.
fn fitted_box(
    page: &Page,
    dpi: Dpi,
    nodes: &[NodeId],
    padding: f64,
) -> Option<(Bx, PageSize, (f64, f64))> {
    // A locked page is not changed (S146-05).
    if page.locked || !(padding.is_finite() && padding >= 0.0) {
        return None;
    }
    let mut bx: Option<Bx> = None;
    for &root in nodes {
        for id in members(page, root) {
            let node = page.node(id)?;
            if matches!(node.kind, NodeKind::Group(_)) && !node.children.is_empty() {
                continue;
            }
            let mut b = bounds(&node.base.placement);
            // The photo of a frame may leave it (spec 162).
            if let NodeKind::Frame(frame) = &node.kind
                && frame.pop.is_some()
            {
                let p = &node.base.placement;
                let drawn = p
                    .to_transform()
                    .transform_rect_bbox(frame.drawn_box(p.w, p.h));
                b = b.union(&Bx {
                    x0: drawn.x0,
                    y0: drawn.y0,
                    x1: drawn.x1,
                    y1: drawn.y1,
                });
            }
            // The outline is drawn half out of the box.
            let half = match &node.kind {
                NodeKind::Shape(shape) => shape.stroke.map_or(0.0, |s| s.width / 2.0),
                NodeKind::Frame(frame) => frame.stroke.map_or(0.0, |s| s.width / 2.0),
                NodeKind::Line(line) => line.width / 2.0,
                _ => 0.0,
            };
            b = Bx {
                x0: b.x0 - half,
                y0: b.y0 - half,
                x1: b.x1 + half,
                y1: b.y1 + half,
            };
            bx = Some(bx.map_or(b, |all| all.union(&b)));
        }
    }
    // A box without width or height is no page (S146-05).
    let bx = bx.filter(|b| b.w() > 0.0 && b.h() > 0.0)?;
    let (w, h) = (bx.w() + 2.0 * padding, bx.h() + 2.0 * padding);
    if !(w.is_finite() && h.is_finite()) {
        return None;
    }
    let ppi = f64::from(dpi.get());
    let unit = page.size.width.unit();
    let side = |px: f64| Length::new(px, Unit::Px).convert(unit, ppi).ok();
    let size = PageSize {
        width: side(w)?,
        height: side(h)?,
    };
    size.check(dpi).ok()?;
    Some((bx, size, (w, h)))
}

/// Whether [`fit_to_nodes`] can fit `page` to `nodes` (spec 146: the
/// action is offered only then).
#[must_use]
pub fn can_fit_to_nodes(page: &Page, dpi: Dpi, nodes: &[NodeId]) -> bool {
    fitted_box(page, dpi, nodes, 0.0).is_some()
}

/// `page` cut to `nodes` (spec 135, «Ajustar la página a la selección»):
/// its size is the box around them as they are drawn, with `padding` px
/// around, and everything on the page moves the same so they sit in it.
/// What is not among them stays on the page, even out of sight. `None`
/// without nodes, or when the size is one a page cannot have.
#[must_use]
pub fn fit_to_nodes(page: &Page, dpi: Dpi, nodes: &[NodeId], padding: f64) -> Option<Page> {
    let (bx, size, (w, h)) = fitted_box(page, dpi, nodes, padding)?;
    let ppi = f64::from(dpi.get());
    let (dx, dy) = (padding - bx.x0, padding - bx.y0);
    let mut out = page.clone();
    out.size = size;
    let map = Map::Uniform { s: 1.0, dx, dy };
    for node in out.nodes.values_mut() {
        map.apply(Arc::make_mut(node));
    }
    // The guides move with the content; one left outside goes (S146-03).
    let mut guides = Vec::with_capacity(out.guides.0.len());
    for guide in &out.guides.0 {
        let at = guide.position.to_px(ppi).ok()?;
        let (at, side) = match guide.axis {
            GuideAxis::Vertical => (at + dx, w),
            GuideAxis::Horizontal => (at + dy, h),
        };
        if (0.0..=side).contains(&at) {
            guides.push(Guide {
                position: Length::new(at, Unit::Px),
                ..*guide
            });
        }
    }
    out.guides.0 = guides;
    Some(out)
}

#[cfg(test)]
mod tests {
    use gafira_doc::{
        ElementBase, FrameNode, GroupNode, ShapeNode, ShapeStroke, SpanStyle, TableNode, TextNode,
    };

    use super::*;

    fn px(v: f64) -> Length {
        Length::new(v, Unit::Px)
    }

    fn size(w: f64, h: f64) -> PageSize {
        PageSize {
            width: px(w),
            height: px(h),
        }
    }

    fn colour() -> gafira_color::Color {
        gafira_color::Color::Srgb(gafira_color::Rgba::new(0.2, 0.2, 0.2, 1.0))
    }

    fn style(letters: f64) -> SpanStyle {
        SpanStyle {
            font: "Inter".to_owned(),
            size: letters,
            color: colour(),
            bold: false,
            italic: false,
            gradient: None,
        }
    }

    fn rect() -> NodeKind {
        NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect))
    }

    fn text(letters: f64) -> NodeKind {
        NodeKind::Text(TextNode::plain("Hola", &style(letters)))
    }

    /// A page of `w` × `h` px with these root nodes, ids from 2.
    fn page(w: f64, h: f64, nodes: Vec<(Placement, NodeKind)>) -> Page {
        let mut page = Page::new(PageId::new(1), String::new(), size(w, h));
        for (at, (placement, kind)) in nodes.into_iter().enumerate() {
            let id = NodeId::new(at as u64 + 2);
            page.nodes.insert(
                id,
                Arc::new(Node::new(ElementBase::new(id, placement), kind)),
            );
            page.roots.push(id);
        }
        page
    }

    fn fit(page: &Page, w: f64, h: f64, mode: Mode) -> Fitted {
        let request = Request {
            size: size(w, h),
            mode,
            anchor: Anchor::CENTRE,
        };
        fit_page(page, Dpi::new(96), &request).expect("fitted")
    }

    fn at(fitted: &Fitted, id: u64) -> Placement {
        fitted
            .page
            .node(NodeId::new(id))
            .expect("the node")
            .base
            .placement
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    // S108-04, CA-13: «Escalar contenido» keeps the fit of spec 108. A
    // 100 × 50 page onto 300 × 300: three times as large, centred, with
    // letters, outline, corners and guides; the ids kept.
    #[test]
    fn s135_01_scale_fits_the_content_whole_and_centred() {
        let mut shape = ShapeNode::new(ShapeGeometry::Rect);
        shape.corner_radius = 4.0;
        shape.stroke = Some(ShapeStroke::new(colour(), 2.0));
        let mut page = page(
            100.0,
            50.0,
            vec![
                (
                    Placement::new(10.0, 10.0, 20.0, 10.0),
                    NodeKind::Shape(shape),
                ),
                (Placement::new(30.0, 20.0, 50.0, 25.0), text(20.0)),
            ],
        );
        page.guides.0.push(Guide {
            axis: GuideAxis::Horizontal,
            position: px(10.0),
            locked: false,
        });
        page.guides.0.push(Guide {
            axis: GuideAxis::Vertical,
            position: Length::new(1.0, Unit::In),
            locked: true,
        });
        let out = fit(&page, 300.0, 300.0, Mode::Scale);
        assert_eq!(out.page.size, size(300.0, 300.0));
        assert_eq!(out.page.id, page.id);
        assert_eq!(out.page.roots, page.roots);
        assert_eq!(at(&out, 2), Placement::new(30.0, 105.0, 60.0, 30.0));
        let NodeKind::Shape(shape) = &out.page.node(NodeId::new(2)).expect("shape").kind else {
            panic!("a shape");
        };
        assert_eq!(shape.corner_radius, 12.0);
        assert_eq!(shape.stroke.map(|s| s.width), Some(6.0));
        let NodeKind::Text(words) = &out.page.node(NodeId::new(3)).expect("text").kind else {
            panic!("a text");
        };
        assert_eq!(words.content.first_style().map(|s| s.size), Some(60.0));
        assert_eq!(out.page.guides.0[0].position, px(105.0));
        assert_eq!(out.page.guides.0[1].position, px(288.0));
        assert!(out.page.guides.0[1].locked);
        assert!(out.notices.is_empty());
        // A size that cannot be measured.
        let none = Request {
            size: size(0.0, 100.0),
            mode: Mode::Scale,
            anchor: Anchor::CENTRE,
        };
        assert!(fit_page(&page, Dpi::new(96), &none).is_none());
    }

    // CA-01: the same proportions, twice as large, in every mode that
    // scales: factor 2, and a group is not scaled twice.
    #[test]
    fn s135_02_the_same_proportions_scale_everything_once() {
        let mut page = page(
            1080.0,
            1080.0,
            vec![
                (Placement::new(0.0, 0.0, 1080.0, 1080.0), rect()),
                (
                    Placement::new(100.0, 100.0, 400.0, 300.0),
                    NodeKind::Group(GroupNode::default()),
                ),
                (Placement::new(100.0, 100.0, 400.0, 80.0), text(40.0)),
                (Placement::new(100.0, 320.0, 200.0, 80.0), rect()),
            ],
        );
        // Nodes 4 and 5 are the children of the group 3.
        page.roots = vec![NodeId::new(2), NodeId::new(3)];
        Arc::make_mut(page.nodes.get_mut(&NodeId::new(3)).expect("group")).children =
            vec![NodeId::new(4), NodeId::new(5)];
        for mode in [Mode::Scale, Mode::Adapt] {
            let out = fit(&page, 2160.0, 2160.0, mode);
            assert_eq!(at(&out, 2), Placement::new(0.0, 0.0, 2160.0, 2160.0));
            assert_eq!(at(&out, 3), Placement::new(200.0, 200.0, 800.0, 600.0));
            assert_eq!(at(&out, 4), Placement::new(200.0, 200.0, 800.0, 160.0));
            assert_eq!(at(&out, 5), Placement::new(200.0, 640.0, 400.0, 160.0));
            let NodeKind::Text(words) = &out.page.node(NodeId::new(4)).expect("text").kind else {
                panic!("a text");
            };
            assert_eq!(words.content.first_style().map(|s| s.size), Some(80.0));
            let group = out.page.node(NodeId::new(3)).expect("group");
            assert_eq!(group.children, vec![NodeId::new(4), NodeId::new(5)]);
            assert!(out.notices.is_empty());
        }
    }

    // CA-02, CA-13: resizing to the size a page has changes nothing.
    #[test]
    fn s135_03_the_same_size_is_the_same_page() {
        let page = page(
            1080.0,
            1080.0,
            vec![(Placement::new(40.0, 40.0, 200.0, 80.0), text(40.0))],
        );
        for mode in [Mode::PageOnly, Mode::Scale, Mode::Adapt] {
            let out = fit(&page, 1080.0, 1080.0, mode);
            assert_eq!(out.page, page);
            assert!(out.notices.is_empty());
        }
    }

    // CA-02, CA-05: with other proportions what covered the page still
    // covers it: a rectangle and a frame follow its sides, an image grows
    // until it covers it without losing its proportions.
    #[test]
    fn s135_04_a_background_still_covers_the_page() {
        let image = NodeKind::Image(gafira_doc::ImageNode::new(gafira_doc::AssetRef::new(
            gafira_doc::ContentHash([7; 32]),
        )));
        let page = page(
            1000.0,
            1000.0,
            vec![
                (Placement::new(-10.0, -10.0, 1020.0, 1020.0), rect()),
                (
                    Placement::new(0.0, 0.0, 1000.0, 1000.0),
                    NodeKind::Frame(FrameNode::new(ShapeGeometry::Rect)),
                ),
                (Placement::new(0.0, 0.0, 1000.0, 1000.0), image),
            ],
        );
        for mode in [Mode::Scale, Mode::Adapt] {
            let out = fit(&page, 1000.0, 2000.0, mode);
            assert_eq!(at(&out, 2), Placement::new(-10.0, -20.0, 1020.0, 2040.0));
            assert_eq!(at(&out, 3), Placement::new(0.0, 0.0, 1000.0, 2000.0));
            assert_eq!(at(&out, 4), Placement::new(-500.0, 0.0, 2000.0, 2000.0));
            assert!(out.notices.is_empty(), "{:?}", out.notices);
        }
        // «Solo página» moves it and nothing else.
        let out = fit(&page, 1000.0, 2000.0, Mode::PageOnly);
        assert_eq!(at(&out, 3), Placement::new(0.0, 500.0, 1000.0, 1000.0));
    }

    // CA-02: a bar from edge to edge is still one, as deep as the content
    // makes it; a panel that takes a good part of the page grows with it;
    // and what sits on a band stays on it.
    #[test]
    fn s135_05_bands_still_cross_the_page() {
        let page = page(
            1000.0,
            1000.0,
            vec![
                // A header bar, 100 deep.
                (Placement::new(0.0, 0.0, 1000.0, 100.0), rect()),
                // The lower half as a panel.
                (Placement::new(0.0, 500.0, 1000.0, 500.0), rect()),
                // A title in the bar.
                (Placement::new(40.0, 30.0, 300.0, 40.0), text(30.0)),
                // Words in the middle of the panel.
                (Placement::new(300.0, 700.0, 400.0, 100.0), text(40.0)),
            ],
        );
        let out = fit(&page, 2000.0, 1000.0, Mode::Adapt);
        assert!(out.notices.is_empty(), "{:?}", out.notices);
        let bar = at(&out, 2);
        assert!(near(bar.x, 0.0) && near(bar.w, 2000.0) && near(bar.y, 0.0));
        let panel = at(&out, 3);
        assert_eq!(panel, Placement::new(0.0, 500.0, 2000.0, 500.0));
        // The title is inside the bar, the words inside the panel and
        // still in the middle of it.
        let title = at(&out, 4);
        assert!(title.y >= bar.y && title.y + title.h <= bar.y + bar.h + 1e-6);
        let words = at(&out, 5);
        assert!(near(words.x + words.w / 2.0, 1000.0));
        assert!(near(words.y + words.h / 2.0, 750.0));
    }

    // CA-02, CA-07: a title and its line under it travel together and keep
    // their distance at the new scale; a block that was centred stays
    // centred; nothing leaves the page or ends over something else; a
    // deliberate overlap, words on a label, is kept.
    #[test]
    fn s135_06_blocks_travel_together_and_stay_in_the_page() {
        let page = page(
            1080.0,
            1080.0,
            vec![
                (Placement::new(0.0, 0.0, 1080.0, 1080.0), rect()),
                // Title and subtitle, close and in line.
                (Placement::new(140.0, 120.0, 800.0, 120.0), text(90.0)),
                (Placement::new(140.0, 250.0, 800.0, 60.0), text(40.0)),
                // A label with its words on it, centred, lower.
                (Placement::new(340.0, 800.0, 400.0, 120.0), rect()),
                (Placement::new(360.0, 830.0, 360.0, 60.0), text(36.0)),
            ],
        );
        for (w, h) in [(1080.0, 1920.0), (1920.0, 1080.0), (1080.0, 1350.0)] {
            let out = fit(&page, w, h, Mode::Adapt);
            assert!(out.notices.is_empty(), "{w}×{h}: {:?}", out.notices);
            let (title, sub) = (at(&out, 3), at(&out, 4));
            let s = title.w / 800.0;
            assert!(s >= (w / 1080.0f64).min(h / 1080.0) - 1e-9, "never smaller");
            assert!(near(sub.w / 800.0, s), "one scale for the page");
            assert!(near(sub.x, title.x), "still in line");
            assert!(near(sub.y - title.y, 130.0 * s), "the same distance");
            assert!(near(title.x + title.w / 2.0, w / 2.0), "still centred");
            let (label, words) = (at(&out, 5), at(&out, 6));
            assert!(
                near(words.x - label.x, 20.0 * s),
                "the words on their label"
            );
            assert!(near(words.y - label.y, 30.0 * s));
            assert!(sub.y + sub.h <= label.y, "the title above the label");
            for id in 3..=6 {
                let p = at(&out, id);
                assert!(p.x >= 0.0 && p.y >= 0.0 && p.x + p.w <= w && p.y + p.h <= h);
            }
        }
        // A taller page spreads the blocks: more room between them.
        let tall = fit(&page, 1080.0, 1920.0, Mode::Adapt);
        assert!(at(&tall, 5).y - at(&tall, 4).y > 800.0 - 250.0);
    }

    // CA-07: what is locked or hidden stays so and moves with the rest;
    // an ornament cut by the corner of the page stays cut the same.
    #[test]
    fn s135_07_locked_hidden_and_cut_elements_follow() {
        let mut page = page(
            1000.0,
            1000.0,
            vec![
                (Placement::new(0.0, 0.0, 1000.0, 1000.0), rect()),
                (
                    Placement::new(800.0, -100.0, 300.0, 300.0),
                    NodeKind::Shape(ShapeNode::new(ShapeGeometry::Ellipse)),
                ),
                (Placement::new(100.0, 450.0, 300.0, 100.0), text(40.0)),
            ],
        );
        Arc::make_mut(page.nodes.get_mut(&NodeId::new(2)).expect("ground"))
            .base
            .locked = true;
        Arc::make_mut(page.nodes.get_mut(&NodeId::new(4)).expect("text"))
            .base
            .visible = false;
        let out = fit(&page, 1000.0, 2000.0, Mode::Adapt);
        let ground = out.page.node(NodeId::new(2)).expect("ground");
        assert!(ground.base.locked);
        assert_eq!(
            ground.base.placement,
            Placement::new(0.0, 0.0, 1000.0, 2000.0)
        );
        let hidden = out.page.node(NodeId::new(4)).expect("text");
        assert!(!hidden.base.visible);
        let p = hidden.base.placement;
        assert!(near(p.y + p.h / 2.0, 1000.0), "its middle kept");
        // The circle: out of the top by 100 and of the right by 100, as
        // before, and still a circle.
        let disc = at(&out, 3);
        assert!(near(disc.w, disc.h));
        let s = disc.w / 300.0;
        assert!(near(disc.y, -100.0 * s));
        assert!(near(disc.x + disc.w, 1000.0 + 100.0 * s));
        assert!(out.notices.is_empty(), "{:?}", out.notices);
    }

    // RF-04: «Solo página» keeps every size and moves the content by the
    // anchor; what ends out of the page is told.
    #[test]
    fn s135_08_page_only_keeps_the_content_and_tells_what_is_cut() {
        let page = page(
            1000.0,
            1000.0,
            vec![
                (Placement::new(100.0, 100.0, 200.0, 100.0), text(40.0)),
                (Placement::new(700.0, 800.0, 200.0, 100.0), rect()),
            ],
        );
        let request = |x: f64, y: f64| Request {
            size: size(600.0, 1400.0),
            mode: Mode::PageOnly,
            anchor: Anchor { x, y },
        };
        let top_left = fit_page(&page, Dpi::new(96), &request(0.0, 0.0)).expect("fitted");
        assert_eq!(at(&top_left, 2), Placement::new(100.0, 100.0, 200.0, 100.0));
        assert_eq!(at(&top_left, 3), Placement::new(700.0, 800.0, 200.0, 100.0));
        assert_eq!(
            top_left.notices,
            vec![Notice {
                kind: NoticeKind::Outside,
                page: page.id,
                node: Some(NodeId::new(3)),
            }]
        );
        let bottom_right = fit_page(&page, Dpi::new(96), &request(1.0, 1.0)).expect("fitted");
        assert_eq!(
            at(&bottom_right, 3),
            Placement::new(300.0, 1200.0, 200.0, 100.0)
        );
        assert_eq!(bottom_right.notices[0].node, Some(NodeId::new(2)));
    }

    // §7: letters that end too small to read are told.
    #[test]
    fn s135_09_small_letters_are_told() {
        let page = page(
            2000.0,
            2000.0,
            vec![(Placement::new(100.0, 100.0, 400.0, 40.0), text(12.0))],
        );
        let out = fit(&page, 500.0, 500.0, Mode::Scale);
        assert_eq!(out.notices.len(), 1);
        assert_eq!(out.notices[0].kind, NoticeKind::SmallText);
        assert_eq!(out.notices[0].node, Some(NodeId::new(2)));
    }

    // CA-14: a table keeps its cells and scales its rows, columns, room
    // and letters with its box.
    #[test]
    fn s135_10_a_table_scales_with_its_box() {
        let cell = gafira_doc::CellStyle::new("Inter", 16.0, colour());
        let table = TableNode::new(2, 3, (100.0, 40.0), &cell);
        let page = page(
            1000.0,
            1000.0,
            vec![(
                Placement::new(100.0, 100.0, 300.0, 80.0),
                NodeKind::Table(Box::new(table)),
            )],
        );
        let out = fit(&page, 2000.0, 2000.0, Mode::Scale);
        let NodeKind::Table(table) = &out.page.node(NodeId::new(2)).expect("table").kind else {
            panic!("a table");
        };
        assert_eq!(table.columns, vec![200.0; 3]);
        assert_eq!(table.rows, vec![80.0; 2]);
        assert_eq!(table.padding, 16.0);
        assert!(table.cells.iter().all(|cell| cell.style.size == 32.0));
        assert_eq!(table.cells.len(), 6);
    }

    // RNF-03: the same page and request give the same page and notices.
    #[test]
    fn s135_11_the_plan_is_the_same_every_time() {
        let page = page(
            1200.0,
            630.0,
            vec![
                (Placement::new(0.0, 0.0, 1200.0, 630.0), rect()),
                (Placement::new(700.0, 0.0, 500.0, 630.0), rect()),
                (Placement::new(60.0, 60.0, 500.0, 90.0), text(64.0)),
                (Placement::new(60.0, 170.0, 500.0, 50.0), text(28.0)),
                (Placement::new(60.0, 480.0, 240.0, 70.0), rect()),
                (Placement::new(760.0, 120.0, 380.0, 380.0), rect()),
            ],
        );
        for (w, h) in [(1080.0, 1080.0), (1080.0, 1920.0), (600.0, 200.0)] {
            let first = fit(&page, w, h, Mode::Adapt);
            let second = fit(&page, w, h, Mode::Adapt);
            assert_eq!(first, second);
            // Every element is still there, in its order.
            assert_eq!(first.page.roots, page.roots);
            assert_eq!(first.page.nodes.len(), page.nodes.len());
            for node in first.page.nodes.values() {
                let p = &node.base.placement;
                assert!(p.w > 0.0 && p.h > 0.0 && p.x.is_finite() && p.y.is_finite());
            }
        }
    }

    // CA-09: the page cut to a selection: the box around what is drawn,
    // turned elements and outlines included, with its padding; the rest of
    // the page moves the same; no selection, no fit.
    #[test]
    fn s135_12_the_page_is_cut_to_the_selection() {
        let mut shape = ShapeNode::new(ShapeGeometry::Rect);
        shape.stroke = Some(ShapeStroke::new(colour(), 10.0));
        let mut turned = Placement::new(300.0, 300.0, 200.0, 100.0);
        turned.rotation_deg = 90.0;
        let mut page = page(
            1000.0,
            1000.0,
            vec![
                (
                    Placement::new(100.0, 100.0, 200.0, 100.0),
                    NodeKind::Shape(shape),
                ),
                (turned, rect()),
                (Placement::new(800.0, 800.0, 100.0, 100.0), text(20.0)),
            ],
        );
        page.guides.0.push(Guide {
            axis: GuideAxis::Vertical,
            position: px(500.0),
            locked: false,
        });
        let dpi = Dpi::new(96);
        // The first alone: 200 × 100 and 5 px of outline around.
        let one = fit_to_nodes(&page, dpi, &[NodeId::new(2)], 0.0).expect("fitted");
        assert_eq!(one.size, size(210.0, 110.0));
        let moved = one.node(NodeId::new(2)).expect("shape").base.placement;
        assert_eq!(
            (moved.x, moved.y, moved.w, moved.h),
            (5.0, 5.0, 200.0, 100.0)
        );
        // What is not selected moves the same and stays on the page.
        let other = one.node(NodeId::new(4)).expect("text").base.placement;
        assert_eq!((other.x, other.y), (705.0, 705.0));
        // The guide at 405 falls outside the 210 px page: it goes (S146-03).
        assert!(one.guides.0.is_empty());
        // The turned one is 100 wide and 200 tall as drawn; with padding.
        let two = fit_to_nodes(&page, dpi, &[NodeId::new(3)], 20.0).expect("fitted");
        let side = |length: Length| length.to_px(96.0).expect("px");
        assert!(near(side(two.size.width), 140.0));
        assert!(near(side(two.size.height), 240.0));
        // Both.
        let both = fit_to_nodes(&page, dpi, &[NodeId::new(2), NodeId::new(3)], 0.0).expect("fits");
        assert!(near(side(both.size.width), 355.0));
        assert!(near(side(both.size.height), 355.0));
        assert!(fit_to_nodes(&page, dpi, &[], 0.0).is_none());
        assert!(fit_to_nodes(&page, dpi, &[NodeId::new(99)], 0.0).is_none());
        assert!(fit_to_nodes(&page, dpi, &[NodeId::new(2)], f64::NAN).is_none());
        // A size no page can have.
        assert!(fit_to_nodes(&page, dpi, &[NodeId::new(2)], 20_000.0).is_none());
    }

    // S146-02, S146-03: a guide that stays on the new page moves with the
    // content; one left outside is taken away. A mirrored element keeps its
    // box; the distances between elements do not change.
    #[test]
    fn s146_03_guides_outside_the_new_page_go() {
        let mut mirrored = Placement::new(300.0, 100.0, 200.0, 100.0);
        mirrored.flip.x = true;
        let mut page = page(
            1000.0,
            1000.0,
            vec![
                (mirrored, rect()),
                (Placement::new(800.0, 800.0, 100.0, 100.0), rect()),
            ],
        );
        for (axis, at) in [
            (GuideAxis::Vertical, 400.0),
            (GuideAxis::Vertical, 900.0),
            (GuideAxis::Horizontal, 150.0),
            (GuideAxis::Horizontal, 50.0),
        ] {
            page.guides.0.push(Guide {
                axis,
                position: px(at),
                locked: false,
            });
        }
        let fitted = fit_to_nodes(&page, Dpi::new(96), &[NodeId::new(2)], 0.0).expect("fitted");
        assert_eq!(fitted.size, size(200.0, 100.0));
        let at: Vec<_> = fitted
            .guides
            .0
            .iter()
            .map(|g| (g.axis, g.position))
            .collect();
        assert_eq!(
            at,
            vec![
                (GuideAxis::Vertical, px(100.0)),
                (GuideAxis::Horizontal, px(50.0))
            ]
        );
        let other = fitted.node(NodeId::new(3)).expect("other").base.placement;
        assert_eq!((other.x, other.y), (500.0, 700.0));
    }

    // S146-05: no fit on a locked page, nor to a box without width or
    // height.
    #[test]
    fn s146_05_no_fit_when_locked_or_flat() {
        let mut page = page(
            1000.0,
            1000.0,
            vec![
                (Placement::new(100.0, 100.0, 200.0, 0.0), rect()),
                (Placement::new(500.0, 500.0, 100.0, 100.0), rect()),
            ],
        );
        let dpi = Dpi::new(96);
        assert!(fit_to_nodes(&page, dpi, &[NodeId::new(2)], 0.0).is_none());
        assert!(fit_to_nodes(&page, dpi, &[NodeId::new(3)], 0.0).is_some());
        page.locked = true;
        assert!(fit_to_nodes(&page, dpi, &[NodeId::new(3)], 0.0).is_none());
    }

    proptest::proptest! {
        // §9: with the proportions kept, «Adaptar» is «Escalar»: every box
        // by the same factor, whatever the page holds.
        #[test]
        fn s135_13_the_same_proportions_adapt_as_they_scale(
            k in 0.25f64..4.0,
            boxes in proptest::collection::vec(
                (-100.0f64..900.0, -100.0f64..900.0, 10.0f64..1200.0, 10.0f64..1200.0),
                1..12,
            ),
        ) {
            let nodes = boxes
                .iter()
                .enumerate()
                .map(|(at, &(x, y, w, h))| {
                    let kind = if at % 2 == 0 { rect() } else { text(24.0) };
                    (Placement::new(x, y, w, h), kind)
                })
                .collect();
            let page = page(1000.0, 800.0, nodes);
            let adapted = fit(&page, 1000.0 * k, 800.0 * k, Mode::Adapt);
            let scaled = fit(&page, 1000.0 * k, 800.0 * k, Mode::Scale);
            proptest::prop_assert_eq!(&adapted.page, &scaled.page);
            for (id, node) in &page.nodes {
                let (a, b) = (node.base.placement, adapted.page.nodes[id].base.placement);
                proptest::prop_assert!((b.w - a.w * k).abs() < 1e-6 * a.w.max(1.0));
                proptest::prop_assert!((b.x - a.x * k).abs() < 1e-6 * a.x.abs().max(1.0));
            }
        }

        // §9: whatever the page holds and whatever the new size, every
        // element is still there with a real box, and what covered the
        // page still covers it.
        #[test]
        fn s135_14_adapting_keeps_every_element_and_the_ground(
            w in 200.0f64..4000.0,
            h in 200.0f64..4000.0,
            boxes in proptest::collection::vec(
                (-100.0f64..900.0, -100.0f64..900.0, 10.0f64..1200.0, 10.0f64..1200.0),
                0..12,
            ),
        ) {
            let mut nodes = vec![(Placement::new(0.0, 0.0, 1000.0, 1000.0), rect())];
            nodes.extend(boxes.iter().enumerate().map(|(at, &(x, y, w, h))| {
                let kind = if at % 2 == 0 { rect() } else { text(24.0) };
                (Placement::new(x, y, w, h), kind)
            }));
            let page = page(1000.0, 1000.0, nodes);
            let out = fit(&page, w, h, Mode::Adapt);
            proptest::prop_assert_eq!(&out.page.roots, &page.roots);
            let ground = at(&out, 2);
            proptest::prop_assert!(ground.x.abs() < 1e-6 && ground.y.abs() < 1e-6);
            proptest::prop_assert!((ground.w - w).abs() < 1e-6 && (ground.h - h).abs() < 1e-6);
            for node in out.page.nodes.values() {
                let p = &node.base.placement;
                proptest::prop_assert!(p.w > 0.0 && p.h > 0.0);
                proptest::prop_assert!(p.x.is_finite() && p.y.is_finite());
            }
        }
    }
}
