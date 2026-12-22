//! «Marco con desborde» (spec 162): what cuts the photo and what the
//! colour fills.

use gafira_doc::timeline::AssetRef;
use gafira_doc::{
    ContentHash, FrameContent, FrameNode, FramePop, PathCommand, PopEdit, PopSide, ShapeGeometry,
    ShapePath,
};
use gafira_pathops::{Affine, BezPath, coverage, pop_paths};

/// The four-pointed star of the spec.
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

fn square(x0: f64, y0: f64, x1: f64, y1: f64, back: bool) -> Vec<PathCommand> {
    let mut p = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    if back {
        p.reverse();
    }
    let mut out = vec![PathCommand::MoveTo(p[0])];
    out.extend(p[1..].iter().map(|p| PathCommand::LineTo(*p)));
    out.push(PathCommand::Close);
    out
}

/// A frame whose photo covers its box and half a box round it.
fn frame(shape: ShapeGeometry, side: PopSide, limit: f64) -> FrameNode {
    let mut frame = FrameNode::new(shape);
    frame.content = Some(FrameContent {
        asset: AssetRef::new(ContentHash([1; 32])),
        natural: (100, 100),
    });
    frame.fit = gafira_doc::Fit::Fit;
    frame.content_scale = 2.0;
    let mut pop = FramePop::new(None);
    (pop.side, pop.limit) = (side, limit);
    frame.pop = Some(Box::new(pop));
    frame
}

/// Whether the point `(u, v)` of a box of 200 × 200 is in `path`.
fn at(path: &BezPath, u: f64, v: f64) -> bool {
    let cover = coverage(path, Affine::translate((100.0, 100.0)), (400, 400));
    let px = |v: f64| (100.0 + 200.0 * v) as usize;
    cover[px(v) * 400 + px(u)] > 127
}

#[test]
fn s162_02_the_four_points_of_the_spec() {
    let paths = pop_paths(&frame(sparkle(), PopSide::Top, 0.5), (200.0, 200.0), 1.0).expect("pop");
    assert!(at(&paths.clip, 0.1, 0.1), "let out by the top");
    assert!(!at(&paths.clip, 0.1, 0.9), "cut below");
    assert!(at(&paths.clip, 0.5, 0.75), "inside of the shape");
    assert!(at(&paths.clip, -0.2, 0.2), "whiskers past the box");
    assert!(at(&paths.fill, 0.5, 0.5));
    assert!(!at(&paths.fill, 0.1, 0.1) && !at(&paths.fill, 0.1, 0.9));
}

#[test]
fn s162_03_each_side_at_none_half_and_all() {
    let shapes = || [sparkle(), ShapeGeometry::Ellipse, ShapeGeometry::Rect];
    let sides = [
        (PopSide::Top, (0.02, -0.3), (0.02, 1.3)),
        (PopSide::Bottom, (0.02, 1.3), (0.02, -0.3)),
        (PopSide::Left, (-0.3, 0.02), (1.3, 0.02)),
        (PopSide::Right, (1.3, 0.02), (-0.3, 0.02)),
    ];
    for shape in shapes() {
        for (side, on, off) in sides {
            let clip = |limit| {
                pop_paths(&frame(shape.clone(), side, limit), (200.0, 200.0), 1.0)
                    .expect("pop")
                    .clip
            };
            let (none, half, all) = (clip(0.0), clip(0.5), clip(1.0));
            for (u, v) in [on, off] {
                assert!(!at(&none, u, v), "{side:?}");
                assert!(at(&all, u, v), "{side:?}");
            }
            assert!(
                at(&half, on.0, on.1) && !at(&half, off.0, off.1),
                "{side:?}"
            );
            for path in [&none, &half, &all] {
                assert!(at(path, 0.5, 0.5));
            }
        }
    }
}

#[test]
fn s162_05_the_last_zone_wins_and_the_inside_stays() {
    let mut it = frame(ShapeGeometry::Ellipse, PopSide::None, 0.5);
    let zone = |show, y0: f64, y1: f64| PopEdit {
        show,
        points: vec![[-0.4, y0], [1.4, y0], [1.4, y1], [-0.4, y1]],
    };
    it.pop.as_mut().expect("pop").edits = vec![zone(true, -0.4, 0.4), zone(false, -0.2, 0.6)];
    let clip = pop_paths(&it, (200.0, 200.0), 1.0).expect("pop").clip;
    assert!(at(&clip, 0.0, -0.3), "shown");
    assert!(!at(&clip, 0.01, 0.1), "hidden after");
    assert!(at(&clip, 0.5, 0.3), "the inside is never hidden");
}

#[test]
fn s162_05_holes_stay_empty_until_a_zone_opens_them() {
    let mut ring = square(0.0, 0.0, 1.0, 1.0, false);
    ring.extend(square(0.3, 0.1, 0.7, 0.4, true));
    let mut it = frame(ShapeGeometry::Path(ShapePath::new(ring)), PopSide::Top, 0.5);
    let clip = pop_paths(&it, (200.0, 200.0), 1.0).expect("pop").clip;
    assert!(!at(&clip, 0.5, 0.25) && at(&clip, 0.5, -0.2) && at(&clip, 0.1, 0.8));
    it.pop.as_mut().expect("pop").edits = vec![PopEdit {
        show: true,
        points: vec![[0.2, 0.0], [0.8, 0.0], [0.8, 0.45], [0.2, 0.45]],
    }];
    let clip = pop_paths(&it, (200.0, 200.0), 1.0).expect("pop").clip;
    assert!(at(&clip, 0.5, 0.25));
}

#[test]
fn s162_02_the_colour_and_the_cut_share_one_edge() {
    // Along the shape the product of both coverages is the coverage of the
    // shape alone: the edge is softened once.
    let it = frame(sparkle(), PopSide::Top, 0.5);
    let paths = pop_paths(&it, (200.0, 200.0), 1.0).expect("pop");
    let to = Affine::translate((100.3, 100.7));
    let of = |p: &BezPath| coverage(p, to, (400, 400));
    let shape = gafira_pathops::frame_outline(&it, 200.0, 200.0);
    let (shape, clip, fill) = (of(&shape), of(&paths.clip), of(&paths.fill));
    let mut off = 0;
    for i in 0..shape.len() {
        let both = f64::from(clip[i]) * f64::from(fill[i]) / 255.0;
        off += usize::from((both - f64::from(shape[i])).abs() > 6.0);
    }
    // Only the few pixels where the guide meets the shape.
    assert!(off <= 24, "{off} pixels");
}

#[test]
fn a_frame_without_it_has_none() {
    let mut it = frame(sparkle(), PopSide::Top, 0.5);
    it.pop = None;
    assert!(pop_paths(&it, (200.0, 200.0), 1.0).is_none());
}
