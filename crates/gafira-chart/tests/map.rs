//! S177-16: the map of Colombia and the heat map.

use gafira_chart::{COLOMBIA, MAPS, Map, Piece, Region, draw, joined, map_of};
use gafira_color::{Color, Rgba};
use gafira_doc::{ChartKind, ChartNode, ChartText, Shades};
use kurbo::Shape as _;

fn map(id: &str) -> &'static Map {
    map_of(id).expect("a map")
}

fn region(words: &str) -> Option<&'static Region> {
    gafira_chart::region(map(COLOMBIA), words)
}

fn likely(words: &str) -> Option<&'static Region> {
    gafira_chart::likely(map(COLOMBIA), words)
}

fn gray(v: f32) -> Color {
    Color::Srgb(Rgba::new(v, v, v, 1.0))
}

fn chart(kind: ChartKind, columns: usize, cells: &[&str]) -> ChartNode {
    let text = ChartText {
        font: "Inter".into(),
        size: 12.0,
        color: gray(0.0),
        bold: false,
        italic: false,
    };
    let cells = cells.iter().map(|c| (*c).to_owned()).collect();
    let mut chart = ChartNode::new(kind, (columns, cells), vec![gray(0.2)], text);
    (chart.legend, chart.names, chart.weight) = (true, true, 1.0);
    chart.shades = Some(Box::new(Shades {
        none: Some(gray(0.5)),
        none_words: "Sin dato".into(),
        ..Shades::default()
    }));
    chart
}

fn measure(text: &str, size: f64, _bold: bool) -> (f64, f64) {
    (text.chars().count() as f64 * size * 0.55, size * 1.2)
}

fn pieces(chart: &ChartNode) -> (Vec<String>, Vec<Color>) {
    let (mut words, mut fills) = (Vec::new(), Vec::new());
    for piece in draw(chart, (800.0, 900.0), &measure) {
        match piece {
            Piece::Words(w) => words.push(w.text),
            Piece::Fill { path, color } => {
                let b = path.bounding_box();
                assert!(b.x0 >= -2.0 && b.x1 <= 802.0 && b.y1 <= 902.0, "{b:?}");
                fills.push(color);
            }
        }
    }
    (words, fills)
}

#[test]
fn s177_16_the_departments_have_their_codes_as_text() {
    assert_eq!(map("").regions.len(), 33);
    assert_eq!(region("05").map(|r| r.name), Some("Antioquia"));
    assert_eq!(region("08").map(|r| r.name), Some("Atlántico"));
    assert_eq!(region("CO-CHO").map(|r| r.code), Some("27"));
    assert_eq!(region(" bogota d.c. ").map(|r| r.code), Some("11"));
    assert_eq!(region("NARIÑO").map(|r| r.code), Some("52"));
    // A code without its zero is another text: it is only proposed.
    assert_eq!(region("5"), None);
    assert_eq!(likely("5").map(|r| r.code), Some("05"));
    assert_eq!(
        likely("Depto. Norte de Santander").map(|r| r.code),
        Some("54")
    );
    assert_eq!(likely("Lima"), None);
}

#[test]
fn s177_16_unknown_rows_are_told_and_can_be_matched() {
    let cells = [
        "codigo", "tasa", "05", "0", "08", "12", "5", "9", "Lima", "3", "05", "7", "11", "",
    ];
    let mut chart = chart(ChartKind::Map, 2, &cells);
    let found = joined(&chart);
    assert_eq!(found.unknown, ["5", "Lima"]);
    assert_eq!(found.twice, ["05"]);
    // Zero is a value; an empty cell is not.
    assert_eq!(found.values["05"].0, 0.0);
    assert!(!found.values.contains_key("11"));
    assert_eq!(found.values.len(), 2);
    let shades = chart.shades.as_mut().expect("shades");
    shades.same.insert("Lima".into(), "91".into());
    assert!(chart.is_valid());
    let found = joined(&chart);
    assert_eq!(found.unknown, ["5"]);
    assert_eq!(found.values["91"].0, 3.0);
}

#[test]
fn s177_16_no_value_is_not_zero_on_the_map() {
    let cells = ["codigo", "tasa", "05", "0", "08", "10", "88", "20"];
    let chart = chart(ChartKind::Map, 2, &cells);
    let (words, fills) = pieces(&chart);
    assert_eq!(fills.iter().filter(|c| **c == gray(0.5)).count(), 30 + 1);
    assert!(words.contains(&"Sin dato".to_owned()));
    assert!(words.contains(&"San Andrés y Providencia".to_owned()));
}

