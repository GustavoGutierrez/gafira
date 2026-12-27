//! The maps by regions and what gives a value its colour (S177-16, S177-18).
//! The outlines are of Natural Earth, in the public domain; the codes, the
//! ones of ISO 3166, and of DANE for Colombia.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use gafira_color::{Color, ColorSpaceId, Rgba};
use gafira_doc::{ChartKind, ChartLabels, ChartNode, Shades};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _, Vec2};

use crate::data::{Data, plain, read};
use crate::paths::{marker, stroke};
use crate::scale::ticks;
use crate::scene::{Anchor, Scene, lighter, over, with_alpha};

/// A region of a map: a department, a state, a country.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    /// Its code, a text: the first digit may be a zero.
    pub code: &'static str,
    /// Its other code: the end of the one of ISO 3166-2, or the one of three
    /// letters of a country.
    pub iso: &'static str,
    /// Its name in Spanish.
    pub name: &'static str,
    pub english: &'static str,
    /// Where its name goes.
    at: Point,
    outline: BezPath,
}

/// San Andrés y Providencia, drawn apart and larger.
const APART: &str = "88";

/// A map: its regions, by their codes, and the boxes around what is drawn
/// apart.
#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    pub id: &'static str,
    pub regions: Vec<Region>,
    frames: Vec<Rect>,
    /// What all of it takes.
    whole: Rect,
}

macro_rules! maps {
    ($($id:literal $file:literal),* $(,)?) => {
        /// The maps there are, the ones of several countries first.
        pub const MAPS: &[&str] = &[$($id),*];
        static ALL: [(&str, LazyLock<Map>); MAPS.len()] = [$((
            $id,
            LazyLock::new(|| {
                parsed($id, include_str!(concat!("../../../assets/maps/", $file, ".txt")))
            }),
        )),*];
    };
}

maps!(
    "world" "world",
    "latam" "latam",
    "south_america" "south_america",
    "north_america" "north_america",
    "europe" "europe",
    "africa" "africa",
    "asia" "asia",
    "oceania" "oceania",
    "co" "colombia",
    "ar" "ar",
    "bo" "bo",
    "br" "br",
    "ca" "ca",
    "cl" "cl",
    "cr" "cr",
    "cu" "cu",
    "do" "do",
    "ec" "ec",
    "es" "es",
    "gt" "gt",
    "hn" "hn",
    "mx" "mx",
    "ni" "ni",
    "pa" "pa",
    "pe" "pe",
    "pt" "pt",
    "py" "py",
    "sv" "sv",
    "us" "us",
    "uy" "uy",
    "ve" "ve",
);

/// The map a chart takes when it says none.
pub const COLOMBIA: &str = "co";

/// The map called `id`, if there is one; the one of Colombia for no name.
#[must_use]
pub fn map_of(id: &str) -> Option<&'static Map> {
    let id = if id.is_empty() { COLOMBIA } else { id };
    let found = ALL.iter().find(|(name, _)| *name == id)?;
    Some(&found.1)
}

/// The map of `chart`.
#[must_use]
pub fn chart_map(chart: &ChartNode) -> Option<&'static Map> {
    map_of(chart.shades.as_ref().map_or("", |s| &s.map))
}

