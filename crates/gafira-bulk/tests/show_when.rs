//! Spec 144: «Mostrar cuando…». Elements and groups shown in a row's page
//! only when its data meets their rule.

use std::sync::Arc;

use gafira_bulk::{Decimal, decimal_mark, from_grid, number, resolve, rule_columns_unknown, shows};
use gafira_doc::{
    Compare, Condition, DataSet, Document, ElementBase, GroupNode, Node, NodeId, NodeKind, Page,
    PageId, PageSize, Placement, ShapeGeometry, ShapeNode, ShowWhen,
};
use gafira_geom::{Length, Unit};

fn table(rows: &[&[&str]]) -> DataSet {
    let grid: Vec<Vec<String>> = rows
        .iter()
        .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
        .collect();
    from_grid(&grid, Some(0), &|i| format!("C{i}")).set
}

fn when(column: &str, compare: Compare, value: &str) -> Condition {
    Condition {
        column: column.to_owned(),
        compare,
        value: value.to_owned(),
        upto: String::new(),
    }
}

fn rule(all: bool, conditions: Vec<Condition>) -> ShowWhen {
    ShowWhen {
        all,
        conditions,
        otherwise: None,
    }
}

/// Whether `compare value` holds for `cell`, with a point as the decimal.
fn one(cell: &str, compare: Compare, value: &str) -> bool {
    let set = table(&[&["Dato"], &[cell]]);
    shows(
        &rule(true, vec![when("dato", compare, value)]),
        &set,
        0,
        Decimal::Point,
    )
    .holds
}

// S144-01 is in gafira-doc (round trip); the rest are here.

// S144-02: text comparisons ignore case, accents and the spaces around.
#[test]
fn s144_02_text_comparisons() {
    use Compare::*;
    let cases = [
        ("  SÍ ", Equals, "si", true),
        ("Sí", Equals, "no", false),
        ("Sí", NotEquals, "no", true),
        ("Ana María", Contains, "maria", true),
        ("Ana María", NotContains, "maria", false),
        ("Ana María", NotContains, "luis", true),
        ("Ángela", StartsWith, "ang", true),
        ("Ángela", StartsWith, "ela", false),
        ("Ángela", EndsWith, "ELA", true),
        ("", Equals, "", true),
    ];
    for (cell, compare, value, want) in cases {
        assert_eq!(
            one(cell, compare, value),
            want,
            "{cell:?} {compare:?} {value:?}"
        );
    }
}

// S144-03: a cell of only spaces is empty.
#[test]
fn s144_03_empty_cells() {
    assert!(one("", Compare::Empty, ""));
    assert!(one("   ", Compare::Empty, ""));
    assert!(!one("x", Compare::Empty, ""));
    assert!(one("x", Compare::NotEmpty, ""));
    assert!(!one(" ", Compare::NotEmpty, ""));
}

// S144-04: numbers compare as numbers, with a comma or a point as the
// decimal; a cell that is not a number does not meet the condition and is
// told apart.
#[test]
fn s144_04_number_comparisons() {
    use Compare::*;
    let cases = [
        ("9,5", Greater, "9", true),
        ("9.5", Greater, "9", true),
        ("10", Greater, "9", true),
        ("9", Greater, "9", false),
        ("9", GreaterOrEqual, "9", true),
        ("8,99", Less, "9", true),
        ("9", LessOrEqual, "9,0", true),
        ("10", Equals, "10,0", true),
        ("1.234,5", Greater, "1000", true),
        ("-3", Less, "0", true),
    ];
    for (cell, compare, value, want) in cases {
        assert_eq!(
            one(cell, compare, value),
            want,
            "{cell:?} {compare:?} {value:?}"
        );
    }
    let between = |cell: &str, from: &str, upto: &str| {
        let set = table(&[&["Nota"], &[cell]]);
        let mut c = when("nota", Between, from);
        c.upto = upto.to_owned();
        shows(&rule(true, vec![c]), &set, 0, Decimal::Point).holds
    };
    assert!(between("5", "5", "7"));
    assert!(between("7", "5", "7"));
    assert!(between("6", "7", "5"), "the ends in either order");
    assert!(!between("7,5", "5", "7"));

    let set = table(&[&["Nota"], &["abc"], &[""]]);
    let r = rule(true, vec![when("nota", Greater, "1")]);
    let shown = shows(&r, &set, 0, Decimal::Point);
    assert!(!shown.holds);
    assert!(shown.not_number);
    let shown = shows(&r, &set, 1, Decimal::Point);
    assert!(!shown.holds);
    assert!(!shown.not_number, "an empty cell is not a wrong number");
}

