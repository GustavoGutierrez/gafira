//! S177-13: data that are hard to draw, and what the axis says.

use gafira_chart::{Notice, Piece, Words, draw, hidden_names, notices, table};
use gafira_color::{Color, Rgba};
use gafira_doc::{ChartKind, ChartNode, ChartScale, ChartText, LabelFit};
use kurbo::{Rect, Shape as _};

const SIZE: (f64, f64) = (600.0, 400.0);

fn gray(v: u8) -> Color {
    let v = f32::from(v) / 255.0;
    Color::Srgb(Rgba::new(v, v, v, 1.0))
}

fn chart(kind: ChartKind, rows: &[(&str, &str)]) -> ChartNode {
    let text = ChartText {
        font: "Inter".into(),
        size: 14.0,
        color: gray(0),
        bold: false,
        italic: false,
    };
    let names = ["mes".to_owned(), "ventas".to_owned()];
    let rows = rows.iter().flat_map(|(a, b)| [(*a).into(), (*b).into()]);
    let cells = names.into_iter().chain(rows).collect();
    let mut chart = ChartNode::new(kind, (2, cells), vec![gray(100)], text);
    (chart.axis, chart.names) = (true, true);
    chart
}

fn scale(chart: &mut ChartNode, set: impl FnOnce(&mut ChartScale)) {
    let mut scale = ChartScale::default();
    set(&mut scale);
    chart.scale = Some(Box::new(scale));
}

fn measure(text: &str, size: f64, _bold: bool) -> (f64, f64) {
    (text.chars().count() as f64 * size * 0.55, size * 1.2)
}

fn words(chart: &ChartNode) -> Vec<Words> {
    let pieces = draw(chart, SIZE, &measure).into_iter();
    pieces
        .filter_map(|p| match p {
            Piece::Words(w) => Some(w),
            Piece::Fill { .. } => None,
        })
        .collect()
}

fn fills(chart: &ChartNode, color: Color) -> Vec<Rect> {
    let pieces = draw(chart, SIZE, &measure).into_iter();
    pieces
        .filter_map(|p| match p {
            Piece::Fill { path, color: c } if c == color => Some(path.bounding_box()),
            _ => None,
        })
        .collect()
}

#[test]
fn s177_13_a_donut_takes_shares_only() {
    let donut = |rows: &[(&str, &str)]| notices(&chart(ChartKind::Donut, rows));
    assert_eq!(donut(&[("a", "5"), ("b", "-1")]), [Notice::NotShares]);
    assert_eq!(donut(&[("a", "0"), ("b", "0")]), [Notice::NotShares]);
    assert!(donut(&[("a", "5"), ("b", "0")]).is_empty());
    let bars = chart(ChartKind::Columns, &[("a", "5"), ("b", "-1")]);
    assert!(notices(&bars).is_empty());
}

// A missing point parts the line until someone asks to join it.
#[test]
fn s177_13_a_gap_is_not_joined_on_its_own() {
    let rows = [("e", "1"), ("f", "2"), ("m", ""), ("a", "4"), ("y", "5")];
    let mut line = chart(ChartKind::Line, &rows);
    assert_eq!(notices(&line), [Notice::Gaps(1)]);
    assert_eq!(fills(&line, gray(100)).len(), 2);
    scale(&mut line, |s| s.join = true);
    assert!(notices(&line).is_empty());
    assert_eq!(fills(&line, gray(100)).len(), 1);
}

#[test]
fn s177_13_the_axis_says_its_unit_and_its_reference() {
    let rows = [("a", "20"), ("b", "40")];
    let mut bars = chart(ChartKind::Columns, &rows);
    let tall = fills(&bars, gray(100))[1].height();
    scale(&mut bars, |s| {
        s.unit = "kg".into();
        s.mark = Some(80.0);
        s.mark_label = "Meta".into();
    });
    let said: Vec<String> = words(&bars).into_iter().map(|w| w.text).collect();
    assert!(said.contains(&"80 kg".to_owned()), "{said:?}");
    assert!(said.contains(&"Meta 80 kg".to_owned()), "{said:?}");
    // The axis grows to hold the mark, from zero still.
    let bars = fills(&bars, gray(100));
    assert!(bars[1].height() < tall * 0.6);
    assert!((bars[1].height() - 2.0 * bars[0].height()).abs() < 1e-6);
}

