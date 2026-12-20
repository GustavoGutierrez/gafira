//! Photo mockups in the document (spec 151, S151-05).

use std::sync::Arc;

use gafira_doc::timeline::{AssetEntry, AssetRef, AssetStorage, AssetTable};
use gafira_doc::{
    ContentHash, Document, Dpi, ElementBase, FrameContent, MOCKUP_RENDER_VERSION, MockupCategory,
    MockupDisplacement, MockupFit, MockupLightMode, MockupLighting, MockupNode, MockupProjection,
    MockupSettings, MockupSurface, Node, NodeId, NodeKind, Page, PageId, PageSize, Placement,
    ValidationError,
};
use gafira_geom::{Length, Unit};

const NODE: NodeId = NodeId::new(2);

fn asset(n: u8) -> AssetRef {
    AssetRef::new(ContentHash([n; 32]))
}

fn table(count: u8) -> AssetTable {
    let mut assets = AssetTable::new();
    for n in 1..=count {
        assets.insert(
            asset(n),
            AssetEntry {
                name: format!("file{n}.png"),
                storage: AssetStorage::Embedded,
            },
        );
    }
    assets
}

fn settings() -> MockupSettings {
    MockupSettings {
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
    }
}

fn mockup() -> MockupNode {
    MockupNode {
        photo: FrameContent {
            asset: asset(1),
            natural: (627, 627),
        },
        category: MockupCategory::Containers,
        render_version: MOCKUP_RENDER_VERSION,
        surfaces: vec![MockupSurface {
            id: "front".into(),
            name_es: "Frente".into(),
            name_en: "Front".into(),
            quad_px: [
                [166.0, 325.0],
                [468.0, 325.0],
                [468.0, 466.0],
                [166.0, 466.0],
            ],
            print_aspect: 2.7,
            projection: MockupProjection::Cylinder {
                half_angle_deg: 66.0,
            },
            mask: asset(2),
            displacement: Some(MockupDisplacement {
                asset: asset(3),
                amplitude_uv: [0.05, 0.1],
                strength: 1.0,
            }),
            lighting: MockupLighting {
                mode: MockupLightMode::Base,
                diffuse: Some(asset(4)),
                texture: None,
                specular: Some(asset(5)),
                specular_gain: 1.0,
            },
            defaults: settings(),
            art: None,
            settings: settings(),
            fill: None,
            art_edit: None,
            art_look: None,
        }],
    }
}

fn document(mockup: MockupNode, assets: AssetTable) -> Result<Document, ValidationError> {
    let size = PageSize {
        width: Length::new(800.0, Unit::Px),
        height: Length::new(800.0, Unit::Px),
    };
    let mut page = Page::new(PageId::new(1), String::new(), size);
    let node = Node::new(
        ElementBase::new(NODE, Placement::new(10.0, 10.0, 400.0, 400.0)),
        NodeKind::Mockup(Box::new(mockup)),
    );
    page.nodes.insert(NODE, Arc::new(node));
    page.roots = vec![NODE];
    Document::from_parts_with_assets(3, Dpi::new(96), vec![Arc::new(page)], assets)
}

// S151-05: a mockup round-trips, empty or with a design.
#[test]
fn s151_05_round_trip() {
    let mut with_art = mockup();
    with_art.surfaces[0].art = Some(FrameContent {
        asset: asset(6),
        natural: (800, 800),
    });
    for node in [mockup(), with_art] {
        let doc = document(node, table(6)).expect("valid");
        let json = doc.to_json().expect("json");
        assert!(json.contains(r#""type":"mockup""#), "{json}");
        assert_eq!(Document::from_json(json.as_bytes()).expect("loads"), doc);
    }
}

// S151-05: the ranges of the settings, the level edges and the assets are
// checked.
#[test]
fn s151_05_validation() {
    let refused = |node: MockupNode, assets: AssetTable| {
        assert_eq!(
            document(node, assets),
            Err(ValidationError::InvalidMockup { node: NODE })
        );
    };
    let mut bad = mockup();
    bad.surfaces[0].settings.zoom = 0.0;
    refused(bad, table(5));
    let mut bad = mockup();
    bad.surfaces[0].settings.strength = 1.5;
    refused(bad, table(5));
    let mut bad = mockup();
    bad.surfaces[0].quad_px[1][1] = 320.0;
    refused(bad, table(5));
    let mut bad = mockup();
    bad.surfaces[0].quad_px[2][0] = 700.0;
    refused(bad, table(5));
    let mut bad = mockup();
    bad.surfaces.clear();
    refused(bad, table(5));
    // The highlights map is not in the table.
    refused(mockup(), table(4));
    let mut bad = mockup();
    bad.surfaces[0].art = Some(FrameContent {
        asset: asset(6),
        natural: (800, 800),
    });
    refused(bad, table(5));
}

// S151-07: without a design the picture is the photo; with one it gets a
// name of its own that follows its settings.
#[test]
fn s151_07_the_shown_picture() {
    let bare = mockup();
    assert_eq!(bare.shown(), asset(1));
    let mut with_art = mockup();
    with_art.surfaces[0].art = Some(FrameContent {
        asset: asset(6),
        natural: (800, 800),
    });
    assert_ne!(with_art.shown(), asset(1));
    let mut moved = with_art.clone();
    moved.surfaces[0].settings.center = [0.4, 0.5];
    assert_ne!(moved.shown(), with_art.shown());
    with_art.surfaces[0].settings.opacity = 0.0;
    assert_eq!(with_art.shown(), asset(1));
}