// S144-04: a number with one separator and not three digits after it has
// it as the decimal; otherwise the table's mark decides.
#[test]
fn s144_04_reading_numbers() {
    assert_eq!(number("9,5", Decimal::Point), Some(9.5));
    assert_eq!(number("9.5", Decimal::Comma), Some(9.5));
    assert_eq!(number("1.234", Decimal::Comma), Some(1234.0));
    assert_eq!(number("1,234", Decimal::Comma), Some(1.234));
    assert_eq!(number("1,234", Decimal::Point), Some(1234.0));
    assert_eq!(number("1.234.567,8", Decimal::Point), Some(1_234_567.8));
    assert_eq!(number("1,234,567.8", Decimal::Comma), Some(1_234_567.8));
    assert_eq!(number(" 12 ", Decimal::Point), Some(12.0));
    assert_eq!(number("+7", Decimal::Point), Some(7.0));
    assert_eq!(number("abc", Decimal::Point), None);
    assert_eq!(number("", Decimal::Point), None);
    assert_eq!(number("1,2,3", Decimal::Comma), None);
    assert_eq!(number("inf", Decimal::Point), None);
    assert_eq!(number("NaN", Decimal::Point), None);
}

// S144-04: the mark the most numbers of the table use.
#[test]
fn s144_04_decimal_mark_of_a_table() {
    let comma = table(&[&["A", "B"], &["9,5", "1.234,50"], &["3,25", "x"]]);
    assert_eq!(decimal_mark(&comma), Decimal::Comma);
    let point = table(&[&["A"], &["9.5"], &["3.25"], &["1,5"]]);
    assert_eq!(decimal_mark(&point), Decimal::Point);
    let none = table(&[&["A"], &["uno"], &["7"]]);
    assert_eq!(decimal_mark(&none), Decimal::Point);
}

// S144-05: all of them, any of them, and a rule with none that always
// holds.
#[test]
fn s144_05_all_and_any() {
    let set = table(&[&["A", "B"], &["si", "si"], &["si", "no"], &["no", "no"]]);
    let both = [
        when("a", Compare::Equals, "si"),
        when("b", Compare::Equals, "si"),
    ];
    let all = rule(true, both.to_vec());
    let any = rule(false, both.to_vec());
    let holds = |r: &ShowWhen, row| shows(r, &set, row, Decimal::Point).holds;
    assert_eq!([0, 1, 2].map(|row| holds(&all, row)), [true, false, false]);
    assert_eq!([0, 1, 2].map(|row| holds(&any, row)), [true, true, false]);
    assert!(holds(&rule(true, Vec::new()), 2));
    assert!(holds(&rule(false, Vec::new()), 2));
}

const STAMP: u64 = 2;
const OTHER: u64 = 3;
const GROUP: u64 = 4;
const INSIDE: u64 = 5;
const PLAIN: u64 = 6;

fn shape(id: u64, rule: Option<ShowWhen>) -> Arc<Node> {
    let mut base = ElementBase::new(NodeId::new(id), Placement::new(0.0, 0.0, 10.0, 10.0));
    base.show_when = rule;
    Arc::new(Node {
        base,
        kind: NodeKind::Shape(ShapeNode::new(ShapeGeometry::Rect)),
        children: Vec::new(),
    })
}

/// A stamp shown when «Aprobado» is «sí», with OTHER shown otherwise; a
/// group shown when «Nota» is above 9; and a plain shape.
fn template() -> (Document, Arc<DataSet>) {
    let size = PageSize {
        width: Length::new(100.0, Unit::Px),
        height: Length::new(100.0, Unit::Px),
    };
    let mut page = Page::new(PageId::new(1), "Diploma".into(), size);
    page.roots = [STAMP, OTHER, GROUP, PLAIN].map(NodeId::new).to_vec();
    let mut stamp = rule(true, vec![when("aprobado", Compare::Equals, "sí")]);
    stamp.otherwise = Some(NodeId::new(OTHER));
    page.nodes
        .insert(NodeId::new(STAMP), shape(STAMP, Some(stamp)));
    page.nodes.insert(NodeId::new(OTHER), shape(OTHER, None));
    let mut base = ElementBase::new(NodeId::new(GROUP), Placement::new(0.0, 0.0, 10.0, 10.0));
    base.show_when = Some(rule(true, vec![when("nota", Compare::Greater, "9")]));
    page.nodes.insert(
        NodeId::new(GROUP),
        Arc::new(Node {
            base,
            kind: NodeKind::Group(GroupNode::default()),
            children: vec![NodeId::new(INSIDE)],
        }),
    );
    page.nodes.insert(NodeId::new(INSIDE), shape(INSIDE, None));
    page.nodes.insert(NodeId::new(PLAIN), shape(PLAIN, None));
    let doc = Document::from_parts(7, gafira_doc::Dpi::default(), vec![Arc::new(page)]).unwrap();
    let set = Arc::new(table(&[
        &["Aprobado", "Nota"],
        &["Sí", "9,5"],
        &["no", "10"],
        &["si", "7"],
    ]));
    let doc = doc.with_data(Some(Arc::clone(&set))).unwrap();
    (doc, set)
}

