//! «Marco con desborde» (spec 162): the model.

use gafira_color::{Color, Rgba};
use gafira_doc::timeline::AssetRef;
use gafira_doc::{
    ContentHash, Fit, FrameNode, ImageNode, Placement, PopEdit, PopSide, ShapeGeometry,
};
use gafira_geom::{Point, Rect};

fn frame(at: &Placement) -> (Placement, FrameNode) {
    let image = ImageNode::new(AssetRef::new(ContentHash([7; 32])));
    let fill = Some(Color::Srgb(Rgba::new(0.0, 0.6, 0.8, 1.0)));
    FrameNode::popping(
        &image,
        (1000, 1400),
        at,
        ShapeGeometry::Ellipse,
        fill,
        ([0.1, 0.05, 0.8, 0.9], PopSide::Left),
    )
    .expect("a frame")
}

/// Where points of the photo are on the page.
fn seen(at: &Placement, frame: &FrameNode) -> Vec<Point> {
    let to = at.to_transform() * frame.content_transform(at.w, at.h).expect("a photo");
    let (w, h) = frame.content.expect("a photo").natural;
    [(0.0, 0.0), (1.0, 0.0), (0.3, 0.8)]
        .map(|(x, y)| to * Point::new(x * f64::from(w), y * f64::from(h)))
        .to_vec()
}

fn near(a: &[Point], b: &[Point]) {
    within(a, b, 1e-6);
}

fn within(a: &[Point], b: &[Point], reach: f64) {
    for (a, b) in a.iter().zip(b) {
        assert!((*a - *b).hypot() < reach, "{a:?} {b:?}");
    }
}

fn boxes() -> [Placement; 3] {
    let plain = Placement::new(50.0, 80.0, 500.0, 700.0);
    let mut turned = plain;
    turned.rotation_deg = 30.0;
    let mut mirrored = turned;
    mirrored.flip.x = true;
    [plain, turned, mirrored]
}

#[test]
fn s162_01_the_photo_stays_where_it_was() {
    for at in boxes() {
        let (to, frame) = frame(&at);
        assert!(frame.is_valid());
        assert_eq!(frame.fit, Fit::Fit);
        let corner = |x: f64, y: f64| at.to_transform() * Point::new(x * at.w, y * at.h);
        let was = [corner(0.0, 0.0), corner(1.0, 0.0), corner(0.3, 0.8)];
        near(&seen(&to, &frame), &was);
        let pop = frame.pop.as_ref().expect("it lets it out");
        assert_eq!((pop.side, pop.limit), (PopSide::Top, 0.5));
        // And back to an image, where it is.
        let back = frame.photo_placement(&to).expect("a photo");
        for (a, b) in [
            (back.x, at.x),
            (back.y, at.y),
            (back.w, at.w),
            (back.h, at.h),
        ] {
            assert!((a - b).abs() < 1e-6);
        }
        assert!((back.rotation_deg - at.rotation_deg).abs() < 1e-9);
    }
}

#[test]
fn s162_01_a_stretched_image_stays_stretched() {
    let at = Placement::new(0.0, 0.0, 900.0, 300.0);
    let (to, frame) = frame(&at);
    within(
        &seen(&to, &frame),
        &[
            Point::new(0.0, 0.0),
            Point::new(900.0, 0.0),
            Point::new(270.0, 240.0),
        ],
        0.05,
    );
}

#[test]
fn s162_04_the_frame_moves_and_turns_with_the_photo_still() {
    for at in boxes() {
        let (at, mut frame) = frame(&at);
        frame.content_rotation_deg = 12.0;
        let was = seen(&at, &frame);
        let (to, next) = frame
            .reboxed(&at, Rect::new(-40.0, 30.0, 500.0, 610.0))
            .expect("a box");
        near(&seen(&to, &next), &was);
        let (to, next) = next.turned(&to, 25.0);
        assert!((to.rotation_deg - at.rotation_deg - 25.0).abs() < 1e-9);
        near(&seen(&to, &next), &was);
        assert!(next.reboxed(&to, Rect::new(0.0, 0.0, 0.0, 5.0)).is_none());
    }
}

