//! The template filled in with a row (spec 104 §7.4, §10): a copy of the
//! template pages with the fields of their texts replaced by the values of
//! the row, without changing the template.

use std::collections::BTreeMap;
use std::sync::Arc;

use gafira_color::Color;
use gafira_doc::{
    AssetEntry, AssetTable, DataSet, Document, FileKind, FrameContent, Gradient, GroupNode,
    MissingFile, Node, NodeId, NodeKind, Page, PageId, Paragraph, PathCommand, Placement, RichText,
    ShapeGeometry, ShapeNode, ShapePath, ShapeStroke, Span, ValidationError,
};

use crate::syntax::{FieldRef, Piece, parse};

/// The order of the pages of a run: every template page of the first row,
/// then of the second… (§10.1).
#[must_use]
pub fn plan(rows: &[usize], pages: &[PageId]) -> Vec<(usize, PageId)> {
    rows.iter()
        .flat_map(|row| pages.iter().map(move |page| (*row, *page)))
        .collect()
}

/// The template pages of `doc`: those `set` names that are in it, in the
/// order of the document, or every page that is not hidden.
#[must_use]
pub fn template_pages(doc: &Document, set: &DataSet) -> Vec<PageId> {
    let chosen: Vec<PageId> = doc
        .pages()
        .iter()
        .filter(|p| set.template_pages.contains(&p.id))
        .map(|p| p.id)
        .collect();
    if !chosen.is_empty() {
        return chosen;
    }
    doc.pages()
        .iter()
        .filter(|p| !p.hidden)
        .map(|p| p.id)
        .collect()
}

/// The value of `field` in the row at `row` of `set`: the column with that
/// key or title, else `fila` or `row`, the number of the row from 1.
#[must_use]
pub fn lookup(set: &DataSet, row: usize, field: &FieldRef) -> Option<String> {
    let column = match field {
        FieldRef::Key(key) => set.column_by_key(key),
        FieldRef::Name(name) => set.column_by_name(name),
    };
    match (column, field) {
        (Some(column), _) => set.value(row, column.id).map(str::to_owned),
        (None, FieldRef::Key(key)) if key == "fila" || key == "row" => Some((row + 1).to_string()),
        (None, _) => None,
    }
}

/// `text` with its fields replaced; the fields with no value stay written
/// and are listed. Values are never read as fields.
#[must_use]
pub fn resolve_plain(
    text: &str,
    value: &dyn Fn(&FieldRef) -> Option<String>,
) -> (String, Vec<FieldRef>) {
    let mut out = String::with_capacity(text.len());
    let mut missing = Vec::new();
    for (range, piece) in parse(text) {
        match piece {
            Piece::Text(words) => out.push_str(&words),
            Piece::Field(field) => match value(&field) {
                Some(v) => out.push_str(&v),
                None => {
                    out.push_str(&text[range]);
                    missing.push(field);
                }
            },
        }
    }
    (out, missing)
}

