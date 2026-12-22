//! Finishes of an element (spec 117): the model, its bytes and its rules.

use std::sync::Arc;

use gafira_color::{Color, Rgba};
use gafira_doc::{
    ArtisticFinish, AssetRef, BrushSource, ContentHash, Document, Dpi, ElementBase, FinishProblem,
    FinishShadowKind, FinishStack, GroupNode, Node, NodeId, NodeKind, OutlineColor, Page, PageId,
    PageSize, Placement, ReliefFinish, ReliefKind, ShadowFinish, ShadowLayer, ShapeGeometry,
    ShapeNode, TextureCorner, TextureFinish, TextureMode, TextureSource, ValidationError,
};
use gafira_geom::{Length, Unit};

const NODE: NodeId = NodeId::new(2);

fn page_with(kind: NodeKind, finish: FinishStack) -> Page {
    let size = PageSize {
        width: Length::new(100.0, Unit::Px),
        height: Length::new(100.0, Unit::Px),
    };
    let mut page = Page::new(PageId::new(1), String::new(), size);
    let mut base = ElementBase::new(NODE, Placement::new(10.0, 10.0, 50.0, 40.0));
    base.finish = finish;
    page.nodes.insert(NODE, Arc::new(Node::new(base, kind)));
    page.roots = vec![NODE];
    page
}

fn shape() -> NodeKind {
    NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect))
}

fn document(finish: FinishStack) -> Result<Document, ValidationError> {
    Document::from_parts(3, Dpi::new(96), vec![Arc::new(page_with(shape(), finish))])
}

/// Every finish, with values off their defaults.
fn full() -> FinishStack {
    let relief = ReliefFinish {
        kind: ReliefKind::Glass,
        width: 30.0,
        light_color: Some(Color::Srgb(Rgba::new(1.0, 0.9, 0.8, 1.0))),
        invert: true,
        noise: 0.3,
        seed: 7,
        ..ReliefFinish::default()
    };
    let texture = TextureFinish {
        mode: TextureMode::ReliefColor,
        scale: 3.5,
        perspective: Some([
            TextureCorner { x: 0.1, y: 0.0 },
            TextureCorner { x: 0.9, y: 0.0 },
            TextureCorner { x: 1.0, y: 1.0 },
            TextureCorner { x: 0.0, y: 1.0 },
        ]),
        ..TextureFinish::default()
    };
    let artistic = ArtisticFinish {
        outline_color: OutlineColor::Fixed(Color::Srgb(Rgba::new(0.2, 0.1, 0.0, 1.0))),
        wave: 40.0,
        seed: 11,
        ..ArtisticFinish::default()
    };
    let shadow = ShadowFinish {
        kind: FinishShadowKind::Layered,
        layers: vec![
            ShadowLayer {
                distance: 4.0,
                blur: 4.0,
                spread: 0.0,
                opacity: 0.35,
                angle_deg: 45.0,
            };
            3
        ],
        ..ShadowFinish::default()
    };
    FinishStack {
        relief: Some(relief),
        texture: Some(texture),
        artistic: Some(artistic),
        shadow: Some(shadow),
        outline: Some(gafira_doc::OutlineFinish {
            gradient: Some(Color::Srgb(Rgba::new(0.9, 0.2, 0.1, 1.0))),
            ..gafira_doc::OutlineFinish::for_kind(gafira_doc::OutlineKind::Shapes)
        }),
        // On a shape: the people outline is for photos (spec 125).
        people: None,
        // Spec 129.
        blur: Some(gafira_doc::BlurFinish::default()),
        glass: Some(gafira_doc::GlassFinish::default()),
        reflection: Some(gafira_doc::ReflectionFinish::default()),
        fusion: Some(gafira_doc::FusionFinish::default()),
    }
}

