//! Spec 171: the letters of a text along a path.

use gafira_geom::Size;
use gafira_pathops::{BezPath, PathWalk};
use gafira_testkit::fonts;
use gafira_text::{OnPath, TextAlign, TextLayout, TextStyle, layout_box, path_layout};

const INTER: &[&[u8]] = &[fonts::INTER.bytes];

fn lay(text: &str) -> TextLayout {
    let room = Size::new(1.0e6, 1.0e6);
    layout_box(text, INTER, &TextStyle::default(), 96.0, room).expect("laid out")
}

fn walk(points: &[(f64, f64)]) -> PathWalk {
    let mut path = BezPath::new();
    path.move_to(points[0]);
    for p in &points[1..] {
        path.line_to(*p);
    }
    PathWalk::new(&path).expect("a walk")
}

fn on(align: TextAlign) -> OnPath {
    OnPath {
        align,
        shift: 0.0,
        lift: 0.0,
    }
}

fn wide(layout: &TextLayout) -> f64 {
    let line = &layout.lines[0];
    line.clusters.iter().map(|c| f64::from(c.advance)).sum()
}

#[test]
fn s171_04_on_a_straight_line_the_letters_are_as_written() {
    let layout = lay("Hola");
    let made = path_layout(
        &layout,
        &walk(&[(10.0, 50.0), (500.0, 50.0)]),
        on(TextAlign::Left),
    );
    let made = made.expect("placed");
    for (placed, c) in made[0].clusters.iter().zip(&layout.lines[0].clusters) {
        let centre = f64::from(c.x) + f64::from(c.advance) / 2.0;
        assert!((placed.x - 10.0 - centre).abs() < 0.01, "{placed:?}");
        assert!((placed.y - 50.0).abs() < 1e-9 && placed.rotation.abs() < 1e-9);
    }
}

#[test]
fn s171_04_letters_turn_and_the_lift_is_across() {
    // Down the page: the letters turn a quarter and stand to the right.
    let lifted = OnPath {
        lift: 7.0,
        shift: 20.0,
        ..on(TextAlign::Left)
    };
    let made = path_layout(&lay("Hola"), &walk(&[(0.0, 0.0), (0.0, 500.0)]), lifted);
    let first = &made.expect("placed")[0].clusters[0];
    assert!((first.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    assert!((first.x - 7.0).abs() < 1e-9 && first.y > 20.0, "{first:?}");
}

#[test]
fn s171_06_the_alignment_says_which_part_of_the_path() {
    let layout = lay("Hola");
    let long = 500.0;
    let path = walk(&[(0.0, 0.0), (long, 0.0)]);
    let ends = |align| {
        let made = path_layout(&layout, &path, on(align)).expect("placed");
        let all = &made[0].clusters;
        let half = |k: usize| f64::from(layout.lines[0].clusters[k].advance) / 2.0;
        let last = all.len() - 1;
        (all[0].x - half(0), all[last].x + half(last))
    };
    let near = |(a, b): (f64, f64), (c, d): (f64, f64)| {
        assert!(
            (a - c).abs() < 0.01 && (b - d).abs() < 0.01,
            "{a} {b}, {c} {d}"
        );
    };
    let own = wide(&layout);
    near(ends(TextAlign::Left), (0.0, own));
    near(
        ends(TextAlign::Center),
        ((long - own) / 2.0, (long + own) / 2.0),
    );
    near(ends(TextAlign::Right), (long - own, long));
    near(ends(TextAlign::Justify), (0.0, long));
}

#[test]
fn s171_05_what_does_not_fit_goes_on_straight() {
    let layout = lay("Una frase larga");
    let made = path_layout(
        &layout,
        &walk(&[(0.0, 0.0), (20.0, 0.0)]),
        on(TextAlign::Left),
    );
    let made = made.expect("placed");
    let xs: Vec<f64> = made[0].clusters.iter().map(|c| c.x).collect();
    assert!(xs.windows(2).all(|w| w[1] > w[0]), "{xs:?}");
    assert!(*xs.last().expect("letters") > 20.0);
}

#[test]
fn s171_04_other_lines_go_under_the_first() {
    let layout = lay("Uno\nDos");
    let made = path_layout(
        &layout,
        &walk(&[(0.0, 80.0), (500.0, 80.0)]),
        on(TextAlign::Center),
    );
    let made = made.expect("placed");
    let apart = f64::from(layout.lines[1].baseline - layout.lines[0].baseline);
    assert!((made[1].clusters[0].y - 80.0 - apart).abs() < 1e-6);
    assert!(
        path_layout(
            &layout,
            &walk(&[(0.0, 0.0), (9.0, 0.0)]),
            OnPath {
                shift: f64::NAN,
                ..on(TextAlign::Left)
            }
        )
        .is_err()
    );
}