/// The file of a map; `tools/gen_maps.py` says how it is written.
fn parsed(id: &'static str, text: &'static str) -> Map {
    let mut regions: Vec<Region> = Vec::new();
    let mut frames = Vec::new();
    let mut step = 1;
    // North is up.
    let point = |x: i32, y: i32| Point::new(f64::from(x) / 1e4, -f64::from(y) / 1e4);
    let pairs = |line: &'static str| {
        let mut n = line.split(' ').filter_map(|v| v.parse::<i32>().ok());
        std::iter::from_fn(move || Some((n.next()?, n.next()?)))
    };
    let first = |words| {
        pairs(words)
            .next()
            .map_or(Point::ZERO, |(x, y)| point(x, y))
    };
    for line in text.lines() {
        let words: Vec<&'static str> = line.split('|').collect();
        let (code, iso, name, english, at) = match words[..] {
            ["=", size] => {
                step = size.parse().unwrap_or(1);
                continue;
            }
            ["#", corners] => {
                let ends: Vec<Point> = pairs(corners).map(|(x, y)| point(x, y)).collect();
                if let [a, b] = ends[..] {
                    frames.push(Rect::from_points(a, b));
                }
                continue;
            }
            [code, iso, name, at] => (code, iso, name, name, at),
            [code, iso, name, english, at] => (code, iso, name, english, at),
            _ => {
                let Some(region) = regions.last_mut() else {
                    continue;
                };
                let (mut x, mut y) = (0, 0);
                for (i, (dx, dy)) in pairs(line).enumerate() {
                    (x, y) = (x + dx * step, y + dy * step);
                    if i == 0 {
                        region.outline.move_to(point(x, y));
                    } else {
                        region.outline.line_to(point(x, y));
                    }
                }
                region.outline.close_path();
                continue;
            }
        };
        regions.push(Region {
            code,
            iso,
            name,
            english,
            at: first(at),
            outline: BezPath::new(),
        });
    }
    if id == COLOMBIA {
        let (to, frame) = apart();
        frames.push(frame);
        for region in regions.iter_mut().filter(|r| r.code == APART) {
            region.outline = grown(&region.outline, to);
            region.at = Point::new(frame.center().x, frame.y1);
        }
    }
    let outlines = regions.iter().map(|r| r.outline.bounding_box());
    let whole = outlines.chain(frames.iter().copied());
    let whole = whole.reduce(|a, b| a.union(b)).unwrap_or_default();
    Map {
        id,
        regions,
        frames,
        whole,
    }
}

/// `words` in small letters, with no accents and no marks.
fn simple(words: &str) -> String {
    let letters = words.trim().chars().flat_map(char::to_lowercase);
    letters
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            c => c,
        })
        .filter(|c| c.is_alphanumeric())
        .collect()
}

impl Region {
    /// Its name in the language called `lang`; the Spanish one for a
    /// language the maps have no names in.
    #[must_use]
    pub fn named(&self, lang: &str) -> &'static str {
        match lang {
            "en" => self.english,
            _ => self.name,
        }
    }

    fn is_called(&self, words: &str) -> bool {
        simple(self.name) == words || simple(self.english) == words
    }
}

/// Other names people write.
fn usual<'a>(map: &Map, words: &'a str) -> &'a str {
    match (map.id, words) {
        ("co", "bogota" | "bogotadistritocapital" | "distritocapital") => "bogotadc",
        ("co", "valle") => "valledelcauca",
        ("co", "guajira") => "laguajira",
        (
            "co",
            "sanandres"
            | "archipielagodesanandresprovidenciaysantacatalina"
            | "sanandresprovidenciaysantacatalina",
        ) => "sanandresyprovidencia",
        ("mx", "cdmx" | "distritofederal" | "df") => "ciudaddemexico",
        ("mx", "edomex") => "estadodemexico",
        ("us", "washingtondc") => "districtofcolumbia",
        ("es", "vizcaya") => "bizkaia",
        ("es", "guipuzcoa") => "gipuzkoa",
        ("es", "acoruna" | "coruna") => "lacoruna",
        ("es", "girona") => "gerona",
        ("es", "lleida") => "lerida",
        ("es", "ourense") => "orense",
        ("es", "baleares" | "islasbaleares") => "illesbalears",
        ("es", "tenerife") => "santacruzdetenerife",
        ("co" | "mx" | "us" | "es", words) => words,
        (_, "eeuu" | "estadosunidosdeamerica" | "unitedstatesofamerica") => "estadosunidos",
        (_, "uk" | "granbretana" | "greatbritain" | "inglaterra") => "reinounido",
        (_, "holanda" | "holland") => "paisesbajos",
        (_, "republicacheca" | "czechrepublic") => "chequia",
        (_, "myanmar") => "birmania",
        (_, "arabiasaudi") => "arabiasaudita",
        (_, "turkiye") => "turquia",
        (_, "swazilandia" | "suazilandia") => "esuatini",
        (_, "cotedivoire") => "costademarfil",
        (_, "republicademocraticadelcongo" | "democraticrepublicofthecongo") => "rddelcongo",
        (_, "republicadelcongo" | "republicofthecongo") => "congo",
        (_, words) => words,
    }
}

