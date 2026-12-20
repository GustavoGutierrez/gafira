//! Spec 145: a design split over several sheets. The whole design is scaled
//! once; each sheet shows a window of it. Lengths in micrometres.

use gafira_geom::poster::{
    A4, LETTER, Margins, PosterError, PosterOptions, SizeMode, effective_ppi, plan, um_to_points,
};
use proptest::prelude::*;

const MM: i64 = 1000;

fn options(paper: gafira_geom::poster::SizeUm, size: SizeMode) -> PosterOptions {
    PosterOptions {
        paper,
        margins: Margins::all(5 * MM),
        guides: 0,
        overlap: 5 * MM,
        size,
    }
}

// S145-01: the 60 × 45 cm example on Letter portrait gives 3 × 2 sheets with
// the windows of its table; landscape gives 3 × 3.
#[test]
fn s145_01_example_on_letter() {
    let p = plan(
        (4000.0, 3000.0),
        &options(LETTER, SizeMode::Width(600 * MM)),
    )
    .unwrap();
    assert_eq!((p.columns, p.rows, p.tiles.len()), (3, 2, 6));
    assert_eq!((p.poster.w, p.poster.h), (600 * MM, 450 * MM));
    let windows: Vec<(i64, i64, i64, i64)> = p
        .tiles
        .iter()
        .map(|t| (t.poster.x, t.poster.y, t.poster.w, t.poster.h))
        .collect();
    assert_eq!(
        windows,
        [
            (0, 0, 205_900, 269_400),
            (200_900, 0, 205_900, 269_400),
            (401_800, 0, 198_200, 269_400),
            (0, 264_400, 205_900, 185_600),
            (200_900, 264_400, 205_900, 185_600),
            (401_800, 264_400, 198_200, 185_600),
        ]
    );
    let last = &p.tiles[5];
    assert_eq!((last.row, last.col, last.page), (1, 2, 6));
    // The window sits at the margins of its sheet, at its real size.
    assert_eq!(
        (last.paper.x, last.paper.y, last.paper.w, last.paper.h),
        (5 * MM, 5 * MM, 198_200, 185_600)
    );
    let land = plan(
        (4000.0, 3000.0),
        &options(LETTER.landscape(), SizeMode::Width(600 * MM)),
    )
    .unwrap();
    assert_eq!((land.columns, land.rows), (3, 3));
}

// S145-01: three sheets wide instead of 60 cm.
#[test]
fn s145_01_three_sheets_wide() {
    let p = plan((4000.0, 3000.0), &options(LETTER, SizeMode::Columns(3))).unwrap();
    assert_eq!(p.columns, 3);
    assert_eq!((p.poster.w, p.poster.h), (607_700, 455_775));
    assert_eq!(p.rows, 2);
}

// S145-02: no sheet more at the exact limit, one more a micrometre past it.
#[test]
fn s145_02_the_exact_limit() {
    let at = |w| plan((4000.0, 3000.0), &options(LETTER, SizeMode::Width(w))).unwrap();
    assert_eq!(at(607_700).columns, 3);
    assert_eq!(at(607_701).columns, 4);
}

// S145-03: A4 portrait, 5 mm margins, no guides nor overlap, 400 × 574 mm.
#[test]
fn s145_03_a4_without_overlap() {
    let mut o = options(A4, SizeMode::Width(400 * MM));
    o.overlap = 0;
    let p = plan((400.0, 574.0), &o).unwrap();
    assert_eq!((p.columns, p.rows), (2, 2));
    assert!(
        p.tiles
            .iter()
            .all(|t| (t.poster.w, t.poster.h) == (200 * MM, 287 * MM))
    );
}

// S145-04: a design smaller than a sheet, by its size: one sheet, not
// enlarged.
#[test]
fn s145_04_one_sheet_at_its_size() {
    let p = plan((100.0, 50.0), &options(LETTER, SizeMode::Width(100 * MM))).unwrap();
    assert_eq!(p.tiles.len(), 1);
    assert_eq!((p.poster.w, p.poster.h), (100 * MM, 50 * MM));
    assert_eq!(
        (p.tiles[0].paper.w, p.tiles[0].paper.h),
        (100 * MM, 50 * MM)
    );
}

// S145-05: marks take 4 mm a side: the example needs eight sheets; without
// them six again.
#[test]
fn s145_05_marks_need_more_sheets() {
    let mut o = options(LETTER, SizeMode::Width(600 * MM));
    o.guides = 4 * MM;
    let p = plan((4000.0, 3000.0), &o).unwrap();
    assert_eq!((p.columns, p.rows, p.tiles.len()), (4, 2, 8));
    assert_eq!(p.tiles[0].paper.x, 9 * MM);
    o.guides = 0;
    assert_eq!(plan((4000.0, 3000.0), &o).unwrap().tiles.len(), 6);
}

