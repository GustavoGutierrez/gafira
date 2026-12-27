//! What a ready-made diagram is drawn with (spec 153): shapes with words,
//! loose words and connectors that stick to the shapes, on a sheet of its
//! own size, then scaled to the page it goes to.

use gafira_doc::{
    Attachment, GaugePart, GroupNode, LineCap, LineDash, LineEnd, LineNode, LineRoute, NodeId,
    NodeKind, Placement, ShapeGeometry, ShapeNode, ShapeStroke, ShapeText, SpanStyle, TextAlign,
    TextNode, VerticalAlign,
};
use gafira_edit::NodeSpec;
use gafira_ports::i18n::Locale;
use kurbo::{BezPath, Point, Rect, Shape as _};

use crate::colors::hex as color;
use crate::shapes::{self, Piece};

/// The same words in Spanish and in English.
pub(super) type Words = (&'static str, &'static str);
/// A box: the middle, across and down, then the width and the height.
pub(super) type Area = (f64, f64, f64, f64);
/// A place on a shape, in its unit box.
type Spot = [f64; 2];

pub(super) const NONE: Words = ("", "");
pub(super) const TOP: Spot = [0.5, 0.0];
pub(super) const RIGHT: Spot = [1.0, 0.5];
pub(super) const BOTTOM: Spot = [0.5, 1.0];
pub(super) const LEFT: Spot = [0.0, 0.5];

/// The most of a page a new diagram takes, unless it says otherwise.
pub(super) const SHARE: f64 = 0.8;

/// How a shape and its words look.
#[derive(Clone, Copy, Debug)]
pub(super) struct Look {
    fill: Option<u32>,
    edge: Option<(u32, f64)>,
    radius: f64,
    opacity: f32,
    font: &'static str,
    ink: u32,
    size: f64,
    bold: bool,
    align: TextAlign,
    valign: VerticalAlign,
}

impl Look {
    /// A flat `fill` with words in `ink`.
    pub(super) const fn new(fill: u32, ink: u32) -> Self {
        Self {
            fill: Some(fill),
            ..Self::words(ink)
        }
    }

    /// No fill: words in `ink` alone.
    pub(super) const fn words(ink: u32) -> Self {
        Self {
            fill: None,
            edge: None,
            radius: 0.0,
            opacity: 1.0,
            font: "Inter",
            ink,
            size: 20.0,
            bold: false,
            align: TextAlign::Center,
            valign: VerticalAlign::Middle,
        }
    }

    pub(super) const fn fill(self, fill: u32) -> Self {
        Self {
            fill: Some(fill),
            ..self
        }
    }

    pub(super) const fn ink(self, ink: u32) -> Self {
        Self { ink, ..self }
    }

    pub(super) const fn edge(self, color: u32, width: f64) -> Self {
        Self {
            edge: Some((color, width)),
            ..self
        }
    }

    pub(super) const fn round(self, radius: f64) -> Self {
        Self { radius, ..self }
    }

    pub(super) const fn see_through(self, opacity: f32) -> Self {
        Self { opacity, ..self }
    }

    pub(super) const fn font(self, font: &'static str) -> Self {
        Self { font, ..self }
    }

    pub(super) const fn size(self, size: f64) -> Self {
        Self { size, ..self }
    }

    pub(super) const fn bold(self) -> Self {
        Self { bold: true, ..self }
    }

    pub(super) const fn left(self) -> Self {
        Self {
            align: TextAlign::Left,
            ..self
        }
    }

    pub(super) const fn top(self) -> Self {
        Self {
            valign: VerticalAlign::Top,
            ..self
        }
    }

    fn style(&self) -> SpanStyle {
        SpanStyle {
            font: self.font.to_owned(),
            size: self.size,
            color: color(self.ink),
            bold: self.bold,
            italic: false,
            gradient: None,
        }
    }
}

/// How the connectors that follow look.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wire {
    pub color: u32,
    pub width: f64,
    pub route: LineRoute,
    pub dash: LineDash,
    pub cap: LineCap,
    /// The font, size and colour of its words.
    pub font: &'static str,
    pub size: f64,
    pub ink: u32,
}

impl Wire {
    /// An elbow with an arrow, its words in the same colour.
    pub(super) const fn elbow(color: u32, width: f64) -> Self {
        Self {
            color,
            width,
            route: LineRoute::Elbow,
            dash: LineDash::Solid,
            cap: LineCap::Arrow,
            font: "Inter",
            size: 17.0,
            ink: color,
        }
    }

