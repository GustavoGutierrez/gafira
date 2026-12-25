//! The vector operations on the selection (spec 169): which ones can be
//! done and why not, what each makes, and the one command that does it.
//!
//! The one definition of every operation, [`VectorOp`], serves the context
//! bar, the menus, the shortcuts and the preview. Geometry runs in page px
//! in `gafira_pathops::vector`; here every shape becomes an outline on the
//! page and every result a shape in the box, turn and paint of its source.

use egui::KeyboardShortcut;
use gafira_doc::msg::MessageKey;
use gafira_doc::{
    BlendMode, FinishStack, Gradient, GradientKind, LineDash, Node, NodeId, NodeKind, Page,
    Placement, RoutePiece, ShapeGeometry, ShapeNode, ShapeStroke, StrokeDash, ThemeLinks,
};
use gafira_edit::{
    Command, InsertNodes, NodeSpec, Property, RemoveNodes, SetProperty, Transaction,
};
use gafira_pathops::vector::{
    components, cut, divide, flatten, fold, fracture, is_closed, subpaths,
};
use gafira_pathops::{BooleanOp, DEFAULT_TOLERANCE, FillRule, Path};
use kurbo::{Affine, BezPath, Point, Shape as _};

use crate::icons::Icon;
use crate::shortcuts as keys_of;
use crate::{gradient_edit, group, pen, shapes};

mod letters;
pub(crate) mod on_path;

/// Two areas this close, as a part of the larger, are the same one.
const SAME_AREA: f64 = 1e-7;

/// An operation on the outlines of the selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum VectorOp {
    Union,
    Difference,
    Intersection,
    Exclusion,
    Division,
    Cut,
    Combine,
    Uncombine,
    Split,
    Fracture,
    Flatten,
    /// The outline of a line or a path as a shape with a fill, so the
    /// operations on areas take it.
    Outline,
    /// The letters of a text as a shape, no longer written (spec 170).
    Letters,
}

impl VectorOp {
    /// In the order of the menus.
    pub(crate) const ALL: [Self; 13] = [
        Self::Union,
        Self::Difference,
        Self::Intersection,
        Self::Exclusion,
        Self::Division,
        Self::Cut,
        Self::Combine,
        Self::Uncombine,
        Self::Split,
        Self::Fracture,
        Self::Flatten,
        Self::Outline,
        Self::Letters,
    ];

    /// Whether a line follows it in the menus.
    pub(crate) fn ends_block(self) -> bool {
        matches!(self, Self::Cut | Self::Split | Self::Flatten)
    }

