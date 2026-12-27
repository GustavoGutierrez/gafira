//! Spec 177 I2: charts linked to a table and updates that apply whole or not
//! at all.

use std::sync::Arc;

use gafira_bulk::links::{
    Issue, Problem, Update, key_issues, linked, new_names, only, read_again, table_of, update,
};
use gafira_color::{Color, Rgba};
use gafira_doc::{
    ChartCombine, ChartKind, ChartNode, ChartText, DataLink, DataTable, Document, Dpi, ElementBase,
    FieldType, FigureLink, Indicator, LinkedMeasure, LinkedRecords, Node, NodeId, NodeKind, Page,
    PageId, PageSize, Placement, SeriesLink,
};
use gafira_geom::{Length, Unit};

type Grid = Vec<Vec<String>>;

fn grid(csv: &str) -> Grid {
    csv.lines()
        .map(|l| l.split(',').map(str::to_owned).collect())
        .collect()
}

const MONTH_1: &str = "region,ventas,meta\nNorte,72,100\nSur,45,60";
const MONTH_2: &str = "region,ventas,meta\nSur,48,60\nNorte,90,100";

fn table(csv: &str) -> DataTable {
    let mut table = table_of(&grid(csv), 0, false, &|c| format!("Column {c}"));
    table.id = 7;
    table.updated = "2026-12-01".to_owned();
    table
}

fn chart(kind: ChartKind) -> ChartNode {
    let text = ChartText {
        font: "Inter".to_owned(),
        size: 16.0,
        color: Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0)),
        bold: false,
        italic: false,
    };
    let mut c = ChartNode::new(kind, (1, vec!["x".into()]), vec![text.color], text);
    if kind.takes_indicator() {
        c.indicator = Some(Box::new(Indicator::default()));
    }
    c
}

fn sales_of(key: &str) -> DataLink {
    DataLink::Figure(FigureLink {
        table: 7,
        records: LinkedRecords::One {
            field: "region".into(),
            key: key.into(),
        },
        value: "ventas".into(),
        measure: LinkedMeasure::Total(Some("meta".into())),
        goal: None,
        reference: None,
    })
}

fn series() -> DataLink {
    DataLink::Series(SeriesLink {
        table: 7,
        labels: "region".into(),
        values: vec!["ventas".into()],
    })
}

/// A page per chart, all of them linked to `table`.
fn document(table: &DataTable, charts: Vec<ChartNode>) -> Document {
    let px = |v| Length::new(v, Unit::Px);
    let pages = charts
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            let i = i as u64;
            let size = PageSize {
                width: px(500.0),
                height: px(500.0),
            };
            let mut page = Page::new(PageId::new(2 * i + 1), String::new(), size);
            let id = NodeId::new(2 * i + 2);
            let base = ElementBase::new(id, Placement::new(0.0, 0.0, 300.0, 300.0));
            page.nodes
                .insert(id, Arc::new(Node::new(base, NodeKind::Chart(Box::new(c)))));
            page.roots.push(id);
            Arc::new(page)
        })
        .collect();
    // The way a file brings its tables.
    let document = Document::from_parts(100, Dpi::default(), pages).expect("valid");
    let mut json = serde_json::to_value(&document).expect("json");
    json["project_tables"] = serde_json::to_value([table]).expect("json");
    Document::from_json(json.to_string().as_bytes()).expect("valid with its table")
}

fn figure(c: &ChartNode) -> (Option<f64>, f64) {
    let i = c.indicator.as_ref().expect("a figure");
    (i.value, i.max)
}

/// The document with a ring for each region, and month 2 read over it.
fn months(csv: &str) -> (Document, Result<Update, Vec<Issue>>) {
    let was = table(MONTH_1);
    let ring = chart(ChartKind::ProgressRing);
    let charts = ["Norte", "Sur"]
        .map(|key| linked(&ring, &sales_of(key), &was).expect("links"))
        .to_vec();
    let document = document(&was, charts);
    let next = read_again(&was, &grid(csv), &[], "2026-12-26");
    let update = next.and_then(|next| update(&document, next, &[]));
    (document, update)
}

// S177-09: the integrated example, month 1.
#[test]
fn s177_09_a_figure_is_a_record_and_a_field() {
    let table = table(MONTH_1);
    let ring = chart(ChartKind::ProgressRing);
    let norte = linked(&ring, &sales_of("Norte"), &table).expect("links");
    let sur = linked(&ring, &sales_of("Sur"), &table).expect("links");
    assert_eq!(figure(&norte), (Some(72.0), 100.0));
    assert_eq!(figure(&sur), (Some(45.0), 60.0));
    assert_eq!(sur.indicator.unwrap().proportion(), Some(0.75));
    assert_eq!(norte.colors, ring.colors);
}