    pub(super) const fn straight(self) -> Self {
        Self {
            route: LineRoute::Straight,
            ..self
        }
    }

    pub(super) const fn plain(self) -> Self {
        Self {
            cap: LineCap::None,
            ..self
        }
    }

    pub(super) const fn font(self, font: &'static str) -> Self {
        Self { font, ..self }
    }
}

/// A shape of the sheet, to stick connectors to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct At(usize);

/// The sheet a diagram is drawn on.
pub(crate) struct Sheet {
    locale: Locale,
    parts: Vec<NodeSpec>,
    /// How the next connectors look.
    pub(super) wire: Wire,
    /// The most of a page it takes, across or down.
    pub(super) share: f64,
}

impl Sheet {
    pub(super) fn new(locale: Locale) -> Self {
        Self {
            locale,
            parts: Vec::new(),
            wire: Wire::elbow(0x33_4155, 2.5),
            share: SHARE,
        }
    }

    fn say(&self, words: Words) -> &'static str {
        self.locale.say(words)
    }

    fn push(&mut self, spec: NodeSpec) -> At {
        self.parts.push(spec);
        At(self.parts.len() - 1)
    }

    fn shape(
        &mut self,
        geometry: ShapeGeometry,
        (x, y, w, h): Area,
        words: Words,
        look: Look,
    ) -> At {
        let mut shape = ShapeNode::new(geometry);
        shape.fill = look.fill.map(color);
        shape.stroke = look
            .edge
            .map(|(edge, width)| ShapeStroke::new(color(edge), width));
        shape.corner_radius = look.radius;
        let said = self.say(words);
        if !said.is_empty() {
            let mut text = ShapeText::plain(said, &look.style());
            text.align = look.align;
            text.valign = look.valign;
            shape.text = Some(text);
        }
        let placement = Placement::new(x - w / 2.0, y - h / 2.0, w, h);
        let mut spec = NodeSpec::new(NodeKind::Shape(shape), placement);
        spec.opacity = look.opacity;
        self.push(spec)
    }

    /// A shape of the Formas panel with words in it.
    pub(super) fn put(&mut self, piece: Piece, area: Area, words: Words, look: Look) -> At {
        self.shape(piece.geometry(), area, words, look)
    }

    /// A rectangle, rounded as `look` says.
    pub(super) fn card(&mut self, area: Area, words: Words, look: Look) -> At {
        self.put(Piece::Square, area, words, look)
    }

    /// The icon `name` of the Iconos panel, its longer side `side` px,
    /// around the middle `(x, y)`.
    pub(super) fn icon(&mut self, name: &str, (x, y, side): (f64, f64, f64), fill: u32) {
        if let Some((geometry, aspect)) = crate::icon_geometry(name) {
            let (w, h) = (side * aspect.min(1.0), side / aspect.max(1.0));
            self.shape(geometry, (x, y, w, h), NONE, Look::new(fill, fill));
        }
    }

    /// An outline of its own, in px of the sheet.
    pub(super) fn path(&mut self, path: BezPath, words: Words, look: Look) -> At {
        let b = path.bounding_box();
        let (unit, _) = shapes::finished(path);
        let area = (b.center().x, b.center().y, b.width(), b.height());
        self.shape(ShapeGeometry::Path(unit), area, words, look)
    }

    /// Straight sides through `points`.
    pub(super) fn poly(&mut self, points: &[(f64, f64)], words: Words, look: Look) -> At {
        self.path(shapes::poly(points), words, look)
    }

    /// Loose words `w` wide at most, their lines centred on `y` down and
    /// their box on `x` across.
    pub(super) fn text(&mut self, (x, y, w): (f64, f64, f64), words: Words, look: Look) {
        let mut text = TextNode::plain(self.say(words), &look.style());
        text.align = look.align;
        let fonts = crate::canvas::text_fonts();
        let h = gafira_render::text_outline(&text, (w, 1.0), fonts)
            .map_or(look.size * 1.2, |(_, _, height)| height);
        let placement = Placement::new(x - w / 2.0, y - h / 2.0, w, h);
        self.push(NodeSpec::new(NodeKind::Text(text), placement));
    }

    /// A connector from a side of a shape to a side of another, with words
    /// half way along.
    pub(super) fn link(&mut self, from: (At, Spot), to: (At, Spot), words: Words) {
        let wire = self.wire;
        let ends = [self.stuck(from), self.stuck(to)];
        let [a, b] = ends.map(|(_, point)| point);
        let (placement, at) = between((a.x, a.y), (b.x, b.y));
        let mut line = LineNode::new(
            LineEnd::new(at[0], LineCap::None),
            LineEnd::new(at[1], wire.cap),
            color(wire.color),
            wire.width,
        );
        line.start.attached = Some(ends[0].0);
        line.end.attached = Some(ends[1].0);
        line.route = wire.route;
        line.dash = wire.dash;
        if wire.route == LineRoute::Curved {
            line.bends = s_curve(a, b, from.1);
        }
        let said = self.say(words);
        if !said.is_empty() {
            let look = Look::words(wire.ink).font(wire.font).size(wire.size).bold();
            line.label = Some(ShapeText::plain(said, &look.style()));
        }
        self.push(NodeSpec::new(NodeKind::Line(line), placement));
    }

    /// An arrow down from every shape to the next.
    pub(super) fn down(&mut self, chain: &[At]) {
        for pair in chain.windows(2) {
            self.link((pair[0], BOTTOM), (pair[1], TOP), NONE);
        }
    }

    /// An arrow to the right from every shape to the next.
    pub(super) fn across(&mut self, chain: &[At]) {
        for pair in chain.windows(2) {
            self.link((pair[0], RIGHT), (pair[1], LEFT), NONE);
        }
    }

    /// Where `spot` of a shape meets its outline: the middle of a side of
    /// a slanted shape lies inside its box.
    fn stuck(&self, (at, spot): (At, Spot)) -> (Attachment, Point) {
        let spec = &self.parts[at.0];
        let p = &spec.placement;
        let spot = match &spec.kind {
            NodeKind::Shape(shape) => rim(&shape.geometry, spot),
            _ => spot,
        };
        // Until the diagram is in a document a shape is known by its place
        // on the sheet, from 1: the group they go in is 0.
        let attached = Attachment {
            node: NodeId::new(at.0 as u64 + 1),
            at: spot,
        };
        (
            attached,
            Point::new(p.x + spot[0] * p.w, p.y + spot[1] * p.h),
        )
    }

    /// Its parts.
    #[cfg(test)]
    pub(crate) fn parts(&self) -> &[NodeSpec] {
        &self.parts
    }

    /// A piece of the dial `index` of a gauge of `r` px around `at`.
    pub(super) fn gauge(&mut self, (x, y): (f64, f64), r: f64, part: GaugePart, look: Look) {
        let around = Placement::new(x - r, y - r, 2.0 * r, 2.0 * r);
        if let Some((p, path, part)) = part.drawn(&around) {
            let area = (p.x + p.w / 2.0, p.y + p.h / 2.0, p.w, p.h);
            let at = self.shape(ShapeGeometry::Path(path), area, NONE, look);
            if let NodeKind::Shape(shape) = &mut self.parts[at.0].kind {
                shape.gauge = Some(Box::new(part));
            }
        }
    }

    /// The diagram as a group on a page of `page_px` (see [`placed`]).
    pub(crate) fn spec(
        self,
        page_px: (f64, f64),
        at: Option<(f64, f64)>,
        next: u64,
        name: String,
    ) -> NodeSpec {
        let share = self.share;
        placed(self.parts, share, (page_px, at), next, name)
    }
}