// S117-01: a stack with every finish round-trips without losing a field.
#[test]
fn s117_01_finish_round_trip() {
    let doc = document(full()).expect("valid");
    let json = doc.to_json().expect("json");
    assert!(
        json.contains(r#""finish":{"relief":{"kind":"glass""#),
        "{json}"
    );
    let back = Document::from_json(json.as_bytes()).expect("loads");
    assert_eq!(back, doc);
    let node = back.pages()[0].node(NODE).expect("node");
    assert_eq!(node.base.finish, full());
    // One finish alone writes only that one.
    let only = FinishStack {
        shadow: Some(ShadowFinish::default()),
        ..FinishStack::default()
    };
    let json = document(only).expect("valid").to_json().expect("json");
    assert!(
        json.contains(r#""finish":{"shadow":{"kind":"soft""#),
        "{json}"
    );
    assert!(
        !json.contains("relief") && !json.contains("layers"),
        "{json}"
    );
}

// S117-01: an element without finishes writes no `finish`, so a document
// from before spec 117 keeps its bytes, and loads with an empty stack.
#[test]
fn s117_01_old_document_without_finish_loads() {
    let doc = document(FinishStack::default()).expect("valid");
    let json = doc.to_json().expect("json");
    assert!(!json.contains("finish"), "{json}");
    let back = Document::from_json(json.as_bytes()).expect("loads");
    assert!(
        back.pages()[0]
            .node(NODE)
            .expect("node")
            .base
            .finish
            .is_empty()
    );
    assert_eq!(back.to_json().expect("json"), json, "same bytes");
    assert!(FinishStack::default().is_empty());
    assert!(!full().is_empty() && full().has_surface());
}

fn refused(finish: FinishStack) -> FinishProblem {
    match document(finish) {
        Err(ValidationError::InvalidFinish { node, problem }) => {
            assert_eq!(node, NODE);
            problem
        }
        other => panic!("expected InvalidFinish, got {other:?}"),
    }
}

fn relief(edit: impl FnOnce(&mut ReliefFinish)) -> FinishStack {
    let mut relief = ReliefFinish::default();
    edit(&mut relief);
    FinishStack {
        relief: Some(relief),
        ..FinishStack::default()
    }
}

fn shadow(edit: impl FnOnce(&mut ShadowFinish)) -> FinishStack {
    let mut shadow = ShadowFinish::default();
    edit(&mut shadow);
    FinishStack {
        shadow: Some(shadow),
        ..FinishStack::default()
    }
}

fn texture(edit: impl FnOnce(&mut TextureFinish)) -> FinishStack {
    let mut texture = TextureFinish::default();
    edit(&mut texture);
    FinishStack {
        texture: Some(texture),
        ..FinishStack::default()
    }
}

// S117-09: numbers that are not finite, values out of range, a perspective
// with no area, too many shadow layers, a missing asset and an element that
// takes no finishes are refused with `InvalidFinish`; nothing is clamped.
#[test]
fn s117_09_invalid_finish_is_rejected() {
    use FinishProblem::*;
    // Every default is valid, and so are the limits.
    assert!(document(full()).is_ok());
    assert!(document(relief(|r| (r.width, r.depth) = (200.0, 100.0))).is_ok());
    assert!(
        document(shadow(|s| s.angle_deg = 225.0)).is_ok(),
        "spec 121 uses 225°"
    );
    assert_eq!(refused(relief(|r| r.width = f64::NAN)), NotFinite);
    assert_eq!(refused(relief(|r| r.depth = f64::INFINITY)), NotFinite);
    assert_eq!(
        refused(relief(
            |r| r.light_color = Some(Color::Srgb(Rgba::new(f32::NAN, 0.0, 0.0, 1.0)))
        )),
        NotFinite
    );
    assert_eq!(refused(relief(|r| r.width = 200.5)), OutOfRange);
    assert_eq!(refused(relief(|r| r.intensity = -0.1)), OutOfRange);
    assert_eq!(
        refused(relief(|r| r.light_elevation_deg = 91.0)),
        OutOfRange
    );
    assert_eq!(refused(texture(|t| t.scale = 0.01)), OutOfRange);
    assert_eq!(refused(texture(|t| t.scale = 25.0)), OutOfRange);
    assert_eq!(refused(texture(|t| t.offset_x = 1000.5)), OutOfRange);
    let flat = [TextureCorner { x: 0.5, y: 0.5 }; 4];
    assert_eq!(refused(texture(|t| t.perspective = Some(flat))), OutOfRange);
    let mut corners = full().texture.and_then(|t| t.perspective).expect("corners");
    corners[2].x = f64::NAN;
    assert_eq!(
        refused(texture(|t| t.perspective = Some(corners))),
        NotFinite
    );
    assert_eq!(refused(shadow(|s| s.opacity = 1.5)), OutOfRange);
    assert_eq!(refused(shadow(|s| s.elevation_deg = 4.0)), OutOfRange);
    assert_eq!(refused(shadow(|s| s.distance = 501.0)), OutOfRange);
    assert_eq!(
        refused(shadow(|s| s.layers = vec![ShadowLayer::default(); 4])),
        TooLarge
    );
    let bad_layer = ShadowLayer {
        opacity: 2.0,
        ..ShadowLayer::default()
    };
    assert_eq!(refused(shadow(|s| s.layers = vec![bad_layer])), OutOfRange);
    let artistic = |edit: fn(&mut ArtisticFinish)| {
        let mut a = ArtisticFinish::default();
        edit(&mut a);
        FinishStack {
            artistic: Some(a),
            ..FinishStack::default()
        }
    };
    assert_eq!(refused(artistic(|a| a.wave = 250.0)), OutOfRange);
    assert_eq!(refused(artistic(|a| a.thinning = f64::NAN)), NotFinite);
    // An asset the table lacks.
    let missing = AssetRef::new(ContentHash([7; 32]));
    assert_eq!(
        refused(texture(|t| t.source = TextureSource::Asset(missing))),
        MissingAsset
    );
    let brush = artistic(|_| {});
    let mut brush_asset = brush.clone();
    if let Some(a) = brush_asset.artistic.as_mut() {
        a.fill_brush = BrushSource::Asset(missing);
    }
    assert_eq!(refused(brush_asset), MissingAsset);
    // A group takes no finishes in this version; with an empty stack it is fine.
    let group = |finish| {
        Document::from_parts(
            3,
            Dpi::new(96),
            vec![Arc::new(page_with(
                NodeKind::Group(GroupNode::default()),
                finish,
            ))],
        )
    };
    assert!(group(FinishStack::default()).is_ok());
    assert_eq!(
        group(shadow(|_| {})),
        Err(ValidationError::InvalidFinish {
            node: NODE,
            problem: UnsupportedNode
        })
    );
}

// S118-01: each kind of relief starts with the values of spec 118: width,
// depth, intensity, softness and profile («Suave» is the hyperbolic one,
// «Recto» the linear one); «Hundido» is inverted with the light from the
// lower right, «Ruido» has its noise.
#[test]
fn s118_01_each_relief_kind_has_its_initial_values() {
    use gafira_doc::ReliefKind::*;
    use gafira_doc::ReliefProfile as P;
    let table = [
        (Rounded, 24.0, 24.0, 0.85, 0.20, P::Rounded),
        (Chamfered, 20.0, 16.0, 0.85, 0.00, P::Linear),
        (Frame, 40.0, 20.0, 0.85, 0.15, P::Hyperbolic),
        (Edge, 4.0, 0.0, 1.00, 0.00, P::Linear),
        (ReliefOnly, 24.0, 24.0, 1.00, 0.20, P::Rounded),
        (SoftEdge, 12.0, 0.0, 1.00, 0.00, P::Rounded),
        (Sunken, 24.0, 20.0, 0.85, 0.20, P::Rounded),
        (InnerFrame, 40.0, 18.0, 0.85, 0.20, P::Hyperbolic),
        (Sphere, 0.0, 60.0, 0.90, 0.00, P::Rounded),
        (Block, 24.0, 24.0, 0.90, 0.00, P::Linear),
        (Bulged, 0.0, 30.0, 0.85, 0.20, P::Rounded),
        (Glass, 24.0, 30.0, 0.80, 0.15, P::Rounded),
        (Trail, 60.0, 0.0, 0.70, 0.00, P::Linear),
        (Zoom, 60.0, 0.0, 0.70, 0.00, P::Linear),
        (Backlight, 40.0, 0.0, 0.80, 0.15, P::Rounded),
        (Blur, 20.0, 0.0, 1.00, 0.00, P::Linear),
        (GradientLight, 0.0, 0.0, 0.50, 0.00, P::Linear),
        (Noise, 24.0, 20.0, 0.85, 0.20, P::Rounded),
        (TexturedRelief, 32.0, 30.0, 0.85, 0.15, P::Rounded),
        (SpotHighlight, 24.0, 24.0, 1.00, 0.10, P::Rounded),
    ];
    for (kind, width, depth, intensity, softness, profile) in table {
        let r = ReliefFinish::for_kind(kind);
        assert_eq!(r.kind, kind);
        assert_eq!(
            (r.width, r.depth, r.intensity, r.softness, r.profile),
            (width, depth, intensity, softness, profile),
            "{kind:?}"
        );
        let doc = document(FinishStack {
            relief: Some(r),
            ..FinishStack::default()
        });
        assert!(doc.is_ok(), "{kind:?} is valid");
    }
    let sunken = ReliefFinish::for_kind(Sunken);
    assert!(sunken.invert && sunken.light_azimuth_deg == 45.0);
    assert_eq!(ReliefFinish::for_kind(Noise).noise, 0.35);
    assert_eq!(ReliefFinish::for_kind(Rounded), ReliefFinish::default());
}

// D-134: a material is kept by its name; it needs no entry in the asset
// table (its images come with the app) and it saves and loads as it was.
#[test]
fn s119_material_is_kept_by_name() {
    use gafira_doc::{MaterialTexture, TextureSource};
    let stack = texture(|t| t.source = TextureSource::Material(MaterialTexture::Gold));
    let doc = document(stack.clone()).expect("valid without the asset table");
    let json = doc.to_json().expect("json");
    assert!(json.contains("\"material\":\"gold\""), "{json}");
    let back = Document::from_json(json.as_bytes()).expect("loads");
    let node = back.pages()[0].nodes.values().next().expect("node").clone();
    assert_eq!(node.base.finish, stack);
    assert_eq!(stack.assets().count(), 0, "nothing for the asset table");
    let gold = MaterialTexture::Gold;
    let pixels: Vec<_> = stack.pixels().collect();
    assert_eq!(pixels, vec![gold.color(), gold.height().expect("a height")]);
}

// S120-05: each medium sets the initial values of its row of the table,
// and keeps what a user can change within the model's ranges.
#[test]
fn s120_05_the_initial_values_of_each_medium() {
    use gafira_doc::{ArtisticMedium as M, BuiltinPaper as P, PaperSource};
    let table = [
        (M::Pencil, 2.0, 0.7, 0.55, 0.15, P::Grain, 0.55, 8.0),
        (M::Charcoal, 6.0, 0.9, 0.70, 0.10, P::Rough, 0.70, 18.0),
        (
            M::Watercolor,
            2.0,
            0.2,
            0.60,
            0.55,
            P::Watercolor,
            0.65,
            28.0,
        ),
        (M::Oil, 5.0, 0.8, 0.90, 0.05, P::Canvas, 0.30, 12.0),
        (M::Marker, 3.0, 1.0, 0.95, 0.00, P::Smooth, 0.10, 2.0),
        (M::Crayon, 4.0, 0.6, 0.65, 0.05, P::Grain, 0.75, 16.0),
        (M::Ink, 3.0, 1.0, 0.80, 0.00, P::Smooth, 0.05, 2.0),
        (M::Engraving, 1.0, 1.0, 0.75, 0.00, P::Smooth, 0.05, 0.0),
        (M::Gouache, 4.0, 0.5, 0.90, 0.10, P::Canvas, 0.25, 6.0),
        (M::ColoredPencil, 3.0, 0.6, 0.65, 0.05, P::Grain, 0.60, 10.0),
        (M::DryBrush, 5.0, 0.8, 0.50, 0.20, P::Rough, 0.70, 22.0),
        (M::InkWater, 3.0, 0.8, 0.70, 0.45, P::Watercolor, 0.60, 30.0),
    ];
    assert_eq!(table.len(), ArtisticFinish::MEDIUMS.len());
    for (medium, width, hardness, fill, thinning, paper, strength, wave) in table {
        let a = ArtisticFinish::for_medium(medium);
        assert_eq!(a.medium, medium);
        assert_eq!(a.outline_width, width, "{medium:?}");
        assert_eq!(a.outline_hardness, hardness, "{medium:?}");
        assert_eq!(a.fill_intensity, fill, "{medium:?}");
        assert_eq!(a.thinning, thinning, "{medium:?}");
        assert_eq!(a.paper, PaperSource::Builtin(paper), "{medium:?}");
        assert_eq!(a.paper_strength, strength, "{medium:?}");
        assert_eq!(a.wave, wave, "{medium:?}");
        let stack = FinishStack {
            artistic: Some(a),
            ..FinishStack::default()
        };
        assert!(document(stack).is_ok(), "{medium:?} is valid");
    }
    assert_eq!(
        ArtisticFinish::for_medium(M::Pencil),
        ArtisticFinish::default()
    );
}

// S121-09 (initial values): each kind of shadow starts with its row of the
// table; the layered one with its three layers, near to far.
#[test]
fn s121_the_initial_values_of_each_kind() {
    use FinishShadowKind as K;
    let table = [
        (K::Soft, 12.0, 18.0, 0.0, 0.45, 45.0, 45.0, 0.0),
        (K::Directional, 40.0, 12.0, 0.0, 0.45, 45.0, 35.0, 0.3),
        (K::Glow, 0.0, 24.0, 8.0, 0.55, 0.0, 45.0, 0.0),
        (K::Outline, 6.0, 0.0, 2.0, 0.65, 45.0, 45.0, 0.0),
        (K::Gradient, 30.0, 10.0, 0.0, 0.55, 45.0, 45.0, 0.0),
        (K::Contact, 8.0, 12.0, 0.0, 0.6, 90.0, 45.0, 0.0),
        (K::Inset, 6.0, 10.0, 0.0, 0.55, 225.0, 45.0, 0.0),
        (K::InsetAndOuter, 10.0, 14.0, 0.0, 0.55, 45.0, 45.0, 0.0),
        (K::Halo, 0.0, 6.0, 12.0, 0.60, 0.0, 45.0, 0.0),
        (K::Cutout, 10.0, 14.0, 0.0, 0.55, 45.0, 45.0, 0.0),
        (K::Knockout, 12.0, 16.0, 0.0, 0.60, 45.0, 45.0, 0.0),
        (K::Perspective, 60.0, 18.0, 0.6, 0.50, 90.0, 30.0, 0.0),
        (K::Ambient, 0.0, 60.0, 20.0, 0.35, 0.0, 45.0, 0.0),
    ];
    // The layered one, «Eco» and «Distorsión» are checked apart.
    assert_eq!(table.len() + 3, ShadowFinish::KINDS.len());
    for (kind, distance, blur, spread, opacity, angle, elevation, curve) in table {
        let s = ShadowFinish::for_kind(kind);
        assert_eq!(s.kind, kind);
        assert_eq!(
            (s.distance, s.blur, s.spread, s.opacity),
            (distance, blur, spread, opacity),
            "{kind:?}"
        );
        assert_eq!(
            (s.angle_deg, s.elevation_deg, s.curve),
            (angle, elevation, curve),
            "{kind:?}"
        );
        assert!(s.layers.is_empty());
    }
    let layered = ShadowFinish::for_kind(K::Layered);
    let layers: Vec<(f64, f64, f64)> = layered
        .layers
        .iter()
        .map(|l| (l.distance, l.blur, l.opacity))
        .collect();
    assert_eq!(
        layers,
        vec![(4.0, 4.0, 0.35), (12.0, 16.0, 0.25), (28.0, 40.0, 0.15)]
    );
    for kind in ShadowFinish::KINDS {
        let stack = FinishStack {
            shadow: Some(ShadowFinish::for_kind(kind)),
            ..FinishStack::default()
        };
        assert!(document(stack).is_ok(), "{kind:?} is valid");
    }
    assert_eq!(ShadowFinish::for_kind(K::Soft), ShadowFinish::default());
}

// S121-06: an image shadow becomes the shadow of its kind with its colour,
// opacity and angle, its lengths from shares of the shorter side to
// document units; the letter shadow and glow of a text, from shares of its
// size. Other letter effects are no shadow.
#[test]
fn s121_06_legacy_shadows_convert_to_one_shadow() {
    use gafira_doc::{ImageShadow, ShadowKind, TextEffect, TextEffectKind};
    let red = Color::Srgb(Rgba::new(0.8, 0.1, 0.1, 1.0));
    let mut drop = ImageShadow::new(ShadowKind::Drop);
    drop.color = red;
    drop.opacity = 0.7;
    drop.distance = 0.05;
    drop.blur = 0.02;
    drop.angle_deg = 30.0;
    let s = ShadowFinish::from_image(&drop, 200.0);
    assert_eq!(s.kind, FinishShadowKind::Soft);
    assert_eq!((s.color, s.opacity, s.angle_deg), (red, 0.7, 30.0));
    assert!((s.distance - 10.0).abs() < 1e-9, "5 % of 200");
    assert!(
        (s.blur - 12.0).abs() < 1e-9,
        "seen to three times its radius"
    );
    let kinds = [
        (ShadowKind::Glow, FinishShadowKind::Glow),
        (ShadowKind::Outline, FinishShadowKind::Outline),
        (ShadowKind::Curved, FinishShadowKind::Directional),
        (ShadowKind::Floating, FinishShadowKind::Ambient),
        (ShadowKind::Angled, FinishShadowKind::Directional),
        (ShadowKind::Ground, FinishShadowKind::Perspective),
    ];
    for (from, to) in kinds {
        let s = ShadowFinish::from_image(&ImageShadow::new(from), 300.0);
        assert_eq!(s.kind, to, "{from:?}");
        let stack = FinishStack {
            shadow: Some(s),
            ..FinishStack::default()
        };
        assert!(
            document(stack).is_ok(),
            "{from:?} converts to a valid shadow"
        );
    }
    assert_eq!(
        ShadowFinish::from_image(&ImageShadow::new(ShadowKind::Curved), 300.0).curve,
        0.6
    );
    let mut letters = TextEffect::new(TextEffectKind::Drop);
    letters.color = red;
    let t = ShadowFinish::from_letters(&letters, 50.0).expect("a shadow");
    assert_eq!(t.kind, FinishShadowKind::Soft);
    assert!((t.opacity - 0.4).abs() < 1e-9 && t.color == red);
    // 20 % of the far reach (0.4 em) of 50: 4 units.
    assert!((t.distance - 4.0).abs() < 1e-9, "{}", t.distance);
    assert_eq!(t.angle_deg, 45.0);
    let glow = ShadowFinish::from_letters(&TextEffect::new(TextEffectKind::Glow), 50.0);
    assert_eq!(glow.map(|g| g.kind), Some(FinishShadowKind::Glow));
    assert!(ShadowFinish::from_letters(&TextEffect::new(TextEffectKind::Outline), 50.0).is_none());
}

// Owner request (spec 121): «Eco» and «Distorsión» are kinds of their own,
// the second with a second colour; the letter echo and glitch convert to
// them; the named styles are valid shadows.
#[test]
fn s121_echo_and_split_kinds() {
    use gafira_doc::{TextEffect, TextEffectKind};
    assert_eq!(ShadowFinish::KINDS.len(), 16);
    let echo = ShadowFinish::for_kind(FinishShadowKind::Echo);
    assert!(echo.distance > 0.0 && echo.second.is_none());
    let split = ShadowFinish::for_kind(FinishShadowKind::Split);
    assert!(split.second.is_some() && split.second != Some(split.color));
    let bad = FinishStack {
        shadow: Some(ShadowFinish {
            second: Some(Color::Srgb(Rgba::new(f32::NAN, 0.0, 0.0, 1.0))),
            ..split.clone()
        }),
        ..FinishStack::default()
    };
    assert!(document(bad).is_err(), "the second colour is checked");
    let from_echo = ShadowFinish::from_letters(&TextEffect::new(TextEffectKind::Echo), 50.0);
    assert_eq!(from_echo.map(|s| s.kind), Some(FinishShadowKind::Echo));
    let from_glitch = ShadowFinish::from_letters(&TextEffect::new(TextEffectKind::Glitch), 50.0);
    assert_eq!(from_glitch.map(|s| s.kind), Some(FinishShadowKind::Split));
    assert_eq!(ShadowFinish::STYLES.len(), 9);
    for (name, style) in ShadowFinish::STYLES {
        let stack = FinishStack {
            shadow: Some(style()),
            ..FinishStack::default()
        };
        assert!(document(stack).is_ok(), "{name} is valid");
    }
}

// S123-08: an outline keeps its values in range; each kind starts valid;
// an outline alone is a finish of its own.
#[test]
fn s123_08_outline_values_are_checked() {
    use FinishProblem::{NotFinite, OutOfRange};
    use gafira_doc::{OutlineFinish, OutlineKind};
    assert_eq!(OutlineFinish::KINDS.len(), 13);
    for kind in OutlineFinish::KINDS {
        let o = OutlineFinish::for_kind(kind);
        assert_eq!(o.kind, kind);
        let stack = FinishStack {
            outline: Some(o),
            ..FinishStack::default()
        };
        assert!(!stack.is_empty());
        assert!(document(stack).is_ok(), "{kind:?} is valid");
    }
    let with = |edit: fn(&mut OutlineFinish)| {
        let mut o = OutlineFinish::default();
        edit(&mut o);
        FinishStack {
            outline: Some(o),
            ..FinishStack::default()
        }
    };
    assert_eq!(refused(with(|o| o.width = 0.0)), OutOfRange);
    assert_eq!(refused(with(|o| o.width = 500.0)), OutOfRange);
    assert_eq!(refused(with(|o| o.distance = -500.0)), OutOfRange);
    assert_eq!(refused(with(|o| o.count = 9)), OutOfRange);
    assert_eq!(refused(with(|o| o.amplitude = f64::NAN)), NotFinite);
    assert_eq!(
        refused(with(
            |o| o.gradient = Some(Color::Srgb(Rgba::new(f32::NAN, 0.0, 0.0, 1.0)))
        )),
        NotFinite
    );
    assert_eq!(OutlineFinish::default().kind, OutlineKind::Solid);
}
