//! Animated SVG (spec 173, P2): a small declarative part of it. The tracks
//! are taken out of the document and their values written back into it for
//! each instant, so the still renderer draws every frame.

use std::num::NonZeroU32;
use std::ops::Range;

use resvg::{tiny_skia, usvg};
use roxmltree::{Document, Node};

use crate::{Blocker, MAX_PIXELS, MotionError, Picture, corrupt};

/// The most nodes of a document.
const MOST_NODES: u32 = 200_000;
/// The longest lap of several tracks together, in microseconds.
const LONGEST: u64 = 60_000_000;

const ANIMATIONS: [&str; 5] = [
    "animate",
    "set",
    "animateTransform",
    "animateMotion",
    "animateColor",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    Translate,
    Scale,
    Rotate,
}

#[derive(Clone, Debug)]
enum Values {
    Transform {
        kind: Turn,
        sum: bool,
        all: Vec<[f64; 3]>,
    },
    Opacity(Vec<f64>),
    Visibility(&'static str),
}

/// One animation of the document.
#[derive(Clone, Debug)]
struct Track {
    begin: i64,
    /// None never ends, for a value that is only set.
    dur: Option<u64>,
    /// None is without end.
    count: Option<u32>,
    freeze: bool,
    /// Where in the lap each value is.
    times: Vec<f64>,
    values: Values,
}

impl Track {
    /// How long it is at work; none is without end.
    fn length(&self) -> Option<u64> {
        Some(self.dur?.saturating_mul(u64::from(self.count?)))
    }

    /// Where in its lap it is at `at`, from 0 to 1; none when it is not at
    /// work.
    fn share(&self, at: i64) -> Option<f64> {
        let gone = u64::try_from(at - self.begin).ok()?;
        let Some(dur) = self.dur else {
            return Some(0.0);
        };
        if self.length().is_some_and(|length| gone >= length) {
            return self.freeze.then_some(1.0);
        }
        Some((gone % dur) as f64 / dur as f64)
    }

    /// The two values it is between at `share`, and how far.
    fn between(&self, share: f64) -> (usize, usize, f64) {
        let last = self.times.len() - 1;
        let next = self
            .times
            .partition_point(|t| *t <= share)
            .clamp(1, last.max(1));
        if last == 0 {
            return (0, 0, 0.0);
        }
        let (a, b) = (self.times[next - 1], self.times[next]);
        let u = if b > a { (share - a) / (b - a) } else { 1.0 };
        (next - 1, next, u.clamp(0.0, 1.0))
    }
}

/// A place of the text that changes.
#[derive(Clone, Debug)]
enum Hole {
    Drop,
    /// The attribute `transform`: what it holds, and its tracks.
    Transform(String, Vec<Track>),
    /// The attribute `style`, the same.
    Style(String, Vec<Track>),
}

pub(crate) struct Moving {
    text: String,
    holes: Vec<(Range<usize>, Hole)>,
    pub(crate) size: (u32, u32),
    pub(crate) cycle_us: u64,
    pub(crate) plays: Option<NonZeroU32>,
    /// Added to every instant, so tracks that start one after another are
    /// all at work and the lap closes.
    lead: i64,
}

fn parse(bytes: &[u8]) -> Result<Document<'_>, MotionError> {
    let text = std::str::from_utf8(bytes).map_err(corrupt)?;
    // No document types, so no entities either.
    let options = roxmltree::ParsingOptions {
        allow_dtd: false,
        nodes_limit: MOST_NODES,
    };
    Document::parse_with_options(text, options).map_err(corrupt)
}

fn is_animation(node: &Node<'_, '_>) -> bool {
    node.is_element() && ANIMATIONS.contains(&node.tag_name().name())
}

/// Whether style text moves things.
fn style_moves(text: &str) -> bool {
    let text = text.to_ascii_lowercase();
    text.contains("@keyframes")
        || text.contains("@-webkit-keyframes")
        || text.contains("animation:")
        || text.contains("animation-name")
        || text.contains("transition:")
}

/// Whether the drawing `bytes` moves; an error when it does in a way not
/// played here. One that is not XML is left to the still reader.
pub(crate) fn moves(bytes: &[u8]) -> Result<bool, MotionError> {
    let Ok(document) = parse(bytes) else {
        return Ok(false);
    };
    if document.root_element().tag_name().name() != "svg" {
        return Err(MotionError::Unknown);
    }
    let mut moving = false;
    for node in document.descendants().filter(Node::is_element) {
        moving |= is_animation(&node);
        let styled = node.tag_name().name() == "style"
            && node.descendants().filter_map(|n| n.text()).any(style_moves);
        if styled || node.attribute("style").is_some_and(style_moves) {
            return Err(MotionError::Unsupported(Blocker::Active));
        }
    }
    if moving {
        read(&document)?;
    }
    Ok(moving)
}

