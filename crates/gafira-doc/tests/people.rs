//! «Contorno de personas» (spec 125): the model, its ranges, its presets and
//! its place in the finish stack.

use gafira_doc::{
    AssetRef, ContentHash, FinishProblem, FinishStack, ImageNode, NodeKind, OutlineKind,
    PeopleOutline, PeopleStyle, StrokeMaterial,
};

fn mask() -> AssetRef {
    AssetRef::new(ContentHash([7; 32]))
}

fn outline() -> PeopleOutline {
    PeopleOutline::new(mask(), 2)
}

// S125-01: a new outline takes every person found, apart, with the chalk
// stroke the panel opens with.
#[test]
fn s125_01_a_new_outline() {
    let o = outline();
    assert_eq!(o.found, 2);
    assert_eq!(o.chosen, [1, 2]);
    assert!(!o.together);
    assert_eq!(o.strokes, PeopleStyle::Chalk.strokes());
    assert_eq!(o.problem(), None);
}

// S125-02: the people chosen are people found, once each, and there are one
// or two strokes in range.
#[test]
fn s125_02_what_is_wrong() {
    let with = |f: &dyn Fn(&mut PeopleOutline)| {
        let mut o = outline();
        f(&mut o);
        o.problem()
    };
    assert_eq!(
        with(&|o: &mut PeopleOutline| o.chosen = vec![3]),
        Some(FinishProblem::OutOfRange)
    );
    assert_eq!(
        with(&|o: &mut PeopleOutline| o.chosen = vec![0]),
        Some(FinishProblem::OutOfRange)
    );
    assert_eq!(
        with(&|o: &mut PeopleOutline| o.chosen = vec![1, 1]),
        Some(FinishProblem::OutOfRange)
    );
    assert_eq!(
        with(&|o: &mut PeopleOutline| o.found = 0),
        Some(FinishProblem::OutOfRange)
    );
    assert_eq!(
        with(&|o: &mut PeopleOutline| o.strokes.clear()),
        Some(FinishProblem::OutOfRange)
    );
    assert_eq!(
        with(&|o: &mut PeopleOutline| o.strokes =
            [PeopleStyle::Double.strokes(), PeopleStyle::Solid.strokes()].concat()),
        Some(FinishProblem::TooLarge)
    );
    assert_eq!(
        with(&|o: &mut PeopleOutline| o.strokes[0].grain = 1.0),
        Some(FinishProblem::OutOfRange)
    );
    assert_eq!(
        with(&|o: &mut PeopleOutline| o.strokes[0].line.width = f64::NAN),
        Some(FinishProblem::NotFinite)
    );
    // None chosen is a valid choice: it draws nothing.
    assert_eq!(with(&|o: &mut PeopleOutline| o.chosen.clear()), None);
}

// S125-03: the presets of the first version, and the double one is a thick
// textured pink line with a thin white one further out.
#[test]
fn s125_03_the_presets() {
    for style in PeopleStyle::ALL {
        let strokes = style.strokes();
        assert!((1..=2).contains(&strokes.len()), "{style:?}");
        let mut o = outline();
        o.strokes = strokes;
        assert_eq!(o.problem(), None, "{style:?}");
    }
    assert_eq!(PeopleStyle::Solid.strokes()[0].material, None);
    assert_eq!(
        PeopleStyle::Dotted.strokes()[0].line.kind,
        OutlineKind::Dotted
    );
    assert_eq!(
        PeopleStyle::Chalk.strokes()[0].material,
        Some(StrokeMaterial::Chalk)
    );
    let double = PeopleStyle::Double.strokes();
    assert_eq!(double.len(), 2);
    assert!(double[0].line.width > double[1].line.width);
    assert!(double[1].line.distance > double[0].line.distance + double[0].line.width);
    assert!(double[0].material.is_some());
    // Each material has a preset of its own.
    for material in StrokeMaterial::ALL {
        assert!(
            PeopleStyle::ALL
                .iter()
                .any(|s| s.strokes()[0].material == Some(material)),
            "{material:?}"
        );
    }
}

