//! Finishes through the history (spec 117): one gesture, one undo step.

use std::sync::Arc;
use std::time::Duration;

use gafira_doc::msg::MessageKey;
use gafira_doc::{
    Document, Dpi, ElementBase, FinishStack, GroupNode, Node, NodeId, NodeKind, Page, PageId,
    PageSize, Placement, ReliefFinish, ShadowFinish, ShapeGeometry, ShapeNode,
};
use gafira_edit::{Command, CommandError, History, Property, SetProperty, Transaction};
use gafira_geom::{Length, Unit};

const PAGE: PageId = PageId::new(1);
const SHAPES: [NodeId; 3] = [NodeId::new(2), NodeId::new(3), NodeId::new(4)];
const GROUP: NodeId = NodeId::new(5);

fn document() -> Document {
    let size = PageSize {
        width: Length::new(200.0, Unit::Px),
        height: Length::new(200.0, Unit::Px),
    };
    let mut page = Page::new(PAGE, String::new(), size);
    for (i, id) in SHAPES.iter().enumerate() {
        let at = Placement::new(10.0 + 50.0 * i as f64, 10.0, 40.0, 40.0);
        let node = Node::new(
            ElementBase::new(*id, at),
            NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect)),
        );
        page.nodes.insert(*id, Arc::new(node));
    }
    let group = Node::new(
        ElementBase::new(GROUP, Placement::new(0.0, 100.0, 10.0, 10.0)),
        NodeKind::Group(GroupNode::default()),
    );
    page.nodes.insert(GROUP, Arc::new(group));
    page.roots = vec![SHAPES[0], SHAPES[1], SHAPES[2], GROUP];
    Document::from_parts(6, Dpi::new(96), vec![Arc::new(page)]).expect("valid")
}

fn finish_of(history: &History, node: NodeId) -> FinishStack {
    history
        .document()
        .page(PAGE)
        .and_then(|p| p.node(node))
        .expect("node")
        .base
        .finish
        .clone()
}

fn with_relief(width: f64) -> FinishStack {
    FinishStack {
        relief: Some(ReliefFinish {
            width,
            ..ReliefFinish::default()
        }),
        ..FinishStack::default()
    }
}

/// One change of the panel: each node gets its own stack, one transaction.
fn change(
    stacks: &[(NodeId, FinishStack)],
    gesture: Option<gafira_edit::GestureId>,
) -> Box<dyn Command> {
    let commands = stacks
        .iter()
        .map(|(node, stack)| {
            Box::new(SetProperty::new(
                PAGE,
                vec![*node],
                Property::Finish(Box::new(stack.clone())),
                gesture,
            )) as Box<dyn Command>
        })
        .collect();
    Box::new(Transaction::new(MessageKey("edit.set_finish"), commands))
}

// S117-05: a change on three nodes, each with a stack of its own, is one
// undo step; a slider dragged in one gesture stays one step; undo and redo
// give back the stacks.
#[test]
fn s117_05_three_nodes_one_undo() {
    let mut history = History::new(document()).expect("history");
    let gesture = history.begin_gesture();
    // A drag of the width slider: every frame sets the three nodes.
    for (i, width) in [10.0, 20.0, 30.0].into_iter().enumerate() {
        let stacks: Vec<(NodeId, FinishStack)> = SHAPES
            .iter()
            .enumerate()
            .map(|(k, node)| {
                // The third keeps a shadow it had: the panel computes each
                // node's stack before it writes.
                let mut stack = with_relief(width + k as f64);
                if k == 2 {
                    stack.shadow = Some(ShadowFinish::default());
                }
                (*node, stack)
            })
            .collect();
        let at = Duration::from_secs(i as u64 * 5);
        history
            .execute(change(&stacks, Some(gesture)), at)
            .expect("applied");
    }
    history.end_gesture();
    assert_eq!(history.len(), 1, "one undo step");
    assert_eq!(finish_of(&history, SHAPES[0]), with_relief(30.0));
    assert_eq!(finish_of(&history, SHAPES[1]), with_relief(31.0));
    assert!(finish_of(&history, SHAPES[2]).shadow.is_some());
    history.undo().expect("undo");
    for node in SHAPES {
        assert!(finish_of(&history, node).is_empty(), "back to none");
    }
    history.redo().expect("redo");
    assert_eq!(finish_of(&history, SHAPES[0]), with_relief(30.0));
}

// S117-09: the command refuses what validation refuses: a value out of
// range, and any finish on a group.
#[test]
fn s117_05_the_command_refuses_invalid_finishes() {
    let mut history = History::new(document()).expect("history");
    let bad = with_relief(f64::NAN);
    let refused = history.execute(
        Box::new(SetProperty::new(
            PAGE,
            vec![SHAPES[0]],
            Property::Finish(Box::new(bad)),
            None,
        )),
        Duration::ZERO,
    );
    assert_eq!(refused, Err(CommandError::InvalidValue("finish")));
    let on_group = history.execute(
        Box::new(SetProperty::new(
            PAGE,
            vec![GROUP],
            Property::Finish(Box::new(with_relief(5.0))),
            None,
        )),
        Duration::ZERO,
    );
    assert!(
        matches!(on_group, Err(CommandError::InvalidValue(_))),
        "{on_group:?}"
    );
    // An empty stack on a group is no change, not an error.
    assert!(finish_of(&history, GROUP).is_empty());
    assert!(history.is_empty());
}
