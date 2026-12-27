//! Charts of one figure (spec 177): the card with its number, the symbols
//! filled as far as it goes and the two bars compared.

use gafira_doc::{ChartLabels, ChartNode, Indicator, Symbol};
use kurbo::{Affine, BezPath, Circle, PathEl, Point, Rect, RoundedRect, Shape as _, Vec2};

use crate::data::{Data, Series};
use crate::paths::TOLERANCE;
use crate::scene::{Anchor, Scene, with_alpha};

/// What the kinds shared with the charts of data read of `figure`.
pub(crate) fn data(figure: &Indicator) -> Data {
    Data {
        labels: vec![figure.label.clone()],
        groups: Vec::new(),
        series: vec![Series {
            column: 0,
            name: String::new(),
            values: vec![figure.value],
            words: vec![figure.value.map_or_else(String::new, |v| amount(figure, v))],
        }],
        comma: figure.comma,
        percent: false,
    }
}

/// `v` with the decimals of `figure` and its thousands apart, without unit.
fn digits(figure: &Indicator, v: f64) -> String {
    let places = figure.decimals.unwrap_or(Indicator::MAX_DECIMALS);
    let mut text = format!("{:.*}", usize::from(places), v.abs());
    if figure.decimals.is_none() && text.contains('.') {
        let kept = text.trim_end_matches('0').trim_end_matches('.').len();
        text.truncate(kept);
    }
    let (thousands, mark) = if figure.comma { ('.', ',') } else { (',', '.') };
    let (whole, rest) = text
        .split_once('.')
        .map_or((text.as_str(), None), |(whole, rest)| (whole, Some(rest)));
    let mut out = String::new();
    for (i, digit) in whole.chars().enumerate() {
        // With decimal commas, a number of four figures takes no mark.
        let marked = whole.len() > if figure.comma { 4 } else { 3 };
        if i > 0 && marked && (whole.len() - i).is_multiple_of(3) {
            out.push(thousands);
        }
        out.push(digit);
    }
    if let Some(rest) = rest {
        out.push(mark);
        out.push_str(rest);
    }
    out
}

/// The sign of `v` as `text` shows it: none when it was rounded to zero.
fn sign(v: f64, text: &str, plus: bool) -> &'static str {
    let zero = !text.chars().any(|c| matches!(c, '1'..='9'));
    match v {
        _ if zero => "",
        v if v < 0.0 => "-",
        _ if plus => "+",
        _ => "",
    }
}

/// `v` as `figure` writes it, with its prefix and its unit.
#[must_use]
pub fn amount(figure: &Indicator, v: f64) -> String {
    with_sign(figure, v, false)
}

fn with_sign(figure: &Indicator, v: f64, plus: bool) -> String {
    if !v.is_finite() {
        return figure.words.no_data.clone();
    }
    let text = digits(figure, v);
    let sign = sign(v, &text, plus);
    let space = if figure.suffix.is_empty() || figure.suffix.starts_with('%') && !figure.comma {
        ""
    } else {
        " "
    };
    format!("{sign}{}{text}{space}{}", figure.prefix, figure.suffix)
}

/// `share` as a percentage: whole, unless the decimals are chosen.
#[must_use]
pub fn percent(figure: &Indicator, share: f64, plus: bool) -> String {
    if !share.is_finite() {
        return figure.words.no_data.clone();
    }
    let bare = Indicator {
        decimals: Some(figure.decimals.unwrap_or(0)),
        prefix: String::new(),
        suffix: "%".to_owned(),
        ..figure.clone()
    };
    with_sign(&bare, share * 100.0, plus)
}

/// The number of a progress, if it is written.
pub(crate) fn written(chart: &ChartNode, figure: &Indicator) -> Option<String> {
    if chart.numbers == ChartLabels::None {
        return None;
    }
    let no_data = || figure.words.no_data.clone();
    Some(match chart.numbers {
        ChartLabels::Percent => figure
            .share()
            .map_or_else(no_data, |share| percent(figure, share, false)),
        _ => figure.value.map_or_else(no_data, |v| amount(figure, v)),
    })
}

/// How the value changed: `+18 (+25 %)`; what it says without a base.
fn change(figure: &Indicator) -> Option<String> {
    let change = figure.change()?;
    let more = with_sign(figure, change, true);
    Some(match figure.growth() {
        Some(growth) => format!("{more} ({})", percent(figure, growth, true)),
        None if figure.words.no_base.is_empty() => more,
        None => format!("{more} · {}", figure.words.no_base),
    })
}

