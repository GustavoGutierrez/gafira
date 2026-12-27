//! S177: charts of one figure.

use gafira_chart::{Piece, draw, spoken};
use gafira_color::{Color, Rgba};
use gafira_doc::{ChartKind, ChartLabels, ChartNode, ChartText, Indicator, IndicatorWords};
use kurbo::{BezPath, Shape as _};
use proptest::prelude::*;

const KINDS: [ChartKind; 7] = [
    ChartKind::ResultCard,
    ChartKind::Pictogram,
    ChartKind::Comparison,
    ChartKind::ProgressRing,
    ChartKind::ProgressArc,
    ChartKind::ProgressBar,
    ChartKind::Gauge,
];

fn chart(kind: ChartKind, change: impl FnOnce(&mut Indicator)) -> ChartNode {
    let gray = |v: f32| Color::Srgb(Rgba::new(v, v, v, 1.0));
    let text = ChartText {
        font: "Inter".into(),
        size: 14.0,
        color: gray(0.0),
        bold: false,
        italic: false,
    };
    let mut c = ChartNode::new(kind, (1, vec![String::new()]), vec![gray(0.5)], text);
    c.names = true;
    c.numbers = ChartLabels::Percent;
    let mut figure = Indicator {
        comma: true,
        words: IndicatorWords {
            no_data: "Sin dato".into(),
            no_base: "Sin base de comparación".into(),
            before: "Antes".into(),
            after: "Después".into(),
        },
        ..Indicator::default()
    };
    change(&mut figure);
    c.indicator = Some(Box::new(figure));
    c
}

fn pieces(c: &ChartNode) -> Vec<Piece> {
    // Few letters: the cast is exact.
    let measure =
        |text: &str, size: f64, _: bool| (text.chars().count() as f64 * size * 0.5, size * 1.25);
    draw(c, (400.0, 300.0), &measure)
}

fn words(c: &ChartNode) -> Vec<String> {
    pieces(c)
        .into_iter()
        .filter_map(|p| match p {
            Piece::Words(w) => Some(w.text),
            Piece::Fill { .. } => None,
        })
        .collect()
}

/// The area of the fills in the full colour of the figure.
fn filled(c: &ChartNode) -> Vec<f64> {
    pieces(c)
        .into_iter()
        .filter_map(|p| match p {
            Piece::Fill { path, color } if color == c.colors[0] => Some(path.area().abs()),
            _ => None,
        })
        .collect()
}

fn first_path(c: &ChartNode, at: usize) -> BezPath {
    match pieces(c).swap_remove(at) {
        Piece::Fill { path, .. } => path,
        Piece::Words(w) => panic!("words {}", w.text),
    }
}

#[test]
fn s177_02_a_ring_from_35_to_80() {
    let ring = |v: f64| chart(ChartKind::ProgressRing, |i| i.value = Some(v));
    for (value, shown) in [(35.0, "35 %"), (80.0, "80 %")] {
        let c = ring(value);
        assert_eq!(words(&c), [shown]);
        let whole = first_path(&c, 0).area().abs();
        let turns = first_path(&c, 1).area().abs() / whole;
        assert!((turns * 360.0 - value * 3.6).abs() < 0.2, "{turns}");
    }
}

#[test]
fn s177_01_past_the_goal_is_written_and_not_drawn() {
    let c = chart(ChartKind::ProgressRing, |i| i.value = Some(120.0));
    assert_eq!(words(&c), ["120 %"]);
    let (track, done) = (first_path(&c, 0).area(), first_path(&c, 1).area());
    assert!((track - done).abs() < 1e-6);
}

#[test]
fn s177_02_the_goal_has_a_mark() {
    for kind in &KINDS[3..] {
        let without = chart(*kind, |i| i.value = Some(50.0));
        let with = chart(*kind, |i| (i.value, i.goal) = (Some(50.0), Some(80.0)));
        assert_eq!(pieces(&with).len(), pieces(&without).len() + 1, "{kind:?}");
    }
    let mut bar = chart(ChartKind::ProgressBar, |i| {
        (i.value, i.goal) = (Some(50.0), Some(80.0));
    });
    bar.numbers = ChartLabels::Value;
    let mark = first_path(&bar, 2).bounding_box().center().x;
    assert!((mark - 320.0).abs() < 1e-6);
}

#[test]
fn s177_04_seven_and_a_half_of_ten() {
    let of = |v: f64| {
        let mut c = chart(ChartKind::Pictogram, |i| {
            (i.value, i.max) = (Some(v), 10.0);
            i.symbol = gafira_doc::Symbol::Square;
        });
        c.numbers = ChartLabels::Value;
        c
    };
    let seven = filled(&of(7.0));
    assert_eq!(seven.len(), 7);
    let more = filled(&of(7.5));
    assert_eq!(more.len(), 8);
    assert!((more[7] / more[0] - 0.5).abs() < 0.01, "{more:?}");
    assert_eq!(words(&of(7.5)), ["7,5 / 10"]);
    assert_eq!(filled(&of(0.0)).len(), 0);
    assert_eq!(filled(&of(14.0)).len(), 10);
}

