//! Spec 155: a `.gaf` holds the assets something in it names, and nothing
//! that was only left behind.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Cursor, Read};
use std::sync::{Arc, Mutex};

use gafira_color::{Color, Rgba};
use gafira_doc::{
    ArtisticFinish, AssetRef, BackgroundFit, BrushSource, ContentHash, Document, FinishStack,
    FrameContent, FrameNode, ImageAdjust, ImageLook, ImageNode, ImageZone,
    MOCKUP_SLEEVE_RENDER_VERSION, MockupCategory, MockupDisplacement, MockupFit, MockupLightMode,
    MockupLighting, MockupNode, MockupProjection, MockupSettings, MockupSurface, Model3dFormat,
    Model3dNode, NodeKind, PageBackground, PageId, PaperSource, PeopleOutline, QrContent, QrLogo,
    QrNode, ShapeGeometry, TextureFinish, TextureSource, ZoneKind,
};
use gafira_format::{Limits, read_gaf, read_thumbnail, write_gaf};
use gafira_ports::common::UnixTime;
use gafira_ports::repository::{Thumbnail, Version, VersionId, VersionInfo, VersionKind};
use gafira_ports::store::{ContentStore, StoreError};
use gafira_ports::system::ReadSeek;
use gafira_raster::{ImageBuf, PixelBuf};
use serde_json::{Value, json};
use zip::ZipArchive;

/// Contents kept in memory.
#[derive(Default)]
struct MemoryStore(Mutex<BTreeMap<ContentHash, Vec<u8>>>);

impl ContentStore for MemoryStore {
    fn put(&self, src: &mut dyn io::Read) -> Result<ContentHash, StoreError> {
        let mut bytes = Vec::new();
        src.read_to_end(&mut bytes).map_err(StoreError::Io)?;
        let hash = ContentHash(*blake3::hash(&bytes).as_bytes());
        self.0.lock().expect("a lock").insert(hash, bytes);
        Ok(hash)
    }

    fn open(&self, hash: ContentHash) -> Result<Box<dyn ReadSeek + Send>, StoreError> {
        let bytes = self.0.lock().expect("a lock").get(&hash).cloned();
        let bytes = bytes.ok_or(StoreError::NotFound { hash })?;
        Ok(Box::new(Cursor::new(bytes)))
    }

    fn contains(&self, hash: ContentHash) -> Result<bool, StoreError> {
        Ok(self.0.lock().expect("a lock").contains_key(&hash))
    }
}

/// The bytes of the made-up asset `name`, and its hash in hex.
fn bytes(name: &str) -> Vec<u8> {
    format!("the bytes of {name}").into_bytes()
}

fn hex(name: &str) -> String {
    AssetRef::new(ContentHash(*blake3::hash(&bytes(name)).as_bytes())).hex()
}

/// A page with `nodes`, whose document has the assets `names` embedded and
/// a linked one, with `edit` applied to its JSON.
fn document(names: &[&str], nodes: &[Value], edit: impl FnOnce(&mut Value)) -> Document {
    let text = include_str!("../../gafira-doc/tests/golden/minimal.json");
    let mut value: Value = serde_json::from_str(text).expect("json");
    value["next_id"] = json!(100);
    value["pages"][0]["roots"] = nodes.iter().map(|n| n["base"]["id"].clone()).collect();
    value["pages"][0]["nodes"] = json!(nodes);
    for name in names {
        value["assets"][hex(name)] =
            json!({ "name": format!("{name}.png"), "storage": "embedded" });
    }
    value["assets"][hex("linked")] = json!({ "name": "linked.mov", "storage": "linked" });
    edit(&mut value);
    Document::from_json(&serde_json::to_vec(&value).expect("json")).expect("a valid document")
}

fn node(id: u64, kind: Value) -> Value {
    json!({
        "base": { "id": id, "name": null, "opacity": 1.0, "blend": "normal",
            "visible": true, "locked": false,
            "placement": { "x": 0.0, "y": 0.0, "w": 10.0, "h": 10.0, "rotation_deg": 0.0,
                "skew": 0.0, "flip": { "x": false, "y": false } } },
        "kind": kind,
        "children": []
    })
}

/// A picture showing `name`.
fn picture(id: u64, name: &str) -> Value {
    let asset = AssetRef::from_hex(&hex(name)).expect("a hash");
    node(
        id,
        serde_json::to_value(gafira_doc::NodeKind::Image(gafira_doc::ImageNode::new(
            asset,
        )))
        .expect("json"),
    )
}

fn store(names: &[&str]) -> MemoryStore {
    let store = MemoryStore::default();
    for name in names {
        store.put(&mut bytes(name).as_slice()).expect("puts");
    }
    store
}

