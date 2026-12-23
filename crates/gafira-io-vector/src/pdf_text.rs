//! Spec 126: the text of a PDF page as Gafira text boxes.
//!
//! A PDF draws text as positioned glyphs, often one at a time. They are
//! joined into lines (same baseline, small gaps, S126-02), and the lines into
//! boxes (same size and font, a regular leading, a shared edge, S126-03); a
//! change of style inside a box becomes its own span (S126-04). Font names
//! are matched against the families Gafira has (S126-05).

use gafira_doc::{Paragraph, RichText, Span, SpanStyle, TextAlign, TextNode, TextSizing};

/// One glyph (or a run drawn as one) in page px, y down.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Glyph {
    /// What it reads as (may be more than one char, or empty).
    pub text: String,
    /// Its left edge.
    pub x: f64,
    /// Its baseline.
    pub baseline: f64,
    /// Its advance.
    pub width: f64,
    /// Its style; `style.size` is the font size in px.
    pub style: SpanStyle,
    /// Its place among the page's elements, bottom to top.
    pub z: usize,
    /// The opacity of the groups it is drawn in.
    pub opacity: f32,
}

/// A line of text: its spans and where it lies.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Line {
    pub spans: Vec<Span>,
    pub x0: f64,
    pub x1: f64,
    pub baseline: f64,
    pub size: f64,
    /// Even room between its letters, in thousandths of an em (S126-02).
    pub letter_spacing: f64,
    /// The place and opacity of its first glyph.
    pub z: usize,
    pub opacity: f32,
}

impl Line {
    #[cfg(test)]
    pub fn text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }
}

/// A text box: its box in page px and the text element.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TextBox {
    pub bounds: (f64, f64, f64, f64),
    pub node: TextNode,
    /// The place and opacity of its first line.
    pub z: usize,
    pub opacity: f32,
}

/// S126-02: glyphs, in drawing order, as lines.
pub(crate) fn lines(glyphs: &[Glyph]) -> Vec<Line> {
    let mut groups: Vec<Vec<&Glyph>> = Vec::new();
    let mut end = 0.0_f64;
    for g in glyphs {
        if g.text.is_empty() || g.style.size.is_nan() || g.style.size <= 0.0 {
            continue;
        }
        let joins = groups
            .last()
            .and_then(|group| group.first())
            .is_some_and(|first| {
                let em = first.style.size.max(g.style.size);
                let gap = g.x - end;
                (g.baseline - first.baseline).abs() < 0.25 * em && gap > -0.5 * em && gap < 0.8 * em
            });
        if joins {
            if let Some(group) = groups.last_mut() {
                group.push(g);
            }
        } else if !g.text.trim().is_empty() {
            groups.push(vec![g]);
        } else {
            continue;
        }
        end = if joins {
            end.max(g.x + g.width)
        } else {
            g.x + g.width
        };
    }
    groups.into_iter().map(|group| line_of(&group)).collect()
}

fn blank(g: &Glyph) -> bool {
    g.text.trim().is_empty()
}

/// The median of `values` (not empty).
fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