// S177-10: month 2 comes in another order and each figure keeps its record.
#[test]
fn s177_10_a_reordered_sheet_keeps_every_record() {
    let (_, found) = months(MONTH_2);
    let found = found.expect("updates");
    let values: Vec<_> = found.charts.iter().map(|(_, _, c)| figure(c)).collect();
    assert_eq!(values, [(Some(90.0), 100.0), (Some(48.0), 60.0)]);
    assert_eq!(found.changes.changed, ["Norte", "Sur"]);
    assert!(found.changes.added.is_empty() && found.changes.removed.is_empty());
    assert_eq!(found.tables[0].updated, "2026-12-26");
}

// S177-10: a goal that is gone or a key twice changes nothing and says where.
#[test]
fn s177_10_an_error_anywhere_stops_it_all() {
    let (_, found) = months("region,ventas\nNorte,90\nSur,48");
    let wrong = found.expect_err("no goal");
    assert_eq!(
        (wrong[0].problem, wrong[0].field.as_str()),
        (Problem::NoField, "meta")
    );

    let (_, found) = months("region,ventas,meta\nNorte,90,100\nSur,48,60\nNorte,1,2");
    let wrong = found.expect_err("a key twice");
    assert_eq!(wrong.len(), 1);
    assert_eq!(
        (wrong[0].problem, wrong[0].row),
        (Problem::RepeatedKey, Some(4))
    );

    let (_, found) = months("region,ventas,meta\nNorte,90,100\nSur,muchas,60");
    let wrong = found.expect_err("not a number");
    assert_eq!(wrong.len(), 1);
    let at = (
        wrong[0].row,
        wrong[0].field.as_str(),
        wrong[0].value.as_str(),
    );
    assert_eq!(at, (Some(3), "ventas", "muchas"));

    let (_, found) = months("region,ventas,meta\nNorte,90,100");
    let wrong = found.expect_err("a linked record is gone");
    assert_eq!(
        (wrong[0].problem, wrong[0].value.as_str()),
        (Problem::NoRecord, "Sur")
    );

    let (_, found) = months("region,ventas,meta\nNorte,90,0\nSur,48,60");
    assert_eq!(found.expect_err("no scale")[0].problem, Problem::NoTotal);
}

// S177-10: what is new and what is gone, when nothing is linked to it.
#[test]
fn s177_10_new_and_removed_records_are_told() {
    let was = table("region,ventas,meta\nNorte,72,100\nEste,1,2");
    let c = linked(&chart(ChartKind::Gauge), &sales_of("Norte"), &was).unwrap();
    let document = document(&was, vec![c]);
    let next = read_again(&was, &grid(MONTH_1), &[], "x").unwrap();
    let found = update(&document, next, &[]).expect("updates");
    assert_eq!(found.changes.added, ["Sur"]);
    assert_eq!(found.changes.removed, ["Este"]);
    assert!(found.charts.is_empty(), "Norte says the same");
}

// S177-10: a column with another name is asked for, and its links follow.
#[test]
fn s177_10_a_renamed_column_is_reassigned() {
    let was = table(MONTH_1);
    let c = linked(&chart(ChartKind::Gauge), &sales_of("Norte"), &was).unwrap();
    let document = document(&was, vec![c]);
    let new = grid("zona,objetivo,ventas,region\nA,100,90,Norte");
    assert!(read_again(&was, &new, &[], "x").is_err());
    assert_eq!(new_names(&was, &new), ["zona", "objetivo"]);
    let renames = [("meta".to_owned(), "objetivo".to_owned())];
    let next = read_again(&was, &new, &renames, "x").expect("reads");
    let found = update(&document, next, &renames).expect("updates");
    assert_eq!(figure(&found.charts[0].2), (Some(90.0), 100.0));
    let link = found.charts[0].2.link.as_ref().unwrap();
    assert!(link.fields().contains(&"objetivo"));
}

// S177-09: a percentage says which scale it is on.
#[test]
fn s177_09_a_percentage_is_of_a_hundred_or_of_one() {
    let table = table("region,p\nNorte,72\nSur,0.07");
    let of = |key: &str, measure| {
        let mut link = sales_of(key);
        if let DataLink::Figure(link) = &mut link {
            (link.value, link.measure) = ("p".into(), measure);
        }
        figure(&linked(&chart(ChartKind::Gauge), &link, &table).unwrap())
    };
    assert_eq!(of("Norte", LinkedMeasure::Percent), (Some(72.0), 100.0));
    assert_eq!(of("Sur", LinkedMeasure::Share), (Some(7.0), 100.0));
}