/// `rich` with its fields replaced (§7.4): the fixed words keep their
/// styles, a field takes the style of the span it starts in, even when it is
/// written across spans, and a line in a value starts a new paragraph. The
/// fields with no value stay written and are listed.
#[must_use]
pub fn resolve_rich(
    rich: &RichText,
    value: &dyn Fn(&FieldRef) -> Option<String>,
) -> (RichText, Vec<FieldRef>) {
    let mut missing = Vec::new();
    let mut paragraphs = Vec::new();
    for paragraph in &rich.paragraphs {
        let whole: String = paragraph.spans.iter().map(|s| s.text.as_str()).collect();
        if !whole.contains("{{") && !whole.contains('\\') {
            paragraphs.push(paragraph.clone());
            continue;
        }
        // Where each span starts in the paragraph.
        let mut starts = Vec::with_capacity(paragraph.spans.len());
        let mut at = 0;
        for span in &paragraph.spans {
            starts.push(at);
            at += span.text.len();
        }
        let span_at = |byte: usize| starts.iter().rposition(|s| *s <= byte).unwrap_or(0);
        let mut spans: Vec<Span> = Vec::new();
        let push = |spans: &mut Vec<Span>, text: &str, index: usize| {
            let from = &paragraph.spans[index];
            match spans.last_mut() {
                Some(last) if last.style == from.style && last.lang == from.lang => {
                    last.text.push_str(text);
                }
                _ => spans.push(Span {
                    text: text.to_owned(),
                    style: from.style.clone(),
                    lang: from.lang.clone(),
                }),
            }
        };
        for (range, piece) in parse(&whole) {
            match piece {
                // Words as they are: cut where the spans are.
                Piece::Text(words) if words.len() == range.len() => {
                    let mut from = range.start;
                    while from < range.end {
                        let index = span_at(from);
                        let end = starts.get(index + 1).copied().unwrap_or(whole.len());
                        let to = end.min(range.end);
                        push(&mut spans, &whole[from..to], index);
                        from = to;
                    }
                }
                Piece::Text(words) => push(&mut spans, &words, span_at(range.start)),
                Piece::Field(field) => {
                    let index = span_at(range.start);
                    match value(&field) {
                        Some(v) => push(&mut spans, &v, index),
                        None => {
                            push(&mut spans, &whole[range.clone()], index);
                            missing.push(field);
                        }
                    }
                }
            }
        }
        if spans.is_empty()
            && let Some(first) = paragraph.spans.first()
        {
            spans.push(Span {
                text: String::new(),
                style: first.style.clone(),
                lang: first.lang.clone(),
            });
        }
        paragraphs.extend(split_lines(spans));
    }
    (RichText { paragraphs }, missing)
}

/// `spans` as paragraphs, one more at each `\n` of their words.
fn split_lines(spans: Vec<Span>) -> Vec<Paragraph> {
    let mut out = vec![Paragraph::default()];
    for span in spans {
        let mut lines = span.text.split('\n');
        if let Some(first) = lines.next()
            && let Some(current) = out.last_mut()
        {
            current.spans.push(Span {
                text: first.to_owned(),
                style: span.style.clone(),
                lang: span.lang.clone(),
            });
        }
        for line in lines {
            out.push(Paragraph {
                spans: vec![Span {
                    text: line.to_owned(),
                    style: span.style.clone(),
                    lang: span.lang.clone(),
                }],
            });
        }
    }
    // A span left empty by a line break is not kept beside others.
    for paragraph in &mut out {
        if paragraph.spans.len() > 1 {
            paragraph.spans.retain(|s| !s.text.is_empty());
        }
    }
    out
}

/// The texts of `node` with their fields replaced, and the fields missing.
fn resolve_node(node: &mut Node, value: &dyn Fn(&FieldRef) -> Option<String>) -> Vec<FieldRef> {
    let mut missing = Vec::new();
    let mut rich = |content: &mut RichText| {
        let (out, lost) = resolve_rich(content, value);
        *content = out;
        missing.extend(lost);
    };
    match &mut node.kind {
        NodeKind::Text(text) => rich(&mut text.content),
        NodeKind::Shape(shape) => {
            if let Some(text) = &mut shape.text {
                rich(&mut text.content);
            }
        }
        NodeKind::Table(table) => {
            for cell in &mut table.cells {
                let (out, lost) = resolve_plain(&cell.text, value);
                cell.text = out;
                missing.extend(lost);
            }
        }
        _ => {}
    }
    missing
}

/// Whether `node` has a text with a field or an escape to resolve.
fn has_fields(node: &Node) -> bool {
    let rich = |r: &RichText| {
        r.spans()
            .any(|s| s.text.contains("{{") || s.text.contains('\\'))
    };
    match &node.kind {
        NodeKind::Text(text) => rich(&text.content),
        NodeKind::Shape(shape) => shape.text.as_ref().is_some_and(|t| rich(&t.content)),
        NodeKind::Table(table) => table
            .cells
            .iter()
            .any(|c| c.text.contains("{{") || c.text.contains('\\')),
        _ => false,
    }
}

