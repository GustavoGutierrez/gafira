//! Spec 151: the descriptor, the projection and the light of the photo
//! mockups, and the pictures of reference of the kit.

use std::collections::HashMap;
use std::path::PathBuf;

use gafira_doc::timeline::AssetRef;
use gafira_doc::{ContentHash, MockupFit, MockupNode};
use gafira_mockup::{
    Art, DescriptorError, art_px, compose, cylinder_u, parse, shade_channel, surface_maps,
};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The files of a bundled mockup, by their path in the descriptor.
fn files(id: &str) -> (Vec<u8>, HashMap<String, Vec<u8>>) {
    let dir = root().join("assets/mockups").join(id);
    let json = std::fs::read(dir.join("mockup.json")).expect("the descriptor");
    let mut out = HashMap::new();
    for entry in std::fs::read_dir(&dir).expect("the folder") {
        let path = entry.expect("an entry").path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        out.insert(
            format!("assets/{id}/{name}"),
            std::fs::read(&path).expect("a file"),
        );
    }
    (json, out)
}

/// A name for each path, made from the path.
fn asset_of(path: &str) -> AssetRef {
    let mut bytes = [0u8; 32];
    for (i, b) in path.bytes().enumerate() {
        bytes[i % 32] ^= b.wrapping_add(i as u8);
    }
    AssetRef::new(ContentHash(bytes))
}

fn mockup(id: &str) -> (MockupNode, HashMap<AssetRef, Vec<u8>>) {
    let (json, files) = files(id);
    let descriptor = parse(&json).expect("a v2 descriptor");
    let node = descriptor
        .node(|path| files.contains_key(path).then(|| asset_of(path)))
        .expect("a valid mockup");
    let by_asset = files
        .into_iter()
        .map(|(path, bytes)| (asset_of(&path), bytes))
        .collect();
    (node, by_asset)
}

fn rgba(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let picture = image::load_from_memory(bytes)
        .expect("a picture")
        .to_rgba8();
    (picture.width(), picture.height(), picture.into_raw())
}

/// The kit's reference render of `id` with the sample design Isla.
fn render(id: &str, edit: impl Fn(&mut MockupNode)) -> (Vec<u8>, Vec<u8>) {
    let (mut node, assets) = mockup(id);
    edit(&mut node);
    let (w, h, photo) = rgba(&assets[&node.photo.asset]);
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let (aw, ah, art) = rgba(&std::fs::read(fixtures.join("Isla.png")).expect("Isla"));
    let art = Art::from_rgba8(aw, ah, &art);
    let surface = &node.surfaces[0];
    let maps =
        surface_maps(surface, (w, h), |a| assets.get(&a).map(Vec::as_slice)).expect("the maps");
    (
        photo.clone(),
        compose(&photo, (w, h), &[(surface, &maps, &art)]),
    )
}

fn reference(id: &str) -> Vec<u8> {
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    rgba(&std::fs::read(fixtures.join(format!("{id}.png"))).expect("the reference")).2
}

// S151-01: a v2 descriptor is read; another version is refused before the
// rest is read.
#[test]
fn s151_01_the_version_is_read_first() {
    let (json, _) = files("m01");
    assert!(parse(&json).is_ok());
    let v1 = String::from_utf8(json)
        .unwrap()
        .replace("\"version\": 2", "\"version\": 1");
    assert_eq!(
        parse(v1.as_bytes()).unwrap_err(),
        DescriptorError::Unsupported {
            format: "gafira.mockup".into(),
            version: 1
        }
    );
}

// S151-01: every bundled descriptor makes a valid mockup.
#[test]
fn s151_01_every_bundled_mockup_is_valid() {
    for i in 1..=28 {
        let id = format!("m{i:02}");
        let (node, _) = mockup(&id);
        assert!(node.is_valid(), "{id}");
        assert!(node.is_bare());
    }
}