/// A time as it is written, in microseconds.
fn time(text: &str) -> Option<i64> {
    let text = text.trim();
    let (number, unit) = if let Some(ms) = text.strip_suffix("ms") {
        (ms, 1e3)
    } else {
        (text.strip_suffix('s').unwrap_or(text), 1e6)
    };
    let us = number.trim().parse::<f64>().ok()? * unit;
    // A day at most: it fits.
    (us.is_finite() && us.abs() <= 86_400e6).then(|| us.round() as i64)
}

fn numbers(text: &str) -> Option<Vec<f64>> {
    text.split([',', ' ', '\t', '\n', '\r'])
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<f64>().ok().filter(|n| n.is_finite()))
        .collect()
}

fn track(node: &Node<'_, '_>) -> Result<Track, MotionError> {
    let timing = MotionError::Unsupported(Blocker::Timing);
    let shape = MotionError::Unsupported(Blocker::Shape);
    let kind = node.tag_name().name();
    let get = |name: &str| node.attribute(name).map(str::trim);
    for unknown in ["end", "repeatDur", "min", "max", "keySplines", "path"] {
        if node.has_attribute(unknown) {
            return Err(timing);
        }
    }
    if get("calcMode").is_some_and(|mode| mode != "linear")
        || get("accumulate").is_some_and(|how| how != "none")
    {
        return Err(timing);
    }
    let sum = match get("additive") {
        None | Some("replace") => false,
        Some("sum") if kind == "animateTransform" => true,
        Some(_) => return Err(timing),
    };
    let begin = time(get("begin").unwrap_or("0")).ok_or(timing.clone())?;
    let dur = match get("dur") {
        None | Some("indefinite") if kind == "set" => None,
        other => Some(
            other
                .and_then(time)
                .and_then(|dur| u64::try_from(dur).ok())
                .filter(|dur| *dur > 0)
                .ok_or(timing.clone())?,
        ),
    };
    let count = match get("repeatCount") {
        None => Some(1),
        Some("indefinite") => None,
        Some(n) => Some(
            n.parse::<u32>()
                .ok()
                .filter(|n| *n > 0)
                .ok_or(timing.clone())?,
        ),
    };
    let list: Vec<&str> = if kind == "set" {
        vec![get("to").ok_or(timing.clone())?]
    } else if let Some(values) = get("values") {
        values
            .split(';')
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .collect()
    } else {
        // Only from one value to another: from what it has, or by how much,
        // is not followed.
        match (get("from"), get("to")) {
            (Some(from), Some(to)) => vec![from, to],
            _ => return Err(timing),
        }
    };
    if list.is_empty() {
        return Err(timing);
    }
    let times = match get("keyTimes") {
        Some(written) => {
            let times = numbers(&written.replace(';', " ")).ok_or(timing.clone())?;
            let sorted = times.windows(2).all(|pair| pair[0] <= pair[1]);
            if times.len() != list.len()
                || !sorted
                || times.first() != Some(&0.0)
                || times.last() != Some(&1.0)
            {
                return Err(timing);
            }
            times
        }
        None => {
            let steps = (list.len().max(2) - 1) as f64;
            (0..list.len()).map(|i| i as f64 / steps).collect()
        }
    };
    let values = match (kind, get("attributeName").unwrap_or_default()) {
        ("animateTransform", "transform" | "") => {
            let turn = match get("type").unwrap_or("translate") {
                "translate" => Turn::Translate,
                "scale" => Turn::Scale,
                "rotate" => Turn::Rotate,
                _ => return Err(shape),
            };
            let one = |text: &&str| {
                let n = numbers(text)?;
                let first = *n.first()?;
                let second = match turn {
                    Turn::Scale => first,
                    _ => 0.0,
                };
                Some([
                    first,
                    n.get(1).copied().unwrap_or(second),
                    n.get(2).copied().unwrap_or(0.0),
                ])
            };
            Values::Transform {
                kind: turn,
                sum,
                all: list.iter().map(one).collect::<Option<_>>().ok_or(timing)?,
            }
        }
        ("animate" | "set", "opacity") => {
            let one = |text: &&str| text.parse::<f64>().ok().filter(|n| n.is_finite());
            Values::Opacity(list.iter().map(one).collect::<Option<_>>().ok_or(timing)?)
        }
        ("set", "visibility") => Values::Visibility(match list[0] {
            "visible" => "visible",
            "hidden" | "collapse" => "hidden",
            _ => return Err(timing),
        }),
        _ => return Err(shape),
    };
    Ok(Track {
        begin,
        dur,
        count: if dur.is_none() { Some(1) } else { count },
        freeze: get("fill") == Some("freeze"),
        times,
        values,
    })
}

