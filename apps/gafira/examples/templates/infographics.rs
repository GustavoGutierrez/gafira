//! Infographics (spec 177 I6): two for each kind of story, on a tall page
//! with sections. The figures are samples, and each one says so at its foot.

use gafira_doc::{ChartKind, ChartLabels, ChartNode, ChartText, Indicator, NodeKind, Shades};

use super::kit::*;
use super::*;
use gafira_color::Color;

const W: f64 = 1080.0;
/// The room at the sides.
const M: f64 = 84.0;
const ROOM: f64 = W - M * 2.0;

/// The colours and the letters of one of them.
#[derive(Clone, Copy)]
struct Look {
    paper: &'static str,
    ink: &'static str,
    soft: &'static str,
    main: &'static str,
    pale: &'static str,
    other: &'static str,
    head: &'static str,
    body: &'static str,
}

const SKY: Look = Look {
    paper: "#F4F9FD",
    ink: "#0F2A47",
    soft: "#48617C",
    main: "#1769AA",
    pale: "#D8EAF8",
    other: "#F2A33A",
    head: "Poppins",
    body: "Inter",
};
const NIGHT: Look = Look {
    paper: "#F6F4FC",
    ink: "#221B45",
    soft: "#5B5480",
    main: "#5B45C9",
    pale: "#E2DCF8",
    other: "#F28C6A",
    head: "Manrope",
    body: "Inter",
};
const PAPER: Look = Look {
    paper: "#FBF7EF",
    ink: "#2B2118",
    soft: "#6B5B4B",
    main: "#B4472B",
    pale: "#F2DFCF",
    other: "#2F6B62",
    head: "DM Serif Display",
    body: "Lato",
};
const GRASS: Look = Look {
    paper: "#F5FAF3",
    ink: "#15321F",
    soft: "#4B6652",
    main: "#23804A",
    pale: "#D6EDDC",
    other: "#E59A2F",
    head: "Montserrat",
    body: "Inter",
};
const STEEL: Look = Look {
    paper: "#FFFFFF",
    ink: "#18243B",
    soft: "#46526B",
    main: "#17695A",
    pale: "#E3F5F1",
    other: "#E8604C",
    head: "Manrope",
    body: "Inter",
};

fn color(hex: &str) -> Color {
    serde_json::from_value(rgb(hex)).expect("a colour")
}

/// About how tall `text` is in `f`, `w` wide.
fn tall(text: &str, w: f64, f: Font) -> f64 {
    let wide = if f.bold { 0.6 } else { 0.54 };
    let lines: f64 = text
        .split('\n')
        .map(|l| {
            (l.chars().count() as f64 * f.size * wide / w)
                .ceil()
                .max(1.0)
        })
        .sum();
    lines * f.size * f.line * 1.35
}

/// A text as tall as its lines; where it ends.
fn put(d: &mut Doc, p: &mut Page, (x, y, w): (f64, f64, f64), text: &str, f: Font) -> f64 {
    d.text(p, (x, y, w), text, f);
    let h = tall(text, w, f);
    if let Some(node) = p.nodes.last_mut() {
        node["base"]["placement"]["h"] = json!(h);
    }
    y + h
}

/// The head of the page: the band, the kind of story, the title and a line
/// under it.
fn heading(d: &mut Doc, p: &mut Page, k: Look, h: f64, (over, title, under): (&str, &str, &str)) {
    block(d, p, (0.0, 0.0, W, h), k.main, 0.0);
    put(
        d,
        p,
        (M, 76.0, ROOM),
        over,
        font(k.body, 26.0, k.pale).bold().spaced(3.0),
    );
    let y = put(
        d,
        p,
        (M, 126.0, ROOM),
        title,
        font(k.head, 88.0, WHITE).bold().line(0.85),
    );
    put(
        d,
        p,
        (M, y + 48.0, ROOM),
        under,
        font(k.body, 32.0, WHITE).line(1.05),
    );
}

fn title(d: &mut Doc, p: &mut Page, k: Look, y: f64, text: &str) {
    put(
        d,
        p,
        (M, y, ROOM),
        text,
        font(k.head, 46.0, k.ink).bold().line(0.95),
    );
}

/// The foot: what the figures are.
fn foot(d: &mut Doc, p: &mut Page, k: Look, l: Lang, y: f64) {
    block(d, p, (M, y + 30.0, ROOM, 2.0), k.pale, 0.0);
    let text = l.pick(
        "Cifras de ejemplo: compruébalas y escribe aquí tu fuente y la fecha.",
        "Sample figures: check them and write your source and the date here.",
    );
    put(d, p, (M, y + 52.0, ROOM), text, font(k.body, 24.0, k.soft));
}

/// A chart of the page.
fn chart(
    d: &mut Doc,
    p: &mut Page,
    k: Look,
    at: (f64, f64, f64, f64),
    kind: ChartKind,
    rows: &[&[&str]],
    dress: impl FnOnce(&mut ChartNode),
) {
    let text = ChartText {
        font: k.body.to_owned(),
        size: 26.0,
        color: color(k.ink),
        bold: false,
        italic: false,
    };
    let columns = rows.first().map_or(1, |r| r.len());
    let cells = rows.iter().flat_map(|r| r.iter().map(|c| (*c).to_owned()));
    let colors = [k.main, k.other, k.pale].map(color).to_vec();
    let mut c = ChartNode::new(kind, (columns, cells.collect()), colors, text);
    (c.names, c.round, c.weight) = (true, 0.25, 6.0);
    dress(&mut c);
    assert!(c.is_valid(), "a chart a document holds");
    let kind = serde_json::to_value(NodeKind::Chart(Box::new(c))).expect("a chart");
    d.add(p, "Gráfico", at, kind, 1.0);
}

