//! The two skews of an element (spec 157).

use gafira_doc::Placement;

// S157-01: a box without the vertical skew keeps its bytes, and one written
// before it reads the same.
#[test]
fn s157_01_the_vertical_skew_is_additive() {
    let mut p = Placement::new(1.0, 2.0, 30.0, 40.0);
    let json = serde_json::to_string(&p).expect("writes");
    assert!(!json.contains("skew_y"), "{json}");
    assert_eq!(serde_json::from_str::<Placement>(&json).expect("reads"), p);
    p.skew_y = -20.0;
    let json = serde_json::to_string(&p).expect("writes");
    assert_eq!(serde_json::from_str::<Placement>(&json).expect("reads"), p);
}

// S157-02: no pair of skews flattens the box, and its centre stays.
#[test]
fn s157_02_skews_keep_the_centre_and_the_area() {
    for a in [-60.0, -45.0, 0.0, 45.0, 60.0] {
        for b in [-60.0, -45.0, 0.0, 45.0, 60.0] {
            let mut p = Placement::new(10.0, 20.0, 100.0, 60.0);
            (p.skew, p.skew_y, p.rotation_deg) = (a, b, 25.0);
            let t = p.to_transform();
            assert!((t.determinant() - 1.0).abs() < 1e-9, "{a} {b}");
            let c = t * gafira_geom::Point::new(50.0, 30.0);
            assert!((c.x - 60.0).abs() < 1e-9 && (c.y - 50.0).abs() < 1e-9);
        }
    }
    // A vertical skew alone leaves the sides upright and slants the top.
    let mut p = Placement::new(0.0, 0.0, 100.0, 60.0);
    p.skew_y = 45.0;
    let t = p.to_transform();
    let at = |x, y| t * gafira_geom::Point::new(x, y);
    assert!((at(0.0, 0.0).x - at(0.0, 60.0).x).abs() < 1e-9);
    assert!((at(100.0, 0.0).y - at(0.0, 0.0).y - 100.0).abs() < 1e-9);
}
