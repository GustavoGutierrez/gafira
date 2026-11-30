//! Spec 125 through the whole export path (graph, planner, CPU backend):
//! the people of a photo outlined, cut to the photo's box.
//!
//! The visual check runs when `GAFIRA_PEOPLE_PHOTOS` (photos), and
//! `GAFIRA_PEOPLE_MASKS` (their masks, a grey PNG of the same stem, as
//! `gafira-vision`'s `people_model` test writes them) and
//! `GAFIRA_PEOPLE_OUT` (where the results go) are set.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gafira_doc::contract::CancelToken;
use gafira_doc::timeline::{AssetEntry, AssetRef, AssetStorage, AssetTable};
use gafira_doc::{
    ContentHash, Document, Dpi, ElementBase, ImageNode, Node, NodeId, NodeKind, Page, PageId,
    PageSize, PeopleOutline, PeopleStyle, Placement,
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
const MASK: AssetRef = AssetRef::new(ContentHash([8; 32]));

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> UnixTime {
        UnixTime(0)
    }

    fn monotonic(&self) -> Duration {
        Duration::ZERO
    }
}

/// A page of `size` with a photo placed at `at`, outlined by `people`.
fn document(size: (f64, f64), at: Placement, people: PeopleOutline) -> Document {
    let mut page = Page::new(
        PageId::new(1),
        "S125".to_string(),
        PageSize {
            width: Length::new(size.0, Unit::Px),
            height: Length::new(size.1, Unit::Px),
        },
    );
    let mut base = ElementBase::new(NodeId::new(2), at);
    base.finish.people = Some(people);
    let node = Node::new(base, NodeKind::Image(ImageNode::new(PHOTO)));
    page.roots.push(node.base.id);
    page.nodes.insert(node.base.id, Arc::new(node));
    let mut assets = AssetTable::new();
    for (asset, name) in [(PHOTO, "photo.jpg"), (MASK, "people.png")] {
        let entry = AssetEntry {
            name: name.to_owned(),
            storage: AssetStorage::Embedded,
        };
        assets.insert(asset, entry);
    }
    Document::from_parts_with_assets(3, Dpi::default(), vec![Arc::new(page)], assets)
        .expect("valid")
}