/// A chart of one figure.
fn figure(
    d: &mut Doc,
    p: &mut Page,
    (k, l): (Look, Lang),
    at: (f64, f64, f64, f64),
    kind: ChartKind,
    set: impl FnOnce(&mut Indicator),
) {
    let mut i = Indicator {
        comma: l == Lang::Es,
        words: gafira_doc::IndicatorWords {
            no_data: l.pick("Sin dato", "No data").to_owned(),
            no_base: l
                .pick("Sin base de comparación", "Nothing to compare")
                .to_owned(),
            before: l.pick("Antes", "Before").to_owned(),
            after: l.pick("Después", "After").to_owned(),
        },
        ..Indicator::default()
    };
    set(&mut i);
    chart(d, p, k, at, kind, &[&[""]], |c| {
        c.numbers = if kind.needs_indicator() {
            ChartLabels::Value
        } else {
            ChartLabels::Percent
        };
        (c.hole, c.round) = (
            0.72,
            if kind == ChartKind::ResultCard {
                0.4
            } else {
                1.0
            },
        );
        if kind == ChartKind::Gauge {
            // From good to bad.
            c.colors = [k.other, "#E3B04B", k.main].map(color).to_vec();
            c.numbers = ChartLabels::Value;
        }
        c.indicator = Some(Box::new(i));
    });
}

/// A step: its number or its icon on a disc, its title and what it says.
fn step(
    d: &mut Doc,
    p: &mut Page,
    k: Look,
    (x, y, w): (f64, f64, f64),
    icon: &str,
    (name, says): (&str, &str),
) {
    disc(d, p, (x, y, 108.0, 108.0), k.main);
    d.icon_at(p, (x + 54.0, y + 54.0, 54.0), icon, WHITE);
    let left = x + 140.0;
    let end = put(
        d,
        p,
        (left, y + 2.0, w - 140.0),
        name,
        font(k.head, 36.0, k.ink).bold().line(0.95),
    );
    put(
        d,
        p,
        (left, end + 4.0, w - 140.0),
        says,
        font(k.body, 28.0, k.soft).line(1.05),
    );
}

/// The page, `tall` px, cut into sections at `cuts`.
fn sheet(
    k: Look,
    l: Lang,
    tall: f64,
    cuts: &[(f64, (&str, &str))],
    draw: impl FnOnce(&mut Doc, &mut Page),
) -> Document {
    let mut d = Doc::new();
    d.page((W, tall, "px"), solid(k.paper), |d, p| {
        draw(d, p);
        foot(d, p, k, l, tall - 130.0);
    });
    let document = d.document();
    let mut names = vec![l.pick("Título", "Title")];
    names.extend(cuts.iter().map(|(_, (es, en))| l.pick(es, en)));
    names.push(l.pick("Fuente", "Source"));
    let mut at: Vec<f64> = cuts.iter().map(|c| c.0).collect();
    at.push(tall - 130.0);
    let mut page = (*document.pages()[0]).clone();
    let flow = gafira_doc::flow::divided(
        &page,
        &at,
        &|i| names.get(i).copied().unwrap_or_default().to_owned(),
        document.dpi(),
    );
    assert!(flow.free.is_empty(), "nothing lies across two sections");
    page.flow = Some(flow);
    // What it says is as tall as it will be: no section grows on opening.
    let mut settled = page.clone();
    gafira_doc::flow::settle(&mut settled, None, document.dpi());
    assert_eq!(settled.size, page.size, "the sections hold what they have");
    let mut value = serde_json::to_value(&document).expect("json");
    value["pages"][0] = serde_json::to_value(&page).expect("a page");
    Document::from_json(value.to_string().as_bytes()).expect("a valid template")
}

// ---------------------------------------------------------------- education