type Holes = Vec<(Range<usize>, Hole)>;

/// The places of the document that change, in order.
fn read(document: &Document<'_>) -> Result<Holes, MotionError> {
    let text = document.input_text();
    let mut holes: Holes = Vec::new();
    // By the start of the element they change.
    let mut targets: std::collections::BTreeMap<usize, (Node<'_, '_>, Vec<Track>)> =
        std::collections::BTreeMap::new();
    for node in document.descendants().filter(Node::is_element) {
        let name = node.tag_name().name();
        match name {
            "script" | "handler" | "listener" => {
                return Err(MotionError::Unsupported(Blocker::Active));
            }
            "text" => return Err(MotionError::Unsupported(Blocker::Text)),
            "image" | "feImage" => return Err(MotionError::Unsupported(Blocker::External)),
            "foreignObject" | "animateMotion" | "animateColor" => {
                return Err(MotionError::Unsupported(Blocker::Shape));
            }
            _ => {}
        }
        if node.attributes().any(|a| a.name().starts_with("on")) {
            return Err(MotionError::Unsupported(Blocker::Active));
        }
        if !is_animation(&node) {
            continue;
        }
        let link = node
            .attributes()
            .find(|a| a.name() == "href")
            .map(|a| a.value().trim());
        let target = match link {
            Some(link) => {
                let id = link.strip_prefix('#');
                document
                    .descendants()
                    .find(|n| id.is_some() && n.attribute("id") == id)
            }
            None => node.parent_element(),
        };
        let target = target.ok_or_else(|| corrupt("an animation of the SVG has no element"))?;
        if is_animation(&target) || node.children().any(|n| n.is_element()) {
            return Err(MotionError::Unsupported(Blocker::Timing));
        }
        let track = track(&node)?;
        targets
            .entry(target.range().start)
            .or_insert_with(|| (target, Vec::new()))
            .1
            .push(track);
        holes.push((node.range(), Hole::Drop));
    }
    for (start, (node, tracks)) in targets {
        let (turns, styles): (Vec<Track>, Vec<Track>) = tracks
            .into_iter()
            .partition(|track| matches!(track.values, Values::Transform { .. }));
        let tag = &text[start + 1..];
        let end = tag.find(|c: char| c.is_whitespace() || c == '/' || c == '>');
        let after = start + 1 + end.unwrap_or(tag.len());
        let mut hole =
            |name: &str, mut tracks: Vec<Track>, make: fn(String, Vec<Track>) -> Hole| {
                if tracks.is_empty() {
                    return;
                }
                // The one that starts later wins.
                tracks.sort_by_key(|track| track.begin);
                let own = node.attributes().find(|a| a.name() == name);
                let (range, held) = own.map_or((after..after, String::new()), |a| {
                    (a.range(), text[a.range_value()].to_owned())
                });
                holes.push((range, make(held, tracks)));
            };
        hole("transform", turns, Hole::Transform);
        hole("style", styles, Hole::Style);
    }
    holes.sort_by_key(|(range, _)| (range.start, range.end));
    Ok(holes)
}

fn tracks(holes: &Holes) -> impl Iterator<Item = &Track> {
    holes.iter().flat_map(|(_, hole)| match hole {
        Hole::Drop => &[][..],
        Hole::Transform(_, tracks) | Hole::Style(_, tracks) => tracks,
    })
}

fn common(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { common(b, a % b) }
}