/// Every field written in the template pages, with its page and element.
fn written(doc: &Document, pages: &[PageId]) -> Vec<(PageId, NodeId, FieldRef)> {
    let mut out = Vec::new();
    for page in pages.iter().filter_map(|id| doc.page(*id)) {
        for (id, node) in &page.nodes {
            if !has_fields(node) {
                continue;
            }
            // Nothing resolves: every field comes back as missing.
            let mut copy = (**node).clone();
            let none = |_: &FieldRef| None;
            let seen = resolve_node(&mut copy, &none);
            out.extend(seen.into_iter().map(|f| (page.id, *id, f)));
        }
    }
    out
}

/// How many elements of the template pages use each field (§7.1).
#[must_use]
pub fn usage(doc: &Document, pages: &[PageId]) -> BTreeMap<FieldRef, usize> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = BTreeMap::new();
    for (page, node, field) in written(doc, pages) {
        if seen.insert((page, node, field.clone())) {
            *out.entry(field).or_insert(0) += 1;
        }
    }
    out
}

/// The fields of the template pages no column of `set` has (§9: they block
/// a run), each with its page and element.
#[must_use]
pub fn unknown(doc: &Document, set: &DataSet, pages: &[PageId]) -> Vec<(PageId, NodeId, FieldRef)> {
    written(doc, pages)
        .into_iter()
        .filter(|(_, _, field)| !knows(set, field))
        .collect()
}

/// Whether `set` knows `field`, whatever its rows.
fn knows(set: &DataSet, field: &FieldRef) -> bool {
    match field {
        FieldRef::Key(key) if key == "fila" || key == "row" => true,
        FieldRef::Key(key) => set.column_by_key(key).is_some(),
        FieldRef::Name(name) => set.column_by_name(name).is_some(),
    }
}

/// A document of resolved pages and the row each page came from.
#[derive(Clone, Debug)]
pub struct Resolved {
    pub document: Document,
    /// The index in the table of the row of each page, in page order.
    pub rows: Vec<usize>,
    /// The fields with no value, by page of the result, element and field.
    pub missing: Vec<(PageId, NodeId, FieldRef)>,
    /// The elements of the result whose texts had fields, by page: the ones
    /// whose boxes may need to follow their new words.
    pub filled: Vec<(PageId, NodeId)>,
    /// The elements whose words do not fit their box (§9), by page.
    pub overflow: Vec<(PageId, NodeId)>,
    /// The frames and shapes whose file was missing (spec 143), by page of
    /// the result, element and key of the column.
    pub files_missing: Vec<(PageId, NodeId, String)>,
}

/// A piece of an SVG (spec 143): its box in the px of the drawing, its
/// outline in that box's unit square, and its own colours.
#[derive(Clone, Debug, PartialEq)]
pub struct SvgPart {
    pub bounds: (f64, f64, f64, f64),
    pub path: ShapePath,
    pub fill: Option<Color>,
    pub gradient: Option<Gradient>,
    /// The colour and width, in px of the drawing.
    pub stroke: Option<(Color, f64)>,
}

/// An SVG read for a row, bottom piece first.
#[derive(Clone, Debug, PartialEq)]
pub struct SvgArt {
    pub parts: Vec<SvgPart>,
}

impl SvgArt {
    /// The box around every piece.
    fn bounds(&self) -> Option<(f64, f64, f64, f64)> {
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for part in &self.parts {
            let (x, y, w, h) = part.bounds;
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x + w);
            y1 = y1.max(y + h);
        }
        let (w, h) = (x1 - x0, y1 - y0);
        (w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()).then_some((x0, y0, w, h))
    }
}

/// The file of a column for a row, read by the interface (spec 143).
#[derive(Clone, Debug, PartialEq)]
pub enum Media {
    /// A photo for a frame, its bytes already in the content store; the
    /// entry goes into the asset table of the result.
    Image(FrameContent, AssetEntry),
    /// An SVG for a shape.
    Svg(Arc<SvgArt>),
    /// No file, or one that could not be read.
    Missing,
}