pub(super) fn water_cycle(l: Lang) -> Document {
    let k = SKY;
    let cuts = [
        (560.0, ("Las etapas", "The stages")),
        (1500.0, ("El agua dulce", "Fresh water")),
    ];
    sheet(k, l, 2300.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("CIENCIAS NATURALES", "NATURAL SCIENCE"),
                l.pick("El ciclo\ndel agua", "The water\ncycle"),
                l.pick(
                    "El agua cambia de estado y de lugar, pero siempre vuelve.",
                    "Water changes state and place, but it always comes back.",
                ),
            ),
        );
        title(d, p, k, 600.0, l.pick("Cuatro etapas", "Four stages"));
        let steps = [
            (
                "sun",
                l.pick("Evaporación", "Evaporation"),
                l.pick(
                    "El sol calienta mares y ríos, y el agua sube como vapor.",
                    "The sun warms seas and rivers, and water rises as vapour.",
                ),
            ),
            (
                "cloud",
                l.pick("Condensación", "Condensation"),
                l.pick(
                    "En lo alto el vapor se enfría y forma las nubes.",
                    "High up the vapour cools down and forms clouds.",
                ),
            ),
            (
                "cloud-rain",
                l.pick("Precipitación", "Precipitation"),
                l.pick(
                    "Las gotas se juntan, pesan más y caen como lluvia o nieve.",
                    "Drops join, get heavier and fall as rain or snow.",
                ),
            ),
            (
                "ripple",
                l.pick("Escorrentía", "Runoff"),
                l.pick(
                    "El agua corre por la tierra, llena los ríos y vuelve al mar.",
                    "Water runs over the land, fills the rivers and returns to the sea.",
                ),
            ),
        ];
        for (i, (icon, name, says)) in steps.iter().enumerate() {
            let y = 710.0 + 190.0 * i as f64;
            if i > 0 {
                block(d, p, (M + 51.0, y - 74.0, 6.0, 66.0), k.pale, 3.0);
            }
            step(d, p, k, (M, y, ROOM), icon, (name, says));
        }
        block(d, p, (0.0, 1500.0, W, 640.0), k.pale, 0.0);
        title(
            d,
            p,
            k,
            1550.0,
            l.pick("¿Cuánta agua es dulce?", "How much water is fresh?"),
        );
        figure(
            d,
            p,
            (k, l),
            (M, 1650.0, 640.0, 330.0),
            ChartKind::Pictogram,
            |i| {
                (i.value, i.max, i.symbols) = (Some(1.0), 40.0, 40);
                i.symbol = gafira_doc::Symbol::Drop;
                i.label = l
                    .pick("gotas de agua dulce", "drops of fresh water")
                    .to_owned();
            },
        );
        put(
            d,
            p,
            (M, 2010.0, ROOM),
            l.pick(
                "Cuida cada gota: cierra la llave mientras te cepillas.",
                "Care for every drop: turn off the tap while you brush.",
            ),
            font(k.body, 30.0, k.ink),
        );
    })
}

pub(super) fn sleep_better(l: Lang) -> Document {
    let k = NIGHT;
    let cuts = [
        (560.0, ("Horas por edad", "Hours by age")),
        (1290.0, ("Hábitos", "Habits")),
    ];
    sheet(k, l, 2150.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("BIENESTAR", "WELLBEING"),
                l.pick("Dormir bien\nse aprende", "Good sleep\ncan be learned"),
                l.pick(
                    "Pequeños cambios antes de acostarte hacen la diferencia.",
                    "Small changes before bed make the difference.",
                ),
            ),
        );
        title(
            d,
            p,
            k,
            600.0,
            l.pick("Horas de sueño por edad", "Hours of sleep by age"),
        );
        chart(
            d,
            p,
            k,
            (M, 690.0, ROOM, 540.0),
            ChartKind::Rows,
            &[
                &[l.pick("Edad", "Age"), l.pick("Horas", "Hours")],
                &[
                    l.pick("6 a 12 años", "6 to 12 years"),
                    l.pick("10,5", "10.5"),
                ],
                &[l.pick("13 a 18 años", "13 to 18 years"), "9"],
                &[l.pick("19 a 64 años", "19 to 64 years"), "8"],
                &[l.pick("65 o más", "65 or more"), l.pick("7,5", "7.5")],
            ],
            |c| c.numbers = ChartLabels::Value,
        );
        title(
            d,
            p,
            k,
            1310.0,
            l.pick("Tres hábitos para empezar", "Three habits to start with"),
        );
        let steps = [
            (
                "alarm",
                l.pick("La misma hora", "The same time"),
                l.pick(
                    "Acuéstate y levántate igual todos los días.",
                    "Go to bed and get up at the same time every day.",
                ),
            ),
            (
                "device-mobile",
                l.pick("Sin pantallas", "No screens"),
                l.pick(
                    "Deja el teléfono lejos una hora antes.",
                    "Leave your phone away one hour before.",
                ),
            ),
            (
                "coffee",
                l.pick("Café, solo en la mañana", "Coffee, mornings only"),
                l.pick(
                    "La cafeína sigue activa varias horas.",
                    "Caffeine stays active for several hours.",
                ),
            ),
        ];
        for (i, (icon, name, says)) in steps.iter().enumerate() {
            let y = 1420.0 + 190.0 * i as f64;
            step(d, p, k, (M, y, ROOM), icon, (name, says));
        }
    })
}

// --------------------------------------------------------------- statistics

pub(super) fn reading_habits(l: Lang) -> Document {
    let k = PAPER;
    let cuts = [
        (560.0, ("Quiénes leen", "Who reads")),
        (1240.0, ("Qué leen", "What they read")),
    ];
    sheet(k, l, 2110.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("ENCUESTA DE LECTURA", "READING SURVEY"),
                l.pick("Así leemos\nen el barrio", "How our\ntown reads"),
                l.pick(
                    "Preguntamos a 400 vecinos por sus libros y sus ratos.",
                    "We asked 400 neighbours about their books and their time.",
                ),
            ),
        );
        title(d, p, k, 600.0, l.pick("Quiénes leen", "Who reads"));
        figure(
            d,
            p,
            (k, l),
            (M, 690.0, 420.0, 420.0),
            ChartKind::ProgressRing,
            |i| {
                i.value = Some(72.0);
                i.label = l.pick("leyó un libro", "read a book").to_owned();
            },
        );
        figure(
            d,
            p,
            (k, l),
            (560.0, 730.0, 436.0, 340.0),
            ChartKind::Pictogram,
            |i| {
                (i.value, i.max) = (Some(7.0), 10.0);
                i.label = l.pick("leen cada semana", "read every week").to_owned();
            },
        );
        title(
            d,
            p,
            k,
            1270.0,
            l.pick("Qué géneros prefieren", "What they like to read"),
        );
        chart(
            d,
            p,
            k,
            (M, 1370.0, ROOM, 560.0),
            ChartKind::Rows,
            &[
                &[l.pick("Género", "Genre"), l.pick("Personas", "People")],
                &[l.pick("Novela", "Novels"), "148"],
                &[l.pick("Historia", "History"), "96"],
                &[l.pick("Cocina", "Cooking"), "71"],
                &[l.pick("Poesía", "Poetry"), "52"],
                &[l.pick("Ciencia", "Science"), "33"],
            ],
            |c| c.numbers = ChartLabels::Value,
        );
    })
}