#[test]
fn s177_16_the_ranges_can_be_written() {
    let cells = ["codigo", "tasa", "05", "4", "08", "10", "88", "20"];
    let mut chart = chart(ChartKind::Map, 2, &cells);
    let shades = chart.shades.as_mut().expect("shades");
    shades.limits = vec![5.0, 15.0];
    shades.source = "Fuente: datos de ejemplo".into();
    let (words, _) = pieces(&chart);
    for said in ["< 5", "5 – 15", "≥ 15", "Fuente: datos de ejemplo"] {
        assert!(words.contains(&said.to_owned()), "{said}: {words:?}");
    }
    chart.shades.as_mut().expect("shades").limits = vec![15.0, 5.0];
    assert!(!chart.is_valid());
}

// The key may be a code, that is a number as well, and not come first.
#[test]
fn s177_16_the_column_of_the_departments_is_found() {
    let cells = ["tasa", "nota", "codigo", "12", "x", "05", "30", "y", "91"];
    let found = joined(&chart(ChartKind::Map, 3, &cells));
    assert_eq!(found.values["05"].0, 12.0);
    assert_eq!(found.values["91"].0, 30.0);
}

#[test]
fn s177_16_a_heat_map_has_a_cell_for_each_value() {
    let cells = ["dia", "am", "pm", "lun", "0", "", "mar", "5", "10"];
    let (words, fills) = pieces(&chart(ChartKind::HeatMap, 3, &cells));
    assert_eq!(fills.iter().filter(|c| **c == gray(0.5)).count(), 2);
    for said in ["lun", "mar", "am", "pm", "Sin dato"] {
        assert!(words.contains(&said.to_owned()), "{said}");
    }
}

#[test]
fn s177_18_every_map_has_its_regions_named_once_and_draws_them() {
    assert!(MAPS.len() >= 31);
    for id in MAPS {
        let map = map(id);
        assert_eq!(map.id, *id);
        let (w, h) = map.size();
        assert!(map.regions.len() >= 7 && w > 1.0 && h > 1.0, "{id}");
        let mut cells = vec!["code".to_owned(), "v".to_owned()];
        for (i, r) in map.regions.iter().enumerate() {
            assert!(
                !r.name.is_empty() && !r.english.is_empty(),
                "{id} {}",
                r.code
            );
            // Its code and its two names are its own.
            for words in [r.code, r.name, r.english] {
                let found = gafira_chart::region(map, words).map(|r| r.code);
                assert_eq!(found, Some(r.code), "{id}: {words}");
            }
            cells.extend([r.code.to_owned(), i.to_string()]);
        }
        let cells: Vec<&str> = cells.iter().take(400).map(String::as_str).collect();
        let mut chart = chart(ChartKind::Map, 2, &cells);
        chart.shades.as_mut().expect("shades").map = (*id).to_owned();
        assert!(chart.is_valid(), "{id}");
        let found = joined(&chart);
        assert!(found.unknown.is_empty() && found.twice.is_empty(), "{id}");
        let (_, fills) = pieces(&chart);
        assert!(fills.len() >= 2 * map.regions.len(), "{id}");
    }
}

#[test]
fn s177_18_a_country_is_known_by_the_ways_it_is_written() {
    let of = |id, words| gafira_chart::region(map(id), words).map(|r| r.code);
    for words in ["CO", "COL", "Colombia", "colombia "] {
        assert_eq!(of("world", words), Some("CO"));
    }
    for words in ["Estados Unidos", "United States", "EE. UU.", "USA"] {
        assert_eq!(of("world", words), Some("US"), "{words}");
    }
    assert_eq!(of("mx", "CDMX"), Some("CMX"));
    assert_eq!(of("mx", "MX-JAL"), Some("JAL"));
    assert_eq!(of("us", "Nueva York"), Some("NY"));
    assert_eq!(of("br", "Sao Paulo"), Some("SP"));
    // A region of another map is not one of this.
    assert_eq!(of("mx", "Antioquia"), None);
}

#[test]
fn s177_18_the_names_are_in_the_language_of_the_chart() {
    let cells = ["pais", "v", "BR", "3", "US", "4"];
    let mut chart = chart(ChartKind::Map, 2, &cells);
    let shades = chart.shades.as_mut().expect("shades");
    (shades.map, shades.lang) = ("latam".into(), "en".into());
    assert!(pieces(&chart).0.contains(&"Brazil".to_owned()));
    assert_eq!(joined(&chart).unknown, ["US"]);
    chart.shades.as_mut().expect("shades").lang = "es".into();
    assert!(pieces(&chart).0.contains(&"Brasil".to_owned()));
    // A map of a later version draws nothing, and breaks nothing.
    chart.shades.as_mut().expect("shades").map = "atlantis".into();
    assert!(chart.is_valid());
    assert!(pieces(&chart).1.is_empty());
}
