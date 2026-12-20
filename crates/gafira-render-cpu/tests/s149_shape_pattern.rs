//! Spec 149: a shape filled with a pattern, through the graph of
//! `gafira-render` and the CPU backend.

use std::sync::Arc;
use std::time::Duration;

use gafira_color::{Color, Rgba};
use gafira_doc::contract::CancelToken;
use gafira_doc::{
    Document, Dpi, ElementBase, Gradient, GradientKind, GradientStop, Node, NodeId, NodeKind, Page,
    PageId, PageSize, PatternKind, Placement, ShapeGeometry, ShapeNode, ShapePattern,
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
const PAGE: u32 = 100;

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

/// An ellipse over the whole page with `fill` and `pattern`, drawn on a
/// transparent page.
fn pixels(fill: Option<Color>, pattern: ShapePattern) -> Vec<u8> {
    let mut shape = ShapeNode::new(ShapeGeometry::Ellipse);
    shape.fill = fill;
    shape.pattern = Some(Box::new(pattern));
    let side = f64::from(PAGE);
    let base = ElementBase::new(NodeId::new(2), Placement::new(0.0, 0.0, side, side));
    let mut page = Page::new(
        PageId::new(1),
        "S149".to_string(),
        PageSize {
            width: Length::new(side, Unit::Px),
            height: Length::new(side, Unit::Px),
        },
    );
    page.nodes.insert(
        NodeId::new(2),
        Arc::new(Node::new(base, NodeKind::Shape(shape))),
    );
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

fn at(bytes: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * PAGE + x) * 4) as usize;
    [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]
}

fn red() -> Color {
    Color::Srgb(Rgba::new(1.0, 0.0, 0.0, 1.0))
}

fn white() -> Color {
    Color::Srgb(Rgba::new(1.0, 1.0, 1.0, 1.0))
}

// S149-04: the dots are drawn over the fill, inside the shape; outside it
// nothing is. The dot of the second cell is centred on (48, 48).
#[test]
fn s149_04_the_pattern_is_drawn_over_the_fill_inside_the_shape() {
    let pixels = pixels(Some(white()), ShapePattern::new(PatternKind::Dots, red()));
    assert_eq!(at(&pixels, 48, 48), [255, 0, 0, 255], "a dot");
    assert_eq!(at(&pixels, 32, 32), [255, 255, 255, 255], "the fill");
    assert_eq!(at(&pixels, 2, 2)[3], 0, "outside the ellipse");
}

// S149-04: a shape with only a pattern draws only the pattern.
#[test]
fn s149_04_a_pattern_alone_draws_only_the_pattern() {
    let pixels = pixels(None, ShapePattern::new(PatternKind::Dots, red()));
    assert_eq!(at(&pixels, 48, 48), [255, 0, 0, 255], "a dot");
    assert_eq!(at(&pixels, 32, 32)[3], 0, "between the dots");
}

// S149-04: a gradient paints the pattern, over the box of the shape: red on
// the left, blue on the right.
#[test]
fn s149_04_a_gradient_paints_the_pattern() {
    let stop = |offset, r, b| GradientStop {
        offset,
        color: Color::Srgb(Rgba::new(r, 0.0, b, 1.0)),
    };
    let mut pattern = ShapePattern::new(PatternKind::Dots, red());
    pattern.gradient = Some(Gradient {
        kind: GradientKind::Linear { angle_deg: 0.0 },
        stops: vec![stop(0.0, 1.0, 0.0), stop(1.0, 0.0, 1.0)],
    });
    let pixels = pixels(None, pattern);
    let left = at(&pixels, 16, 48);
    let right = at(&pixels, 80, 48);
    assert!(
        left[0] > left[2] && right[2] > right[0],
        "{left:?} {right:?}"
    );
}
