//! Spec 143: frames take the photo of their row and shapes the SVG of their
//! row when the template is resolved.

use std::sync::Arc;

use gafira_bulk::{Files, Media, SvgArt, SvgPart, from_grid, resolve_files};
use gafira_color::{Color, Rgba};
use gafira_doc::{
    AssetEntry, AssetRef, AssetStorage, AssetTable, ContentHash, DataSet, Document, ElementBase,
    FileExtension, FileKind, FileSource, FrameContent, FrameNode, GroupNode, MissingFile, Node,
    NodeId, NodeKind, Page, PageId, PageSize, PathCommand, Placement, ShapeGeometry, ShapeNode,
    ShapePath,
};
use gafira_geom::{Length, Unit};

const FRAME: u64 = 2;
const SHAPE: u64 = 3;
const PLAIN: u64 = 4;

fn red() -> Color {
    Color::Srgb(Rgba::new(1.0, 0.0, 0.0, 1.0))
}

fn blue() -> Color {
    Color::Srgb(Rgba::new(0.0, 0.0, 1.0, 1.0))
}

fn node(id: u64, placement: Placement, kind: NodeKind, link: Option<&str>) -> Arc<Node> {
    let mut base = ElementBase::new(NodeId::new(id), placement);
    base.data_link = link.map(str::to_owned);
    Arc::new(Node {
        base,
        kind,
        children: Vec::new(),
    })
}

fn asset(byte: u8) -> AssetRef {
    AssetRef::new(ContentHash([byte; 32]))
}

fn template(missing: MissingFile, svg_colors: bool) -> (Document, Arc<DataSet>) {
    let size = PageSize {
        width: Length::new(400.0, Unit::Px),
        height: Length::new(300.0, Unit::Px),
    };
    let mut page = Page::new(PageId::new(1), "Tarjeta".into(), size);
    page.roots = vec![NodeId::new(FRAME), NodeId::new(SHAPE), NodeId::new(PLAIN)];
    let mut frame = FrameNode::new(ShapeGeometry::Ellipse);
    frame.content = Some(FrameContent {
        asset: asset(9),
        natural: (10, 10),
    });
    frame.content_scale = 1.5;
    page.nodes.insert(
        NodeId::new(FRAME),
        node(
            FRAME,
            Placement::new(10.0, 10.0, 100.0, 100.0),
            NodeKind::Frame(frame),
            Some("foto"),
        ),
    );
    let mut shape = ShapeNode::new(ShapeGeometry::Rect);
    shape.fill = Some(red());
    let mut placement = Placement::new(200.0, 50.0, 100.0, 50.0);
    placement.rotation_deg = 30.0;
    page.nodes.insert(
        NodeId::new(SHAPE),
        node(SHAPE, placement, NodeKind::Shape(shape), Some("logo")),
    );
    page.nodes.insert(
        NodeId::new(PLAIN),
        node(
            PLAIN,
            Placement::new(0.0, 0.0, 10.0, 10.0),
            NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect)),
            None,
        ),
    );
    let mut assets = AssetTable::new();
    assets.insert(
        asset(9),
        AssetEntry {
            name: "plantilla.png".into(),
            storage: AssetStorage::Embedded,
        },
    );
    let doc = Document::from_parts_with_assets(
        5,
        gafira_doc::Dpi::default(),
        vec![Arc::new(page)],
        assets,
    )
    .unwrap();
    let grid: Vec<Vec<String>> = [
        ["Foto", "Logo"],
        ["ana", "uno"],
        ["luis", "dos"],
        ["eva", "nada"],
    ]
    .iter()
    .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
    .collect();
    let mut set = from_grid(&grid, Some(0), &|i| format!("C{i}")).set;
    set.columns[0].source = Some(FileSource {
        missing,
        ..FileSource::new(FileKind::Image)
    });
    set.columns[1].source = Some(FileSource {
        extension: FileExtension::Add("svg".into()),
        svg_colors,
        ..FileSource::new(FileKind::Svg)
    });
    let set = Arc::new(set);
    let doc = doc.with_data(Some(Arc::clone(&set))).unwrap();
    (doc, set)
}