fn gaf(document: &Document, versions: &[Version], store: &MemoryStore) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    write_gaf(&mut out, document, versions, None, store).expect("writes");
    out.into_inner()
}

fn entries(bytes: &[u8]) -> Vec<String> {
    let zip = ZipArchive::new(Cursor::new(bytes)).expect("a zip");
    zip.file_names()
        .filter_map(Result::ok)
        .map(|n| n.into_owned())
        .collect()
}

fn part(bytes: &[u8], name: &str) -> Value {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).expect("a zip");
    let mut text = Vec::new();
    zip.by_name(name)
        .expect("an entry")
        .read_to_end(&mut text)
        .expect("bytes");
    serde_json::from_slice(&text).expect("json")
}

/// The embedded assets of the file, by the names of `among`.
fn kept<'a>(bytes: &[u8], among: &[&'a str]) -> Vec<&'a str> {
    let entries = entries(bytes);
    among
        .iter()
        .copied()
        .filter(|name| entries.contains(&format!("assets/{}.png", hex(name))))
        .collect()
}

fn version(id: u64, document: Document) -> Version {
    Version {
        info: VersionInfo {
            id: VersionId(id),
            name: String::new(),
            kind: VersionKind::Auto,
            created: UnixTime(1_700_000_000),
            app: "0.1.0".to_owned(),
            schema: document.schema_version(),
        },
        document: Arc::new(document),
    }
}

// S155-01: what nothing names is in no part of the file; the pages are the
// same, and so is an asset kept outside the file.
#[test]
fn s155_01_an_asset_nothing_names_is_left_out() {
    let names = ["shown", "gone"];
    let document = document(&names, &[picture(2, "shown")], |_| {});
    // Its bytes are not even asked for.
    let written = gaf(&document, &[], &store(&["shown"]));
    assert_eq!(kept(&written, &names), ["shown"]);
    for part in [
        part(&written, "document.json"),
        part(&written, "manifest.json"),
    ] {
        let table = part["assets"].as_object().expect("a table");
        assert!(table.contains_key(&hex("shown")));
        assert!(table.contains_key(&hex("linked")), "it costs nothing");
        assert!(!table.contains_key(&hex("gone")));
    }
    let fresh = MemoryStore::default();
    let loaded = read_gaf(Cursor::new(written), Limits::default(), &fresh).expect("reads");
    assert_eq!(loaded.document.pages(), document.pages());
}

// S155-02: a name anywhere counts, also in what this build does not know
// and inside a longer text.
#[test]
fn s155_02_a_name_anywhere_keeps_the_asset() {
    let names = ["key", "value", "path", "gone"];
    let extension = node(
        2,
        json!({ "type": "extension", "type_id": "com.example.sticker", "schema_version": 1,
            "payload": {
                "by": { hex("key"): 1 },
                "list": [[{ "image": hex("value") }]],
                "file": format!("assets/{}.png", hex("path")),
            } }),
    );
    let document = document(&names, &[extension], |_| {});
    let written = gaf(&document, &[], &store(&names));
    assert_eq!(kept(&written, &names), ["key", "value", "path"]);
}

// S155-02: every asset a version names travels, and what a version left
// behind does not.
#[test]
fn s155_02_the_assets_of_a_version_are_kept() {
    let names = ["shown", "before", "gone"];
    let now = document(&names, &[picture(2, "shown")], |_| {});
    let old = version(1, document(&names, &[picture(2, "before")], |_| {}));
    let written = gaf(&now, std::slice::from_ref(&old), &store(&names));
    assert_eq!(kept(&written, &names), ["shown", "before"]);
    let table = |name: &str| part(&written, name)["assets"].clone();
    assert!(table("document.json").get(hex("before")).is_none());
    assert!(
        table("versions/1/document.json")
            .get(hex("shown"))
            .is_none()
    );
    let fresh = MemoryStore::default();
    let loaded = read_gaf(Cursor::new(written), Limits::default(), &fresh).expect("reads");
    assert_eq!(loaded.versions[0].document.pages(), old.document.pages());
}

/// The reference of the made-up asset `name`.
fn asset(name: &str) -> AssetRef {
    AssetRef::from_hex(&hex(name)).expect("a hash")
}

/// A picture with something to go back to and a zone of its own.
fn worked(name: &str) -> ImageNode {
    let of = |part: &str| asset(&format!("{name}.{part}"));
    let zone = ImageZone {
        kind: ZoneKind::Element,
        mask: of("mask"),
        inverted: false,
        adjust: ImageAdjust {
            hue: 10.0,
            ..ImageAdjust::default()
        },
    };
    let mut image = ImageNode::new(of("original"))
        .edited(of("shown"), of("base"))
        .looking(ImageLook {
            zones: vec![zone],
            ..ImageLook::default()
        });
    image.crop = None;
    image
}