/// The files of a run: what each connected column gives for a row, and the
/// asset table the result starts from (the template's); the photos given
/// are added to it, each once.
pub struct Files<'a> {
    pub media: &'a dyn Fn(&str, usize) -> Media,
    pub assets: AssetTable,
}

/// A new document with the template pages `pages` of `doc` once per row of
/// `rows`, in [`plan`] order, every field replaced by the value of its row
/// (§10.1). Pages and elements get new ids; a page is named after its
/// template page and the number of its row (`Frente #2`). The result has
/// the assets of `doc`, no timeline and no table (§10.2: it does not carry
/// the rows of other people). `doc` does not change.
///
/// # Errors
/// The rule the result breaks, which a valid template does not.
pub fn resolve(
    doc: &Document,
    set: &DataSet,
    rows: &[usize],
    pages: &[PageId],
) -> Result<Resolved, ValidationError> {
    let mut go_on = |_: usize| true;
    resolve_with(doc, set, rows, pages, &mut go_on, &|_| false)
        .map(|done| done.unwrap_or_else(|| unreachable!()))
}

/// [`resolve_files`] without files: connected frames and shapes stay as the
/// template draws them.
///
/// # Errors
/// As [`resolve`].
pub fn resolve_with(
    doc: &Document,
    set: &DataSet,
    rows: &[usize],
    pages: &[PageId],
    go_on: &mut dyn FnMut(usize) -> bool,
    fit: &dyn Fn(&mut Node) -> bool,
) -> Result<Option<Resolved>, ValidationError> {
    let none = |_: &str, _: usize| Media::Missing;
    let files = Files {
        media: &none,
        assets: doc.assets().clone(),
    };
    resolve_files(doc, set, rows, pages, go_on, fit, &files)
}