/// Two pieces side by side, 20 × 10 px in all: the art is twice as wide as
/// tall.
fn art() -> Arc<SvgArt> {
    let square = ShapePath::new(vec![
        PathCommand::MoveTo([0.0, 0.0]),
        PathCommand::LineTo([1.0, 0.0]),
        PathCommand::LineTo([1.0, 1.0]),
        PathCommand::Close,
    ]);
    Arc::new(SvgArt {
        parts: vec![
            SvgPart {
                bounds: (0.0, 0.0, 10.0, 10.0),
                path: square.clone(),
                fill: Some(blue()),
                gradient: None,
                stroke: None,
            },
            SvgPart {
                bounds: (10.0, 0.0, 10.0, 10.0),
                path: square,
                fill: Some(red()),
                gradient: None,
                stroke: None,
            },
        ],
    })
}

/// The media of each row: photos for «ana» and «luis», the SVG for «uno»
/// and «dos», nothing for «eva» and «nada».
fn media(key: &str, row: usize) -> Media {
    match (key, row) {
        ("foto", 0) => Media::Image(
            FrameContent {
                asset: asset(1),
                natural: (640, 480),
            },
            entry("ana.png"),
        ),
        // Luis has the same photo as Ana: one asset for both.
        ("foto", 1) => Media::Image(
            FrameContent {
                asset: asset(1),
                natural: (640, 480),
            },
            entry("luis.png"),
        ),
        ("logo", 0 | 1) => Media::Svg(art()),
        _ => Media::Missing,
    }
}

fn entry(name: &str) -> AssetEntry {
    AssetEntry {
        name: name.into(),
        storage: AssetStorage::Embedded,
    }
}

fn run(doc: &Document, set: &DataSet) -> gafira_bulk::Resolved {
    let files = Files {
        media: &media,
        assets: doc.assets().clone(),
    };
    let mut go_on = |_: usize| true;
    resolve_files(
        doc,
        set,
        &[0, 1, 2],
        &[PageId::new(1)],
        &mut go_on,
        &|_| false,
        &files,
    )
    .unwrap()
    .unwrap()
}

/// The node of the result page `page` that came from the template node at
/// `index` of the roots.
fn root(out: &gafira_bulk::Resolved, page: usize, index: usize) -> &Node {
    let page = &out.document.pages()[page];
    &page.nodes[&page.roots[index]]
}

// S143-09: each frame takes the photo of its row, keeps its own crop and
// fit, and a missing file keeps what the template shows.
#[test]
fn s143_09_frames_take_the_photo_of_their_row() {
    let (doc, set) = template(MissingFile::Template, false);
    let before = doc.clone();
    let out = run(&doc, &set);
    assert_eq!(doc, before);
    for (page, want) in [(0, asset(1)), (1, asset(1)), (2, asset(9))] {
        let NodeKind::Frame(frame) = &root(&out, page, 0).kind else {
            panic!("not a frame");
        };
        assert_eq!(
            frame.content.as_ref().map(|c| c.asset),
            Some(want),
            "page {page}"
        );
        assert!((frame.content_scale - 1.5).abs() < 1e-9);
        // The result is not connected to a table it does not carry.
        assert_eq!(root(&out, page, 0).base.data_link, None);
    }
    let NodeKind::Frame(frame) = &root(&out, 0, 0).kind else {
        panic!("not a frame");
    };
    assert_eq!(frame.content.as_ref().map(|c| c.natural), Some((640, 480)));
    // The missing files are listed by page, element and column.
    let missing: Vec<_> = out
        .files_missing
        .iter()
        .map(|(_, _, key)| key.as_str())
        .collect();
    assert_eq!(missing, ["foto", "logo"]);
    assert_eq!(out.files_missing[0].0, out.document.pages()[2].id);
}