/// One line from its glyphs: even gaps between letters are its letter
/// spacing; a gap wider than that by 0.15 em is a space.
fn line_of(group: &[&Glyph]) -> Line {
    let size = group.iter().map(|g| g.style.size).fold(0.0, f64::max);
    // Gaps between letters of one word (no blank on either side).
    let gaps: Vec<f64> = group
        .windows(2)
        .filter(|w| !blank(w[0]) && !blank(w[1]))
        .map(|w| w[1].x - (w[0].x + w[0].width))
        .collect();
    let tracking = if gaps.len() >= 2 {
        let m = median(gaps.clone());
        let even = gaps
            .iter()
            .filter(|g| (*g - m).abs() <= 0.25 * m.abs().max(0.02 * size))
            .count();
        if m.abs() > 0.02 * size && even * 2 > gaps.len() {
            m
        } else {
            0.0
        }
    } else {
        0.0
    };
    let mut spans: Vec<Span> = Vec::new();
    let mut end: Option<f64> = None;
    let mut ink_end = group[0].x;
    let mut baseline = group[0].baseline;
    let mut biggest = 0.0;
    for g in group {
        if let Some(end) = end {
            let gap = g.x - end - tracking;
            let ends_blank = spans
                .last()
                .is_some_and(|s| s.text.ends_with(char::is_whitespace));
            if gap > 0.15 * size && !ends_blank && !blank(g) {
                let style = spans
                    .last()
                    .map_or_else(|| g.style.clone(), |s| s.style.clone());
                push_text(&mut spans, " ", &style);
            }
        }
        push_text(&mut spans, &g.text, &g.style);
        let right = g.x + g.width;
        end = Some(end.map_or(right, |e: f64| e.max(right)));
        if !blank(g) {
            ink_end = ink_end.max(right);
        }
        if g.style.size > biggest {
            biggest = g.style.size;
            baseline = g.baseline;
        }
    }
    finish(Line {
        spans,
        x0: group[0].x,
        x1: ink_end,
        baseline,
        size,
        letter_spacing: (tracking / size * 1000.0).clamp(
            *TextNode::LETTER_SPACING.start(),
            *TextNode::LETTER_SPACING.end(),
        ),
        z: group[0].z,
        opacity: group[0].opacity,
    })
}

/// Appends `text` in `style`, into the last span when it has that style.
fn push_text(spans: &mut Vec<Span>, text: &str, style: &SpanStyle) {
    match spans.last_mut() {
        Some(last) if last.style == *style => last.text.push_str(text),
        _ => spans.push(Span {
            text: text.to_owned(),
            style: style.clone(),
            lang: None,
        }),
    }
}

/// A line without the blanks at its end.
fn finish(mut line: Line) -> Line {
    while let Some(last) = line.spans.last_mut() {
        let kept = last.text.trim_end().len();
        last.text.truncate(kept);
        if last.text.is_empty() {
            line.spans.pop();
        } else {
            break;
        }
    }
    line
}

/// The style most of a line is set in: its longest span.
fn main_style(line: &Line) -> Option<&SpanStyle> {
    line.spans
        .iter()
        .max_by_key(|s| s.text.chars().count())
        .map(|s| &s.style)
}

fn same_look(a: &SpanStyle, b: &SpanStyle) -> bool {
    a.font == b.font && a.bold == b.bold && a.italic == b.italic && a.color == b.color
}

/// Whether `next` continues the box whose lines are `lines` (S126-03).
fn continues(lines: &[Line], next: &Line) -> bool {
    let Some(last) = lines.last() else {
        return false;
    };
    let size = last.size;
    if (next.size - size).abs() > 0.1 * size {
        return false;
    }
    match (main_style(last), main_style(next)) {
        (Some(a), Some(b)) if same_look(a, b) => {}
        _ => return false,
    }
    let leading = next.baseline - last.baseline;
    if leading < 0.9 * size || leading > 1.8 * size {
        return false;
    }
    if lines.len() >= 2 {
        let before = last.baseline - lines[lines.len() - 2].baseline;
        if (leading - before).abs() > 0.15 * before {
            return false;
        }
    }
    let x0 = lines.iter().map(|l| l.x0).fold(f64::INFINITY, f64::min);
    let x1 = lines.iter().map(|l| l.x1).fold(f64::NEG_INFINITY, f64::max);
    if next.x0 >= x1 || next.x1 <= x0 {
        return false;
    }
    let tol = 0.5 * size;
    (next.x0 - last.x0).abs() <= tol
        || (next.x1 - last.x1).abs() <= tol
        || ((next.x0 + next.x1) - (last.x0 + last.x1)).abs() / 2.0 <= tol
}