    /// The catalog keys of its name, of what it does, and of the notice
    /// that it is done.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Union => "vector.union",
            Self::Difference => "vector.difference",
            Self::Intersection => "vector.intersection",
            Self::Exclusion => "vector.exclusion",
            Self::Division => "vector.division",
            Self::Cut => "vector.cut",
            Self::Combine => "vector.combine",
            Self::Uncombine => "vector.uncombine",
            Self::Split => "vector.split",
            Self::Fracture => "vector.fracture",
            Self::Flatten => "vector.flatten",
            Self::Outline => "vector.outline",
            Self::Letters => "vector.letters",
        }
    }

    pub(crate) fn hint(self) -> &'static str {
        match self {
            Self::Union => "vector.union_hint",
            Self::Difference => "vector.difference_hint",
            Self::Intersection => "vector.intersection_hint",
            Self::Exclusion => "vector.exclusion_hint",
            Self::Division => "vector.division_hint",
            Self::Cut => "vector.cut_hint",
            Self::Combine => "vector.combine_hint",
            Self::Uncombine => "vector.uncombine_hint",
            Self::Split => "vector.split_hint",
            Self::Fracture => "vector.fracture_hint",
            Self::Flatten => "vector.flatten_hint",
            Self::Outline => "vector.outline_hint",
            Self::Letters => "vector.letters_hint",
        }
    }

    pub(crate) fn icon(self) -> Icon {
        match self {
            Self::Union => Icon::VectorUnion,
            Self::Difference => Icon::VectorDifference,
            Self::Intersection => Icon::VectorIntersection,
            Self::Exclusion => Icon::VectorExclusion,
            Self::Division => Icon::VectorDivision,
            Self::Cut => Icon::VectorCut,
            Self::Combine => Icon::VectorCombine,
            Self::Uncombine => Icon::VectorUncombine,
            Self::Split => Icon::VectorSplit,
            Self::Fracture => Icon::VectorFracture,
            Self::Flatten => Icon::VectorFlatten,
            Self::Outline => Icon::PathCurve,
            Self::Letters => Icon::VectorLetters,
        }
    }

    pub(crate) fn keys(self) -> KeyboardShortcut {
        match self {
            Self::Union => keys_of::VECTOR_UNION,
            Self::Difference => keys_of::VECTOR_DIFFERENCE,
            Self::Intersection => keys_of::VECTOR_INTERSECTION,
            Self::Exclusion => keys_of::VECTOR_EXCLUSION,
            Self::Division => keys_of::VECTOR_DIVISION,
            Self::Cut => keys_of::VECTOR_CUT,
            Self::Combine => keys_of::VECTOR_COMBINE,
            Self::Uncombine => keys_of::VECTOR_UNCOMBINE,
            Self::Split => keys_of::VECTOR_SPLIT,
            Self::Fracture => keys_of::VECTOR_FRACTURE,
            Self::Flatten => keys_of::VECTOR_FLATTEN,
            Self::Outline => keys_of::VECTOR_OUTLINE,
            Self::Letters => keys_of::VECTOR_LETTERS,
        }
    }

    /// Whether it tells its base apart from what cuts it.
    pub(crate) fn has_cutter(self) -> bool {
        matches!(self, Self::Difference | Self::Division | Self::Cut)
    }

    /// Whether it works on the surfaces, not on the outlines.
    fn on_areas(self) -> bool {
        matches!(
            self,
            Self::Union
                | Self::Difference
                | Self::Intersection
                | Self::Exclusion
                | Self::Division
                | Self::Fracture
                | Self::Flatten
        )
    }
}

/// Why an operation cannot be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    /// It takes two shapes or more.
    NeedsTwo,
    /// It takes exactly two.
    NeedsPair,
    /// It takes one.
    NeedsOne,
    NeedsAny,
    /// It takes a text.
    NeedsText,
    /// A text with nothing written.
    NoWords,
    Locked,
    /// Not all in the same group.
    Apart,
    Text,
    Picture,
    Group,
    Light,
    /// Another element with no outline to work on.
    Other,
    /// Words written in a shape or on a line.
    Words,
    /// A path that is not closed has no surface.
    Open,
    /// Transparency, blending, effects or outlines a cut would change.
    Look,
    /// One outline alone.
    Simple,
    /// Nothing drawn along the edge.
    NoStroke,
    /// The parts belong together.
    OnePart,
    NoCommon,
    AllGone,
    NoCut,
    NoOverlap,
    /// The shapes are too large or too detailed.
    Failed,
}

impl Reason {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::NeedsTwo => "vector.why_two",
            Self::NeedsPair => "vector.why_pair",
            Self::NeedsOne => "vector.why_one",
            Self::NeedsAny => "vector.why_any",
            Self::NeedsText => "vector.why_needs_text",
            Self::NoWords => "vector.why_no_words",
            Self::Locked => "vector.why_locked",
            Self::Apart => "vector.why_apart",
            Self::Text => "vector.why_text",
            Self::Picture => "vector.why_picture",
            Self::Group => "vector.why_group",
            Self::Light => "vector.why_light",
            Self::Other => "vector.why_other",
            Self::Words => "vector.why_words",
            Self::Open => "vector.why_open",
            Self::Look => "vector.why_look",
            Self::Simple => "vector.why_simple",
            Self::NoStroke => "vector.why_no_stroke",
            Self::OnePart => "vector.why_one_part",
            Self::NoCommon => "vector.why_no_common",
            Self::AllGone => "vector.why_all_gone",
            Self::NoCut => "vector.why_no_cut",
            Self::NoOverlap => "vector.why_no_overlap",
            Self::Failed => "vector.why_failed",
        }
    }
}