fn mockup() -> MockupNode {
    let settings = MockupSettings {
        fit: MockupFit::Contain,
        center: [0.5, 0.5],
        zoom: 1.0,
        rotation_deg: 0.0,
        opacity: 1.0,
        strength: 1.0,
        specular_gain: 1.0,
        texture_gain: 1.0,
        flip_x: false,
        flip_y: false,
    };
    let content = |name: &str| FrameContent {
        asset: asset(name),
        natural: (600, 600),
    };
    let surface = MockupSurface {
        id: "front".into(),
        name_es: "Frente".into(),
        name_en: "Front".into(),
        quad_px: [
            [100.0, 100.0],
            [500.0, 100.0],
            [500.0, 500.0],
            [100.0, 500.0],
        ],
        print_aspect: 1.0,
        projection: MockupProjection::Sleeve {
            uv: asset("mockup.uv"),
        },
        mask: asset("mockup.mask"),
        displacement: Some(MockupDisplacement {
            asset: asset("mockup.displacement"),
            amplitude_uv: [0.05, 0.1],
            strength: 1.0,
        }),
        lighting: MockupLighting {
            mode: MockupLightMode::Sleeve,
            diffuse: Some(asset("mockup.diffuse")),
            texture: Some(asset("mockup.texture")),
            specular: Some(asset("mockup.specular")),
            specular_gain: 1.0,
        },
        defaults: settings,
        art: Some(content("mockup.art")),
        settings,
        fill: None,
        art_edit: None,
        art_look: None,
    };
    MockupNode {
        photo: content("mockup.photo"),
        category: MockupCategory::Containers,
        render_version: MOCKUP_SLEEVE_RENDER_VERSION,
        surfaces: vec![surface.with_design(&worked("art"))],
    }
}

// S155-02: one of each thing that holds an asset, with every asset it can
// hold; the file has them all and opens.
#[test]
fn s155_02_every_kind_of_element_keeps_its_assets() {
    let black = Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0));
    let mut frame = FrameNode::new(ShapeGeometry::Rect);
    frame.content = Some(FrameContent {
        asset: asset("photo.first"),
        natural: (40, 40),
    });
    let frame = frame.with_photo(&worked("photo"));
    let text = QrContent::Text { text: "hi".into() };
    let mut qr = QrNode::new(text, black, black);
    qr.logo = Some(QrLogo {
        asset: asset("logo"),
        natural: (40, 40),
        share: 0.2,
        clear_behind: true,
    });
    let finish = FinishStack {
        texture: Some(TextureFinish {
            source: TextureSource::Asset(asset("finish.texture")),
            ..TextureFinish::default()
        }),
        artistic: Some(ArtisticFinish {
            outline_brush: BrushSource::Asset(asset("finish.outline")),
            fill_brush: BrushSource::Asset(asset("finish.fill")),
            paper: PaperSource::Asset(asset("finish.paper")),
            ..ArtisticFinish::default()
        }),
        people: Some(PeopleOutline::new(asset("finish.people"), 1)),
        ..FinishStack::default()
    };
    let model = Box::new(Model3dNode::new(asset("model"), Model3dFormat::Obj));
    let mockup = mockup();
    // What the model says each one needs, and the picture behind the page.
    let mut needed: Vec<AssetRef> = worked("picture").assets().collect();
    needed.extend(finish.assets());
    needed.extend(frame.photo_assets());
    needed.extend(mockup.assets());
    needed.extend(model.assets());
    needed.extend([asset("logo"), asset("behind")]);
    let behind = PageBackground::Image {
        asset: asset("behind"),
        natural: (40, 40),
        fit: BackgroundFit::default(),
    };
    let kinds = [
        NodeKind::Image(worked("picture")),
        NodeKind::Frame(frame),
        NodeKind::Qr(Box::new(qr)),
        NodeKind::Model3d(model),
        NodeKind::Mockup(Box::new(mockup)),
    ];
    let mut nodes: Vec<Value> = (2..)
        .zip(&kinds)
        .map(|(id, kind)| node(id, serde_json::to_value(kind).expect("json")))
        .collect();
    nodes[0]["base"]["finish"] = serde_json::to_value(&finish).expect("json");

    let mut names: Vec<String> = Vec::new();
    for of in ["picture", "photo", "art"] {
        names.extend(["shown", "original", "base", "mask"].map(|part| format!("{of}.{part}")));
    }
    names.extend(
        [
            "photo",
            "uv",
            "mask",
            "displacement",
            "diffuse",
            "texture",
            "specular",
        ]
        .map(|part| format!("mockup.{part}")),
    );
    names.extend(
        ["texture", "outline", "fill", "paper", "people"].map(|part| format!("finish.{part}")),
    );
    names.extend(["logo", "model", "behind"].map(str::to_owned));
    let mut names: Vec<&str> = names.iter().map(String::as_str).collect();
    let all: BTreeSet<AssetRef> = names.iter().map(|name| asset(name)).collect();
    // `photo.first` and `mockup.art` were replaced.
    let needed: BTreeSet<AssetRef> = needed.into_iter().collect();
    let missing = |a: &BTreeSet<AssetRef>, b: &BTreeSet<AssetRef>| a.difference(b).count();
    assert!(missing(&needed, &all) <= 2 && missing(&all, &needed) == 0);

    let used = names.clone();
    names.extend(["photo.first", "mockup.art", "gone"]);
    let document = document(&names, &nodes, |value| {
        value["pages"][0]["background"] = serde_json::to_value(&behind).expect("json");
    });
    let written = gaf(&document, &[], &store(&names));
    let kept: BTreeSet<&str> = kept(&written, &names).into_iter().collect();
    for name in &used {
        assert!(kept.contains(name), "{name}");
    }
    assert!(!kept.contains("gone"));
    let fresh = MemoryStore::default();
    let loaded = read_gaf(Cursor::new(written), Limits::default(), &fresh).expect("reads");
    assert_eq!(loaded.document.pages(), document.pages());
}