#[test]
fn s177_04_every_symbol_is_cut_by_its_width() {
    for symbol in gafira_doc::Symbol::ALL {
        let c = chart(ChartKind::Pictogram, |i| {
            (i.value, i.symbols, i.symbol) = (Some(75.0), 2, symbol);
        });
        let areas = filled(&c);
        let share = areas[1] / areas[0];
        assert!((share - 0.5).abs() < 0.02, "{symbol:?} {share}");
    }
}

#[test]
fn s177_03_the_card_says_how_it_changed() {
    let card = |reference: Option<f64>| {
        chart(ChartKind::ResultCard, |i| {
            i.label = "Ventas".into();
            i.prefix = "$".into();
            (i.value, i.reference) = (Some(12_500.5), reference);
        })
    };
    assert_eq!(words(&card(None)), ["Ventas", "$12.500,5"]);
    assert_eq!(
        words(&card(Some(10_000.4)))[2],
        "+$2500,1 (+25 %)",
        "both differences, with their sign"
    );
    assert!(words(&card(Some(25_001.0)))[2].starts_with("-$12.500,5 (-50 %)"));
    let none = spoken(&card(Some(0.0))).expect("a figure");
    assert!(none.ends_with("Sin base de comparación"), "{none}");
}

#[test]
fn s177_05_two_bars_on_one_scale() {
    let c = chart(ChartKind::Comparison, |i| {
        (i.reference, i.value) = (Some(50.0), Some(100.0));
    });
    let wide: Vec<f64> = pieces(&c)
        .iter()
        .filter_map(|p| match p {
            Piece::Fill { path, .. } => Some(path.bounding_box().width()),
            Piece::Words(_) => None,
        })
        .collect();
    assert!((wide[0] - 200.0).abs() < 1e-6 && (wide[1] - 400.0).abs() < 1e-6);
    assert_eq!(words(&c), ["Antes", "50", "Después", "100", "+50 (+100 %)"]);
}

#[test]
fn s177_06_without_a_value() {
    for kind in KINDS {
        let c = chart(kind, |_| {});
        assert!(words(&c).iter().any(|w| w.contains("Sin dato")), "{kind:?}");
        assert_eq!(
            filled(&c).len(),
            usize::from(kind == ChartKind::ResultCard) + usize::from(kind == ChartKind::Gauge)
        );
    }
}

#[test]
fn s177_06_no_scale_is_no_data() {
    let c = chart(ChartKind::ProgressRing, |i| {
        (i.value, i.max) = (Some(2.0), 0.0)
    });
    assert_eq!(words(&c), ["Sin dato"]);
}

proptest! {
    #[test]
    fn s177_06_what_is_drawn_is_finite(
        kind in prop::sample::select(KINDS.to_vec()),
        value in prop::option::of(-1e15..1e15_f64),
        reference in prop::option::of(-1e15..1e15_f64),
        goal in prop::option::of(-1e15..1e15_f64),
        (min, max) in (-1e15..1e15_f64, -1e15..1e15_f64),
        symbols in 1_u8..=100,
        (w, h) in (1.0..2000.0_f64, 1.0..2000.0_f64),
    ) {
        let c = chart(kind, |i| {
            (i.value, i.reference, i.goal) = (value, reference, goal);
            (i.min, i.max, i.symbols) = (min, max, symbols);
        });
        prop_assert!(c.is_valid());
        let measure = |text: &str, size: f64, _: bool| (text.len() as f64 * size * 0.5, size);
        for piece in draw(&c, (w, h), &measure) {
            match piece {
                Piece::Fill { path, .. } => prop_assert!(path.is_finite()),
                Piece::Words(w) => {
                    prop_assert!(w.at.is_finite() && w.size.is_finite());
                    prop_assert!(!w.text.contains("NaN") && !w.text.contains("inf"));
                }
            }
        }
    }
}

// S177-13: a name keeps its colour when its row moves, and a new one takes a
// colour nobody has.
#[test]
fn s177_13_the_colour_goes_with_the_name() {
    let gray = |v: f32| Color::Srgb(Rgba::new(v, v, v, 1.0));
    let cells = |rows: &[&str]| -> Vec<String> {
        let names = ["region", "ventas"].into_iter().map(str::to_owned);
        let rows = rows.iter().flat_map(|r| [(*r).to_owned(), "5".to_owned()]);
        names.chain(rows).collect()
    };
    let text = ChartText {
        font: "Inter".to_owned(),
        size: 16.0,
        color: gray(0.0),
        bold: false,
        italic: false,
    };
    let colors = vec![gray(0.1), gray(0.2), gray(0.3)];
    let was = ChartNode::new(
        ChartKind::Donut,
        (2, cells(&["Norte", "Sur"])),
        colors,
        text,
    );
    let mut next = was.clone();
    next.cells = cells(&["Este", "Sur", "Norte"]);
    gafira_chart::follow_colors(&was, &mut next);
    assert_eq!(next.colors, [gray(0.3), gray(0.2), gray(0.1)]);
}