/// One element of the selection as an outline on the page.
#[derive(Clone, Debug)]
struct Source {
    node: Node,
    /// A line or a text gives way to new shapes; a shape keeps being the
    /// one it is.
    replaced: bool,
    placement: Placement,
    shape: ShapeNode,
    path: BezPath,
}

impl Source {
    fn of(page: &Page, id: NodeId, op: VectorOp) -> Result<Self, Reason> {
        let node = page.node(id).ok_or(Reason::Other)?;
        if node.base.locked {
            return Err(Reason::Locked);
        }
        match &node.kind {
            NodeKind::Shape(shape) => {
                if shape.effect.is_some() {
                    return Err(Reason::Light);
                }
                let words = shape.text.as_ref().map(|t| t.content.plain_text());
                if words.is_some_and(|words| !words.trim().is_empty()) {
                    return Err(Reason::Words);
                }
                let placement = node.base.placement;
                let to_page = placement.to_transform();
                if !(to_page.is_finite() && to_page.determinant().abs() > 1e-9) {
                    return Err(Reason::Failed);
                }
                Ok(Self {
                    replaced: false,
                    placement,
                    shape: shape.clone(),
                    path: to_page * local(shape, &placement),
                    node: node.clone(),
                })
            }
            NodeKind::Line(line) => {
                if line
                    .label
                    .as_ref()
                    .is_some_and(|l| !l.content.plain_text().trim().is_empty())
                {
                    return Err(Reason::Words);
                }
                let route = line.route(page, &node.base.placement);
                let mut path = BezPath::new();
                path.move_to(*route.points.first().ok_or(Reason::Failed)?);
                for piece in route.pieces(gafira_doc::ELBOW_RADIUS) {
                    match piece {
                        RoutePiece::Line(p) => path.line_to(p),
                        RoutePiece::Quad(c, p) => path.quad_to(c, p),
                        RoutePiece::Cubic(a, b, p) => path.curve_to(a, b, p),
                    }
                }
                let ((x, y, w, h), geometry) = pen::to_shape(&path).ok_or(Reason::Failed)?;
                let mut shape = ShapeNode::new(ShapeGeometry::Path(geometry));
                shape.stroke = Some(ShapeStroke {
                    dash: match line.dash {
                        LineDash::Solid => StrokeDash::Solid,
                        LineDash::Dashed => StrokeDash::Dashed,
                        LineDash::Dotted => StrokeDash::Dotted,
                    },
                    start: line.start.cap,
                    end: line.end.cap,
                    ..ShapeStroke::new(line.color, line.width)
                });
                shape.stroke_gradient.clone_from(&line.stroke_gradient);
                Ok(Self {
                    replaced: true,
                    placement: Placement::new(x, y, w, h),
                    shape,
                    path,
                    node: node.clone(),
                })
            }
            NodeKind::Text(_) if op == VectorOp::Letters => letters::source(page, node),
            NodeKind::Text(_) => Err(Reason::Text),
            NodeKind::Image(_) | NodeKind::Frame(_) => Err(Reason::Picture),
            NodeKind::Group(_) => Err(Reason::Group),
            _ => Err(Reason::Other),
        }
    }

    fn stroked(&self) -> bool {
        self.shape
            .stroke
            .as_ref()
            .is_some_and(|s| s.width > 0.0 && s.color.alpha() > 0.0)
    }

    fn filled(&self) -> bool {
        self.shape.fill.is_some() || self.shape.gradient.is_some()
    }

    fn open(&self) -> bool {
        subpaths(&self.path).iter().any(|sub| !is_closed(sub))
    }

    /// A line or an open path that only its stroke shows, as the curves of
    /// Dibujo: its surface is that stroke.
    fn drawn_line(&self) -> bool {
        self.stroked() && !self.filled() && self.shape.pattern.is_none() && self.open()
    }

    /// Whether it has a surface: an open path has one when either its
    /// stroke or its fill is all that shows of it.
    fn has_area(&self) -> Result<(), Reason> {
        if self.open() && !self.drawn_line() && (self.stroked() || !self.filled()) {
            return Err(Reason::Open);
        }
        Ok(())
    }