// S177-09: totals are always chosen, and money adds up.
#[test]
fn s177_09_sums_means_and_counts() {
    let table = table("region,p\nA,0.1\nB,0.2\nC,");
    let of = |how| {
        let link = DataLink::Figure(FigureLink {
            table: 7,
            records: LinkedRecords::All(how),
            value: "p".into(),
            measure: LinkedMeasure::Total(None),
            goal: None,
            reference: None,
        });
        assert!(link.is_valid());
        figure(&linked(&chart(ChartKind::ResultCard), &link, &table).unwrap()).0
    };
    assert_eq!(of(ChartCombine::Sum), Some(0.3));
    assert_eq!(of(ChartCombine::Mean), Some(0.15));
    assert_eq!(of(ChartCombine::Count), Some(2.0));
}

// S177-06: an empty cell is no data, not zero.
#[test]
fn s177_06_an_empty_cell_is_no_data() {
    let table = table("region,ventas,meta\nNorte,,100");
    let c = linked(&chart(ChartKind::Gauge), &sales_of("Norte"), &table).unwrap();
    assert_eq!(figure(&c), (None, 100.0));
}

// S177-09: what the cells are: codes keep their zeros.
#[test]
fn s177_09_the_kind_of_each_field() {
    let t = table("codigo,valor,dia,nombre\n05,\"1\",2026-12-01,A\n08,2,2026-12-02,B");
    let kinds: Vec<_> = t.fields.iter().map(|f| f.kind).collect();
    use FieldType::{Date, Text};
    assert_eq!((kinds[0], kinds[2], kinds[3]), (Text, Date, Text));
    assert_eq!(t.records[0].cells[0], "05");
    assert_eq!(t.key.as_deref(), Some("codigo"));
    let comma = table_of(
        &vec![
            vec!["v".into()],
            vec!["1.234,5".into()],
            vec!["2.000".into()],
        ],
        0,
        false,
        &|_| String::new(),
    );
    assert!(comma.comma);
    assert_eq!(comma.fields[0].kind, FieldType::Number);
}

// S177-09: a series is its rows, and reads back what it wrote.
#[test]
fn s177_09_a_series_follows_the_records() {
    let was = table("region,ventas\nNorte,1.234\nSur,\nEste,2.5");
    let c = linked(&chart(ChartKind::Columns), &series(), &was).expect("links");
    assert!(c.is_valid());
    assert_eq!((c.columns, c.labels), (2, Some(0)));
    assert_eq!(c.cells[2..], ["Norte", "1.2340", "Sur", "", "Este", "2.5"]);
    let many: String = (0..201).map(|i| format!("\nr{i},{i}")).collect();
    let wrong = linked(&c, &series(), &table(&format!("region,ventas{many}")));
    assert_eq!(wrong.unwrap_err()[0].problem, Problem::TooMany);
}

// S177-11: only the columns that are needed go in, and the key with them.
#[test]
fn s177_11_columns_left_out_do_not_travel() {
    let t = only(&table(MONTH_1), &|name| name != "meta");
    assert_eq!(t.fields.len(), 2);
    assert!(t.records.iter().all(|r| r.cells.len() == 2));
    assert!(t.is_valid());
    assert!(key_issues(&t, "region").is_empty());
    assert_eq!(only(&t, &|name| name != "region").key, None);
}

// S177-12: the copy to share says the same and has nothing behind.
#[test]
fn s177_12_the_shared_copy_has_no_table() {
    let (document, _) = months(MONTH_2);
    let shared = document.clone().unlinked();
    shared.validate().expect("valid");
    let json = shared.to_json().unwrap();
    assert!(!json.contains("project_tables") && !json.contains("\"link\""));
    assert!(!json.contains("Norte"), "nothing of the table is left");
    let seen = |d: &Document| -> Vec<_> {
        d.pages()
            .iter()
            .flat_map(|p| p.nodes.values())
            .map(|n| match &n.kind {
                NodeKind::Chart(c) => figure(c),
                _ => (None, 0.0),
            })
            .collect()
    };
    assert_eq!(seen(&shared), seen(&document));
}

// S177-13: a donut linked to values it cannot draw changes nothing.
#[test]
fn s177_13_a_donut_rejects_what_is_not_a_share() {
    let of = |last: &str| {
        let table = table(&format!("region,ventas\nNorte,5\nSur,{last}"));
        let found = linked(&chart(ChartKind::Donut), &series(), &table);
        found.map_err(|wrong| (wrong[0].problem, wrong[0].row))
    };
    assert!(of("3").is_ok());
    assert_eq!(of("-3").err(), Some((Problem::Negative, Some(3))));
    let table = table("region,ventas\nNorte,0\nSur,0");
    let wrong = linked(&chart(ChartKind::Donut), &series(), &table).expect_err("no sum");
    assert_eq!(wrong[0].problem, Problem::NoSum);
}