// S151-01: a corner that breaks the level edges, an angle out of range or
// a missing file is refused.
#[test]
fn s151_01_bad_descriptors_are_refused() {
    let (json, files) = files("m01");
    let descriptor = parse(&json).unwrap();
    let mut bad = descriptor.clone();
    bad.surfaces[0].quad_px[1][1] += 3.0;
    assert!(matches!(
        bad.node(|p| files.contains_key(p).then(|| asset_of(p))),
        Err(DescriptorError::Invalid(_))
    ));
    let mut bad = descriptor.clone();
    bad.surfaces[0].projection.half_angle_deg = Some(95.0);
    assert!(
        bad.node(|p| files.contains_key(p).then(|| asset_of(p)))
            .is_err()
    );
    assert!(matches!(
        descriptor.node(|p| (!p.ends_with("mask.png")).then(|| asset_of(p))),
        Err(DescriptorError::Missing(_))
    ));
}

// S151-03 (QA-04): the cylinder at 65° gives 0, ½ and 1, symmetric and
// growing.
#[test]
fn s151_03_the_cylinder_unrolls() {
    let theta = 65f64.to_radians();
    assert!(cylinder_u(0.0, theta).abs() < 1e-5);
    assert!((cylinder_u(0.5, theta) - 0.5).abs() < 1e-5);
    assert!((cylinder_u(1.0, theta) - 1.0).abs() < 1e-5);
    let mut last = -1.0;
    for k in 0..=1000 {
        let s = f64::from(k) / 1000.0;
        let u = cylinder_u(s, theta);
        assert!(u > last);
        assert!((u + cylinder_u(1.0 - s, theta) - 1.0).abs() < 1e-9);
        last = u;
    }
}

// S151-03 (QA-07): a 2:1 design on a 1:1 surface at zoom 1: «Ajustar»
// spans the width and half the height, «Rellenar» shows the middle half of
// the width.
#[test]
fn s151_03_contain_and_cover() {
    let (mut node, _) = mockup("m01");
    let surface = &mut node.surfaces[0];
    surface.print_aspect = 1.0;
    let mut settings = surface.defaults;
    let size = (200.0, 100.0);
    let left = art_px(surface, &settings, (0.0, 0.5), size);
    let top = art_px(surface, &settings, (0.5, 0.25), size);
    assert!((left.0 + 0.5).abs() < 1e-9, "{left:?}");
    assert!((top.1 + 0.5).abs() < 1e-9, "{top:?}");
    settings.fit = MockupFit::Cover;
    let left = art_px(surface, &settings, (0.0, 0.5), size);
    assert!((left.0 - 49.5).abs() < 1e-9, "{left:?}");
}

// S151-04 (QA-06): B 0.8, S 0.1, ink 0.2, alpha 0.5 gives 0.52; white ink
// gives the photo back and black keeps the highlight.
#[test]
fn s151_04_the_light_formula() {
    assert!((shade_channel(0.8, 0.1, 0.5, (1.0, 1.0), 0.1) - 0.52).abs() < 1e-5);
    assert!((shade_channel(0.8, 1.0, 1.0, (1.0, 1.0), 0.1) - 0.8).abs() < 1e-9);
    assert!((shade_channel(0.8, 0.0, 1.0, (1.0, 1.0), 0.1) - 0.1).abs() < 1e-9);
    assert_eq!(shade_channel(0.8, 0.1, 0.5, (0.0, 1.0), 0.1), 0.8);
}

// S151-04 (QA-01, QA-02): at opacity 0 the photo comes back as it is.
#[test]
fn s151_04_opacity_zero_keeps_the_photo() {
    let (photo, out) = render("m01", |n| n.surfaces[0].settings.opacity = 0.0);
    assert_eq!(out, photo);
}

// S151-04: the sample design on the cream jar (cylinder, photo light) and
// on the white shirt (flat, maps) gives the kit's pictures of reference,
// and nothing changes outside the mask.
#[test]
fn s151_04_the_pictures_of_reference() {
    for id in ["m01", "m24"] {
        let (photo, out) = render(id, |_| {});
        let expected = reference(id);
        let differ = out.iter().zip(&expected).filter(|(a, b)| a != b).count();
        assert_eq!(differ, 0, "{id}: {differ} channels differ");
        assert_ne!(out, photo, "{id}: the design shows");
    }
}