/// [`resolve`], telling `go_on` how many rows are done before each row;
/// `None` when it answers `false` (the run was cancelled). `fit` is given
/// each element whose texts had fields, once filled, to make its box follow
/// its words; it answers whether they still do not fit. A frame or shape
/// connected to a column of files takes what `files` gives for its row
/// (spec 143); the result has the assets of `files`.
///
/// # Errors
/// As [`resolve`].
pub fn resolve_files(
    doc: &Document,
    set: &DataSet,
    rows: &[usize],
    pages: &[PageId],
    go_on: &mut dyn FnMut(usize) -> bool,
    fit: &dyn Fn(&mut Node) -> bool,
    files: &Files<'_>,
) -> Result<Option<Resolved>, ValidationError> {
    let mut counter: u64 = 1;
    let mut next = || {
        let id = counter;
        counter += 1;
        id
    };
    let mut out_pages = Vec::new();
    let mut out_rows = Vec::new();
    let mut missing = Vec::new();
    let mut filled = Vec::new();
    let mut overflow = Vec::new();
    let mut files_missing = Vec::new();
    let mut assets = files.assets.clone();
    let mark = crate::rules::decimal_mark(set);
    let mut last = None;
    let mut done = 0;
    for (row, page_id) in plan(rows, pages) {
        if last != Some(row) {
            if last.is_some() {
                done += 1;
            }
            last = Some(row);
            if !go_on(done) {
                return Ok(None);
            }
        }
        let Some(source) = doc.page(page_id) else {
            continue;
        };
        let value = |field: &FieldRef| lookup(set, row, field);
        let id = PageId::new(next());
        let ids: BTreeMap<NodeId, NodeId> = source
            .nodes
            .keys()
            .map(|old| (*old, NodeId::new(next())))
            .collect();
        let map = |old: &NodeId| ids.get(old).copied().unwrap_or(*old);
        let mut page: Page = Page::clone(source);
        page.id = id;
        page.name = if source.name.is_empty() {
            format!("#{}", row + 1)
        } else {
            format!("{} #{}", source.name, row + 1)
        };
        // «Mostrar cuando…» (spec 144): what this row does not show is not
        // on its page.
        let hidden = crate::rules::hidden(source, set, row, mark);
        let gone = |old: &NodeId| hidden.contains(old);
        page.roots = source.roots.iter().filter(|r| !gone(r)).map(map).collect();
        let mut extra: Vec<(NodeId, Arc<Node>)> = Vec::new();
        page.nodes = source
            .nodes
            .iter()
            .filter(|(old, _)| !gone(old))
            .map(|(old, node)| {
                let mut node = Node::clone(node);
                node.base.show_when = None;
                node.children.retain(|c| !gone(c));
                if let Some(key) = node.base.data_link.take() {
                    match connect(&mut node, set, &key, row, files, &mut assets) {
                        Connected::Done => {}
                        Connected::Missing => files_missing.push((id, map(old), key)),
                        Connected::Pieces(pieces) => {
                            for piece in pieces {
                                let child = NodeId::new(next());
                                node.children.push(child);
                                let mut piece = piece;
                                piece.base.id = child;
                                extra.push((child, Arc::new(piece)));
                            }
                        }
                    }
                }
                node.base.id = map(old);
                node.children = node.children.iter().map(map).collect();
                if let NodeKind::Line(line) = &mut node.kind {
                    for end in [&mut line.start, &mut line.end] {
                        if end.attached.as_ref().is_some_and(|a| gone(&a.node)) {
                            end.attached = None;
                        }
                        if let Some(attached) = &mut end.attached {
                            attached.node = map(&attached.node);
                        }
                    }
                }
                if has_fields(&node) {
                    filled.push((id, map(old)));
                    let lost = resolve_node(&mut node, &value);
                    missing.extend(lost.into_iter().map(|f| (id, map(old), f)));
                    if fit(&mut node) {
                        overflow.push((id, map(old)));
                    }
                }
                (map(old), Arc::new(node))
            })
            .collect();
        page.nodes.extend(extra);
        page.flow = source.flow.as_ref().map(|flow| flow.renumbered(&map));
        out_pages.push(Arc::new(page));
        out_rows.push(row);
    }
    let document = Document::from_parts_with_assets(counter, doc.dpi(), out_pages, assets)?;
    Ok(Some(Resolved {
        document,
        rows: out_rows,
        missing,
        filled,
        overflow,
        files_missing,
    }))
}

/// What a connected element became.
enum Connected {
    /// It took its file, or it is not of a kind its column fills.
    Done,
    /// Its file is missing.
    Missing,
    /// It became a group: these pieces go below it, with ids to give.
    Pieces(Vec<Node>),
}

/// `node`, connected to the column `key`, with the file of the row `row`
/// (S143-09, S143-11, S143-12).
fn connect(
    node: &mut Node,
    set: &DataSet,
    key: &str,
    row: usize,
    files: &Files<'_>,
    assets: &mut AssetTable,
) -> Connected {
    let Some(source) = set.column_by_key(key).and_then(|c| c.source.as_ref()) else {
        return Connected::Done;
    };
    match (&mut node.kind, source.kind) {
        (NodeKind::Frame(frame), FileKind::Image) => match (files.media)(key, row) {
            Media::Image(content, entry) => {
                assets.entry(content.asset).or_insert(entry);
                // Its look stays; what the old photo could go back to does
                // not (S148-04).
                *frame = frame.holding(Some(content));
                Connected::Done
            }
            _ => {
                if source.missing == MissingFile::Empty {
                    *frame = frame.holding(None);
                }
                Connected::Missing
            }
        },
        (NodeKind::Shape(_), FileKind::Svg) => match (files.media)(key, row) {
            Media::Svg(art) => {
                if source.svg_colors {
                    svg_group(node, &art)
                } else {
                    svg_shape(node, &art);
                    Connected::Done
                }
            }
            _ => Connected::Missing,
        },
        _ => Connected::Done,
    }
}