#[test]
fn s177_13_names_that_do_not_fit_are_counted_and_have_a_way() {
    let long: Vec<(String, String)> = (0..12)
        .map(|i| (format!("Departamento {i}"), i.to_string()))
        .collect();
    let rows: Vec<(&str, &str)> = long.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let mut bars = chart(ChartKind::Columns, &rows);
    assert!(hidden_names(&bars, SIZE, &measure) > 0);
    let few = chart(ChartKind::Columns, &[("a", "1"), ("b", "2")]);
    assert_eq!(hidden_names(&few, SIZE, &measure), 0);

    scale(&mut bars, |s| s.fit = LabelFit::Turned);
    let turned = words(&bars);
    let turned: Vec<&Words> = turned.iter().filter(|w| w.turn != 0.0).collect();
    assert_eq!(turned.len(), 12);
    // The ones at the left end have less room.
    assert!(hidden_names(&bars, SIZE, &measure) <= 2);

    scale(&mut bars, |s| s.fit = LabelFit::Keyed);
    assert_eq!(hidden_names(&bars, SIZE, &measure), 0);
    let said: Vec<String> = words(&bars).into_iter().map(|w| w.text).collect();
    assert!(said.contains(&"12".to_owned()), "{said:?}");
    assert!(said.contains(&"12 Departamento 11".to_owned()), "{said:?}");
}

#[test]
fn s177_13_the_same_as_a_table_of_words() {
    let line = chart(ChartKind::Line, &[("ene", "1,5"), ("feb", "")]);
    assert_eq!(table(&line), "mes\tventas\nene\t1,5\nfeb\t");
}

// Bars as shares of their whole: every stack is as tall.
#[test]
fn s177_16_stacks_of_a_whole() {
    let mut bars = chart(ChartKind::StackedColumns, &[]);
    bars.columns = 3;
    bars.colors = vec![gray(100), gray(150)];
    bars.cells = ["", "a", "b", "x", "10", "30", "y", "5", "5"]
        .map(str::to_owned)
        .to_vec();
    scale(&mut bars, |s| s.whole = true);
    let (a, b) = (fills(&bars, gray(100)), fills(&bars, gray(150)));
    let tall = |i: usize| a[i].y1 - b[i].y0;
    assert!((tall(0) - tall(1)).abs() < 1e-6);
    assert!((a[1].height() / tall(1) - 0.5).abs() < 0.01);
    let said: Vec<String> = words(&bars).into_iter().map(|w| w.text).collect();
    assert!(said.iter().any(|w| w.starts_with("100")), "{said:?}");
}

// S177-19: the small charts say how it ends.
#[test]
fn s177_19_only_the_last_value_stands_out() {
    let rows = [("e", "10"), ("f", "20"), ("m", "30"), ("a", "")];
    let mut bars = chart(ChartKind::Columns, &rows);
    (bars.axis, bars.names) = (false, false);
    bars.numbers = gafira_doc::ChartLabels::Value;
    assert_eq!(fills(&bars, gray(100)).len(), 3);
    scale(&mut bars, |s| s.last = true);
    // The last with a value, and the others fainter.
    assert_eq!(fills(&bars, gray(100)).len(), 1);
    let said: Vec<String> = words(&bars).into_iter().map(|w| w.text).collect();
    assert_eq!(said, ["30"]);
    bars.kind = ChartKind::Line;
    // The line and one mark.
    assert_eq!(fills(&bars, gray(100)).len(), 2);
    let last = &words(&bars)[0];
    assert_eq!(last.text, "30");
}