/// How long a lap is, how many there are and what is added to its instants.
fn lap(holes: &Holes) -> (u64, Option<NonZeroU32>, i64) {
    let endless: Vec<&Track> = tracks(holes)
        .filter(|t| t.length().is_none() && t.dur.is_some())
        .collect();
    let latest = |begin: i64| u64::try_from(begin).unwrap_or(0);
    // When everything that ends has ended.
    let done = tracks(holes)
        .filter(|t| t.length().is_some() || t.dur.is_none())
        .map(|t| latest(t.begin.saturating_add_unsigned(t.length().unwrap_or(0))))
        .max();
    let mut durations = endless.iter().filter_map(|t| t.dur);
    let longest = durations.clone().max();
    let Some(longest) = longest else {
        // Up to the instant after its end, which is how it stays.
        return (done.unwrap_or(0) + 1, Some(NonZeroU32::MIN), 0);
    };
    let whole = durations
        .try_fold(1u64, |all, dur| {
            (all / common(all, dur))
                .checked_mul(dur)
                .filter(|all| *all <= LONGEST)
        })
        .unwrap_or(longest);
    let up = |to: u64| to.div_ceil(whole).max(1).saturating_mul(whole);
    match done {
        Some(done) => (up(done), None, 0),
        None => {
            let begin = endless.iter().map(|t| latest(t.begin)).max().unwrap_or(0);
            let lead = begin.div_ceil(whole).saturating_mul(whole);
            (whole, None, i64::try_from(lead).unwrap_or(0))
        }
    }
}

fn written(kind: Turn, v: [f64; 3]) -> String {
    match kind {
        Turn::Translate => format!("translate({} {})", v[0], v[1]),
        Turn::Scale => format!("scale({} {})", v[0], v[1]),
        Turn::Rotate => format!("rotate({} {} {})", v[0], v[1], v[2]),
    }
}

impl Moving {
    /// The moving drawing in `bytes`; none when it is still.
    pub(crate) fn read(bytes: &[u8]) -> Result<Option<Self>, MotionError> {
        if !moves(bytes)? {
            return Ok(None);
        }
        let document = parse(bytes)?;
        let holes = read(&document)?;
        let (cycle_us, plays, lead) = lap(&holes);
        let mut moving = Self {
            text: document.input_text().to_owned(),
            holes,
            size: (0, 0),
            cycle_us,
            plays,
            lead,
        };
        let size = moving.tree(0)?.size();
        // Checked just after: a size is positive.
        let side = |v: f32| v.ceil().max(1.0) as u32;
        moving.size = (side(size.width()), side(size.height()));
        if u64::from(moving.size.0) * u64::from(moving.size.1) > MAX_PIXELS {
            return Err(MotionError::TooLarge);
        }
        Ok(Some(moving))
    }

    /// The document as it is at `at`.
    fn text_at(&self, at: i64) -> String {
        let mut out = String::with_capacity(self.text.len() + 256);
        let mut from = 0;
        for (range, hole) in &self.holes {
            out.push_str(&self.text[from..range.start]);
            from = range.end;
            match hole {
                Hole::Drop => {}
                Hole::Transform(own, tracks) => {
                    let mut value = own.clone();
                    for track in tracks {
                        let Values::Transform { kind, sum, all } = &track.values else {
                            continue;
                        };
                        let Some(share) = track.share(at) else {
                            continue;
                        };
                        let (a, b, u) = track.between(share);
                        let mixed = [0, 1, 2].map(|i| all[a][i] + (all[b][i] - all[a][i]) * u);
                        let now = written(*kind, mixed);
                        value = if *sum { format!("{value} {now}") } else { now };
                    }
                    out.push_str(&format!(" transform=\"{}\"", quoted(&value)));
                }
                Hole::Style(own, tracks) => {
                    let mut value = own.clone();
                    for track in tracks {
                        let Some(share) = track.share(at) else {
                            continue;
                        };
                        match &track.values {
                            Values::Opacity(all) => {
                                let (a, b, u) = track.between(share);
                                let now = (all[a] + (all[b] - all[a]) * u).clamp(0.0, 1.0);
                                value.push_str(&format!(";opacity:{now}"));
                            }
                            Values::Visibility(now) => {
                                value.push_str(&format!(";visibility:{now}"));
                            }
                            Values::Transform { .. } => {}
                        }
                    }
                    out.push_str(&format!(" style=\"{}\"", quoted(&value)));
                }
            }
        }
        out.push_str(&self.text[from..]);
        out
    }

    fn tree(&self, at: i64) -> Result<usvg::Tree, MotionError> {
        let text = self.text_at(at + self.lead);
        usvg::Tree::from_str(&text, &usvg::Options::default()).map_err(corrupt)
    }