pub(super) fn colombia_map(l: Lang) -> Document {
    let k = STEEL;
    let cuts = [
        (560.0, ("El mapa", "The map")),
        (1880.0, ("En resumen", "In short")),
    ];
    // Made up, and with two departments that have no figure.
    let map = gafira_chart::map_of(gafira_chart::COLOMBIA).expect("the map");
    let codes = map.regions.iter().enumerate();
    let rows: Vec<[String; 2]> = codes
        .filter(|(i, _)| ![20, 30].contains(i))
        .map(|(i, r)| [r.code.to_owned(), format!("{}%", 38 + (i * 23) % 55)])
        .collect();
    let head = [
        l.pick("Código", "Code"),
        l.pick("Hogares conectados", "Homes connected"),
    ];
    let mut table: Vec<Vec<&str>> = vec![head.to_vec()];
    table.extend(rows.iter().map(|r| vec![r[0].as_str(), r[1].as_str()]));
    let table: Vec<&[&str]> = table.iter().map(Vec::as_slice).collect();
    sheet(k, l, 2330.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("COLOMBIA POR DEPARTAMENTOS", "COLOMBIA BY DEPARTMENT"),
                l.pick("Hogares\nconectados", "Homes\nonline"),
                l.pick(
                    "Porcentaje de hogares con internet en cada departamento.",
                    "Share of homes with internet in each department.",
                ),
            ),
        );
        chart(
            d,
            p,
            k,
            (M, 600.0, ROOM, 1220.0),
            ChartKind::Map,
            &table,
            |c| {
                (c.legend, c.weight, c.text.size) = (true, 2.0, 21.0);
                c.shades = Some(Box::new(Shades {
                    none: Some(color("#D9D3C8")),
                    limits: vec![50.0, 60.0, 70.0, 80.0],
                    none_words: l.pick("Sin dato", "No data").to_owned(),
                    source: l
                        .pick(
                            "Mapa: Natural Earth. Datos de ejemplo.",
                            "Map: Natural Earth. Sample data.",
                        )
                        .to_owned(),
                    ..Shades::default()
                }));
            },
        );
        title(d, p, k, 1900.0, l.pick("En resumen", "In short"));
        put(
            d,
            p,
            (M, 1980.0, ROOM),
            l.pick(
                "Cambia los datos por los tuyos: usa el código o el nombre de cada departamento.\nLos que no tienen dato se ven en gris, no como un cero.",
                "Put your own data in: use the code or the name of each department.\nThose with no data are shown in grey, not as a zero.",
            ),
            font(k.body, 30.0, k.soft).line(1.05),
        );
    })
}

// -------------------------------------------------------------- comparisons

pub(super) fn home_or_office(l: Lang) -> Document {
    let k = NIGHT;
    let cuts = [
        (560.0, ("Lado a lado", "Side by side")),
        (1290.0, ("Satisfacción", "Satisfaction")),
    ];
    sheet(k, l, 2020.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("DOS FORMAS DE TRABAJAR", "TWO WAYS TO WORK"),
                l.pick("¿En casa o\nen la oficina?", "Home or\nthe office?"),
                l.pick(
                    "Lo que gana y lo que pide cada una.",
                    "What each one gives and what it asks for.",
                ),
            ),
        );
        let wide = (ROOM - 40.0) / 2.0;
        let sides = [
            (
                "home",
                k.main,
                l.pick("En casa", "At home"),
                l.pick(
                    "Sin viajes diarios\nHorario flexible\nMás silencio\nMenos contacto",
                    "No daily commute\nFlexible hours\nMore quiet\nLess contact",
                ),
            ),
            (
                "building",
                k.other,
                l.pick("En la oficina", "At the office"),
                l.pick(
                    "Ayuda inmediata\nEquipo a la mano\nHorario fijo\nTiempo de viaje",
                    "Help right there\nTools at hand\nFixed hours\nTravel time",
                ),
            ),
        ];
        for (i, (icon, fill, name, says)) in sides.iter().enumerate() {
            let x = M + (wide + 40.0) * i as f64;
            block(d, p, (x, 610.0, wide, 610.0), WHITE, 28.0);
            block(d, p, (x, 610.0, wide, 14.0), fill, 7.0);
            disc(d, p, (x + 40.0, 664.0, 116.0, 116.0), fill);
            d.icon_at(p, (x + 98.0, 722.0, 60.0), icon, WHITE);
            put(
                d,
                p,
                (x + 40.0, 810.0, wide - 80.0),
                name,
                font(k.head, 42.0, k.ink).bold().line(0.95),
            );
            put(
                d,
                p,
                (x + 40.0, 890.0, wide - 80.0),
                says,
                font(k.body, 30.0, k.soft).line(1.65),
            );
        }
        title(
            d,
            p,
            k,
            1320.0,
            l.pick("Qué tan a gusto trabajan", "How happy people are"),
        );
        figure(
            d,
            p,
            (k, l),
            (M, 1420.0, ROOM, 420.0),
            ChartKind::Comparison,
            |i| {
                (i.reference, i.value, i.max) = (Some(64.0), Some(81.0), 100.0);
                i.label = l.pick("Satisfacción", "Satisfaction").to_owned();
                i.suffix = l.pick(" %", "%").to_owned();
                i.words.before = l.pick("Oficina", "Office").to_owned();
                i.words.after = l.pick("Casa", "Home").to_owned();
            },
        );
    })
}

