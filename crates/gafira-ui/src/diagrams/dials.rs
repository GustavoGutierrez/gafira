//! The value of a gauge (spec 154): the dials of a group, and what changes
//! when one shows another number.

use gafira_doc::{
    GaugePart, GaugeRole, NodeId, NodeKind, Page, Placement, RichText, ShapeGeometry,
};
use gafira_edit::Property;
use gafira_geom::Point;

use super::links::below;

/// A dial with a value that can change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Dial {
    pub index: u8,
    /// The number it shows, and the ones at its ends.
    pub shown: f64,
    pub range: [f64; 2],
}

/// The pieces below `root` that show a value, with where they are.
fn pieces(page: &Page, root: NodeId) -> Vec<(NodeId, Placement, GaugePart)> {
    below(page, root)
        .into_iter()
        .filter_map(|id| {
            let node = page.node(id)?;
            let NodeKind::Shape(shape) = &node.kind else {
                return None;
            };
            let part = **shape.gauge.as_ref()?;
            (part.role != GaugeRole::Band).then_some((id, node.base.placement, part))
        })
        .collect()
}

/// The dials below `root`, by their number.
pub(crate) fn dials(page: &Page, root: NodeId) -> Vec<Dial> {
    let mut out: Vec<Dial> = Vec::new();
    for (_, _, part) in pieces(page, root) {
        if out.iter().all(|d| d.index != part.dial) {
            out.push(Dial {
                index: part.dial,
                shown: part.shown(),
                range: part.range,
            });
        }
    }
    out.sort_by_key(|d| d.index);
    out
}

/// Where the number `said` is in `text`, as a whole number: the paragraph,
/// the span and the bytes.
fn find(text: &RichText, said: &str) -> Option<(usize, usize, std::ops::Range<usize>)> {
    text.paragraphs
        .iter()
        .enumerate()
        .find_map(|(p, paragraph)| {
            paragraph.spans.iter().enumerate().find_map(|(s, span)| {
                span.text.match_indices(said).find_map(|(at, _)| {
                    let end = at + said.len();
                    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
                    let apart = !digit(span.text[..at].chars().next_back())
                        && !digit(span.text[end..].chars().next());
                    apart.then_some((p, s, at..end))
                })
            })
        })
}

/// What changes when the dial `index` below `root` shows `number`: its
/// pieces, and the number written nearest to its middle, if it is there.
pub(crate) fn show(page: &Page, root: NodeId, index: u8, number: f64) -> Vec<(NodeId, Property)> {
    let found: Vec<_> = pieces(page, root)
        .into_iter()
        .filter(|(_, _, part)| part.dial == index)
        .collect();
    let Some((_, at, first)) = found.first() else {
        return Vec::new();
    };
    let center = at.to_transform() * Point::new(first.center[0] * at.w, first.center[1] * at.h);
    let mut out = Vec::new();
    for (id, at, part) in &found {
        let value = part.value_of(number);
        if let Some((placement, path, next)) = part.at_value(at, value) {
            out.push((
                *id,
                Property::Gauge(placement, ShapeGeometry::Path(path), Some(Box::new(next))),
            ));
        }
    }
    let said = |v: f64| format!("{v:.0}");
    let (old, new) = (said(first.shown()), said(number));
    let nearest = below(page, root)
        .into_iter()
        .filter_map(|id| {
            let node = page.node(id)?;
            let NodeKind::Text(text) = &node.kind else {
                return None;
            };
            let place = find(&text.content, &old)?;
            let p = &node.base.placement;
            let far = (Point::new(p.x + p.w / 2.0, p.y + p.h / 2.0) - center).hypot();
            Some((far, id, text, place))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    // Written when it is the same too: the steps of a drag pair up.
    if let Some((_, id, text, (p, s, bytes))) = nearest {
        let mut content = text.content.clone();
        content.paragraphs[p].spans[s]
            .text
            .replace_range(bytes, &new);
        out.push((id, Property::TextContent(content)));
    }
    out
}