/// The region of `map` that `words` name: by its code as it is written, zero
/// and all, or by its name.
#[must_use]
pub fn region(map: &'static Map, words: &str) -> Option<&'static Region> {
    let words = words.trim();
    let country = words
        .split_once('-')
        .filter(|(c, _)| c.eq_ignore_ascii_case(map.id));
    let iso = country.map_or(words, |(_, rest)| rest);
    let coded = |r: &&Region| r.code == words || r.code == iso || r.iso == iso;
    if let Some(found) = map.regions.iter().find(coded) {
        return Some(found);
    }
    let words = simple(words);
    if words.is_empty() {
        return None;
    }
    let words = usual(map, &words);
    map.regions.iter().find(|r| r.is_called(words))
}

/// The region `words` may stand for, for someone to say so: a code that lost
/// its zero, or a name with letters over.
#[must_use]
pub fn likely(map: &'static Map, words: &str) -> Option<&'static Region> {
    let words = words.trim();
    if words.len() == 1 && words.chars().all(|c| c.is_ascii_digit()) {
        return region(map, &format!("0{words}"));
    }
    let words = simple(words);
    let within = |r: &&Region| {
        [r.name, r.english].into_iter().map(simple).any(|name| {
            words.len() > 3 && (name.len() > 3 && words.contains(&name) || name.starts_with(&words))
        })
    };
    // The longest name: «Norte de Santander» has another in it.
    map.regions
        .iter()
        .filter(within)
        .max_by_key(|r| r.name.len())
}

/// The column of `chart` that says the departments: the one that names the
/// most.
pub(crate) fn key_column(chart: &ChartNode) -> Option<usize> {
    let map = chart_map(chart)?;
    let named = |c: usize| {
        let rows = 1..chart.rows();
        rows.filter(|r| region(map, chart.cell(*r, c)).is_some())
            .count()
    };
    let mut best: Option<(usize, usize)> = None;
    for c in 0..chart.columns {
        let count = named(c);
        if count > best.map_or(0, |b| b.1) {
            best = Some((c, count));
        }
    }
    best.map(|b| b.0)
}

/// The rows of a chart on the map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Joined {
    /// The value of each department and how it is written, by its code. One
    /// with no value is not here: it is not a zero.
    pub values: BTreeMap<&'static str, (f64, String)>,
    /// What names no department.
    pub unknown: Vec<String>,
    /// The departments with more than one row: the first one counts.
    pub twice: Vec<&'static str>,
}

/// What of the data of `chart` is on the map and what is not.
#[must_use]
pub fn joined(chart: &ChartNode) -> Joined {
    join(chart, &read(chart))
}

fn join(chart: &ChartNode, data: &Data) -> Joined {
    let mut out = Joined::default();
    let mut seen = Vec::new();
    let same = chart.shades.as_ref().map(|s| &s.same);
    let map = chart_map(chart);
    let region = |words: &str| map.and_then(|map| region(map, words));
    for (row, label) in data.labels.iter().enumerate() {
        let said = same.and_then(|same| same.get(label));
        let Some(found) = said.map_or_else(|| region(label), |code| region(code)) else {
            if !out.unknown.contains(label) {
                out.unknown.push(label.clone());
            }
            continue;
        };
        if seen.contains(&found.code) {
            if !out.twice.contains(&found.code) {
                out.twice.push(found.code);
            }
            continue;
        }
        seen.push(found.code);
        if let Some(series) = data.series.first()
            && let Some(v) = series.values.get(row).copied().flatten()
        {
            let words = series.words.get(row).cloned().unwrap_or_default();
            out.values.insert(found.code, (v, words));
        }
    }
    out
}

/// The colours of the values.
struct Bands {
    /// Where one ends and the next begins.
    limits: Vec<f64>,
    colors: Vec<Color>,
    none: Color,
}

fn mixed(a: Color, b: Color, share: f32) -> Color {
    let (Color::Srgb(a), Color::Srgb(b)) =
        (a.convert(ColorSpaceId::Srgb), b.convert(ColorSpaceId::Srgb))
    else {
        return b;
    };
    let mix = |a: f32, b: f32| a + (b - a) * share;
    Color::Srgb(Rgba::new(
        mix(a.r, b.r),
        mix(a.g, b.g),
        mix(a.b, b.b),
        mix(a.a, b.a),
    ))
}

/// The limits `chart` parts `values` at: the ones written, or round ones.
#[must_use]
pub fn limits(chart: &ChartNode, values: &[f64], percent: bool) -> Vec<f64> {
    let shades = chart.shades.as_deref();
    if let Some(shades) = shades.filter(|s| !s.limits.is_empty()) {
        let k = if percent { 100.0 } else { 1.0 };
        return shades.limits.iter().map(|v| v / k).collect();
    }
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if min >= max {
        return Vec::new();
    }
    let steps = shades.map_or(Shades::STEPS, |s| s.steps);
    let ends = ticks(min, max, usize::from(steps));
    let mut inner = ends.get(1..ends.len() - 1).unwrap_or_default().to_vec();
    inner.truncate(Shades::MAX_LIMITS);
    inner
}

impl Bands {
    fn of(chart: &ChartNode, values: &[f64], percent: bool) -> Self {
        let limits = limits(chart, values, percent);
        let shades = chart.shades.as_deref();
        let high = chart.colors.first().copied().unwrap_or(chart.text.color);
        let low = shades
            .and_then(|s| s.low)
            .unwrap_or_else(|| lighter(high, 0.8));
        // Few limits: the casts are exact.
        let last = limits.len().max(1) as f32;
        let colors = (0..=limits.len())
            .map(|i| {
                mixed(
                    low,
                    high,
                    if limits.is_empty() {
                        1.0
                    } else {
                        i as f32 / last
                    },
                )
            })
            .collect();
        let gray = Color::Srgb(Rgba::new(0.87, 0.88, 0.9, 1.0));
        Self {
            limits,
            colors,
            none: shades.and_then(|s| s.none).unwrap_or(gray),
        }
    }

    fn color(&self, v: f64) -> Color {
        let at = self.limits.iter().filter(|l| v >= **l).count();
        self.colors[at.min(self.colors.len() - 1)]
    }
}

/// A row of the legend: its width, and the colour, the words and the width
/// of each entry.
type KeyRow = (f64, Vec<(Color, String, f64)>);

/// The source at the bottom and, over it, what each colour says.
fn key(scene: &mut Scene<'_>, area: &mut Rect, bands: &Bands, missing: bool) {
    let shades = scene.chart.shades.as_deref();
    let source = shades.map_or("", |s| s.source.trim()).to_owned();
    if !source.is_empty() {
        let size = scene.size * 0.8;
        if let Some(text) = scene.fit(&source, area.width() / 0.8) {
            let at = Point::new(area.x0, area.y1);
            let color = with_alpha(scene.chart.text.color, 0.75);
            scene.sized(&text, at, (Anchor::Start, Anchor::End), color, size);
            area.y1 -= size * 1.6;
        }
    }
    if !scene.chart.legend {
        return;
    }
    let say = |v: f64| scene.with_unit(plain(v, scene.data.percent, scene.data.comma));
    let limits = &bands.limits;
    let mut entries: Vec<(Color, String)> = Vec::new();
    if let (Some(first), Some(last)) = (limits.first(), limits.last()) {
        entries.push((bands.colors[0], format!("< {}", say(*first))));
        for (i, pair) in limits.windows(2).enumerate() {
            let words = format!("{} – {}", say(pair[0]), say(pair[1]));
            entries.push((bands.colors[i + 1], words));
        }
        entries.push((bands.colors[limits.len()], format!("≥ {}", say(*last))));
    }
    if missing {
        let words = shades.map_or("", |s| s.none_words.trim());
        let words = if words.is_empty() { "—" } else { words };
        entries.push((bands.none, words.to_owned()));
    }
    let (mark, tall) = (scene.size * 0.8, scene.size * 1.5);
    let mut rows: Vec<KeyRow> = Vec::new();
    for (color, text) in entries {
        let width = mark * 1.5 + scene.width(&text);
        let wide = width + scene.size;
        match rows.last_mut() {
            Some((used, row)) if *used + width <= area.width() => {
                *used += wide;
                row.push((color, text, wide));
            }
            _ => rows.push((wide, vec![(color, text, wide)])),
        }
    }
    rows.truncate((area.height() / 3.0 / tall).max(0.0) as usize);
    // Few rows: the cast is exact.
    let top = area.y1 - tall * rows.len() as f64;
    let line = with_alpha(scene.chart.text.color, 0.35);
    for (r, (used, row)) in rows.into_iter().enumerate() {
        let y = top + tall * (r as f64 + 0.5);
        let mut x = area.center().x - (used - scene.size) / 2.0;
        for (color, text, wide) in row {
            let square = Rect::from_center_size((x + mark / 2.0, y), (mark, mark)).to_path(0.1);
            let edge = stroke(&square, (scene.size * 0.06).max(0.25));
            scene.fill(square, color);
            scene.fill(edge, line);
            let at = Point::new(x + mark * 1.5, y);
            scene.words(&text, at, Anchor::Start, Anchor::Middle);
            x += wide;
        }
    }
    area.y1 = top - scene.size * 0.4;
}

/// The islands that lie apart, larger, in a box by the coast.
fn apart() -> (Affine, Rect) {
    // The box, in degrees: the sea at the top left of the map.
    let frame = Rect::new(-81.6, -12.45, -78.9, -10.35);
    let near = Point::new(-81.0, -13.05);
    (Affine::translate(frame.center() - near), frame)
}

/// Each piece of `outline` six times as large around its middle.
fn grown(outline: &BezPath, to: Affine) -> BezPath {
    let mut out = BezPath::new();
    let mut piece = BezPath::new();
    for el in outline.elements() {
        piece.push(*el);
        if matches!(el, kurbo::PathEl::ClosePath) {
            let middle = piece.bounding_box().center().to_vec2();
            let grow = Affine::translate(middle) * Affine::scale(6.0) * Affine::translate(-middle);
            out.extend(
                (to * grow * std::mem::take(&mut piece))
                    .elements()
                    .iter()
                    .copied(),
            );
        }
    }
    out
}

/// The map.
pub(crate) fn map(scene: &mut Scene<'_>, mut area: Rect) {
    let Some(map) = chart_map(scene.chart) else {
        return;
    };
    let joined = join(scene.chart, &scene.data);
    let values: Vec<f64> = joined.values.values().map(|v| v.0).collect();
    let bands = Bands::of(scene.chart, &values, scene.data.percent);
    key(
        scene,
        &mut area,
        &bands,
        joined.values.len() < map.regions.len(),
    );
    let whole = map.whole;
    if area.width() < 1.0 || area.height() < 1.0 {
        return;
    }
    let k = (area.width() / whole.width()).min(area.height() / whole.height());
    let place = Affine::translate(area.center().to_vec2())
        * Affine::scale(k)
        * Affine::translate(-whole.center().to_vec2());
    let edge = scene.chart.weight.min(k * 0.2);
    let light = Color::Srgb(Rgba::new(1.0, 1.0, 1.0, 1.0));
    for region in &map.regions {
        let path = place * region.outline.clone();
        let value = joined.values.get(region.code);
        let color = value.map_or(bands.none, |(v, _)| bands.color(*v));
        scene.fill(path.clone(), color);
        scene.fill(stroke(&path, edge), light);
    }
    let faint = with_alpha(scene.chart.text.color, 0.35);
    for frame in &map.frames {
        let around = stroke(&(place * frame.to_path(0.1)), (scene.size * 0.06).max(0.25));
        scene.fill(around, faint);
    }
    let most = values.iter().map(|v| v.abs()).fold(0.0, f64::max);
    let at = |region: &Region| place * region.at;
    let radius = |region: &Region| {
        let value = joined.values.get(region.code);
        let value = value.filter(|_| scene.chart.markers && most > 0.0);
        value.map_or(0.0, |(v, _)| (k * 0.55 * (v.abs() / most).sqrt()).max(0.5))
    };
    let radii: Vec<f64> = map.regions.iter().map(radius).collect();
    if scene.chart.markers && most > 0.0 {
        let color = scene.chart.text.color;
        for (region, radius) in map.regions.iter().zip(&radii) {
            if *radius > 0.0 {
                let circle = marker(0, at(region), *radius);
                scene.fill(stroke(&circle, edge.max(0.5)), light);
                scene.fill(circle, with_alpha(color, 0.55));
            }
        }
    }
    names(scene, map, (&joined, &bands), (&at, &radii, area, place));
}

/// Where a department is drawn.
type Places<'a> = (&'a dyn Fn(&Region) -> Point, &'a [f64], Rect, Affine);

/// The names and the values, the ones of the largest first; one that does
/// not fit in its department is left out, and counted: someone can move it.
fn names(
    scene: &mut Scene<'_>,
    map: &'static Map,
    (joined, bands): (&Joined, &Bands),
    (at, radii, area, place): Places<'_>,
) {
    let numbers = scene.chart.numbers != ChartLabels::None;
    if !(scene.chart.names || numbers) {
        return;
    }
    let shades = scene.chart.shades.as_deref();
    let moved: BTreeMap<String, [f64; 2]> = shades.map(|s| s.moved.clone()).unwrap_or_default();
    let lang = shades.map_or("", |s| &s.lang).to_owned();
    let mut order: Vec<&Region> = map.regions.iter().collect();
    let size = |r: &Region| r.outline.bounding_box().area();
    // The ones someone placed go first: they are never left out.
    order.sort_by(|a, b| {
        let first = |r: &Region| !moved.contains_key(r.code);
        first(a).cmp(&first(b)).then(size(b).total_cmp(&size(a)))
    });
    let mut taken: Vec<Rect> = Vec::new();
    let line = scene.line();
    for region in order {
        let value = joined.values.get(region.code);
        let apart = map.id == COLOMBIA && region.code == APART;
        let mut lines: Vec<String> = Vec::new();
        if scene.chart.names {
            lines.push(region.named(&lang).to_owned());
        }
        if numbers && let Some((_, words)) = value {
            lines.push(scene.with_unit(words.clone()));
        }
        if lines.is_empty() {
            continue;
        }
        let wide = lines.iter().map(|l| scene.width(l)).fold(0.0, f64::max);
        // Two lines at most: the cast is exact.
        let tall = line * lines.len() as f64;
        let from = at(region);
        let off = moved.get(region.code);
        let by = off.map_or(Vec2::ZERO, |[x, y]| {
            Vec2::new(x * area.width(), y * area.height())
        });
        let mut middle = from + by;
        // Under its marker.
        let radius = map.regions.iter().zip(radii).find(|(r, _)| *r == region);
        if let Some((_, radius)) = radius.filter(|(_, radius)| **radius > 0.0)
            && off.is_none()
        {
            middle.y += radius + tall / 2.0;
        }
        if apart && off.is_none() {
            // Under its box.
            middle.y += tall * 0.6;
            middle.x = middle.x.max(area.x0 + wide / 2.0);
        }
        let room = Rect::from_center_size(middle, (wide, tall));
        // Words half over a neighbour, or over the sea, cannot be read.
        let inside = || {
            let outline = place * region.outline.clone();
            let (x, y) = (wide * 0.46, tall * 0.4);
            [(-x, -y), (0.0, -y), (x, -y), (-x, y), (0.0, y), (x, y)]
                .into_iter()
                .all(|by| outline.contains(middle + Vec2::from(by)))
        };
        let fits = apart || off.is_some() || inside();
        if !fits || off.is_none() && taken.iter().any(|t| t.overlaps(room)) {
            scene.hidden += 1;
            continue;
        }
        taken.push(room);
        let away = by.hypot() > line;
        if away {
            let mut path = BezPath::new();
            path.move_to(from);
            // As far as the words.
            let part = (wide / 2.0 / by.x.abs()).min(tall / 2.0 / by.y.abs());
            path.line_to(middle - by * part.min(1.0));
            let color = with_alpha(scene.chart.text.color, 0.6);
            scene.fill(stroke(&path, (scene.size * 0.07).max(0.25)), color);
        }
        // Over the sea, or over its own colour.
        let color = if away || apart {
            scene.chart.text.color
        } else {
            over(value.map_or(bands.none, |(v, _)| bands.color(*v)))
        };
        for (i, words) in lines.iter().enumerate() {
            let y = room.y0 + line * (i as f64 + 0.5);
            let at = Point::new(middle.x, y);
            scene.words_in(words, at, (Anchor::Middle, Anchor::Middle), color);
        }
    }
}

/// The heat map: a row for each label, a column for each series.
pub(crate) fn heat(scene: &mut Scene<'_>, mut area: Rect) {
    let all = || scene.data.series.iter().flat_map(|s| &s.values);
    let values: Vec<f64> = all().flatten().copied().collect();
    let missing = all().any(Option::is_none);
    let bands = Bands::of(scene.chart, &values, scene.data.percent);
    key(scene, &mut area, &bands, missing);
    let (rows, columns) = (scene.data.labels.len(), scene.data.series.len());
    let mut plot = area;
    if scene.chart.names {
        let widest = scene.data.labels.iter().map(|l| scene.width(l));
        let widest = widest.fold(0.0, f64::max);
        plot.x0 += widest.min(area.width() * 0.35) + scene.size * 0.6;
        plot.y0 += scene.line() * 1.2;
    }
    if plot.width() < 1.0 || plot.height() < 1.0 {
        return;
    }
    // Few rows and columns: the casts are exact.
    let (w, h) = (plot.width() / columns as f64, plot.height() / rows as f64);
    let gap = w.min(h) * scene.chart.gap * 0.3;
    let round = w.min(h) * scene.chart.round * 0.5;
    for c in 0..columns {
        for r in 0..rows {
            let value = scene.data.series[c].values.get(r).copied().flatten();
            let color = value.map_or(bands.none, |v| bands.color(v));
            let x = plot.x0 + w * c as f64;
            let y = plot.y0 + h * r as f64;
            let cell = Rect::new(x, y, x + w, y + h).inset(-gap / 2.0);
            scene.fill(cell.to_rounded_rect(round).to_path(0.05), color);
            let words = value.and_then(|_| scene.number(c, r, 0.0));
            if let Some(words) = words
                && scene.line() <= h
                && let Some((words, size)) = scene.squeezed(&words, w * 0.9)
            {
                let middle = (Anchor::Middle, Anchor::Middle);
                scene.sized(&words, cell.center(), middle, over(color), size);
            }
        }
    }
    if !scene.chart.names {
        return;
    }
    // One in every few when they do not fit.
    let every = (scene.line() / h).ceil().max(1.0) as usize;
    for r in 0..rows {
        let name = scene.data.labels[r].clone();
        let room = plot.x0 - area.x0 - scene.size * 0.6;
        let text = scene.fit(&name, room + 0.5).filter(|_| r % every == 0);
        scene.hidden += usize::from(text.as_ref() != Some(&name));
        if let Some(text) = text {
            let y = plot.y0 + h * (r as f64 + 0.5);
            let at = Point::new(plot.x0 - scene.size * 0.6, y);
            scene.words(&text, at, Anchor::End, Anchor::Middle);
        }
    }
    for c in 0..columns {
        let name = scene.data.series[c].name.clone();
        let text = scene.fit(&name, w * 0.95);
        scene.hidden += usize::from(text.as_ref() != Some(&name));
        if let Some(text) = text {
            let x = plot.x0 + w * (c as f64 + 0.5);
            let at = Point::new(x, plot.y0 - scene.line() * 0.2);
            scene.words(&text, at, Anchor::Middle, Anchor::End);
        }
    }
}

/// Whether the colours of a kind say how much, and not which.
#[must_use]
pub const fn shaded(kind: ChartKind) -> bool {
    matches!(kind, ChartKind::Map | ChartKind::HeatMap)
}

impl Map {
    /// How wide and how tall it is, for a box it fills.
    #[must_use]
    pub fn size(&self) -> (f64, f64) {
        (self.whole.width(), self.whole.height())
    }
}