// S125-04: the stack names the mask as an asset and the textures as pixels
// of the app; it takes the outline only on an image.
#[test]
fn s125_04_in_the_stack() {
    let mut stack = FinishStack {
        people: Some(outline()),
        ..FinishStack::default()
    };
    assert!(!stack.is_empty());
    assert_eq!(stack.assets().collect::<Vec<_>>(), [mask()]);
    let pixels: Vec<AssetRef> = stack.pixels().collect();
    assert_eq!(pixels, [mask(), StrokeMaterial::Chalk.image()]);
    let image = NodeKind::Image(ImageNode::new(mask()));
    assert_eq!(stack.problem(&image), None);
    let group = NodeKind::Group(gafira_doc::GroupNode::default());
    assert_eq!(stack.problem(&group), Some(FinishProblem::UnsupportedNode));
    stack.people.as_mut().unwrap().found = 0;
    assert_eq!(stack.problem(&image), Some(FinishProblem::OutOfRange));
}

// S125-05: a stack without it writes what it wrote before; with it, it comes
// back the same.
#[test]
fn s125_05_saved_and_read() {
    let empty = serde_json::to_string(&FinishStack::default()).unwrap();
    assert!(!empty.contains("people"));
    let mut o = outline();
    o.strokes = PeopleStyle::Double.strokes();
    o.together = true;
    o.chosen = vec![2];
    let stack = FinishStack {
        people: Some(o),
        ..FinishStack::default()
    };
    let json = serde_json::to_string(&stack).unwrap();
    let back: FinishStack = serde_json::from_str(&json).unwrap();
    assert_eq!(back, stack);
    // The textures are named, not their bytes.
    assert!(json.contains("\"material\":\"crayon\""), "{json}");
}

// S125-06: the textures are distinct images with a stem each.
#[test]
fn s125_06_the_textures() {
    let mut seen = std::collections::BTreeSet::new();
    for m in StrokeMaterial::ALL {
        assert!(seen.insert(m.image()), "{m:?}");
        assert!(m.stem().starts_with("stroke_"));
    }
    assert_eq!(StrokeMaterial::ALL.len(), 8);
}

// S125-19: a stroke can be torn paper or a wool yarn; a stroke without the
// field reads as a flat one and writes nothing new.
#[test]
fn s125_19_stroke_looks() {
    use gafira_doc::StrokeLook;
    let flat = &PeopleStyle::Solid.strokes()[0];
    assert_eq!(flat.look, StrokeLook::Flat);
    let json = serde_json::to_string(flat).unwrap();
    assert!(!json.contains("look"), "{json}");
    let paper = &PeopleStyle::TornPaper.strokes()[0];
    assert_eq!(paper.look, StrokeLook::TornPaper);
    let yarn = &PeopleStyle::Yarn.strokes()[0];
    assert_eq!(yarn.look, StrokeLook::Yarn);
    let json = serde_json::to_string(yarn).unwrap();
    assert!(json.contains("\"look\":\"yarn\""), "{json}");
    let back: gafira_doc::PeopleStroke = serde_json::from_str(&json).unwrap();
    assert_eq!(&back, yarn);
    // Torn paper and yarn are wide enough to read as what they are.
    assert!(paper.line.width >= 12.0 && yarn.line.width >= 12.0);
    assert_eq!(
        PeopleStyle::of(&PeopleStyle::Yarn.strokes()),
        Some(PeopleStyle::Yarn)
    );
}

// S125-23: a yarn stroke draws with the photo of a yarn that comes with the
// app: the stack names it among its pixels, not among its assets.
#[test]
fn s125_23_the_yarn_image() {
    use gafira_doc::StrokeLook;
    let yarn = StrokeLook::Yarn.image().expect("an image");
    assert_eq!(StrokeLook::Flat.image(), None);
    assert_eq!(StrokeLook::TornPaper.image(), None);
    let mut o = outline();
    o.strokes = PeopleStyle::Yarn.strokes();
    let stack = FinishStack {
        people: Some(o),
        ..FinishStack::default()
    };
    assert_eq!(stack.assets().collect::<Vec<_>>(), [mask()]);
    assert_eq!(stack.pixels().collect::<Vec<_>>(), [mask(), yarn]);
}