/// What `chart` says, for who does not see it: its label, its value and its
/// range.
#[must_use]
pub fn spoken(chart: &ChartNode) -> Option<String> {
    let figure = chart.figure()?;
    let value = figure
        .value
        .map_or_else(|| figure.words.no_data.clone(), |v| amount(figure, v));
    let mut out = if figure.label.is_empty() {
        value
    } else {
        format!("{}: {value}", figure.label)
    };
    if chart.kind.needs_indicator() && chart.kind != gafira_doc::ChartKind::Pictogram {
        if let Some(change) = change(figure) {
            out = format!("{out}, {change}");
        }
        return Some(out);
    }
    if let Some(share) = figure.share() {
        out = format!("{out}, {}", percent(figure, share, false));
    }
    let (min, max) = (amount(figure, figure.min), amount(figure, figure.max));
    Some(format!("{out} ({min} – {max})"))
}

/// The way a value went: an arrow, or a line when it did not move, so the
/// colour is not what says it.
fn arrow(at: Point, side: f64, change: f64) -> BezPath {
    let half = side / 2.0;
    if change == 0.0 {
        return Rect::from_center_size(at, (side, side * 0.22)).to_path(TOLERANCE);
    }
    let tip = if change > 0.0 { -half } else { half };
    let mut path = BezPath::new();
    path.move_to(at + Vec2::new(0.0, tip));
    path.line_to(at + Vec2::new(half, -tip));
    path.line_to(at + Vec2::new(-half, -tip));
    path.close_path();
    path
}

/// The arrow and the words of the change, from `at` on, the middle of the
/// line.
fn change_line(scene: &mut Scene<'_>, figure: &Indicator, at: Point, room: f64) {
    let (Some(text), Some(change)) = (change(figure), figure.change()) else {
        return;
    };
    let side = scene.size * 0.7;
    let ink = scene.chart.text.color;
    scene.fill(arrow(at + Vec2::new(side / 2.0, 0.0), side, change), ink);
    let start = side + scene.size * 0.4;
    if let Some((text, size)) = scene.squeezed(&text, room - start) {
        let at = at + Vec2::new(start, 0.0);
        scene.sized(&text, at, (Anchor::Start, Anchor::Middle), ink, size);
    }
}

pub(crate) fn card(scene: &mut Scene<'_>, area: Rect) {
    let Some(figure) = scene.chart.figure() else {
        return;
    };
    let (color, ink) = (scene.color(0), scene.chart.text.color);
    let least = area.width().min(area.height());
    let radius = scene.chart.round * least / 4.0;
    let shape = RoundedRect::from_rect(area, radius).to_path(TOLERANCE);
    scene.fill(shape, with_alpha(color, 0.12));
    let pad = scene.size.min(least * 0.15);
    let bar = pad * 0.35;
    let mark = Rect::new(
        area.x0 + pad,
        area.y0 + pad,
        area.x0 + pad + bar,
        area.y1 - pad,
    );
    scene.fill(
        RoundedRect::from_rect(mark, bar / 2.0).to_path(TOLERANCE),
        color,
    );
    let (left, right) = (mark.x1 + pad, area.x1 - pad);
    let room = right - left;
    if room <= 0.0 {
        return;
    }
    let named = scene.chart.names && !figure.label.trim().is_empty();
    let moved = figure.change().is_some();
    let line = scene.line();
    let rest = line * (f64::from(u8::from(named)) + f64::from(u8::from(moved)));
    let tall = (area.height() - pad * 2.0 - rest).max(scene.size * 0.5);
    let number = figure
        .value
        .map_or_else(|| figure.words.no_data.clone(), |v| amount(figure, v));
    // As large as the card takes, up to four times the words.
    let wide = scene.width(&number).max(0.1);
    let k = (room / wide).min(tall / line).clamp(0.2, 4.0);
    let mut y = area.center().y - (rest + line * k) / 2.0;
    if named {
        if let Some((text, size)) = scene.squeezed(&figure.label, room) {
            let at = Point::new(left, y + line / 2.0);
            scene.sized(&text, at, (Anchor::Start, Anchor::Middle), ink, size);
        }
        y += line;
    }
    let at = Point::new(left, y + line * k / 2.0);
    let size = scene.size * k;
    scene.sized(&number, at, (Anchor::Start, Anchor::Middle), ink, size);
    y += line * k;
    change_line(scene, figure, Point::new(left, y + line / 2.0), room);
}