    pub(crate) fn draw(&self, at_us: u64, (w, h): (u32, u32)) -> Result<Picture, MotionError> {
        let tree = self.tree(i64::try_from(at_us).unwrap_or(0))?;
        let mut target =
            tiny_skia::Pixmap::new(w, h).ok_or_else(|| corrupt("the SVG has no size"))?;
        let fit = tiny_skia::Transform::from_scale(
            w as f32 / tree.size().width(),
            h as f32 / tree.size().height(),
        );
        resvg::render(&tree, fit, &mut target.as_mut());
        Ok(Picture {
            width: w,
            height: h,
            rgba: target.take(),
        })
    }
}

/// A value for an attribute between double quotes: what it held may have
/// been between single ones.
fn quoted(value: &str) -> String {
    value.replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(inside: &str, us: i64) -> String {
        let text = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10">{inside}</svg>"#
        );
        let moving = Moving::read(text.as_bytes()).expect("read").expect("moves");
        moving.text_at(us)
    }

    fn refused(inside: &str) -> MotionError {
        let text = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10">{inside}</svg>"#
        );
        moves(text.as_bytes()).expect_err("refused")
    }

    // P2: a value per property and instant, and what is left at the end.
    #[test]
    fn s173_p2_values_are_written_for_each_instant() {
        let turn = r#"<g transform="scale(2)"><animateTransform attributeName="transform" type="rotate" from="0 5 5" to="360 5 5" dur="2s" repeatCount="indefinite"/></g>"#;
        assert!(at(turn, 500_000).contains(r#" transform="rotate(90 5 5)">"#));
        let sum = turn.replace("dur=", r#"additive="sum" dur="#);
        assert!(at(&sum, 500_000).contains(r#"transform="scale(2) rotate(90 5 5)""#));
        let fade = |fill: &str| {
            format!(
                r#"<g style="opacity:.3"><animate attributeName="opacity" values="0;1;0" dur="400ms" begin="1s" {fill}/></g>"#
            )
        };
        assert!(at(&fade(""), 0).contains(r#"style="opacity:.3""#));
        assert!(at(&fade(""), 1_100_000).contains(";opacity:0.5"));
        assert!(at(&fade(""), 1_400_000).contains(r#"style="opacity:.3""#));
        assert!(at(&fade(r#"fill="freeze""#), 9_000_000).contains(";opacity:0\""));
        let set = r#"<g><set attributeName="visibility" to="hidden" begin="1s"/></g>"#;
        assert!(!at(set, 999_999).contains("hidden"));
        assert!(at(set, 1_000_000).contains("visibility:hidden"));
    }

    #[test]
    fn s173_p2_what_is_out_of_the_profile_is_named() {
        let unsupported = |b| MotionError::Unsupported(b);
        let turn = r#"<g><animateTransform attributeName="transform" type="rotate" from="0" to="9" dur="1s"/></g>"#;
        assert_eq!(
            refused(&format!("<script/>{turn}")),
            unsupported(Blocker::Active)
        );
        assert_eq!(
            refused(&turn.replace("<g>", r#"<g onclick="x()">"#)),
            unsupported(Blocker::Active)
        );
        assert_eq!(
            refused("<style>@keyframes a{to{opacity:0}}</style>"),
            unsupported(Blocker::Active)
        );
        assert_eq!(
            refused(&turn.replace("dur=", r#"begin="click" dur="#)),
            unsupported(Blocker::Timing)
        );
        assert_eq!(
            refused(&turn.replace("rotate", "skewX")),
            unsupported(Blocker::Shape)
        );
        assert_eq!(
            refused(r#"<g><animateMotion dur="1s" path="M0 0L9 9"/></g>"#),
            unsupported(Blocker::Shape)
        );
        assert_eq!(
            refused(&format!(r#"<image href="/etc/x.png"/>{turn}"#)),
            unsupported(Blocker::External)
        );
    }

    // Tracks that start one after another close their lap.
    #[test]
    fn s173_p2_the_lap_of_several_tracks() {
        let dot = |begin: &str, dur: &str| {
            format!(
                r#"<g><animate attributeName="opacity" from="0" to="1" dur="{dur}" begin="{begin}" repeatCount="indefinite"/></g>"#
            )
        };
        let read = |inside: String| {
            let text = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10">{inside}</svg>"#
            );
            Moving::read(text.as_bytes()).expect("read").expect("moves")
        };
        let m = read(dot("0s", "1s") + &dot("0.2s", "1.5s"));
        assert_eq!((m.cycle_us, m.plays, m.lead), (3_000_000, None, 3_000_000));
        let once = read(dot("0s", "1s").replace("indefinite", "2"));
        assert_eq!((once.cycle_us, once.plays), (2_000_001, NonZeroU32::new(1)));
    }
}