/// S126-03, S126-04: lines, in drawing order, as text boxes.
pub(crate) fn boxes(lines: Vec<Line>) -> Vec<TextBox> {
    let mut out = Vec::new();
    let mut group: Vec<Line> = Vec::new();
    for line in lines {
        if !group.is_empty() && !continues(&group, &line) {
            out.push(text_box(std::mem::take(&mut group)));
        }
        group.push(line);
    }
    if !group.is_empty() {
        out.push(text_box(group));
    }
    out
}

fn align_of(lines: &[Line]) -> TextAlign {
    let Some(first) = lines.first() else {
        return TextAlign::Left;
    };
    if lines.len() < 2 {
        return TextAlign::Left;
    }
    let tol = 0.5 * first.size;
    let all =
        |f: &dyn Fn(&Line) -> f64, of: &[Line]| of.iter().all(|l| (f(l) - f(first)).abs() <= tol);
    let left = all(&|l| l.x0, lines);
    let right = all(&|l| l.x1, lines);
    let centre = all(&|l| (l.x0 + l.x1) / 2.0, lines);
    let body = &lines[..lines.len() - 1];
    if left && !right && lines.len() >= 3 && all(&|l| l.x1, body) {
        return TextAlign::Justify;
    }
    if left {
        TextAlign::Left
    } else if right {
        TextAlign::Right
    } else if centre {
        TextAlign::Center
    } else {
        TextAlign::Left
    }
}

/// One box from its lines.
fn text_box(lines: Vec<Line>) -> TextBox {
    let size = lines.first().map_or(12.0, |l| l.size);
    let one_line = lines.len() == 1;
    let (z, opacity) = lines.first().map_or((0, 1.0), |l| (l.z, l.opacity));
    let align = align_of(&lines);
    let line_height = (lines.len() >= 2).then(|| {
        let span = lines[lines.len() - 1].baseline - lines[0].baseline;
        (span / (lines.len() - 1) as f64 / size)
            .clamp(*TextNode::LINE_HEIGHT.start(), *TextNode::LINE_HEIGHT.end())
    });
    let x0 = lines.iter().map(|l| l.x0).fold(f64::INFINITY, f64::min);
    let x1 = lines.iter().map(|l| l.x1).fold(f64::NEG_INFINITY, f64::max);
    let widest = lines.iter().map(|l| l.x1 - l.x0).fold(0.0, f64::max);
    let width = widest * 1.03;
    let x = match align {
        TextAlign::Left | TextAlign::Justify => x0,
        TextAlign::Right => x1 - width,
        TextAlign::Center => (x0 + x1) / 2.0 - width / 2.0,
    };
    let lh = line_height.unwrap_or(1.2);
    let y = lines[0].baseline - size * ((lh - 1.0) / 2.0 + 0.8);
    let height = lines.len() as f64 * lh * size;
    let letter_spacing = {
        let first = lines.first().map_or(0.0, |l| l.letter_spacing);
        if lines
            .iter()
            .all(|l| (l.letter_spacing - first).abs() <= 20.0)
        {
            first
        } else {
            0.0
        }
    };
    let mut spans: Vec<Span> = Vec::new();
    for line in lines {
        if let Some(last) = spans.last_mut()
            && !last.text.ends_with('-')
            && !last.text.ends_with(char::is_whitespace)
        {
            last.text.push(' ');
        }
        for span in line.spans {
            push_text(&mut spans, &span.text, &span.style);
        }
    }
    let node = TextNode {
        letter_spacing,
        content: RichText {
            paragraphs: vec![Paragraph { spans }],
        },
        // One line grows sideways with its text, so a wider font never
        // breaks a word; more lines keep their width and grow downwards.
        sizing: if one_line {
            TextSizing::AutoWidth
        } else {
            TextSizing::AutoHeight
        },
        align,
        line_height,
        ..TextNode::plain(
            "",
            &SpanStyle {
                font: String::new(),
                size,
                color: gafira_color::Color::Srgb(gafira_color::Rgba::new(0.0, 0.0, 0.0, 1.0)),
                bold: false,
                italic: false,
                gradient: None,
            },
        )
    };
    TextBox {
        bounds: (x, y, width, height),
        node,
        z,
        opacity,
    }
}