    /// What an operation on surfaces takes: the stroke of a drawn line as a
    /// shape, any other as it is.
    fn surfaced(self) -> Result<Self, Reason> {
        if !self.drawn_line() {
            return Ok(self);
        }
        let Fate::Becomes(pieces) = outlined(&self)? else {
            return Err(Reason::Failed);
        };
        let stroke = pieces.into_iter().next_back().ok_or(Reason::Failed)?;
        Ok(Self {
            placement: stroke.placement,
            shape: stroke.shape,
            path: stroke.path,
            ..self
        })
    }

    fn area(&self) -> Result<Path, Reason> {
        self.has_area()?;
        Ok(Path::new(self.path.clone(), FillRule::NonZero).close_subpaths())
    }

    fn outline(&self) -> Path {
        Path::new(self.path.clone(), FillRule::NonZero)
    }

    /// Whether cutting it changes nothing of what is left of it.
    fn plain(&self) -> bool {
        let solid = |gradient: &Gradient| gradient.stops.iter().all(|s| s.color.alpha() >= 1.0);
        let base = &self.node.base;
        let line = self.drawn_line();
        let stroke = self.shape.stroke.as_ref().map(|s| s.color);
        let (gradient, colour) = if line {
            (&self.shape.stroke_gradient, stroke)
        } else {
            (&self.shape.gradient, self.shape.fill)
        };
        base.blend == BlendMode::Normal
            && base.opacity >= 1.0
            && base.finish.is_empty()
            && (line || !self.stroked())
            && match (gradient, colour) {
                (Some(gradient), _) => solid(gradient),
                (None, Some(fill)) => fill.alpha() >= 1.0,
                (None, None) => false,
            }
    }

    /// `path`, on the page, as a shape with the box, the turn and the paint
    /// of this one.
    fn piece(&self, path: &BezPath) -> Result<Piece, Reason> {
        let to_page = self.placement.to_transform();
        let own = to_page.inverse() * path.clone();
        let ((x, y, w, h), geometry) = pen::to_shape(&own).ok_or(Reason::Failed)?;
        let centre = to_page * Point::new(x + w / 2.0, y + h / 2.0);
        let mut placement = self.placement;
        (placement.w, placement.h) = (w, h);
        (placement.x, placement.y) = (centre.x - w / 2.0, centre.y - h / 2.0);
        let mut shape = ShapeNode {
            geometry: ShapeGeometry::Path(geometry),
            corner_radius: 0.0,
            text: None,
            gauge: None,
            formula: None,
            ..self.shape.clone()
        };
        let was = (self.placement.w, self.placement.h);
        let gradients = [
            shape.gradient.as_mut(),
            shape.stroke_gradient.as_mut(),
            shape.pattern.as_mut().and_then(|p| p.gradient.as_mut()),
        ];
        for gradient in gradients.into_iter().flatten() {
            gradient.kind = moved(gradient.kind, was, (x, y, w, h));
        }
        if let Some(pattern) = shape.pattern.as_mut() {
            let [ox, oy, ow, oh] = pattern.over.unwrap_or([0.0, 0.0, was.0, was.1]);
            pattern.over = Some([ox - x, oy - y, ow, oh]);
        }
        Ok(Piece {
            placement,
            shape,
            path: path.clone(),
            look: None,
        })
    }
}

/// The outline of a shape in its own box, with the fewest curves.
fn local(shape: &ShapeNode, placement: &Placement) -> BezPath {
    let (w, h) = (placement.w, placement.h);
    let rect = kurbo::Rect::new(0.0, 0.0, w, h);
    // Four curves for an ellipse, 0.03 % of its radius away from it.
    let close = |r: f64| (r * 3e-4).max(1e-6);
    match &shape.geometry {
        ShapeGeometry::Path(path) => shapes::bez(path, w, h),
        ShapeGeometry::Ellipse => kurbo::Ellipse::from_rect(rect).to_path(close(w.max(h) / 2.0)),
        ShapeGeometry::Rect => {
            let r = shape.corner_radius.clamp(0.0, w.min(h) / 2.0);
            if r > 0.0 {
                kurbo::RoundedRect::from_rect(rect, r).to_path(close(r))
            } else {
                rect.to_path(0.1)
            }
        }
    }
}