/// The page rendered over a transparent background, 8-bit premultiplied.
fn render(document: Document, images: ImagePixels, size: (u32, u32)) -> Vec<u8> {
    let renderer = GraphPageRenderer::new(
        document,
        RenderQuality::Export,
        BackendSelector::new(None, Box::new(CpuBackend::new())),
        ContentTileCache::new(Bytes(64 * 1024 * 1024)),
        Box::new(FixedClock),
    )
    .with_images(images);
    let request = PageRenderRequest {
        page: PageId::new(1),
        time: Default::default(),
        scale: 1.0,
        region: IRect::new(0, 0, size.0 as i32, size.1 as i32),
        transparent: true,
    };
    let image = renderer
        .render(&request, &CancelToken::new())
        .expect("renders");
    match image.data() {
        PixelBuf::Rgba8(bytes) => bytes.clone(),
        // Linear light, premultiplied: straight sRGB bytes, like a PNG.
        PixelBuf::RgbaF32(values) => values
            .chunks_exact(4)
            .flat_map(|p| {
                let a = p[3].clamp(0.0, 1.0);
                let encode = |c: f32| {
                    let c = if a > 0.0 {
                        (c / a).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let s = if c <= 0.003_130_8 {
                        12.92 * c
                    } else {
                        1.055 * c.powf(1.0 / 2.4) - 0.055
                    };
                    (s * 255.0).round() as u8
                };
                [
                    encode(p[0]),
                    encode(p[1]),
                    encode(p[2]),
                    (a * 255.0).round() as u8,
                ]
            })
            .collect(),
        PixelBuf::Alpha8(_) => panic!("not an alpha"),
    }
}

/// The stroke textures, decoded as the app decodes them.
fn textures() -> ImagePixels {
    gafira_assets::STROKES
        .iter()
        .map(|(material, bytes)| {
            let rgba = image::load_from_memory(bytes).expect("webp").to_rgba8();
            let (w, h) = rgba.dimensions();
            let buf = ImageBuf::new(w, h, PixelBuf::Rgba8(rgba.into_raw())).expect("texture");
            (material.image(), Arc::new(buf))
        })
        .collect()
}

// S125-05, S125-10: a person cut by the bottom of the photo gets its
// outline inside the photo's box only: nothing is drawn below the photo,
// and the white stroke is drawn beside the person.
#[test]
fn s125_10_the_outline_is_cut_to_the_photo() {
    // A 100 px photo on a 140 px page; a person at the bottom middle.
    let photo =
        ImageBuf::new(10, 10, PixelBuf::Rgba8([20, 40, 30, 255].repeat(100))).expect("photo");
    let mask: Vec<u8> = (0..100 * 100)
        .map(|i| {
            let (x, y) = (i % 100, i / 100);
            u8::from((35..65).contains(&x) && y >= 40)
        })
        .collect();
    let mask = ImageBuf::new(100, 100, PixelBuf::Alpha8(mask)).expect("mask");
    let images = ImagePixels::from([(PHOTO, Arc::new(photo)), (MASK, Arc::new(mask))]);
    let mut people = PeopleOutline::new(MASK, 1);
    people.strokes = PeopleStyle::Solid.strokes();
    people.strokes[0].line.distance = 4.0;
    people.strokes[0].line.width = 4.0;
    let at = Placement::new(20.0, 20.0, 100.0, 100.0);
    let pixels = render(document((140.0, 140.0), at, people), images, (140, 140));
    let px = |x: u32, y: u32| {
        let i = ((y * 140 + x) * 4) as usize;
        [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
    };
    // Beside the person, left: 20 + 35 − 4 − 2 = 49.
    assert!(px(49, 100)[0] > 200, "{:?}", px(49, 100));
    // Below the photo, under the person: nothing.
    for y in 121..140 {
        assert_eq!(px(70, y)[3], 0, "y {y}");
    }
    // The photo itself is there.
    assert_eq!(px(25, 25), [20, 40, 30, 255]);
}

fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

// S125-13: the styles on real photos, for the eye.
#[test]
fn s125_13_styles_on_real_photos() {
    let (Some(photos), Some(masks), Some(out)) = (
        var("GAFIRA_PEOPLE_PHOTOS"),
        var("GAFIRA_PEOPLE_MASKS"),
        var("GAFIRA_PEOPLE_OUT"),
    ) else {
        return;
    };
    let mut names: Vec<PathBuf> = std::fs::read_dir(&photos)
        .expect("photos")
        .map(|e| e.expect("entry").path())
        .collect();
    names.sort();
    for (i, name) in names.iter().enumerate() {
        let stem = name
            .file_stem()
            .expect("stem")
            .to_string_lossy()
            .to_string();
        let Ok(mask) = image::open(masks.join(format!("{stem}.png"))) else {
            continue;
        };
        let mask = mask.into_luma8();
        let found = u32::from(*mask.as_raw().iter().max().unwrap_or(&0));
        let (mw, mh) = mask.dimensions();
        let mask = ImageBuf::new(mw, mh, PixelBuf::Alpha8(mask.into_raw())).expect("mask");
        let photo = image::open(name).expect("photo").to_rgba8();
        let (w, h) = photo.dimensions();
        let photo = ImageBuf::new(w, h, PixelBuf::Rgba8(photo.into_raw())).expect("photo");
        let mut images = textures();
        images.insert(PHOTO, Arc::new(photo));
        images.insert(MASK, Arc::new(mask));
        let style = [PeopleStyle::Chalk, PeopleStyle::Double, PeopleStyle::Wool][i % 3];
        for (j, style) in [style, PeopleStyle::Dotted].into_iter().enumerate() {
            let mut people = PeopleOutline::new(MASK, found);
            people.strokes = style.strokes();
            let at = Placement::new(0.0, 0.0, f64::from(w), f64::from(h));
            let size = (f64::from(w), f64::from(h));
            let start = std::time::Instant::now();
            let pixels = render(document(size, at, people), images.clone(), (w, h));
            eprintln!("{stem} {style:?}: {:?}", start.elapsed());
            let made = image::RgbaImage::from_raw(w, h, pixels).expect("made");
            made.save(out.join(format!("{stem}-{j}.png")))
                .expect("save");
        }
    }
}