/// A subset font's name without its `ABCDEF+` prefix.
fn without_subset(name: &str) -> &str {
    match name.split_once('+') {
        Some((tag, rest)) if tag.len() == 6 && tag.chars().all(|c| c.is_ascii_uppercase()) => rest,
        _ => name,
    }
}

/// S126-05: the family and style a PostScript name stands for, its subset
/// prefix dropped: `"ABCDEF+OpenSans-BoldItalic"` → `("OpenSans", true, true)`.
pub(crate) fn family_of(postscript: &str) -> (String, bool, bool) {
    let name = without_subset(postscript.trim());
    let (family, style) = match name.find(['-', ',']) {
        Some(at) => (&name[..at], name[at + 1..].to_ascii_lowercase()),
        None => (name, String::new()),
    };
    let bold = ["bold", "black", "heavy", "demi"]
        .iter()
        .any(|w| style.contains(w));
    let italic = style.contains("italic") || style.contains("oblique");
    (family.to_owned(), bold, italic)
}

fn key(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// S126-05: the family of `families` that `wanted` names, compared without
/// spaces, dashes or case (and without a trailing «MT» or «PS»).
pub(crate) fn match_family(wanted: &str, families: &[&str]) -> Option<String> {
    let mut want = key(wanted);
    for _ in 0..2 {
        if let Some(found) = families.iter().find(|f| key(f) == want) {
            return Some((*found).to_owned());
        }
        for tail in ["mt", "ps"] {
            if let Some(stripped) = want.strip_suffix(tail) {
                want = stripped.to_owned();
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_color::{Color, Rgba};

    fn style(size: f64) -> SpanStyle {
        SpanStyle {
            font: "Inter".to_owned(),
            size,
            color: Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0)),
            bold: false,
            italic: false,
            gradient: None,
        }
    }

    /// `text` set from `x` on `baseline`, each char `0.5 × size` wide.
    fn word(text: &str, x: f64, baseline: f64, size: f64) -> Vec<Glyph> {
        text.chars()
            .enumerate()
            .map(|(i, c)| Glyph {
                text: c.to_string(),
                x: x + i as f64 * size * 0.5,
                baseline,
                width: size * 0.5,
                style: style(size),
                z: 0,
                opacity: 1.0,
            })
            .collect()
    }

    fn texts(lines: &[Line]) -> Vec<String> {
        lines.iter().map(Line::text).collect()
    }

    fn plain(node: &TextNode) -> String {
        node.content
            .paragraphs
            .iter()
            .map(|p| p.spans.iter().map(|s| s.text.as_str()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn s126_02_glyphs_on_one_baseline_make_one_line() {
        let mut glyphs = word("Hello world", 10.0, 100.0, 20.0);
        // A baseline a little off (sub- or superscript jitter) stays on the line.
        glyphs[3].baseline += 2.0;
        let got = lines(&glyphs);
        assert_eq!(texts(&got), ["Hello world"]);
        assert!((got[0].x0 - 10.0).abs() < 1e-9);
        assert!((got[0].x1 - (10.0 + 11.0 * 10.0)).abs() < 1e-9);
        assert!((got[0].size - 20.0).abs() < 1e-9);
    }

    #[test]
    fn s126_02_a_wide_gap_splits_the_line() {
        // «Frontend» then, 30 px (1.5 × size) further, «Meridian»: two boxes.
        let mut glyphs = word("Frontend", 0.0, 50.0, 20.0);
        glyphs.extend(word("Meridian", 80.0 + 30.0, 50.0, 20.0));
        // Another baseline is another line too.
        glyphs.extend(word("Next", 0.0, 90.0, 20.0));
        assert_eq!(texts(&lines(&glyphs)), ["Frontend", "Meridian", "Next"]);
    }

    #[test]
    fn s126_02_a_gap_without_a_space_adds_one() {
        // Glyphs placed one by one with a 6 px gap (0.3 × size) and no space.
        let mut glyphs = word("Full", 0.0, 50.0, 20.0);
        glyphs.extend(word("Stack", 40.0 + 6.0, 50.0, 20.0));
        assert_eq!(texts(&lines(&glyphs)), ["Full Stack"]);
        // A written space is not doubled.
        let mut glyphs = word("Full ", 0.0, 50.0, 20.0);
        glyphs.extend(word("Stack", 50.0 + 1.0, 50.0, 20.0));
        assert_eq!(texts(&lines(&glyphs)), ["Full Stack"]);
    }

    #[test]
    fn s126_02_even_letter_gaps_are_letter_spacing() {
        // «GUTIERREZ» set with 0.3 em between letters: letter spacing, not spaces.
        let size = 20.0;
        let glyphs: Vec<Glyph> = "GUTIERREZ"
            .chars()
            .enumerate()
            .map(|(i, c)| Glyph {
                text: c.to_string(),
                x: i as f64 * size * 0.8,
                baseline: 50.0,
                width: size * 0.5,
                style: style(size),
                z: 0,
                opacity: 1.0,
            })
            .collect();
        let got = lines(&glyphs);
        assert_eq!(texts(&got), ["GUTIERREZ"]);
        assert!((got[0].letter_spacing - 300.0).abs() < 1e-6);
        let text = &boxes(got)[0];
        assert!((text.node.letter_spacing - 300.0).abs() < 1e-6);
        // A word gap on top of the spacing is still a space.
        let mut glyphs = word("AB", 0.0, 50.0, size);
        glyphs.extend(word("CD", 20.0 + 12.0, 50.0, size));
        assert_eq!(texts(&lines(&glyphs)), ["AB CD"]);
    }

    #[test]
    fn s126_03_trailing_blanks_do_not_move_the_right_edge() {
        // Justified lines that end in a space glyph.
        let size = 10.0;
        let mut glyphs = word("abcd efgh ", 0.0, 100.0, size);
        glyphs.extend(word("ab cdefgh ", 0.0, 114.0, size));
        glyphs.extend(word("abc", 0.0, 128.0, size));
        let got = lines(&glyphs);
        assert!((got[0].x1 - 45.0).abs() < 1e-9);
        assert_eq!(boxes(got)[0].node.align, TextAlign::Justify);
    }

    #[test]
    fn s126_03_lines_with_a_regular_leading_make_one_box() {
        let size = 10.0;
        let mut glyphs = word("In the present", 50.0, 100.0, size);
        glyphs.extend(word("organization I", 50.0, 114.0, size));
        glyphs.extend(word("exercise-", 50.0, 128.0, size));
        glyphs.extend(word("leadership.", 50.0, 142.0, size));
        let got = boxes(lines(&glyphs));
        assert_eq!(got.len(), 1);
        let text = &got[0];
        assert_eq!(
            plain(&text.node),
            "In the present organization I exercise-leadership."
        );
        assert_eq!(text.node.align, TextAlign::Left);
        assert_eq!(text.node.sizing, TextSizing::AutoHeight);
        assert!((text.node.line_height.unwrap() - 1.4).abs() < 1e-9);
        let (x, _, w, _) = text.bounds;
        assert!((x - 50.0).abs() < 1e-9);
        // The longest line, 14 chars of 5 px, and 3 % more.
        assert!((w - 70.0 * 1.03).abs() < 1e-9);
    }

    #[test]
    fn s126_03_a_different_size_starts_a_new_box() {
        let mut glyphs = word("WORK EXPERIENCE", 50.0, 100.0, 16.0);
        glyphs.extend(word("Senior Web", 50.0, 118.0, 10.0));
        glyphs.extend(word("2017 - Currently", 50.0, 132.0, 10.0));
        // Too far below: a new box even at the same size.
        glyphs.extend(word("In this company", 50.0, 170.0, 10.0));
        let got: Vec<String> = boxes(lines(&glyphs))
            .iter()
            .map(|b| plain(&b.node))
            .collect();
        assert_eq!(
            got,
            [
                "WORK EXPERIENCE",
                "Senior Web 2017 - Currently",
                "In this company"
            ]
        );
    }

    #[test]
    fn s126_03_alignment_from_the_shared_edge() {
        let size = 10.0;
        // Centred: centres at 100, different edges.
        let mut glyphs = word("abcdefghij", 75.0, 100.0, size);
        glyphs.extend(word("abcdef", 85.0, 114.0, size));
        let got = boxes(lines(&glyphs));
        assert_eq!(got[0].node.align, TextAlign::Center);
        // Right: right edges at 200.
        let mut glyphs = word("abcdefghij", 150.0, 100.0, size);
        glyphs.extend(word("abcdef", 170.0, 114.0, size));
        assert_eq!(boxes(lines(&glyphs))[0].node.align, TextAlign::Right);
        // Justified: both edges on every line but the last.
        let mut glyphs = word("abcdefghij", 0.0, 100.0, size);
        glyphs.extend(word("abcdefghij", 0.0, 114.0, size));
        glyphs.extend(word("abc", 0.0, 128.0, size));
        assert_eq!(boxes(lines(&glyphs))[0].node.align, TextAlign::Justify);
        // One line is left aligned, and its box grows sideways with the
        // text: a wider font never breaks a word.
        let glyphs = word("abc", 0.0, 100.0, size);
        let one = &boxes(lines(&glyphs))[0];
        assert_eq!(one.node.align, TextAlign::Left);
        assert_eq!(one.node.sizing, TextSizing::AutoWidth);
    }

    #[test]
    fn s126_04_runs_with_other_styles_become_spans() {
        let mut glyphs = word("Senior ", 0.0, 50.0, 10.0);
        let mut bold = word("Web", 35.0, 50.0, 10.0);
        for g in &mut bold {
            g.style.bold = true;
        }
        glyphs.extend(bold);
        glyphs.extend(word(" dev", 50.0, 50.0, 10.0));
        let got = boxes(lines(&glyphs));
        let spans = &got[0].node.content.paragraphs[0].spans;
        let parts: Vec<(&str, bool)> = spans
            .iter()
            .map(|s| (s.text.as_str(), s.style.bold))
            .collect();
        assert_eq!(parts, [("Senior ", false), ("Web", true), (" dev", false)]);
    }

    #[test]
    fn s126_05_postscript_names_give_family_and_style() {
        assert_eq!(
            family_of("BAAAAA+Catamaran-Bold"),
            ("Catamaran".into(), true, false)
        );
        assert_eq!(
            family_of("AAAAAA+OpenSans-Light"),
            ("OpenSans".into(), false, false)
        );
        assert_eq!(
            family_of("DejaVuSans-BoldOblique"),
            ("DejaVuSans".into(), true, true)
        );
        assert_eq!(family_of("Helvetica"), ("Helvetica".into(), false, false));
        assert_eq!(
            family_of("TimesNewRomanPS-ItalicMT"),
            ("TimesNewRomanPS".into(), false, true)
        );
        assert_eq!(family_of("Roboto-SemiBold"), ("Roboto".into(), true, false));
        assert_eq!(family_of("Arial,Bold"), ("Arial".into(), true, false));
    }

    #[test]
    fn s126_05_unknown_family_falls_back_and_is_reported() {
        let families = ["Inter", "Open Sans", "Playfair Display"];
        assert_eq!(
            match_family("OpenSans", &families),
            Some("Open Sans".into())
        );
        assert_eq!(
            match_family("open-sans", &families),
            Some("Open Sans".into())
        );
        assert_eq!(match_family("Catamaran", &families), None);
    }
}