/// Where the art goes in a box of `w × h`: its size kept, as large as fits,
/// centred. Answers the offset and the scale, in the units of the box.
fn fitted(art: (f64, f64), w: f64, h: f64) -> (f64, f64, f64) {
    let k = (w / art.0).min(h / art.1);
    ((w - art.0 * k) / 2.0, (h - art.1 * k) / 2.0, k)
}

/// The shape with the outline of every piece of `art`, in its own box and
/// with its own style (S143-12).
fn svg_shape(node: &mut Node, art: &SvgArt) {
    let NodeKind::Shape(shape) = &mut node.kind else {
        return;
    };
    let Some((x0, y0, aw, ah)) = art.bounds() else {
        return;
    };
    let (w, h) = (node.base.placement.w.abs(), node.base.placement.h.abs());
    if !(w > 0.0 && h > 0.0) {
        return;
    }
    let (ox, oy, k) = fitted((aw, ah), w, h);
    let mut commands = Vec::new();
    for part in &art.parts {
        let (x, y, pw, ph) = part.bounds;
        // From the piece's unit square to the unit square of the shape.
        let to = |[u, v]: [f64; 2]| {
            [
                (ox + (x - x0 + u * pw) * k) / w,
                (oy + (y - y0 + v * ph) * k) / h,
            ]
        };
        for c in &part.path.commands {
            commands.push(match *c {
                PathCommand::MoveTo(p) => PathCommand::MoveTo(to(p)),
                PathCommand::LineTo(p) => PathCommand::LineTo(to(p)),
                PathCommand::QuadTo(a, p) => PathCommand::QuadTo(to(a), to(p)),
                PathCommand::CubicTo(a, b, p) => PathCommand::CubicTo(to(a), to(b), to(p)),
                PathCommand::Close => PathCommand::Close,
            });
        }
    }
    if commands.is_empty() || commands.len() > ShapePath::MAX_COMMANDS {
        return;
    }
    shape.geometry = ShapeGeometry::Path(ShapePath { commands });
}

/// The shape as a group of the pieces of `art` with their own colours,
/// fitted in its box and turned like it (S143-12). Pieces are placed on the
/// page: a group does not move what is below it.
fn svg_group(node: &mut Node, art: &SvgArt) -> Connected {
    let Some((x0, y0, aw, ah)) = art.bounds() else {
        return Connected::Missing;
    };
    let box_of = node.base.placement;
    let (w, h) = (box_of.w.abs(), box_of.h.abs());
    if !(w > 0.0 && h > 0.0) {
        return Connected::Missing;
    }
    let (ox, oy, k) = fitted((aw, ah), w, h);
    let (cx, cy) = (box_of.x + w / 2.0, box_of.y + h / 2.0);
    let (sin, cos) = box_of.rotation_deg.to_radians().sin_cos();
    let pieces = art
        .parts
        .iter()
        .map(|part| {
            let (x, y, pw, ph) = part.bounds;
            let (pw, ph) = (pw * k, ph * k);
            // The piece's centre, unturned, then turned about the box's.
            let ux = box_of.x + ox + (x - x0) * k + pw / 2.0 - cx;
            let uy = box_of.y + oy + (y - y0) * k + ph / 2.0 - cy;
            let (tx, ty) = (cx + ux * cos - uy * sin, cy + ux * sin + uy * cos);
            let mut placement = Placement::new(tx - pw / 2.0, ty - ph / 2.0, pw, ph);
            placement.rotation_deg = box_of.rotation_deg;
            let mut shape = ShapeNode::new(ShapeGeometry::Path(part.path.clone()));
            shape.fill = part.fill;
            shape.gradient.clone_from(&part.gradient);
            shape.stroke = part
                .stroke
                .map(|(color, width)| ShapeStroke::new(color, width * k));
            let mut base = gafira_doc::ElementBase::new(NodeId::new(0), placement);
            base.opacity = node.base.opacity;
            base.blend = node.base.blend;
            Node::new(base, NodeKind::Shape(shape))
        })
        .collect();
    node.kind = NodeKind::Group(GroupNode::default());
    node.base.placement = box_of;
    Connected::Pieces(pieces)
}