/// The outline of `symbol` in a box of side one.
fn outline(symbol: Symbol) -> BezPath {
    let polygon = |points: &[(f64, f64)]| {
        let mut path = BezPath::new();
        for (i, p) in points.iter().enumerate() {
            if i == 0 {
                path.move_to(*p);
            } else {
                path.line_to(*p);
            }
        }
        path.close_path();
        path
    };
    // The circles of a unit box, seen large.
    let fine = 1e-3;
    match symbol {
        Symbol::Circle => Circle::new((0.5, 0.5), 0.46).to_path(fine),
        Symbol::Square => RoundedRect::new(0.06, 0.06, 0.94, 0.94, 0.12).to_path(fine),
        Symbol::House => polygon(&[
            (0.5, 0.05),
            (0.97, 0.48),
            (0.84, 0.48),
            (0.84, 0.94),
            (0.16, 0.94),
            (0.16, 0.48),
            (0.03, 0.48),
        ]),
        Symbol::Star => {
            let points: Vec<(f64, f64)> = (0..10)
                .map(|i| {
                    let radius = if i % 2 == 0 { 0.5 } else { 0.21 };
                    let p = crate::paths::polar(Point::new(0.5, 0.53), radius, f64::from(i) / 10.0);
                    (p.x, p.y)
                })
                .collect();
            polygon(&points)
        }
        Symbol::Heart => {
            let mut path = BezPath::new();
            path.move_to((0.5, 0.93));
            path.curve_to((0.2, 0.7), (0.03, 0.52), (0.03, 0.32));
            path.curve_to((0.03, 0.02), (0.4, -0.02), (0.5, 0.25));
            path.curve_to((0.6, -0.02), (0.97, 0.02), (0.97, 0.32));
            path.curve_to((0.97, 0.52), (0.8, 0.7), (0.5, 0.93));
            path.close_path();
            path
        }
        Symbol::Drop => {
            let mut path = BezPath::new();
            path.move_to((0.5, 0.04));
            path.curve_to((0.62, 0.26), (0.83, 0.42), (0.83, 0.64));
            path.curve_to((0.83, 0.84), (0.68, 0.96), (0.5, 0.96));
            path.curve_to((0.32, 0.96), (0.17, 0.84), (0.17, 0.64));
            path.curve_to((0.17, 0.42), (0.38, 0.26), (0.5, 0.04));
            path.close_path();
            path
        }
        Symbol::Person => {
            let mut path = Circle::new((0.5, 0.2), 0.16).to_path(fine);
            let body = RoundedRect::new(0.24, 0.41, 0.76, 0.97, (0.24, 0.24, 0.08, 0.08));
            path.extend(body.to_path(fine).elements().iter().copied());
            path
        }
    }
}

/// The part of `path` left of `x`: each of its outlines cut by the line.
fn left_of(path: &BezPath, x: f64) -> BezPath {
    let mut rings: Vec<Vec<Point>> = Vec::new();
    kurbo::flatten(path, TOLERANCE, |el| match el {
        PathEl::MoveTo(p) => rings.push(vec![p]),
        PathEl::LineTo(p) => {
            if let Some(ring) = rings.last_mut() {
                ring.push(p);
            }
        }
        _ => {}
    });
    let mut out = BezPath::new();
    for ring in rings {
        let mut kept: Vec<Point> = Vec::new();
        for (i, b) in ring.iter().enumerate() {
            let a = ring[(i + ring.len() - 1) % ring.len()];
            if (a.x <= x) != (b.x <= x) {
                kept.push(a.lerp(*b, (x - a.x) / (b.x - a.x)));
            }
            if b.x <= x {
                kept.push(*b);
            }
        }
        if kept.len() > 2 {
            out.move_to(kept[0]);
            for p in &kept[1..] {
                out.line_to(*p);
            }
            out.close_path();
        }
    }
    out
}

/// The columns that make `count` squares the largest in `w` × `h`, and their
/// side.
fn arrange(count: u8, w: f64, h: f64) -> (u8, f64) {
    let mut best = (1, 0.0);
    for columns in 1..=count.max(1) {
        let rows = count.max(1).div_ceil(columns);
        let side = (w / f64::from(columns)).min(h / f64::from(rows));
        // A tie goes to the wider one.
        if side >= best.1 - 1e-9 {
            best = (columns, side);
        }
    }
    best
}