/// How many elements each page of the result keeps.
fn kept(doc: &Document) -> Vec<usize> {
    doc.pages().iter().map(|p| p.nodes.len()).collect()
}

// S144-06: an element whose rule does not hold is not in its row's page,
// a group with its children; «otherwise» shows only then; the result keeps
// no rules and its ids are valid.
#[test]
fn s144_06_resolved_pages_keep_what_their_row_shows() {
    let (doc, set) = template();
    let resolved = resolve(&doc, &set, &[0, 1, 2], &[PageId::new(1)]).unwrap();
    let pages = resolved.document.pages();
    // Row 1: stamp, group (and its child), plain. Row 2: other, group and
    // child, plain. Row 3: stamp, plain.
    assert_eq!(kept(&resolved.document), [4, 4, 2]);
    for page in pages {
        assert_eq!(
            page.roots.len(),
            page.nodes
                .values()
                .filter(|n| { !page.nodes.values().any(|p| p.children.contains(&n.base.id)) })
                .count()
        );
        for root in &page.roots {
            assert!(page.nodes.contains_key(root));
        }
        assert!(page.nodes.values().all(|n| n.base.show_when.is_none()));
        assert!(
            page.nodes
                .values()
                .all(|n| n.children.iter().all(|c| page.nodes.contains_key(c)))
        );
    }
    // Which template element each page keeps: by the number of groups.
    let groups = |p: &Page| {
        p.nodes
            .values()
            .filter(|n| matches!(n.kind, NodeKind::Group(_)))
            .count()
    };
    assert_eq!(
        pages.iter().map(|p| groups(p)).collect::<Vec<_>>(),
        [1, 1, 0]
    );
    // The template does not change.
    assert!(
        doc.pages()[0].nodes[&NodeId::new(STAMP)]
            .base
            .show_when
            .is_some()
    );
}

// S144-06: «otherwise» pointing at an element that is gone is ignored, and
// an element both hidden by its own rule and named as another's
// «otherwise» is hidden.
#[test]
fn s144_06_otherwise_gone_or_hidden() {
    let (doc, set) = template();
    let mut page = Page::clone(&doc.pages()[0]);
    let mut stamp = Node::clone(&page.nodes[&NodeId::new(STAMP)]);
    if let Some(r) = stamp.base.show_when.as_mut() {
        r.otherwise = Some(NodeId::new(99));
    }
    page.nodes.insert(NodeId::new(STAMP), Arc::new(stamp));
    let doc2 = Document::from_parts(100, gafira_doc::Dpi::default(), vec![Arc::new(page)])
        .unwrap()
        .with_data(Some(Arc::clone(&set)))
        .unwrap();
    let resolved = resolve(&doc2, &set, &[1], &[PageId::new(1)]).unwrap();
    // Row 2: no stamp; OTHER has no tie now and stays; group, child, plain.
    assert_eq!(kept(&resolved.document), [4]);
}

// S144-09: rules that name a column the table does not have.
#[test]
fn s144_09_rules_with_unknown_columns() {
    let (doc, set) = template();
    assert!(rule_columns_unknown(&doc, &set, &[PageId::new(1)]).is_empty());
    let mut fewer = DataSet::clone(&set);
    fewer.columns.retain(|c| c.key != "nota");
    let unknown = rule_columns_unknown(&doc, &fewer, &[PageId::new(1)]);
    assert_eq!(
        unknown,
        vec![(PageId::new(1), NodeId::new(GROUP), "nota".to_owned())]
    );
}