pub(super) fn bike_or_car(l: Lang) -> Document {
    let k = GRASS;
    let cuts = [
        (560.0, ("Tiempo", "Time")),
        (1320.0, ("Costo al mes", "Cost a month")),
    ];
    sheet(k, l, 1990.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("MOVERSE POR LA CIUDAD", "GETTING AROUND TOWN"),
                l.pick("¿Bicicleta\no carro?", "Bike\nor car?"),
                l.pick(
                    "El mismo recorrido, contado en minutos y en dinero.",
                    "The same trips, told in minutes and in money.",
                ),
            ),
        );
        title(
            d,
            p,
            k,
            600.0,
            l.pick("Minutos según la distancia", "Minutes by distance"),
        );
        chart(
            d,
            p,
            k,
            (M, 690.0, ROOM, 570.0),
            ChartKind::GroupedColumns,
            &[
                &[
                    l.pick("Distancia", "Distance"),
                    l.pick("Bicicleta", "Bike"),
                    l.pick("Carro", "Car"),
                ],
                &["2 km", "9", "14"],
                &["5 km", "21", "26"],
                &["8 km", "34", "33"],
                &["12 km", "52", "41"],
            ],
            |c| {
                (c.legend, c.grid, c.axis) = (true, true, true);
                c.numbers = ChartLabels::Value;
            },
        );
        title(
            d,
            p,
            k,
            1350.0,
            l.pick("Lo que cuesta cada mes", "What it costs each month"),
        );
        let wide = (ROOM - 40.0) / 2.0;
        let costs = [
            ("bike", k.main, l.pick("Bicicleta", "Bike"), "$ 12"),
            ("car", k.other, l.pick("Carro", "Car"), "$ 185"),
        ];
        for (i, (icon, fill, name, cost)) in costs.iter().enumerate() {
            let x = M + (wide + 40.0) * i as f64;
            block(d, p, (x, 1450.0, wide, 350.0), WHITE, 28.0);
            d.icon_at(p, (x + 92.0, 1530.0, 76.0), icon, fill);
            put(
                d,
                p,
                (x + 40.0, 1600.0, wide - 80.0),
                cost,
                font(k.head, 72.0, k.ink).bold().line(0.8),
            );
            put(
                d,
                p,
                (x + 40.0, 1706.0, wide - 80.0),
                name,
                font(k.body, 32.0, k.soft),
            );
        }
    })
}

// ---------------------------------------------------------------- processes

pub(super) fn order_to_door(l: Lang) -> Document {
    let k = STEEL;
    let cuts = [
        (560.0, ("Los pasos", "The steps")),
        (1620.0, ("A tiempo", "On time")),
    ];
    sheet(k, l, 2260.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("PASO A PASO", "STEP BY STEP"),
                l.pick("Del pedido\na tu puerta", "From order\nto your door"),
                l.pick(
                    "Qué pasa desde que compras hasta que recibes.",
                    "What happens from the moment you buy.",
                ),
            ),
        );
        let steps = [
            (
                "shopping-cart",
                l.pick("Haces tu pedido", "You order"),
                l.pick(
                    "Te llega la confirmación al correo.",
                    "You get the confirmation by email.",
                ),
            ),
            (
                "credit-card",
                l.pick("Revisamos el pago", "We check the payment"),
                l.pick("Tarda menos de una hora.", "It takes less than an hour."),
            ),
            (
                "package",
                l.pick("Empacamos", "We pack"),
                l.pick(
                    "Con materiales que puedes reciclar.",
                    "With materials you can recycle.",
                ),
            ),
            (
                "truck",
                l.pick("Sale a reparto", "It is on its way"),
                l.pick(
                    "Sigue el camino desde tu teléfono.",
                    "Follow it from your phone.",
                ),
            ),
            (
                "home",
                l.pick("Lo recibes", "You receive it"),
                l.pick("Entre uno y tres días después.", "One to three days later."),
            ),
        ];
        block(d, p, (M + 51.0, 660.0, 6.0, 800.0), k.pale, 3.0);
        for (i, (icon, name, says)) in steps.iter().enumerate() {
            let y = 620.0 + 190.0 * i as f64;
            step(d, p, k, (M, y, ROOM - 110.0), icon, (name, says));
            put(
                d,
                p,
                (W - M - 110.0, y + 2.0, 110.0),
                &(i + 1).to_string(),
                font(k.head, 76.0, k.pale).bold().right().line(0.8),
            );
        }
        block(d, p, (0.0, 1640.0, W, 460.0), k.pale, 0.0);
        figure(
            d,
            p,
            (k, l),
            (M, 1690.0, 360.0, 360.0),
            ChartKind::ProgressRing,
            |i| {
                i.value = Some(94.0);
                i.label = l.pick("a tiempo", "on time").to_owned();
            },
        );
        let end = put(
            d,
            p,
            (500.0, 1750.0, 496.0),
            l.pick("Casi siempre a tiempo", "Nearly always on time"),
            font(k.head, 44.0, k.ink).bold().line(0.95),
        );
        put(
            d,
            p,
            (500.0, end + 12.0, 496.0),
            l.pick(
                "94 de cada 100 pedidos llegan el día prometido.",
                "94 out of 100 orders arrive on the promised day.",
            ),
            font(k.body, 30.0, k.soft).line(1.05),
        );
    })
}