/// A gradient over a box of size `was`, as the one over the box `to` of the
/// same px that paints every point the same.
fn moved(kind: GradientKind, was: (f64, f64), to: (f64, f64, f64, f64)) -> GradientKind {
    let (x, y, w, h) = to;
    let at = |[u, v]: [f64; 2]| [(u * was.0 - x) / w, (v * was.1 - y) / h];
    match gradient_edit::placed(kind, was) {
        GradientKind::Axis { from, to } => GradientKind::Axis {
            from: at(from),
            to: at(to),
        },
        GradientKind::Ellipse {
            center,
            radii,
            angle_deg,
        } => GradientKind::Ellipse {
            center: at(center),
            radii: [radii[0] * was.0 / w, radii[1] * was.1 / h],
            angle_deg,
        },
        placed => placed,
    }
}

/// A shape an operation makes, and its outline on the page.
#[derive(Clone, Debug)]
pub(crate) struct Piece {
    placement: Placement,
    shape: ShapeNode,
    pub(crate) path: BezPath,
    /// Its finishes and theme, when not those of its source.
    look: Option<Box<(FinishStack, ThemeLinks)>>,
}

/// What becomes of one element.
#[derive(Clone, Debug)]
enum Fate {
    Stays,
    /// Replaced by these, back to front; by none, it goes.
    Becomes(Vec<Piece>),
}

/// An operation worked out: nothing is changed yet.
#[derive(Clone, Debug)]
pub(crate) struct Plan {
    pub(crate) op: VectorOp,
    sources: Vec<Source>,
    fates: Vec<Fate>,
    /// A cutter of Diferencia does not touch the base.
    pub(crate) idle_cutter: bool,
    /// The shapes joined had different looks and now have one.
    pub(crate) one_look: bool,
}

impl Plan {
    /// The outlines of what is left, on the page.
    pub(crate) fn outlines(&self) -> Vec<&BezPath> {
        self.sources
            .iter()
            .zip(&self.fates)
            .flat_map(|(source, fate)| match fate {
                Fate::Stays => vec![&source.path],
                Fate::Becomes(pieces) => pieces.iter().map(|p| &p.path).collect(),
            })
            .collect()
    }

    /// The outlines of the elements it works on, back to front.
    pub(crate) fn inputs(&self) -> Vec<&BezPath> {
        self.sources.iter().map(|s| &s.path).collect()
    }

    /// The one command that does it on `page`, and what is selected after;
    /// `next` is the next id of the document.
    pub(crate) fn command(
        &self,
        page: &Page,
        next: u64,
    ) -> Option<(Box<dyn Command>, Vec<NodeId>)> {
        let ids: Vec<NodeId> = self.sources.iter().map(|s| s.node.base.id).collect();
        let (parent, list) = group::siblings(page, &ids)?;
        let mut commands: Vec<Box<dyn Command>> = Vec::new();
        let mut gone = Vec::new();
        let mut next = next;
        let mut chosen: Vec<Vec<NodeId>> = Vec::new();
        // From the front, so what goes in leaves the places below as they
        // were.
        for (source, fate) in self.sources.iter().zip(&self.fates).rev() {
            let id = source.node.base.id;
            let Fate::Becomes(pieces) = fate else {
                chosen.push(vec![id]);
                continue;
            };
            let mut rest = pieces.as_slice();
            let mut made = Vec::new();
            if let Some((first, others)) = pieces.split_first()
                && !source.replaced
            {
                commands.push(Box::new(SetProperty::new(
                    page.id,
                    vec![id],
                    Property::Vector(first.placement, Box::new(first.shape.clone())),
                    None,
                )));
                made.push(id);
                rest = others;
            } else {
                gone.push(id);
            }
            if !rest.is_empty() {
                let base = &source.node.base;
                let name = base.name.clone().or_else(|| letters::name(&source.node));
                let mut specs: Vec<NodeSpec> = rest
                    .iter()
                    .map(|piece| {
                        let (finish, theme) = match piece.look.as_deref() {
                            Some((finish, theme)) => (finish, theme),
                            None => (&base.finish, &base.theme),
                        };
                        NodeSpec {
                            name: name.clone(),
                            opacity: base.opacity,
                            blend: base.blend,
                            visible: base.visible,
                            finish: finish.clone(),
                            theme: theme.clone(),
                            ..NodeSpec::new(NodeKind::Shape(piece.shape.clone()), piece.placement)
                        }
                    })
                    .collect();
                let first = NodeId::new(next);
                let count = specs.len() as u64;
                if self.op == VectorOp::Letters {
                    // A text goes on being one thing on the page.
                    if count > 1 {
                        specs = vec![letters::together(specs, name)];
                        next += 1;
                    }
                    made.push(first);
                } else {
                    made.extend((next..next + count).map(NodeId::new));
                }
                next += count;
                let at = list.iter().position(|other| *other == id)? + 1;
                commands.push(Box::new(InsertNodes::new(page.id, parent, at, specs)));
                if self.op == VectorOp::Letters {
                    commands.extend(letters::reconnect(page, id, first));
                }
            }
            chosen.push(made);
        }
        if !gone.is_empty() {
            commands.push(Box::new(RemoveNodes::new(page.id, gone)));
        }
        let chosen = chosen.into_iter().rev().flatten().collect();
        let command = Transaction::new(MessageKey(self.op.name()), commands);
        Some((Box::new(command), chosen))
    }
}

