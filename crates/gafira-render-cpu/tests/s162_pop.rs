//! «Marco con desborde» (spec 162) through the whole export path: graph,
//! planner and CPU backend.

use std::sync::Arc;
use std::time::Duration;

use gafira_color::{Color, Rgba};
use gafira_doc::contract::CancelToken;
use gafira_doc::timeline::{AssetEntry, AssetRef, AssetStorage, AssetTable};
use gafira_doc::{
    ContentHash, Document, Dpi, ElementBase, Fit, FrameContent, FrameNode, FramePop, Node, NodeId,
    NodeKind, Page, PageId, PageSize, PathCommand, Placement, ShapeGeometry, ShapePath,
};
use gafira_geom::{IRect, Length, Unit};
use gafira_ports::common::{Bytes, UnixTime};
use gafira_ports::export::{ImagePixels, PageRenderRequest, PageRenderer};
use gafira_ports::render::RenderQuality;
use gafira_ports::system::Clock;
use gafira_raster::{ImageBuf, PixelBuf};
use gafira_render::{BackendSelector, ContentTileCache, GraphPageRenderer};
use gafira_render_cpu::CpuBackend;

const PHOTO: AssetRef = AssetRef::new(ContentHash([9; 32]));
const SIDE: u32 = 200;

struct Still;

impl Clock for Still {
    fn now(&self) -> UnixTime {
        UnixTime(0)
    }

    fn monotonic(&self) -> Duration {
        Duration::ZERO
    }
}

fn sparkle() -> ShapeGeometry {
    let q = PathCommand::QuadTo;
    ShapeGeometry::Path(ShapePath::new(vec![
        PathCommand::MoveTo([0.5, 0.0]),
        q([0.66, 0.34], [1.0, 0.5]),
        q([0.66, 0.66], [0.5, 1.0]),
        q([0.34, 0.66], [0.0, 0.5]),
        q([0.34, 0.34], [0.5, 0.0]),
        PathCommand::Close,
    ]))
}

/// The page of 200 × 200 with a frame of 100 × 100 in its middle and a red
/// photo of `alpha` over the whole page, with a clear square in the middle.
fn drawn(fill: Option<Color>, alpha: u8, degrees: f64, scale: f32) -> Vec<[f32; 4]> {
    let mut frame = FrameNode::new(sparkle());
    frame.content = Some(FrameContent {
        asset: PHOTO,
        natural: (SIDE, SIDE),
    });
    frame.fit = Fit::Fit;
    frame.content_scale = 2.0;
    frame.pop = Some(Box::new(FramePop::new(fill)));
    let mut at = Placement::new(50.0, 50.0, 100.0, 100.0);
    at.rotation_deg = degrees;
    let side = Length::new(f64::from(SIDE), Unit::Px);
    let size = PageSize {
        width: side,
        height: side,
    };
    let mut page = Page::new(PageId::new(1), String::new(), size);
    let id = NodeId::new(2);
    let node = Node::new(ElementBase::new(id, at), NodeKind::Frame(frame));
    page.nodes.insert(id, Arc::new(node));
    page.roots = vec![id];
    let mut assets = AssetTable::new();
    let entry = AssetEntry {
        name: "photo.png".to_owned(),
        storage: AssetStorage::Embedded,
    };
    assets.insert(PHOTO, entry);
    let doc = Document::from_parts_with_assets(3, Dpi::new(96), vec![Arc::new(page)], assets)
        .expect("a document");
    let mut bytes = Vec::new();
    for y in 0..SIDE {
        for x in 0..SIDE {
            let clear = (90..110).contains(&x) && (90..110).contains(&y);
            bytes.extend(if clear { [0; 4] } else { [alpha, 0, 0, alpha] });
        }
    }
    let photo = ImageBuf::new(SIDE, SIDE, PixelBuf::Rgba8(bytes)).expect("a photo");
    let images = ImagePixels::from([(PHOTO, Arc::new(photo))]);
    let renderer = GraphPageRenderer::new(
        doc,
        RenderQuality::Export,
        BackendSelector::new(None, Box::new(CpuBackend::new())),
        ContentTileCache::new(Bytes(1 << 26)),
        Box::new(Still),
    )
    .with_images(images);
    let px = (f64::from(SIDE) * f64::from(scale)) as i32;
    let request = PageRenderRequest {
        page: PageId::new(1),
        time: Default::default(),
        scale,
        region: IRect::new(0, 0, px, px),
        transparent: true,
    };
    let out = renderer
        .render(&request, &CancelToken::new())
        .expect("a picture");
    match out.data() {
        PixelBuf::RgbaF32(v) => v
            .chunks_exact(4)
            .map(|p| [p[0], p[1], p[2], p[3]])
            .collect(),
        PixelBuf::Rgba8(v) => v
            .chunks_exact(4)
            .map(|p| [p[0], p[1], p[2], p[3]].map(|c| f32::from(c) / 255.0))
            .collect(),
        PixelBuf::Alpha8(_) => panic!("colours"),
    }
}

const BLUE: Color = Color::Srgb(Rgba::new(0.0, 0.0, 1.0, 1.0));

/// The pixel at `(u, v)` of the box of the frame.
fn at(px: &[[f32; 4]], scale: f32, u: f32, v: f32) -> [f32; 4] {
    let wide = (SIDE as f32 * scale) as usize;
    let of = |v: f32| ((50.0 + 100.0 * v) * scale) as usize;
    px[of(v) * wide + of(u)]
}

#[test]
fn s162_02_the_four_points_of_the_spec() {
    for scale in [1.0, 4.0] {
        let px = drawn(Some(BLUE), 255, 0.0, scale);
        let red = |p: [f32; 4]| p[0] > 0.99 && p[2] < 0.01 && p[3] > 0.99;
        assert!(
            red(at(&px, scale, 0.1, 0.1)),
            "let out: {:?} at {scale}",
            at(&px, scale, 0.1, 0.1)
        );
        assert!(red(at(&px, scale, -0.3, 0.2)), "past the box");
        assert_eq!(at(&px, scale, 0.1, 0.9)[3], 0.0, "cut");
        assert!(red(at(&px, scale, 0.5, 0.75)), "inside");
        let hole = at(&px, scale, 0.5, 0.5);
        assert!(hole[2] > 0.99 && hole[0] < 0.01, "the colour: {hole:?}");
    }
}

#[test]
fn s162_02_no_colour_is_seen_round_the_photo() {
    // The photo covers the shape: whatever the edge, no blue shows but in
    // its clear square. No line where the guide passes either.
    for degrees in [0.0, 30.0] {
        let px = drawn(Some(BLUE), 255, degrees, 1.0);
        let bare = drawn(None, 255, degrees, 1.0);
        let mut worst = 0.0f32;
        for (i, (p, b)) in px.iter().zip(&bare).enumerate() {
            let (x, y) = (i as u32 % SIDE, i as u32 / SIDE);
            if (80..120).contains(&x) && (80..120).contains(&y) {
                continue;
            }
            worst = worst.max(p[2]).max((p[3] - b[3]).abs());
        }
        assert!(worst < 0.03, "{degrees}: {worst}");
    }
}

#[test]
fn s162_02_half_transparent_hair_stays_half() {
    let px = drawn(None, 128, 0.0, 1.0);
    // Where the shape and the part let out are both.
    for (u, v) in [(0.5, 0.3), (0.1, 0.1), (0.5, 0.75)] {
        let alpha = at(&px, 1.0, u, v)[3];
        assert!((alpha - 128.0 / 255.0).abs() < 1.0 / 255.0, "{alpha}");
    }
}