// S143-09: «empty» leaves the frame of a missing file empty, never with the
// photo of another row.
#[test]
fn s143_09_missing_file_empties_the_frame() {
    let (doc, set) = template(MissingFile::Empty, false);
    let out = run(&doc, &set);
    let NodeKind::Frame(frame) = &root(&out, 2, 0).kind else {
        panic!("not a frame");
    };
    assert_eq!(frame.content, None);
}

// S143-11 and S143-12: with the style of the shape, the SVG becomes one
// shape in the same box, fitted without distortion and centred, with the
// fill of the template shape; the layer order stays.
#[test]
fn s143_12_shape_style() {
    let (doc, set) = template(MissingFile::Template, false);
    let out = run(&doc, &set);
    let node = root(&out, 0, 1);
    assert_eq!(
        node.base.placement,
        doc.pages()[0].nodes[&NodeId::new(SHAPE)].base.placement
    );
    let NodeKind::Shape(shape) = &node.kind else {
        panic!("not a shape");
    };
    assert_eq!(shape.fill, Some(red()));
    let ShapeGeometry::Path(path) = &shape.geometry else {
        panic!("not a path");
    };
    // The 2:1 art fills the 2:1 box: x from 0 to 1, y from 0 to 1.
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for command in &path.commands {
        if let PathCommand::MoveTo([x, y]) | PathCommand::LineTo([x, y]) = command {
            x0 = x0.min(*x);
            x1 = x1.max(*x);
            y0 = y0.min(*y);
            y1 = y1.max(*y);
        }
    }
    assert!(
        (x0 - 0.0).abs() < 1e-9 && (x1 - 1.0).abs() < 1e-9,
        "{x0} {x1}"
    );
    assert!(
        (y0 - 0.0).abs() < 1e-9 && (y1 - 1.0).abs() < 1e-9,
        "{y0} {y1}"
    );
    // Second in the layers, as in the template; the plain shape stays.
    assert_eq!(out.document.pages()[0].roots.len(), 3);
    assert!(matches!(root(&out, 0, 2).kind, NodeKind::Shape(_)));
    // A missing SVG leaves the shape as drawn.
    let NodeKind::Shape(shape) = &root(&out, 2, 1).kind else {
        panic!("not a shape");
    };
    assert_eq!(shape.geometry, ShapeGeometry::Rect);
}

// S143-11 and S143-12: with the colours of the SVG, the shape becomes a
// group of its pieces with their own colours, fitted inside the box of the
// shape and turned like it.
#[test]
fn s143_12_svg_colours() {
    let (doc, set) = template(MissingFile::Template, true);
    let out = run(&doc, &set);
    let group = root(&out, 0, 1);
    assert!(matches!(group.kind, NodeKind::Group(GroupNode { .. })));
    assert_eq!(group.children.len(), 2);
    let box_of = &doc.pages()[0].nodes[&NodeId::new(SHAPE)].base.placement;
    let p = &group.base.placement;
    assert!(
        (p.w - 100.0).abs() < 1e-9 && (p.h - 50.0).abs() < 1e-9,
        "{p:?}"
    );
    assert!((p.x - box_of.x).abs() < 1e-9 && (p.y - box_of.y).abs() < 1e-9);
    assert!((p.rotation_deg - 30.0).abs() < 1e-9);
    let page = &out.document.pages()[0];
    let fills: Vec<_> = group
        .children
        .iter()
        .map(|id| match &page.nodes[id].kind {
            NodeKind::Shape(shape) => shape.fill,
            _ => None,
        })
        .collect();
    assert_eq!(fills, [Some(blue()), Some(red())]);
    // Every child is in the page and the document is valid.
    assert_eq!(out.document.validate(), Ok(()));
}

// S143-15: the result holds the assets of the template and the new photos,
// each once, however many rows share them; the first entry stays.
#[test]
fn s143_15_assets_once() {
    let (doc, set) = template(MissingFile::Template, false);
    let out = run(&doc, &set);
    let keys: Vec<_> = out.document.assets().keys().copied().collect();
    assert_eq!(keys, [asset(1), asset(9)]);
    assert_eq!(
        out.document.asset(&asset(1)).map(|e| e.name.as_str()),
        Some("ana.png")
    );
}
