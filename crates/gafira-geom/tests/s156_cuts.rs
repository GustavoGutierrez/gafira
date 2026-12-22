//! Spec 156: a page cut into pieces along its guides.

use gafira_geom::cuts::{PixelBounds, bounds, pieces, pixel_bounds};
use proptest::prelude::*;

const FIVE: [f64; 5] = [1080.0, 2160.0, 3240.0, 4320.0, 5400.0];

// S156-01: the acceptance example, 6 pieces and 12 with a horizontal guide.
#[test]
fn s156_01_the_example_gives_six_and_twelve_pieces() {
    let six = pieces((6480.0, 1920.0), &FIVE, &[]);
    assert_eq!(six.len(), 6);
    assert!(
        six.iter()
            .all(|p| (p.width(), p.height()) == (1080.0, 1920.0))
    );
    let twelve = pieces((6480.0, 1920.0), &FIVE, &[960.0]);
    assert_eq!(twelve.len(), 12);
    // Left to right, then top to bottom.
    assert_eq!((twelve[1].x0, twelve[1].y0), (1080.0, 0.0));
    assert_eq!((twelve[6].x0, twelve[6].y0), (0.0, 960.0));
}

// S156-02: repeated, outer, edge and broken guides cut nothing; order is free.
#[test]
fn s156_02_only_inner_guides_cut() {
    let cuts = [
        50.0,
        20.0,
        50.0,
        50.0 + 1e-9,
        0.0,
        100.0,
        -5.0,
        130.0,
        f64::NAN,
    ];
    assert_eq!(bounds(100.0, &cuts), vec![0.0, 20.0, 50.0, 100.0]);
    assert_eq!(pieces((100.0, 100.0), &[], &[]).len(), 1);
    assert!(pieces((0.0, 100.0), &[], &[]).is_empty());
}

// S156-03: a limit is rounded the same way for the two pieces that share it.
#[test]
fn s156_03_neighbours_share_their_rounded_limit() {
    let cut = pieces((100.0, 10.0), &[33.4], &[]);
    let full = (150, 15);
    let left = pixel_bounds(cut[0], 1.5, full).expect("left");
    let right = pixel_bounds(cut[1], 1.5, full).expect("right");
    assert_eq!(
        left,
        PixelBounds {
            x0: 0,
            y0: 0,
            x1: 50,
            y1: 15
        }
    );
    assert_eq!(
        right,
        PixelBounds {
            x0: 50,
            y0: 0,
            x1: 150,
            y1: 15
        }
    );
    // A piece thinner than a pixel has no pixels, it is not widened.
    let thin = pieces((100.0, 10.0), &[33.1, 33.2], &[]);
    assert_eq!(pixel_bounds(thin[1], 1.0, (100, 10)), None);
}

proptest! {
    // S156-03: the pieces cover every pixel of the page exactly once.
    #[test]
    fn s156_03_pieces_tile_the_page(
        w in 40.0_f64..400.0, h in 40.0_f64..400.0, scale in 0.5_f64..4.0,
        xs in prop::collection::vec(-20.0_f64..420.0, 0..6),
        ys in prop::collection::vec(-20.0_f64..420.0, 0..6),
    ) {
        let full = ((w * scale).round() as u32, (h * scale).round() as u32);
        let mut area = 0_u64;
        for piece in pieces((w, h), &xs, &ys) {
            if let Some(b) = pixel_bounds(piece, scale, full) {
                prop_assert!(b.x1 <= full.0 && b.y1 <= full.1);
                area += u64::from(b.width()) * u64::from(b.height());
            }
        }
        prop_assert_eq!(area, u64::from(full.0) * u64::from(full.1));
    }
}
