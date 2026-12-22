//! Specs 158 and 160: reflections and fusions through the graph of
//! `gafira-render` and the CPU backend.

use std::sync::Arc;
use std::time::Duration;

use gafira_color::{Color, Rgba};
use gafira_doc::contract::CancelToken;
use gafira_doc::{
    Document, Dpi, ElementBase, FinishStack, FusionFinish, FusionKind, FusionStroke, Node, NodeId,
    NodeKind, Page, PageId, PageSize, Placement, ReflectionFinish, ReflectionSide, ShadowFinish,
    ShapeGeometry, ShapeNode,
};
use gafira_geom::{IRect, Length, Unit};
use gafira_ports::common::{Bytes, UnixTime};
use gafira_ports::export::{PageRenderRequest, PageRenderer};
use gafira_ports::render::RenderQuality;
use gafira_ports::system::Clock;
use gafira_raster::PixelBuf;
use gafira_render::{BackendSelector, ContentTileCache, GraphPageRenderer};
use gafira_render_cpu::CpuBackend;

/// The side of the square page, in px: more than one tile of the renderer.
const PAGE: u32 = 400;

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

/// A red ellipse with `finish` across the tiles of a transparent page,
/// turned and slanted, moved by `aside`.
fn pixels(finish: &FinishStack, turn: f64, aside: (u32, u32)) -> Vec<u8> {
    let mut shape = ShapeNode::new(ShapeGeometry::Ellipse);
    shape.fill = Some(Color::Srgb(Rgba::new(1.0, 0.0, 0.0, 1.0)));
    let (x, y) = (150.0 + f64::from(aside.0), 105.0 + f64::from(aside.1));
    let mut base = ElementBase::new(NodeId::new(2), Placement::new(x, y, 130.0, 90.0));
    base.placement.rotation_deg = turn;
    base.placement.skew_y = turn / 2.0;
    base.finish = finish.clone();
    let side = f64::from(PAGE);
    let mut page = Page::new(
        PageId::new(1),
        "S158".to_string(),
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

fn whole(finish: &FinishStack, turn: f64) -> Vec<u8> {
    pixels(finish, turn, (0, 0))
}

fn alpha(bytes: &[u8], x: u32, y: u32) -> u8 {
    bytes[((y * PAGE + x) * 4 + 3) as usize]
}

fn reflected(side: ReflectionSide) -> FinishStack {
    FinishStack {
        reflection: Some(ReflectionFinish {
            side,
            length: 1.0,
            opacity: 1.0,
            fade: 0.0,
            gap: 10.0,
            blur: 4.0,
            ripple: 0.3,
        }),
        ..FinishStack::default()
    }
}

// S158-05: a reflection crosses the tiles of the page without a seam: it
// has the same pixels wherever the tiles cut it.
#[test]
fn s158_05_a_reflection_has_no_seams() {
    for (side, turn) in [
        (ReflectionSide::Below, 0.0),
        (ReflectionSide::Left, 0.0),
        (ReflectionSide::Below, 20.0),
    ] {
        let finish = reflected(side);
        let (page, moved) = (whole(&finish, turn), pixels(&finish, turn, (37, 53)));
        let mut worst = 0;
        for y in 0..PAGE - 53 {
            for x in 0..PAGE - 37 {
                let (a, b) = (
                    ((y * PAGE + x) * 4) as usize,
                    (((y + 53) * PAGE + x + 37) * 4) as usize,
                );
                for i in 0..4 {
                    worst = worst.max(page[a + i].abs_diff(moved[b + i]));
                }
            }
        }
        assert!(worst <= 2, "{side:?} {turn}: {worst}");
    }
}

// S158-02: under the ellipse, past the gap, there is its reflection; the
// gap is empty.
#[test]
fn s158_02_the_reflection_is_under_the_element() {
    let mut finish = reflected(ReflectionSide::Below);
    if let Some(r) = finish.reflection.as_mut() {
        (r.blur, r.ripple) = (0.0, 0.0);
    }
    let page = whole(&finish, 0.0);
    assert_eq!(alpha(&page, 215, 190), 255, "the ellipse");
    assert_eq!(alpha(&page, 215, 200), 0, "the gap");
    assert!(alpha(&page, 215, 212) > 250, "its reflection");
    assert!(alpha(&page, 215, 285) > 250, "to its end");
    assert_eq!(alpha(&page, 215, 300), 0, "and no further");
}

// S160-04: the shadow and the reflection go where the element goes: hidden
// by the brush, none of them is left.
#[test]
fn s160_04_what_is_hidden_has_no_shadow_nor_reflection() {
    let mut finish = reflected(ReflectionSide::Below);
    finish.shadow = Some(ShadowFinish {
        distance: 30.0,
        blur: 20.0,
        opacity: 1.0,
        ..ShadowFinish::default()
    });
    let seen = whole(&finish, 0.0);
    assert!(alpha(&seen, 215, 250) > 0);
    finish.fusion = Some(FusionFinish {
        kind: FusionKind::Brush,
        strokes: vec![FusionStroke {
            points: vec![[0.0, 0.5], [1.0, 0.5]],
            size: 3.0,
            hardness: 1.0,
            strength: 1.0,
            restore: false,
        }],
        ..FusionFinish::default()
    });
    let hidden = whole(&finish, 0.0);
    assert!(hidden.chunks_exact(4).all(|p| p[3] <= 1), "nothing is left");
}