pub(super) fn recycle_at_home(l: Lang) -> Document {
    let k = GRASS;
    let cuts = [
        (560.0, ("Separa", "Sort")),
        (1330.0, ("Los pasos", "The steps")),
    ];
    sheet(k, l, 2210.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("GUÍA PARA LA CASA", "A GUIDE FOR HOME"),
                l.pick("Reciclar\nes fácil", "Recycling\nis easy"),
                l.pick(
                    "Tres bolsas y cuatro pasos son suficientes.",
                    "Three bags and four steps are enough.",
                ),
            ),
        );
        title(
            d,
            p,
            k,
            600.0,
            l.pick("Qué va en cada bolsa", "What goes in each bag"),
        );
        let wide = (ROOM - 60.0) / 3.0;
        let bags = [
            (
                "bottle",
                "#FFFFFF",
                k.ink,
                l.pick("Blanca", "White"),
                l.pick(
                    "Plástico\nVidrio\nMetal\nPapel",
                    "Plastic\nGlass\nMetal\nPaper",
                ),
            ),
            (
                "trash",
                "#2E3B33",
                WHITE,
                l.pick("Negra", "Black"),
                l.pick(
                    "Servilletas\nPapel sucio\nIcopor\nColillas",
                    "Napkins\nDirty paper\nFoam\nCigarettes",
                ),
            ),
            (
                "leaf",
                k.main,
                WHITE,
                l.pick("Verde", "Green"),
                l.pick(
                    "Cáscaras\nRestos\nHojas\nCafé",
                    "Peels\nLeftovers\nLeaves\nCoffee",
                ),
            ),
        ];
        for (i, (icon, fill, ink, name, says)) in bags.iter().enumerate() {
            let x = M + (wide + 30.0) * i as f64;
            block(d, p, (x, 700.0, wide, 560.0), fill, 28.0);
            d.icon_at(p, (x + wide / 2.0, 790.0, 100.0), icon, ink);
            put(
                d,
                p,
                (x + 16.0, 870.0, wide - 32.0),
                name,
                font(k.head, 40.0, ink).bold().center().line(0.95),
            );
            put(
                d,
                p,
                (x + 16.0, 950.0, wide - 32.0),
                says,
                font(k.body, 29.0, ink).center().line(1.65),
            );
        }
        title(d, p, k, 1360.0, l.pick("Cómo hacerlo", "How to do it"));
        let steps = [
            (
                "droplet",
                l.pick("Enjuaga", "Rinse"),
                l.pick(
                    "Quita los restos de comida.",
                    "Take off what is left of the food.",
                ),
            ),
            (
                "wind",
                l.pick("Seca", "Dry"),
                l.pick("Lo mojado daña el papel.", "Wet things spoil the paper."),
            ),
            (
                "box",
                l.pick("Aplasta", "Flatten"),
                l.pick("Ocupa menos espacio.", "It takes less room."),
            ),
            (
                "recycle",
                l.pick("Entrega", "Hand it over"),
                l.pick("El día de tu recolección.", "On your collection day."),
            ),
        ];
        let half = (ROOM - 40.0) / 2.0;
        for (i, (icon, name, says)) in steps.iter().enumerate() {
            let x = M + (half + 40.0) * (i % 2) as f64;
            let y = 1480.0 + 270.0 * (i / 2) as f64;
            step(d, p, k, (x, y, half), icon, (name, says));
        }
    })
}

// ---------------------------------------------------------------- timelines

pub(super) fn our_story(l: Lang) -> Document {
    let k = PAPER;
    let cuts = [(560.0, ("La historia", "The story"))];
    sheet(k, l, 2100.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("PANADERÍA LA ESPIGA", "THE WHEAT EAR BAKERY"),
                l.pick("Quince años\nde pan", "Fifteen years\nof bread"),
                l.pick(
                    "Los momentos que nos trajeron hasta aquí.",
                    "The moments that brought us here.",
                ),
            ),
        );
        let moments = [
            (
                "2011",
                l.pick("Un horno en casa", "An oven at home"),
                l.pick(
                    "Horneábamos para los vecinos los domingos.",
                    "We baked for our neighbours on Sundays.",
                ),
            ),
            (
                "2014",
                l.pick("La primera tienda", "The first shop"),
                l.pick(
                    "Dos mesas, un mostrador y mucha fila.",
                    "Two tables, a counter and a long queue.",
                ),
            ),
            (
                "2018",
                l.pick("Escuela de pan", "Bread school"),
                l.pick(
                    "Más de 300 personas aprendieron a amasar.",
                    "Over 300 people learned to knead.",
                ),
            ),
            (
                "2022",
                l.pick("Harina local", "Local flour"),
                l.pick(
                    "Compramos el trigo a doce familias.",
                    "We buy our wheat from twelve families.",
                ),
            ),
            (
                "2026",
                l.pick("Tres barrios", "Three neighbourhoods"),
                l.pick(
                    "Abrimos dos tiendas más este año.",
                    "We opened two more shops this year.",
                ),
            ),
        ];
        block(d, p, (337.0, 640.0, 6.0, 1230.0), k.pale, 3.0);
        for (i, (year, name, says)) in moments.iter().enumerate() {
            let y = 630.0 + 265.0 * i as f64;
            put(
                d,
                p,
                (M, y, 220.0),
                year,
                font(k.head, 72.0, k.main).line(0.85),
            );
            disc(d, p, (320.0, y + 20.0, 40.0, 40.0), k.main);
            disc(d, p, (331.0, y + 31.0, 18.0, 18.0), k.paper);
            let end = put(
                d,
                p,
                (410.0, y + 6.0, W - M - 410.0),
                name,
                font(k.head, 44.0, k.ink).line(0.95),
            );
            put(
                d,
                p,
                (410.0, end + 6.0, W - M - 410.0),
                says,
                font(k.body, 30.0, k.soft).line(1.05),
            );
        }
    })
}