/// Whether `op` takes `count` elements.
pub(crate) fn enough(op: VectorOp, count: usize) -> Result<(), Reason> {
    match op {
        VectorOp::Uncombine | VectorOp::Split if count != 1 => Err(Reason::NeedsOne),
        VectorOp::Outline if count == 0 => Err(Reason::NeedsAny),
        VectorOp::Letters if count == 0 => Err(Reason::NeedsText),
        VectorOp::Uncombine | VectorOp::Split | VectorOp::Outline | VectorOp::Letters => Ok(()),
        VectorOp::Division | VectorOp::Cut if count != 2 => Err(Reason::NeedsPair),
        _ if count < 2 => Err(Reason::NeedsTwo),
        _ => Ok(()),
    }
}

/// The elements `op` works on, the lowest first.
fn sources(page: &Page, nodes: &[NodeId], op: VectorOp) -> Result<Vec<Source>, Reason> {
    enough(op, nodes.len())?;
    if page.locked {
        return Err(Reason::Locked);
    }
    let (parent, list) = group::siblings(page, nodes).ok_or(Reason::Apart)?;
    let parents = group::parents(page);
    let mut above = parent;
    while let Some(id) = above {
        if page.node(id).is_some_and(|n| n.base.locked) {
            return Err(Reason::Locked);
        }
        above = parents.get(&id).copied().flatten();
    }
    // Beside a text, anything else is left as it is.
    let is_text = |id: &NodeId| {
        page.node(*id)
            .is_some_and(|n| matches!(n.kind, NodeKind::Text(_)))
    };
    let taken: Vec<NodeId> = list
        .into_iter()
        .filter(|id| nodes.contains(id) && (op != VectorOp::Letters || is_text(id)))
        .collect();
    if taken.is_empty() {
        return Err(Reason::NeedsText);
    }
    taken
        .into_iter()
        .map(|id| Source::of(page, id, op))
        .collect()
}

/// Whether `op` can be tried on `nodes`, without working it out.
pub(crate) fn check(page: &Page, nodes: &[NodeId], op: VectorOp) -> Result<(), Reason> {
    admit(&sources(page, nodes, op)?, op)
}

fn admit(sources: &[Source], op: VectorOp) -> Result<(), Reason> {
    let areas = match op {
        // What divides may be open.
        VectorOp::Division => &sources[..1],
        _ if op.on_areas() => sources,
        _ => &[],
    };
    for source in areas {
        source.has_area()?;
    }
    match op {
        VectorOp::Fracture | VectorOp::Flatten if !sources.iter().all(Source::plain) => {
            Err(Reason::Look)
        }
        VectorOp::Uncombine | VectorOp::Split if subpaths(&sources[0].path).len() < 2 => {
            Err(Reason::Simple)
        }
        VectorOp::Outline if !sources.iter().all(Source::stroked) => Err(Reason::NoStroke),
        _ => Ok(()),
    }
}