/// The box around `parts`, their connectors by where their ends were.
pub(super) fn around(parts: &[NodeSpec]) -> Rect {
    parts
        .iter()
        .map(|s| &s.placement)
        .map(|p| Rect::new(p.x, p.y, p.x + p.w, p.y + p.h))
        .reduce(|a, b| a.union(b))
        .unwrap_or_default()
}

/// `parts` as a group on a page of `page_px`: `share` of it at most, centred
/// on `at`, or in the middle, and inside the page. The group takes the id
/// `next` and its parts the ones after it, in preorder (`InsertNodes` gives
/// them so): a connector stuck to the node `n` of the parts, from 1, sticks
/// to that one.
pub(super) fn placed(
    mut parts: Vec<NodeSpec>,
    share: f64,
    (page_px, at): ((f64, f64), Option<(f64, f64)>),
    next: u64,
    name: String,
) -> NodeSpec {
    fn each(part: &mut NodeSpec, edit: &mut impl FnMut(&mut NodeSpec)) {
        edit(part);
        for child in &mut part.children {
            each(child, edit);
        }
    }
    let b = around(&parts);
    let k = (page_px.0 * share / b.width()).min(page_px.1 * share / b.height());
    let (w, h) = (b.width() * k, b.height() * k);
    let (x, y) = at.unwrap_or((page_px.0 / 2.0, page_px.1 / 2.0));
    let inside = |at: f64, side: f64, page: f64| (at - side / 2.0).min(page - side).max(0.0);
    let (left, top) = (inside(x, w, page_px.0), inside(y, h, page_px.1));
    for part in &mut parts {
        each(part, &mut |part| {
            let p = &mut part.placement;
            (p.x, p.y) = (left + (p.x - b.x0) * k, top + (p.y - b.y0) * k);
            (p.w, p.h) = (p.w * k, p.h * k);
            grow(&mut part.kind, k);
            if let NodeKind::Line(line) = &mut part.kind {
                for end in [&mut line.start, &mut line.end] {
                    if let Some(attached) = &mut end.attached {
                        attached.node = NodeId::new(next + attached.node.get());
                    }
                }
            }
        });
    }
    let placement = Placement::new(left, top, w, h);
    NodeSpec {
        name: Some(name),
        ..NodeSpec::new(NodeKind::Group(GroupNode::default()), placement)
    }
    .with_children(parts)
}