// S155-03: writing changes nothing of the open document: a picture deleted,
// saved and brought back is written again.
#[test]
fn s155_03_a_picture_brought_back_is_written_again() {
    let names = ["shown"];
    let with = document(&names, &[picture(2, "shown")], |_| {});
    let without = document(&names, &[], |_| {});
    let store = store(&names);
    let before = without.clone();
    assert_eq!(kept(&gaf(&without, &[], &store), &names), [""; 0]);
    assert_eq!(without, before);
    assert_eq!(kept(&gaf(&with, &[], &store), &names), names);
}

/// A drawing with soft colours and hard edges, `side` a side.
fn drawing(side: u32) -> Thumbnail {
    let mut pixels = Vec::new();
    for y in 0..side {
        for x in 0..side {
            let wave = ((f64::from(x) / 9.0).sin() * (f64::from(y) / 13.0).cos() * 60.0) as i32;
            let base = if (x / 64 + y / 64) % 2 == 0 { 70 } else { 180 };
            let noise = ((x * 7919 + y * 104_729) % 11) as i32;
            for shift in [0, 20, -30] {
                pixels.push((base + wave + shift + noise).clamp(0, 255) as u8);
            }
            pixels.push(255);
        }
    }
    Thumbnail {
        page: PageId::new(1),
        image: ImageBuf::new(side, side, PixelBuf::Rgba8(pixels)).expect("an image"),
    }
}

// S155-04, S155-05: the thumbnail takes far less than without loss, keeps
// its size and looks the same; the same document writes the same bytes.
#[test]
fn s155_04_the_thumbnail_is_light_and_looks_the_same() {
    let document = document(&[], &[], |_| {});
    let thumbnail = drawing(256);
    let write = || {
        let mut out = Cursor::new(Vec::new());
        write_gaf(&mut out, &document, &[], Some(&thumbnail), &store(&[])).expect("writes");
        out.into_inner()
    };
    let written = write();
    assert_eq!(written, write(), "the same bytes");
    let pixels = &gafira_raster::straight_srgb8(&thumbnail.image).expect("a picture");
    let mut whole = Vec::new();
    image_webp::WebPEncoder::new(&mut whole)
        .encode(pixels, 256, 256, image_webp::ColorType::Rgba8)
        .expect("encodes");
    let page = document.pages()[0].id;
    let mut zip = ZipArchive::new(Cursor::new(&written)).expect("a zip");
    let size = zip.by_name("thumbs/1.webp").expect("a thumbnail").size();
    assert_eq!(page, PageId::new(1));
    assert!(size * 2 < whole.len() as u64, "{size} of {}", whole.len());
    let read = read_thumbnail(Cursor::new(written), Limits::default())
        .expect("reads")
        .expect("a thumbnail");
    assert_eq!((read.width, read.height), (256, 256));
    let apart: u64 = read
        .rgba
        .iter()
        .zip(pixels)
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum();
    let mean = apart as f64 / pixels.len() as f64;
    assert!(mean < 4.0, "{mean}");
}