/// Works `op` out on `nodes` of `page`.
pub(crate) fn plan(page: &Page, nodes: &[NodeId], op: VectorOp) -> Result<Plan, Reason> {
    let sources = sources(page, nodes, op)?;
    admit(&sources, op)?;
    let surfaces = match op {
        VectorOp::Division => 1,
        _ if op.on_areas() => sources.len(),
        _ => 0,
    };
    let mut taken = Vec::new();
    for (i, source) in sources.into_iter().enumerate() {
        taken.push(if i < surfaces {
            source.surfaced()?
        } else {
            source
        });
    }
    let mut sources = taken;
    // A shape made of strokes of a brush stays one, whole for the eraser;
    // with anything else in it, it is a shape like any other.
    let joins = !matches!(
        op,
        VectorOp::Outline | VectorOp::Fracture | VectorOp::Flatten | VectorOp::Letters
    );
    if joins && !sources.iter().all(|s| s.shape.drawn_with.is_some()) {
        sources[0].shape.drawn_with = None;
    }
    let mut idle_cutter = false;
    let mut one_look = false;
    let whole = |path: &Path| path.as_bez_path().clone();
    let area = |path: &Path| path.as_bez_path().area().abs();
    let same = |a: f64, b: f64| (a - b).abs() <= SAME_AREA * a.max(b).max(1.0);
    let failed = |_| Reason::Failed;
    // The base becomes these and the rest go.
    let of_base = |paths: Vec<BezPath>| -> Result<Vec<Fate>, Reason> {
        let pieces = paths.iter().map(|path| sources[0].piece(path));
        let mut fates = vec![Fate::Becomes(pieces.collect::<Result<_, _>>()?)];
        fates.resize(sources.len(), Fate::Becomes(Vec::new()));
        Ok(fates)
    };
    let fates = match op {
        VectorOp::Union | VectorOp::Difference | VectorOp::Intersection | VectorOp::Exclusion => {
            let areas = sources
                .iter()
                .map(Source::area)
                .collect::<Result<Vec<_>, _>>()?;
            let (how, empty) = match op {
                VectorOp::Union => (BooleanOp::Union, Reason::AllGone),
                VectorOp::Difference => (BooleanOp::Difference, Reason::AllGone),
                VectorOp::Intersection => (BooleanOp::Intersection, Reason::NoCommon),
                _ => (BooleanOp::Xor, Reason::AllGone),
            };
            let made = fold(&areas, how).map_err(failed)?;
            if made.is_empty() {
                return Err(empty);
            }
            if op == VectorOp::Difference {
                let touches = |cutter: &Path| {
                    fold(&[areas[0].clone(), cutter.clone()], BooleanOp::Intersection)
                        .map(|common| !common.is_empty())
                };
                let mut used = 0;
                for cutter in &areas[1..] {
                    used += usize::from(touches(cutter).map_err(failed)?);
                }
                if used == 0 {
                    return Err(Reason::NoOverlap);
                }
                idle_cutter = used < areas.len() - 1;
            }
            of_base(vec![whole(&made)])?
        }
        VectorOp::Division => {
            let base = sources[0].area()?;
            let made = divide(&base, &sources[1].outline()).map_err(failed)?;
            if made.len() <= components(&base).map_err(failed)?.len() {
                return Err(Reason::NoCut);
            }
            of_base(made.iter().map(whole).collect())?
        }
        VectorOp::Cut => {
            let made = cut(&sources[0].outline(), &sources[1].outline()).map_err(failed)?;
            if made.is_empty() {
                return Err(Reason::NoCut);
            }
            let mut fates = of_base(made)?;
            let colour = sources[0].shape.fill;
            let visible = sources[0].stroked();
            if let Fate::Becomes(pieces) = &mut fates[0] {
                for piece in pieces {
                    let shape = &mut piece.shape;
                    if !visible {
                        // Arcs with nothing drawn along them would vanish:
                        // they take the line of a new path, in the colour
                        // or gradient the shape had.
                        shape.stroke_gradient = shape.gradient.take();
                        let line = crate::editor::new_outline();
                        shape.stroke = Some(ShapeStroke {
                            color: colour.filter(|c| c.alpha() > 0.0).unwrap_or(line.color),
                            ..line
                        });
                    }
                    shape.fill = None;
                    shape.gradient = None;
                    shape.pattern = None;
                }
            }
            fates
        }
        VectorOp::Combine => {
            let look = |s: &Source| {
                (
                    s.shape.fill,
                    s.shape.gradient.clone(),
                    s.shape.stroke,
                    s.node.base.opacity,
                )
            };
            one_look = sources.iter().any(|s| look(s) != look(&sources[0]));
            let mut all = BezPath::new();
            for source in &sources {
                all.extend(source.path.elements().iter().copied());
            }
            of_base(vec![all])?
        }
        VectorOp::Uncombine => of_base(subpaths(&sources[0].path))?,
        VectorOp::Split => {
            let made = components(&sources[0].outline()).map_err(failed)?;
            if made.len() < 2 {
                return Err(Reason::OnePart);
            }
            of_base(made.iter().map(whole).collect())?
        }
        VectorOp::Fracture | VectorOp::Flatten => {
            let areas = sources
                .iter()
                .map(Source::area)
                .collect::<Result<Vec<_>, _>>()?;
            let mut made: Vec<Vec<Path>> = vec![Vec::new(); areas.len()];
            if op == VectorOp::Fracture {
                for (of, piece) in fracture(&areas).map_err(failed)? {
                    made[of].push(piece);
                }
            } else {
                for (of, piece) in flatten(&areas).map_err(failed)?.into_iter().enumerate() {
                    if !piece.is_empty() {
                        made[of].push(piece);
                    }
                }
            }
            let mut fates = Vec::new();
            for ((source, was), made) in sources.iter().zip(&areas).zip(&made) {
                fates.push(match made.as_slice() {
                    [one] if same(area(one), area(was)) => Fate::Stays,
                    made => Fate::Becomes(
                        made.iter()
                            .map(|piece| source.piece(piece.as_bez_path()))
                            .collect::<Result<_, _>>()?,
                    ),
                });
            }
            if fates.iter().all(|f| matches!(f, Fate::Stays)) {
                return Err(Reason::NoOverlap);
            }
            fates
        }
        VectorOp::Outline => sources.iter().map(outlined).collect::<Result<_, _>>()?,
        VectorOp::Letters => sources
            .iter()
            .map(|source| letters::shapes(source).map(Fate::Becomes))
            .collect::<Result<_, _>>()?,
    };
    Ok(Plan {
        op,
        sources,
        fates,
        idle_cutter,
        one_look,
    })
}

