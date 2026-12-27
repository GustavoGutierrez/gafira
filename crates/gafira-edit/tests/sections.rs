//! S177-14: the sections of a page through the history: one step each.

use std::sync::Arc;
use std::time::Duration;

use gafira_doc::flow::divided;
use gafira_doc::msg::MessageKey;
use gafira_doc::{
    Document, Dpi, ElementBase, Node, NodeId, NodeKind, Page, PageId, PageSize, Placement,
    ShapeGeometry, ShapeNode,
};
use gafira_edit::{
    Command, DuplicatePage, EditSections, History, Property, RemoveNodes, SectionEdit, SetProperty,
    Transaction,
};
use gafira_geom::{Length, Unit};

const PAGE: PageId = PageId::new(1);

/// 300, 400 and 200 px, with a box 250 px tall at 50 px in the first two and
/// one of 100 px in the last.
fn history(budget: usize) -> History {
    let px = |v| Length::new(v, Unit::Px);
    let (width, height) = (px(800.0), px(900.0));
    let mut page = Page::new(PAGE, String::new(), PageSize { width, height });
    for (id, y, h) in [(2, 50.0, 250.0), (3, 350.0, 250.0), (4, 750.0, 100.0)] {
        let id = NodeId::new(id);
        let base = ElementBase::new(id, Placement::new(10.0, y, 100.0, h));
        let shape = NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect));
        page.nodes.insert(id, Arc::new(Node::new(base, shape)));
        page.roots.push(id);
    }
    let flow = divided(&page, &[300.0, 700.0], &|i| i.to_string(), Dpi::DEFAULT);
    let document = Document::from_parts(10, Dpi::DEFAULT, vec![Arc::new(page)]).expect("valid");
    let mut history = History::with_budget(document, budget).expect("valid");
    run(&mut history, SectionEdit::Set(Some(flow)));
    history
}

fn go(history: &mut History, command: impl Command) {
    // Far apart, so no two merge.
    let at = Duration::from_secs(history.len() as u64 * 10);
    history.execute(Box::new(command), at).expect("applies");
}

fn run(history: &mut History, edit: SectionEdit) {
    go(history, EditSections::new(PAGE, edit));
}

fn page(history: &History) -> &Page {
    history.document().page(PAGE).expect("the page")
}

/// The tops of the sections and the height of the page.
fn tops(page: &Page) -> (Vec<f64>, f64) {
    let flow = page.flow.as_ref().expect("sections");
    let tops = flow.sections.iter().map(|s| s.top).collect();
    (tops, page.size.height.value())
}

fn grow(id: u64, h: f64, y: f64) -> SetProperty {
    let placement = Placement::new(10.0, y, 100.0, h);
    SetProperty::new(
        PAGE,
        vec![NodeId::new(id)],
        Property::Placement(placement),
        None,
    )
}

#[test]
fn s177_14_growing_is_one_step_and_undoes_whole() {
    // With no room for snapshots, the old steps revert their commands.
    for budget in [usize::MAX, 0] {
        let mut history = history(budget);
        let before = history.document().clone();
        go(&mut history, grow(2, 300.0, 50.0));
        assert_eq!(tops(page(&history)), (vec![0.0, 350.0, 750.0], 950.0));
        assert_eq!(
            page(&history)
                .node(NodeId::new(4))
                .expect("it")
                .base
                .placement
                .y,
            800.0
        );
        go(&mut history, grow(4, 150.0, 800.0));
        let after = history.document().clone();
        history.undo().expect("undoes");
        history.undo().expect("undoes");
        assert_eq!(**history.document(), *before);
        assert_eq!(tops(page(&history)), (vec![0.0, 300.0, 700.0], 900.0));
        history.redo().expect("redoes");
        history.redo().expect("redoes");
        assert_eq!(**history.document(), *after);
    }
}

#[test]
fn s177_14_sections_are_copied_moved_and_removed_with_all_they_hold() {
    let mut history = history(usize::MAX);
    let before = history.document().clone();
    run(&mut history, SectionEdit::Duplicate(0));
    assert_eq!(
        tops(page(&history)),
        (vec![0.0, 300.0, 600.0, 1000.0], 1200.0)
    );
    let flow = page(&history).flow.clone().expect("sections");
    let copy = flow.sections[1].nodes[0];
    assert_ne!(copy, NodeId::new(2));
    assert_eq!(
        page(&history).node(copy).expect("it").base.placement.y,
        350.0
    );
    // The last one goes first.
    run(&mut history, SectionEdit::Move(3, 0));
    assert_eq!(
        tops(page(&history)),
        (vec![0.0, 200.0, 500.0, 800.0], 1200.0)
    );
    assert_eq!(
        page(&history)
            .node(NodeId::new(4))
            .expect("it")
            .base
            .placement
            .y,
        50.0
    );
    run(&mut history, SectionEdit::Remove(1));
    assert!(page(&history).node(NodeId::new(2)).is_none());
    assert_eq!(tops(page(&history)), (vec![0.0, 200.0, 500.0], 900.0));
    for _ in 0..3 {
        history.undo().expect("undoes");
    }
    assert_eq!(**history.document(), *before);
}

// An object taken away inside a larger step, and a copy of the page whose
// sections hold the copies.
#[test]
fn s177_14_any_edit_keeps_the_sections_right() {
    let mut history = history(usize::MAX);
    let steps: Vec<Box<dyn Command>> = vec![
        Box::new(grow(2, 400.0, 50.0)),
        Box::new(RemoveNodes::new(PAGE, vec![NodeId::new(3)])),
    ];
    go(
        &mut history,
        Transaction::new(MessageKey("edit.set_sections"), steps),
    );
    assert_eq!(tops(page(&history)), (vec![0.0, 450.0, 850.0], 1050.0));
    go(&mut history, DuplicatePage::new(PAGE));
    let copy = &history.document().pages()[1];
    let flow = copy.flow.as_ref().expect("sections");
    let held: Vec<NodeId> = flow.sections.iter().flat_map(|s| s.nodes.clone()).collect();
    assert_eq!(held, copy.roots);
    assert!(held.iter().all(|id| page(&history).node(*id).is_none()));
}

#[test]
fn s177_14_a_background_is_as_large_as_its_section() {
    let mut history = history(usize::MAX);
    let color = gafira_color::Color::Srgb(gafira_color::Rgba::new(1.0, 0.0, 0.0, 1.0));
    run(&mut history, SectionEdit::Ground(1, Some(color)));
    let ground = |history: &History| {
        let page = page(history);
        let id = page
            .flow
            .as_ref()
            .and_then(|f| f.sections[1].ground)
            .expect("one");
        assert_eq!(page.roots[0], id, "under the rest");
        page.node(id).expect("it").base.placement
    };
    assert_eq!(ground(&history), Placement::new(0.0, 300.0, 800.0, 400.0));
    go(&mut history, grow(2, 300.0, 50.0));
    assert_eq!(ground(&history), Placement::new(0.0, 350.0, 800.0, 400.0));
}