// S145-01: by height.
#[test]
fn s145_01_by_height() {
    let p = plan(
        (4000.0, 3000.0),
        &options(LETTER, SizeMode::Height(450 * MM)),
    )
    .unwrap();
    assert_eq!((p.poster.w, p.poster.h), (600 * MM, 450 * MM));
}

// S145-11: each wrong value is named.
#[test]
fn s145_11_wrong_values() {
    let good = options(LETTER, SizeMode::Width(600 * MM));
    let mut o = good.clone();
    o.overlap = 205_900;
    assert_eq!(plan((4.0, 3.0), &o), Err(PosterError::Overlap));
    let mut o = good.clone();
    o.overlap = -1;
    assert_eq!(plan((4.0, 3.0), &o), Err(PosterError::Overlap));
    let mut o = good.clone();
    o.margins.left = -1;
    assert_eq!(plan((4.0, 3.0), &o), Err(PosterError::Margins));
    let mut o = good.clone();
    o.margins = Margins::all(110 * MM);
    assert_eq!(plan((4.0, 3.0), &o), Err(PosterError::NoRoom));
    let mut o = good.clone();
    o.guides = -1;
    assert_eq!(plan((4.0, 3.0), &o), Err(PosterError::Guides));
    assert_eq!(plan((0.0, 3.0), &good), Err(PosterError::Source));
    assert_eq!(plan((f64::NAN, 3.0), &good), Err(PosterError::Source));
    let mut o = good.clone();
    o.size = SizeMode::Width(0);
    assert_eq!(plan((4.0, 3.0), &o), Err(PosterError::Size));
    o.size = SizeMode::Columns(0);
    assert_eq!(plan((4.0, 3.0), &o), Err(PosterError::Size));
    o.size = SizeMode::Width(100_000 * MM);
    assert_eq!(plan((4.0, 3.0), &o), Err(PosterError::TooManySheets));
}

// S145-01: millimetres to PDF points; Letter portrait is 612 × 792 pt.
#[test]
fn s145_01_points() {
    assert!((um_to_points(LETTER.w) - 612.0).abs() < 1e-9);
    assert!((um_to_points(LETTER.h) - 792.0).abs() < 1e-9);
}

// S145: the effective resolution of the example is 169.3 ppi.
#[test]
fn s145_quality() {
    let p = plan(
        (4000.0, 3000.0),
        &options(LETTER, SizeMode::Width(600 * MM)),
    )
    .unwrap();
    let ppi = effective_ppi((4000, 3000), p.poster);
    assert!((ppi - 169.33).abs() < 0.01, "{ppi}");
}

proptest! {
    // The windows cover the poster exactly, each sits inside it and on its
    // sheet, and neighbours share the overlap on their axis.
    #[test]
    fn s145_windows_cover_the_poster(
        a in 1.0..5000.0_f64,
        b in 1.0..5000.0_f64,
        width_mm in 50_i64..2000,
        margin in 0_i64..20,
        overlap in 0_i64..15,
        landscape in any::<bool>(),
        a4 in any::<bool>(),
    ) {
        let paper = if a4 { A4 } else { LETTER };
        let paper = if landscape { paper.landscape() } else { paper };
        let o = PosterOptions {
            paper,
            margins: Margins::all(margin * MM),
            guides: 0,
            overlap: overlap * MM,
            size: SizeMode::Width(width_mm * MM),
        };
        let Ok(p) = plan((a, b), &o) else {
            return Ok(());
        };
        prop_assert_eq!(p.tiles.len() as u32, p.columns * p.rows);
        let w = paper.w - 2 * margin * MM;
        let h = paper.h - 2 * margin * MM;
        for t in &p.tiles {
            prop_assert!(t.poster.w > 0 && t.poster.h > 0);
            prop_assert!(t.poster.x + t.poster.w <= p.poster.w);
            prop_assert!(t.poster.y + t.poster.h <= p.poster.h);
            prop_assert!(t.poster.w <= w && t.poster.h <= h);
            prop_assert_eq!((t.paper.w, t.paper.h), (t.poster.w, t.poster.h));
            prop_assert!(t.paper.x + t.paper.w <= paper.w && t.paper.y + t.paper.h <= paper.h);
        }
        // The last column and row reach the edge of the poster.
        let last = p.tiles.last().unwrap();
        prop_assert_eq!(last.poster.x + last.poster.w, p.poster.w);
        prop_assert_eq!(last.poster.y + last.poster.h, p.poster.h);
        // Neighbours share the overlap.
        for t in &p.tiles {
            if t.col + 1 < p.columns {
                let right = &p.tiles[(t.row * p.columns + t.col + 1) as usize];
                prop_assert_eq!(t.poster.x + t.poster.w - right.poster.x, overlap * MM);
            }
            if t.row + 1 < p.rows {
                let below = &p.tiles[((t.row + 1) * p.columns + t.col) as usize];
                prop_assert_eq!(t.poster.y + t.poster.h - below.poster.y, overlap * MM);
            }
        }
    }
}
