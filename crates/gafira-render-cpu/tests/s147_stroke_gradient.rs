//! Spec 147: an outline painted by a gradient, on a shape and on a line,
//! through the graph of `gafira-render` and the CPU backend.

use std::sync::Arc;
use std::time::Duration;

use gafira_color::{Color, Rgba};
use gafira_doc::contract::CancelToken;
use gafira_doc::{
    Document, Dpi, ElementBase, Gradient, GradientKind, GradientStop, LineCap, LineDash, LineEnd,
    LineNode, Node, NodeId, NodeKind, Page, PageId, PageSize, Placement, ShapeGeometry, ShapeNode,
    ShapeStroke,
};
use gafira_geom::{IRect, Length, Unit};
use gafira_ports::common::{Bytes, UnixTime};
use gafira_ports::export::{PageRenderRequest, PageRenderer};
use gafira_ports::render::RenderQuality;
use gafira_ports::system::Clock;
use gafira_raster::PixelBuf;
use gafira_render::{BackendSelector, ContentTileCache, GraphPageRenderer};
use gafira_render_cpu::CpuBackend;

/// The side of the square page, in px.
const PAGE: u32 = 64;

/// A clock stuck at one instant; it never reads the system time (ARQ-02).
struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> UnixTime {
        UnixTime(0)
    }

    fn monotonic(&self) -> Duration {
        Duration::ZERO
    }
}

fn red_blue() -> Gradient {
    let stop = |offset, r, b| GradientStop {
        offset,
        color: Color::Srgb(Rgba::new(r, 0.0, b, 1.0)),
    };
    Gradient {
        kind: GradientKind::Linear { angle_deg: 0.0 },
        stops: vec![stop(0.0, 1.0, 0.0), stop(1.0, 0.0, 1.0)],
    }
}

/// `kind` in the box `(16, 16, 32, 32)`, drawn on a transparent page.
fn pixels(kind: NodeKind) -> Vec<u8> {
    let base = ElementBase::new(NodeId::new(2), Placement::new(16.0, 16.0, 32.0, 32.0));
    let mut page = Page::new(
        PageId::new(1),
        "S147".to_string(),
        PageSize {
            width: Length::new(f64::from(PAGE), Unit::Px),
            height: Length::new(f64::from(PAGE), Unit::Px),
        },
    );
    page.nodes
        .insert(NodeId::new(2), Arc::new(Node::new(base, kind)));
    page.roots = vec![NodeId::new(2)];
    let document = Document::from_parts(3, Dpi::default(), vec![Arc::new(page)])
        .expect("the document validates");
    let renderer = GraphPageRenderer::new(
        document,
        RenderQuality::Preview,
        BackendSelector::new(None, Box::new(CpuBackend::new())),
        ContentTileCache::new(Bytes(1024 * 1024)),
        Box::new(FixedClock),
    );
    let request = PageRenderRequest {
        page: PageId::new(1),
        time: Default::default(),
        scale: 1.0,
        region: IRect::new(0, 0, PAGE as i32, PAGE as i32),
        transparent: true,
    };
    let image = renderer
        .render(&request, &CancelToken::new())
        .expect("the page renders");
    match image.data() {
        PixelBuf::Rgba8(bytes) => bytes.clone(),
        other => panic!("the preview answers Rgba8, not {other:?}"),
    }
}

/// The pixel at `(x, y)`.
fn at(bytes: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * PAGE + x) * 4) as usize;
    [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]
}

/// Mostly red and opaque.
fn reddish(p: [u8; 4]) -> bool {
    p[3] == 255 && p[0] > 200 && p[2] < 60
}

/// Mostly blue and opaque.
fn bluish(p: [u8; 4]) -> bool {
    p[3] == 255 && p[2] > 200 && p[0] < 60
}

// S147-04: the outline of a shape is red on the left and blue on the
// right; inside, with no fill, nothing is painted.
#[test]
fn s147_04_a_shape_outline_painted_by_a_gradient() {
    let mut shape = ShapeNode::new(ShapeGeometry::Rect);
    shape.stroke = Some(ShapeStroke::new(
        Color::Srgb(Rgba::new(0.0, 1.0, 0.0, 1.0)),
        4.0,
    ));
    shape.stroke_gradient = Some(red_blue());
    let image = pixels(NodeKind::Shape(shape));
    assert!(reddish(at(&image, 16, 32)), "{:?}", at(&image, 16, 32));
    assert!(bluish(at(&image, 47, 32)), "{:?}", at(&image, 47, 32));
    assert_eq!(at(&image, 32, 32)[3], 0, "no fill");
    // Without an outline the gradient paints nothing.
    let mut bare = ShapeNode::new(ShapeGeometry::Rect);
    bare.stroke_gradient = Some(red_blue());
    let image = pixels(NodeKind::Shape(bare));
    assert!(image.chunks(4).all(|p| p[3] == 0));
}

// S147-04: a line painted by a gradient, red at its start and blue at
// its end.
#[test]
fn s147_04_a_line_painted_by_a_gradient() {
    let line = LineNode {
        start: LineEnd::new([0.0, 0.5], LineCap::None),
        end: LineEnd::new([1.0, 0.5], LineCap::None),
        color: Color::Srgb(Rgba::new(0.0, 1.0, 0.0, 1.0)),
        width: 4.0,
        dash: LineDash::default(),
        stroke_gradient: Some(red_blue()),
        route: Default::default(),
        bends: Vec::new(),
        shifts: Vec::new(),
        label: None,
    };
    let image = pixels(NodeKind::Line(line));
    assert!(reddish(at(&image, 17, 32)), "{:?}", at(&image, 17, 32));
    assert!(bluish(at(&image, 46, 32)), "{:?}", at(&image, 46, 32));
}
