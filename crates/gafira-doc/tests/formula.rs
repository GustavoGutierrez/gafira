//! The equation of a shape (spec 166).

use std::sync::Arc;

use gafira_doc::{
    Document, Dpi, ElementBase, Formula, FormulaStyle, Node, NodeId, NodeKind, Page, PageId,
    PageSize, Placement, ShapeGeometry, ShapeNode, ValidationError,
};
use gafira_geom::{Length, Unit};

const NODE: NodeId = NodeId::new(2);

fn document(formula: Option<Formula>) -> Result<Document, ValidationError> {
    let px = |v| Length::new(v, Unit::Px);
    let size = PageSize {
        width: px(600.0),
        height: px(600.0),
    };
    let mut page = Page::new(PageId::new(1), String::new(), size);
    let mut shape = ShapeNode::new(ShapeGeometry::Rect);
    shape.formula = formula.map(Box::new);
    let base = ElementBase::new(NODE, Placement::new(10.0, 10.0, 200.0, 80.0));
    page.nodes
        .insert(NODE, Arc::new(Node::new(base, NodeKind::Shape(shape))));
    page.roots = vec![NODE];
    Document::from_parts(3, Dpi::new(96), vec![Arc::new(page)])
}

// S166-02: an equation is saved with its source and its look; a shape that
// is none writes nothing of it, and one that says nothing is refused.
#[test]
fn s166_02_round_trip() {
    let formula = Formula {
        source: r"E=mc^2".to_owned(),
        style: FormulaStyle::Sans,
        boxed: true,
    };
    let made = document(Some(formula.clone())).expect("valid");
    let json = made.to_json().expect("json");
    assert_eq!(Document::from_json(json.as_ref()).expect("reads"), made);
    let plain = document(None).expect("valid");
    assert!(!plain.to_json().expect("json").contains("formula"));
    for source in [" ".to_owned(), "x".repeat(Formula::MAX_SOURCE + 1)] {
        let wrong = Formula {
            source,
            ..formula.clone()
        };
        assert_eq!(
            document(Some(wrong)),
            Err(ValidationError::InvalidFormula { node: NODE })
        );
    }
}