#[test]
fn s162_03_what_the_guide_lets_out() {
    let (_, mut frame) = frame(&boxes()[0]);
    let all = Rect::new(-100.0, -100.0, 300.0, 300.0);
    let pop = frame.pop.as_mut().expect("it lets it out");
    let mut out = |side, limit| {
        pop.side = side;
        pop.limit = limit;
        pop.released((200.0, 100.0), all)
    };
    assert_eq!(
        out(PopSide::Top, 0.5),
        Some(Rect::new(-100.0, -100.0, 300.0, 50.0))
    );
    assert_eq!(
        out(PopSide::Bottom, 0.2),
        Some(Rect::new(-100.0, 80.0, 300.0, 300.0))
    );
    assert_eq!(
        out(PopSide::Left, 0.25),
        Some(Rect::new(-100.0, -100.0, 50.0, 300.0))
    );
    assert_eq!(
        out(PopSide::Right, 0.25),
        Some(Rect::new(150.0, -100.0, 300.0, 300.0))
    );
    for side in [PopSide::Top, PopSide::Bottom, PopSide::Left, PopSide::Right] {
        assert_eq!(out(side, 0.0), None);
        assert_eq!(out(side, 1.0), Some(all));
    }
    assert_eq!(out(PopSide::None, 1.0), None);
}

#[test]
fn s162_06_the_box_it_draws_on_holds_what_is_out() {
    let (at, mut frame) = frame(&boxes()[0]);
    let own = Rect::new(0.0, 0.0, at.w, at.h);
    let drawn = frame.drawn_box(at.w, at.h);
    assert!(drawn.y0 < 0.0 && drawn.y1 == at.h, "{drawn:?}");
    frame.pop.as_mut().expect("pop").side = PopSide::None;
    assert_eq!(frame.drawn_box(at.w, at.h), own);
    frame.pop = None;
    assert_eq!(frame.drawn_box(at.w, at.h), own);
}

#[test]
fn s162_08_it_is_kept_and_old_frames_do_not_change() {
    let (_, mut frame) = frame(&boxes()[0]);
    let json = serde_json::to_string(&FrameNode::new(ShapeGeometry::Rect)).expect("json");
    assert!(!json.contains("pop"));
    let pop = frame.pop.as_mut().expect("pop");
    pop.edits.push(PopEdit {
        show: false,
        points: vec![[0.0, 0.0], [1.0, 0.0], [0.5, -0.5]],
    });
    let json = serde_json::to_string(&frame).expect("json");
    assert_eq!(
        serde_json::from_str::<FrameNode>(&json).expect("frame"),
        frame
    );
    let bad = |change: fn(&mut gafira_doc::FramePop)| {
        let mut frame = frame.clone();
        change(frame.pop.as_mut().expect("pop"));
        assert!(!frame.is_valid());
    };
    bad(|p| p.limit = 1.5);
    bad(|p| p.limit = f64::NAN);
    bad(|p| p.edits[0].points.truncate(2));
    bad(|p| p.edits[0].points[0][0] = f64::INFINITY);
}

// S162-01: of something no wider than high, the head is out of the box and the feet
// are at its foot.
#[test]
fn s162_01_the_head_is_always_out() {
    let image = ImageNode::new(AssetRef::new(ContentHash([3; 32])));
    for (w, h) in [(300, 900), (600, 900), (900, 900)] {
        let at = Placement::new(0.0, 0.0, f64::from(w), f64::from(h));
        let seen = [0.0, 0.0, 1.0, 1.0];
        let shape = ShapeGeometry::Ellipse;
        let (to, _) = FrameNode::popping(&image, (w, h), &at, shape, None, (seen, PopSide::Left))
            .expect("a frame");
        assert!(to.y >= 0.05 * at.h, "{w} × {h}: {}", to.y);
        assert!((to.y + to.h - 0.95 * at.h).abs() < 1e-6);
        assert!((to.x + to.w / 2.0 - at.w / 2.0).abs() < 1e-6);
    }
}

// S162-01: something wide leaves by the side of its head, and the shape cuts
// the other end.
#[test]
fn s162_01_something_wide_leaves_by_its_head() {
    let image = ImageNode::new(AssetRef::new(ContentHash([3; 32])));
    for head in [PopSide::Left, PopSide::Right] {
        for ((w, h), side) in [((600, 900), PopSide::Top), ((1774, 887), head)] {
            let at = Placement::new(0.0, 0.0, f64::from(w), f64::from(h));
            let seen = ([0.0, 0.0, 1.0, 1.0], head);
            let shape = ShapeGeometry::Ellipse;
            let made = FrameNode::popping(&image, (w, h), &at, shape, None, seen);
            let pop = made.expect("a frame").1.pop.expect("pop");
            assert_eq!((pop.side, pop.limit), (side, 0.5), "{w} × {h}");
        }
    }
}