pub(crate) fn pictogram(scene: &mut Scene<'_>, mut area: Rect) {
    let Some(figure) = scene.chart.figure() else {
        return;
    };
    let ink = scene.chart.text.color;
    let line = scene.line();
    // The same in words, below.
    let mut words = Vec::new();
    match (scene.chart.numbers, figure.value) {
        (ChartLabels::None, _) => {}
        (_, None) => words.push(figure.words.no_data.clone()),
        (ChartLabels::Percent, Some(_)) => words.extend(written(scene.chart, figure)),
        (ChartLabels::Value, Some(v)) => words.push(format!(
            "{} / {}",
            amount(figure, v),
            amount(figure, figure.max)
        )),
    }
    if scene.chart.names && !figure.label.trim().is_empty() {
        words.push(figure.label.clone());
    }
    // Few lines: the cast is exact.
    let foot = (words.len() as f64 * line).min(area.height() * 0.5);
    area.y1 -= foot;
    for (i, text) in words.iter().enumerate() {
        let y = area.y1 + line * (i as f64 + 0.5);
        if let Some((text, size)) = scene.squeezed(text, area.width()) {
            let at = Point::new(area.center().x, y);
            scene.sized(&text, at, (Anchor::Middle, Anchor::Middle), ink, size);
        }
    }
    let (columns, side) = arrange(figure.symbols, area.width(), area.height());
    let rows = figure.symbols.div_ceil(columns);
    let start = Point::new(
        area.center().x - side * f64::from(columns) / 2.0,
        area.center().y - side * f64::from(rows) / 2.0,
    );
    let one = outline(figure.symbol);
    let full = figure.proportion().unwrap_or(0.0) * f64::from(figure.symbols);
    let color = scene.color(0);
    let gap = 0.08;
    for i in 0..figure.symbols {
        let at = Vec2::new(f64::from(i % columns), f64::from(i / columns)) + Vec2::new(gap, gap);
        let to = Affine::translate(start.to_vec2())
            * Affine::scale(side)
            * Affine::translate(at)
            * Affine::scale(1.0 - gap * 2.0);
        let path = to * one.clone();
        let part = full - f64::from(i);
        // What a sum leaves below a thousandth is not seen.
        if part >= 1.0 - 1e-3 {
            scene.fill(path, color);
            continue;
        }
        scene.fill(path.clone(), with_alpha(color, 0.2));
        if part > 1e-3 {
            let bounds = path.bounding_box();
            scene.fill(left_of(&path, bounds.x0 + bounds.width() * part), color);
        }
    }
}

pub(crate) fn comparison(scene: &mut Scene<'_>, area: Rect) {
    let Some(figure) = scene.chart.figure() else {
        return;
    };
    let line = scene.line();
    let mut top = area.y0;
    if scene.chart.names && !figure.label.trim().is_empty() {
        if let Some((text, size)) = scene.squeezed(&figure.label, area.width()) {
            let at = Point::new(area.x0, top + line / 2.0);
            let ink = scene.chart.text.color;
            scene.sized(&text, at, (Anchor::Start, Anchor::Middle), ink, size);
        }
        top += line * 1.3;
    }
    let moved = figure.change().is_some();
    let foot = if moved { line * 1.4 } else { 0.0 };
    let band = ((area.y1 - foot - top) / 2.0).max(0.0);
    let sides = [
        (&figure.words.before, figure.reference),
        (&figure.words.after, figure.value),
    ];
    // Both from zero, on the same scale.
    let ends = |pick: fn(f64, f64) -> f64| sides.iter().filter_map(|s| s.1).fold(0.0, pick);
    let (least, most) = (ends(f64::min), ends(f64::max));
    let length = most - least;
    let x = |v: f64| {
        if length > 0.0 {
            area.x0 + area.width() * (v - least) / length
        } else {
            area.x0
        }
    };
    for (i, (name, value)) in sides.into_iter().enumerate() {
        let y = top + band * if i == 0 { 0.0 } else { 1.0 };
        let number = value.map_or_else(|| figure.words.no_data.clone(), |v| amount(figure, v));
        let wide = scene.width(&number) + scene.size;
        if let Some(name) = scene.fit(name, area.width() - wide) {
            let at = Point::new(area.x0, y + line / 2.0);
            scene.words(&name, at, Anchor::Start, Anchor::Middle);
        }
        let at = Point::new(area.x1, y + line / 2.0);
        scene.words(&number, at, Anchor::End, Anchor::Middle);
        let tall = ((band - line) * (1.0 - scene.chart.gap * 0.5)).max(0.0);
        let Some(v) = value.filter(|v| *v != 0.0 && tall > 0.0) else {
            continue;
        };
        let (from, to) = (x(v.min(0.0)), x(v.max(0.0)));
        let bar = Rect::new(from, y + line, to, y + line + tall);
        let radius = (scene.chart.round * tall / 2.0).min(bar.width() / 2.0);
        // The one before is fainter, and both have their name.
        let color = with_alpha(scene.color(0), if i == 0 { 0.45 } else { 1.0 });
        scene.fill(
            RoundedRect::from_rect(bar, radius).to_path(TOLERANCE),
            color,
        );
    }
    let at = Point::new(area.x0, area.y1 - line / 2.0);
    change_line(scene, figure, at, area.width());
}