pub(super) fn launch_plan(l: Lang) -> Document {
    let k = SKY;
    let cuts = [
        (560.0, ("Los meses", "The months")),
        (1620.0, ("El avance", "Progress")),
    ];
    sheet(k, l, 2370.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("PLAN DE SEIS MESES", "SIX-MONTH PLAN"),
                l.pick("Camino al\nlanzamiento", "The road\nto launch"),
                l.pick(
                    "Qué hace el equipo cada mes, de la idea al estreno.",
                    "What the team does each month, from idea to launch.",
                ),
            ),
        );
        let months = [
            (
                l.pick("ENE", "JAN"),
                "bulb",
                l.pick("Idea", "Idea"),
                l.pick("Hablar con 20 clientes", "Talk to 20 customers"),
            ),
            (
                l.pick("FEB", "FEB"),
                "search",
                l.pick("Prueba", "Trial"),
                l.pick("Un modelo en papel", "A model on paper"),
            ),
            (
                l.pick("MAR", "MAR"),
                "hammer",
                l.pick("Construir", "Build"),
                l.pick("Primera versión útil", "First useful version"),
            ),
            (
                l.pick("ABR", "APR"),
                "users",
                l.pick("Invitados", "Guests"),
                l.pick("50 personas la usan", "50 people use it"),
            ),
            (
                l.pick("MAY", "MAY"),
                "checklist",
                l.pick("Ajustes", "Fixes"),
                l.pick("Corregir lo que falla", "Mend what fails"),
            ),
            (
                l.pick("JUN", "JUN"),
                "rocket",
                l.pick("Estreno", "Launch"),
                l.pick("Abrimos a todos", "Open to everyone"),
            ),
        ];
        let wide = (ROOM - 40.0) / 2.0;
        for (i, (month, icon, name, says)) in months.iter().enumerate() {
            let x = M + (wide + 40.0) * (i % 2) as f64;
            let y = 610.0 + 330.0 * (i / 2) as f64;
            block(d, p, (x, y, wide, 290.0), WHITE, 24.0);
            block(
                d,
                p,
                (x, y, 12.0, 290.0),
                if i == 5 { k.other } else { k.main },
                6.0,
            );
            put(
                d,
                p,
                (x + 40.0, y + 30.0, 200.0),
                month,
                font(k.body, 28.0, k.main).bold().spaced(3.0),
            );
            d.icon_at(p, (x + wide - 70.0, y + 62.0, 60.0), icon, k.main);
            put(
                d,
                p,
                (x + 40.0, y + 92.0, wide - 80.0),
                name,
                font(k.head, 42.0, k.ink).bold().line(0.95),
            );
            put(
                d,
                p,
                (x + 40.0, y + 162.0, wide - 80.0),
                says,
                font(k.body, 28.0, k.soft).line(1.05),
            );
        }
        title(
            d,
            p,
            k,
            1650.0,
            l.pick("Tareas terminadas", "Tasks finished"),
        );
        chart(
            d,
            p,
            k,
            (M, 1740.0, ROOM, 440.0),
            ChartKind::Area,
            &[
                &[l.pick("Mes", "Month"), l.pick("Tareas", "Tasks")],
                &[months[0].0, "6"],
                &[months[1].0, "14"],
                &[months[2].0, "29"],
                &[months[3].0, "41"],
                &[months[4].0, "56"],
                &[months[5].0, "64"],
            ],
            |c| (c.axis, c.grid) = (true, true),
        );
    })
}

// ------------------------------------------------------------------ reports