/// The outline of `source` as a surface of its own, over its fill when it
/// has one.
fn outlined(source: &Source) -> Result<Fate, Reason> {
    let stroke = source.shape.stroke.ok_or(Reason::NoStroke)?;
    // In the shape's own px, where the width of the outline is measured.
    let to_page: Affine = source.placement.to_transform();
    let own = to_page.inverse() * source.path.clone();
    let layers: Vec<Path> = gafira_render::stroke_layers(&own, &stroke)
        .into_iter()
        .map(|layer| Path::new(layer, FillRule::NonZero).close_subpaths())
        .collect();
    let mut all = BezPath::new();
    for layer in &layers {
        all.extend(layer.as_bez_path().elements().iter().copied());
    }
    let all = Path::new(all, FillRule::NonZero);
    let made = all
        .boolean_op(&all, BooleanOp::Union, DEFAULT_TOLERANCE)
        .map_err(|_| Reason::Failed)?;
    if made.is_empty() {
        return Err(Reason::Failed);
    }
    let mut line = source.piece(&(to_page * made.as_bez_path().clone()))?;
    line.shape.fill = Some(stroke.color);
    line.shape.gradient = line.shape.stroke_gradient.take();
    line.shape.stroke = None;
    line.shape.pattern = None;
    let mut pieces = Vec::new();
    if source.filled() || source.shape.pattern.is_some() {
        let mut under = source.shape.clone();
        under.stroke = None;
        under.stroke_gradient = None;
        pieces.push(Piece {
            placement: source.placement,
            shape: under,
            path: source.path.clone(),
            look: None,
        });
    }
    pieces.push(line);
    Ok(Fate::Becomes(pieces))
}

#[cfg(test)]
mod tests;