/// Where `spot`, the middle of a side, meets an outline: the side of a
/// slanted shape lies inside its box.
pub(super) fn rim(geometry: &ShapeGeometry, spot: Spot) -> Spot {
    let ShapeGeometry::Path(path) = geometry else {
        return spot;
    };
    if ![TOP, RIGHT, BOTTOM, LEFT].contains(&spot) {
        return spot;
    }
    let outline = shapes::bez(path, 1.0, 1.0);
    (0..200)
        .map(|i| f64::from(i) / 400.0)
        .map(|t| {
            [
                spot[0] + (0.5 - spot[0]) * 2.0 * t,
                spot[1] + (0.5 - spot[1]) * 2.0 * t,
            ]
        })
        .find(|s| outline.winding(Point::new(s[0], s[1])) != 0)
        .unwrap_or(spot)
}

/// The box of a line from `a` to `b` and where each lies in it.
pub(crate) fn between(a: (f64, f64), b: (f64, f64)) -> (Placement, [Spot; 2]) {
    let area = Rect::from_points(a, b);
    let share = |at: f64, side: f64| if side > 0.0 { at / side } else { 0.5 };
    let unit = |p: (f64, f64)| {
        [
            share(p.0 - area.x0, area.width()),
            share(p.1 - area.y0, area.height()),
        ]
    };
    (
        Placement::new(area.x0, area.y0, area.width(), area.height()),
        [unit(a), unit(b)],
    )
}

/// What does not follow the box of a part: its outline, its rounded corners
/// and its words `k` times as large.
pub(super) fn grow(kind: &mut NodeKind, k: f64) {
    let words = |text: &mut gafira_doc::RichText| {
        for span in text.paragraphs.iter_mut().flat_map(|p| &mut p.spans) {
            span.style.size = (span.style.size * k).min(TextNode::MAX_SIZE);
        }
    };
    match kind {
        NodeKind::Shape(shape) => {
            shape.corner_radius *= k;
            if let Some(stroke) = &mut shape.stroke {
                stroke.width = (stroke.width * k).min(ShapeStroke::MAX_WIDTH);
            }
            if let Some(text) = &mut shape.text {
                words(&mut text.content);
            }
        }
        NodeKind::Text(text) => words(&mut text.content),
        NodeKind::Line(line) => {
            line.width = (line.width * k).min(LineNode::MAX_WIDTH);
            if let Some(label) = &mut line.label {
                words(&mut label.content);
            }
        }
        _ => {}
    }
}

/// The bends of a curve that leaves `a` straight out of its side and comes
/// into `b` the same way: an S.
pub(super) fn s_curve(a: Point, b: Point, side: Spot) -> Vec<Spot> {
    let mix = |u: f64, v: f64, t: f64| u + (v - u) * t;
    // The share of the way across at two points, and how far down each is.
    let points = [(0.28, 0.12), (0.72, 0.88)].map(|(along, over)| {
        if side == LEFT || side == RIGHT {
            gafira_geom::Point::new(mix(a.x, b.x, along), mix(a.y, b.y, over))
        } else {
            gafira_geom::Point::new(mix(a.x, b.x, over), mix(a.y, b.y, along))
        }
    });
    let ends = [a, b].map(|p| gafira_geom::Point::new(p.x, p.y));
    points.map(|p| gafira_doc::bend_of(ends, p)).to_vec()
}
