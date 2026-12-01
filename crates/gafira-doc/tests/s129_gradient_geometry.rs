//! Gradients placed by hand (spec 129): an axis between two points and an
//! ellipse with its own centre, radii and turn, in the element's unit box.

use gafira_color::{Color, Rgba};
use gafira_doc::{Gradient, GradientKind, GradientProblem, GradientStop};

fn stop(offset: f32, r: f32, a: f32) -> GradientStop {
    GradientStop {
        offset,
        color: Color::Srgb(Rgba::new(r, 0.0, 0.0, a)),
    }
}

fn of(kind: GradientKind) -> Gradient {
    Gradient {
        kind,
        stops: vec![stop(0.0, 0.0, 1.0), stop(1.0, 1.0, 1.0)],
    }
}

#[test]
fn s129_01_an_axis_runs_from_its_start_to_its_end() {
    let g = of(GradientKind::Axis {
        from: [0.25, 0.5],
        to: [0.75, 0.5],
    });
    // A 200 × 100 box: the axis runs from x = 50 to x = 150.
    assert!((g.position(50.0, 10.0, 200.0, 100.0)).abs() < 1e-9);
    assert!((g.position(100.0, 90.0, 200.0, 100.0) - 0.5).abs() < 1e-9);
    assert!((g.position(150.0, 0.0, 200.0, 100.0) - 1.0).abs() < 1e-9);
    // Past its ends the end colours hold.
    assert_eq!(g.position(0.0, 0.0, 200.0, 100.0), 0.0);
    assert_eq!(g.position(200.0, 0.0, 200.0, 100.0), 1.0);
    // A diagonal axis projects across.
    let d = of(GradientKind::Axis {
        from: [0.0, 0.0],
        to: [1.0, 1.0],
    });
    assert!((d.position(100.0, 0.0, 100.0, 100.0) - 0.5).abs() < 1e-9);
}

#[test]
fn s129_01_an_ellipse_has_its_own_centre_radii_and_turn() {
    let g = of(GradientKind::Ellipse {
        center: [0.5, 0.5],
        radii: [0.25, 0.25],
        angle_deg: 0.0,
    });
    // 200 × 100 box: centre (100, 50), radii 50 × 25 px.
    assert_eq!(g.position(100.0, 50.0, 200.0, 100.0), 0.0);
    assert!((g.position(150.0, 50.0, 200.0, 100.0) - 1.0).abs() < 1e-9);
    assert!((g.position(100.0, 62.5, 200.0, 100.0) - 0.5).abs() < 1e-9);
    // Turned a quarter, the long radius runs down.
    let turned = of(GradientKind::Ellipse {
        center: [0.5, 0.5],
        radii: [0.25, 0.25],
        angle_deg: 90.0,
    });
    assert!((turned.position(100.0, 100.0, 200.0, 100.0) - 1.0).abs() < 1e-9);
    assert!((turned.position(125.0, 50.0, 200.0, 100.0) - 1.0).abs() < 1e-9);
}

#[test]
fn s129_01_degenerate_geometry_shows_the_last_colour() {
    let axis = of(GradientKind::Axis {
        from: [0.5, 0.5],
        to: [0.5, 0.5],
    });
    assert_eq!(axis.position(10.0, 10.0, 100.0, 100.0), 1.0);
    let flat = of(GradientKind::Ellipse {
        center: [0.5, 0.5],
        radii: [0.0, 0.3],
        angle_deg: 0.0,
    });
    assert_eq!(flat.position(10.0, 10.0, 100.0, 100.0), 1.0);
}

#[test]
fn s129_01_new_kinds_round_trip_and_old_ones_still_read() {
    for kind in [
        GradientKind::Axis {
            from: [0.1, 0.2],
            to: [0.9, 0.8],
        },
        GradientKind::Ellipse {
            center: [0.3, 0.4],
            radii: [0.5, 0.2],
            angle_deg: 30.0,
        },
    ] {
        let g = of(kind);
        let json = serde_json::to_string(&g).expect("writes");
        assert_eq!(serde_json::from_str::<Gradient>(&json).expect("reads"), g);
    }
    // A radial of spec 063 keeps its bytes: just the word.
    let json = serde_json::to_string(&of(GradientKind::Radial)).expect("writes");
    assert!(json.contains("\"kind\":\"radial\""), "{json}");
    let old: Gradient = serde_json::from_str(&json).expect("reads");
    assert_eq!(old.kind, GradientKind::Radial);
}

#[test]
fn s129_01_a_point_that_is_not_finite_is_refused() {
    let bad = of(GradientKind::Axis {
        from: [f64::NAN, 0.0],
        to: [1.0, 0.0],
    });
    assert_eq!(bad.problem(), Some(GradientProblem::NotFinite));
    let bad = of(GradientKind::Ellipse {
        center: [0.5, 0.5],
        radii: [-0.1, 0.2],
        angle_deg: 0.0,
    });
    assert_eq!(bad.problem(), Some(GradientProblem::NotFinite));
}