pub(super) fn monthly_report(l: Lang) -> Document {
    let k = STEEL;
    let cuts = [
        (560.0, ("Resultados", "Results")),
        (1180.0, ("Ventas", "Sales")),
        (1830.0, ("Canales", "Channels")),
    ];
    sheet(k, l, 2560.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("INFORME MENSUAL", "MONTHLY REPORT"),
                l.pick("Junio en\ncifras", "June in\nfigures"),
                l.pick(
                    "Lo más importante del mes en una sola página.",
                    "The most important of the month on a single page.",
                ),
            ),
        );
        title(d, p, k, 600.0, l.pick("Resultados", "Results"));
        let wide = (ROOM - 40.0) / 2.0;
        let cards = [
            (l.pick("Ventas", "Sales"), 1250.0, 1000.0, ""),
            (l.pick("Clientes nuevos", "New customers"), 84.0, 70.0, ""),
            (l.pick("Pedidos", "Orders"), 312.0, 325.0, ""),
            (l.pick("A tiempo", "On time"), 96.0, 92.0, l.pick(" %", "%")),
        ];
        for (i, (name, now, before, unit)) in cards.iter().enumerate() {
            let x = M + (wide + 40.0) * (i % 2) as f64;
            let y = 690.0 + 240.0 * (i / 2) as f64;
            figure(
                d,
                p,
                (k, l),
                (x, y, wide, 210.0),
                ChartKind::ResultCard,
                |i| {
                    (i.value, i.reference) = (Some(*now), Some(*before));
                    (i.label, i.suffix) = ((*name).to_owned(), (*unit).to_owned());
                },
            );
        }
        title(d, p, k, 1210.0, l.pick("Ventas por mes", "Sales by month"));
        chart(
            d,
            p,
            k,
            (M, 1300.0, ROOM, 480.0),
            ChartKind::Line,
            &[
                &[l.pick("Mes", "Month"), l.pick("Ventas", "Sales")],
                &[l.pick("Ene", "Jan"), "820"],
                &[l.pick("Feb", "Feb"), "910"],
                &[l.pick("Mar", "Mar"), "870"],
                &[l.pick("Abr", "Apr"), "1040"],
                &[l.pick("May", "May"), "1000"],
                &[l.pick("Jun", "Jun"), "1250"],
            ],
            |c| {
                (c.axis, c.grid, c.markers) = (true, true, true);
                c.scale = Some(Box::new(gafira_doc::ChartScale {
                    mark: Some(1100.0),
                    mark_label: l.pick("Meta", "Goal").to_owned(),
                    ..Default::default()
                }));
            },
        );
        title(
            d,
            p,
            k,
            1860.0,
            l.pick("De dónde vienen", "Where they come from"),
        );
        chart(
            d,
            p,
            k,
            (M, 1950.0, ROOM, 430.0),
            ChartKind::StackedRows,
            &[
                &[
                    l.pick("Mes", "Month"),
                    l.pick("Tienda", "Shop"),
                    l.pick("En línea", "Online"),
                ],
                &[l.pick("Abr", "Apr"), "61", "39"],
                &[l.pick("May", "May"), "55", "45"],
                &[l.pick("Jun", "Jun"), "48", "52"],
            ],
            |c| {
                c.legend = true;
                c.numbers = ChartLabels::Percent;
                c.scale = Some(Box::new(gafira_doc::ChartScale {
                    whole: true,
                    ..Default::default()
                }));
            },
        );
    })
}

pub(super) fn busy_hours(l: Lang) -> Document {
    let k = PAPER;
    let cuts = [
        (560.0, ("Las horas", "The hours")),
        (1450.0, ("La espera", "The wait")),
    ];
    sheet(k, l, 2110.0, &cuts, |d, p| {
        heading(
            d,
            p,
            k,
            500.0,
            (
                l.pick("INFORME DE SERVICIO", "SERVICE REPORT"),
                l.pick("Las horas\ncon más gente", "Our busiest\nhours"),
                l.pick(
                    "Visitas por día y franja, para organizar los turnos.",
                    "Visits by day and time, to plan the shifts.",
                ),
            ),
        );
        title(
            d,
            p,
            k,
            600.0,
            l.pick("Visitas por franja", "Visits by time of day"),
        );
        chart(
            d,
            p,
            k,
            (M, 690.0, ROOM, 700.0),
            ChartKind::HeatMap,
            &[
                &[l.pick("Día", "Day"), "8–11", "11–14", "14–17", "17–20"],
                &[l.pick("Lunes", "Monday"), "18", "42", "25", "38"],
                &[l.pick("Martes", "Tuesday"), "15", "47", "22", "35"],
                &[l.pick("Miércoles", "Wednesday"), "21", "51", "28", "44"],
                &[l.pick("Jueves", "Thursday"), "19", "49", "31", "52"],
                &[l.pick("Viernes", "Friday"), "27", "63", "40", "71"],
                &[l.pick("Sábado", "Saturday"), "55", "78", "66", ""],
            ],
            |c| {
                (c.legend, c.numbers) = (true, ChartLabels::Value);
                c.shades = Some(Box::new(Shades {
                    none_words: l.pick("Cerrado", "Closed").to_owned(),
                    ..Shades::default()
                }));
            },
        );
        block(d, p, (0.0, 1470.0, W, 480.0), k.pale, 0.0);
        figure(
            d,
            p,
            (k, l),
            (M, 1520.0, 420.0, 370.0),
            ChartKind::Gauge,
            |i| {
                (i.value, i.max) = (Some(8.0), 20.0);
                i.label = l.pick("Espera", "Wait").to_owned();
                i.suffix = " min".to_owned();
            },
        );
        let end = put(
            d,
            p,
            (560.0, 1560.0, 436.0),
            l.pick("Ocho minutos de espera", "An eight-minute wait"),
            font(k.head, 46.0, k.ink).line(0.95),
        );
        put(
            d,
            p,
            (560.0, end + 12.0, 436.0),
            l.pick(
                "El viernes en la tarde hace falta una persona más.",
                "One more person is needed on Friday evenings.",
            ),
            font(k.body, 30.0, k.soft).line(1.05),
        );
    })
}
