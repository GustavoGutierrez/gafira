//! What every template module draws with (specs 132 and 133): heights of
//! text, frames, locked grounds and ornaments, lines of contact, level bars
//! and entries of a list.

use super::*;

/// The height `text` takes in `f`, as `Doc::text` lays it out.
pub(super) fn height(text: &str, f: Font) -> f64 {
    (text.split('\n').count() as f64 * f.size * f.line * 1.35).max(f.size)
}

/// A frame of a rectangle with rounded corners.
pub(super) fn rect_clip(radius: f64) -> (Value, f64) {
    (json!("rect"), radius)
}

/// A round frame.
pub(super) fn round_clip() -> (Value, f64) {
    (json!("ellipse"), 0.0)
}

/// An arch: a rectangle whose top is a half circle, for a box `w` × `h`.
pub(super) fn arch(w: f64, h: f64) -> Value {
    let r = (w / 2.0 / h).min(1.0);
    let k = 0.552_284_75;
    json!({ "path": { "commands": [
        { "move_to": [0.0, 1.0] },
        { "line_to": [0.0, r] },
        { "cubic_to": [[0.0, r - r * k], [0.5 - 0.5 * k, 0.0], [0.5, 0.0]] },
        { "cubic_to": [[0.5 + 0.5 * k, 0.0], [1.0, r - r * k], [1.0, r]] },
        { "line_to": [1.0, 1.0] },
        "close"
    ] } })
}

/// A shape of `geometry` filled with `fill`, locked.
pub(super) fn ground(
    d: &mut Doc,
    p: &mut Page,
    at: (f64, f64, f64, f64),
    geometry: Value,
    fill: &str,
) {
    let kind = json!({ "type": "shape", "geometry": geometry, "fill": rgb(fill) });
    d.add(p, "Fondo", at, kind, 1.0);
    Doc::lock_last(p);
}

/// A locked rectangle.
pub(super) fn block(d: &mut Doc, p: &mut Page, at: (f64, f64, f64, f64), fill: &str, radius: f64) {
    d.rect(p, at, fill, radius);
    Doc::lock_last(p);
}

/// A locked shape of the Formas panel.
pub(super) fn ornament(d: &mut Doc, p: &mut Page, at: (f64, f64, f64), key: &str, fill: &str) {
    d.piece(p, at, key, fill);
    Doc::lock_last(p);
}

/// One line of contact: its icon and its text, `step` down from the last.
pub(super) fn contact(
    d: &mut Doc,
    p: &mut Page,
    (x, y, w): (f64, f64, f64),
    lines: &[(&str, &str)],
    (icon, f): (&str, Font),
    step: f64,
) -> f64 {
    let mut y = y;
    for (name, text) in lines {
        d.icon(p, (x, y + 1.0, f.size + 3.0), name, icon);
        d.text(p, (x + f.size + 14.0, y, w - f.size - 14.0), text, f);
        y += step;
    }
    y
}

/// A level bar: its back and how much of it is filled.
pub(super) fn bar(
    d: &mut Doc,
    p: &mut Page,
    (x, y, w, h): (f64, f64, f64, f64),
    level: f64,
    colors: (&str, &str),
) {
    block(d, p, (x, y, w, h), colors.0, h / 2.0);
    block(d, p, (x, y, w * level, h), colors.1, h / 2.0);
}

/// Entries of a section: a title, a line under it (company, dates) and a
/// few lines of detail; returns where the next part starts.
pub(super) fn entries(
    d: &mut Doc,
    p: &mut Page,
    (x, y, w): (f64, f64, f64),
    items: &[(&str, &str, &str)],
    (head, meta, body): (Font, Font, Font),
    gap: f64,
) -> f64 {
    let mut y = y;
    for (title, under, detail) in items {
        d.text(p, (x, y, w), title, head);
        y += height(title, head) + 2.0;
        if !under.is_empty() {
            d.text(p, (x, y, w), under, meta);
            y += height(under, meta) + 4.0;
        }
        if !detail.is_empty() {
            d.text(p, (x, y, w), detail, body);
            y += height(detail, body);
        }
        y += gap;
    }
    y
}

/// A pill: a rounded box of `fill`, locked, with `text` centred on it.
pub(super) fn pill(
    d: &mut Doc,
    p: &mut Page,
    (x, y, w, h): (f64, f64, f64, f64),
    fill: &str,
    text: &str,
    f: Font,
) {
    block(d, p, (x, y, w, h), fill, h / 2.0);
    let f = f.center().line(1.0);
    d.text(p, (x, y + (h - f.size * 1.35) / 2.0, w), text, f);
}

/// A locked rectangle of `fill` at `opacity`: a veil over a photo's edge.
pub(super) fn veil(d: &mut Doc, p: &mut Page, at: (f64, f64, f64, f64), fill: &str, opacity: f64) {
    let kind = json!({ "type": "shape", "geometry": "rect", "fill": rgb(fill) });
    d.add(p, "Velo", at, kind, opacity);
    Doc::lock_last(p);
}

/// A locked polygon through `points` of its box.
pub(super) fn slab(
    d: &mut Doc,
    p: &mut Page,
    at: (f64, f64, f64, f64),
    fill: &str,
    points: &[(f64, f64)],
) {
    d.polygon(p, at, fill, points, 1.0);
    Doc::lock_last(p);
}

/// A locked disc.
pub(super) fn disc(d: &mut Doc, p: &mut Page, at: (f64, f64, f64, f64), fill: &str) {
    d.ellipse(p, at, fill, 1.0);
    Doc::lock_last(p);
}
