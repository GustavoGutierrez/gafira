//! Equations as outlines (spec 166): the source is laid out as mathematics by
//! RaTeX (MIT) with the KaTeX fonts (OFL 1.1) and becomes one outline, so an
//! equation is a shape as any other on the canvas and in every export.

use gafira_doc::{Formula, FormulaStyle, ShapePath};
use kurbo::{Affine, BezPath, Rect, Shape};
use ratex_layout::{LayoutOptions, layout, to_display_list};
use ratex_types::color::Color;
use ratex_types::display_item::{DisplayItem, DisplayList};
use ratex_types::path_command::PathCommand as Order;
use skrifa::MetadataProvider;

use crate::formula_source::{Part, map_leaves, parts};
use crate::{Outline, outline};

/// Why an equation gives no outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormulaError {
    /// It is not well written.
    Unreadable,
    /// It has more than a shape holds.
    TooLong,
    /// The fonts of mathematics lack this character.
    Character(char),
}

impl std::fmt::Display for FormulaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreadable => f.write_str("the equation cannot be read"),
            Self::TooLong => f.write_str("the equation is too long"),
            Self::Character(c) => write!(f, "no font of mathematics has {c:?}"),
        }
    }
}

impl std::error::Error for FormulaError {}

/// The outline of an equation; its `size` is in ems.
///
/// # Errors
/// [`FormulaError`].
pub fn formula(formula: &Formula) -> Result<Outline, FormulaError> {
    let (parts, list) = laid(formula)?;
    let _ = parts;
    let drawn: BezPath = drawn(&list)?
        .into_iter()
        .flat_map(|(path, _)| path)
        .collect();
    let bounds = drawn.bounding_box();
    if drawn.elements().len() > ShapePath::MAX_COMMANDS {
        return Err(FormulaError::TooLong);
    }
    outline(drawn, (bounds.width(), bounds.height())).map_err(|_| FormulaError::Unreadable)
}

/// An equation on screen with the place of its parts, in ems from the corner
/// of its drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct FormulaPreview {
    pub parts: Vec<Part>,
    /// The box of each part, `[x0, y0, x1, y1]`; `None` for one that draws
    /// nothing.
    pub boxes: Vec<Option<[f64; 4]>>,
    pub size: (f64, f64),
    /// The drawing as an SVG in black.
    pub svg: String,
}

/// The preview of an equation.
///
/// # Errors
/// [`FormulaError`].
pub fn formula_preview(formula: &Formula) -> Result<FormulaPreview, FormulaError> {
    let (parts, list) = laid(formula)?;
    let pieces = drawn(&list)?;
    // The same with a colour in each part tells which piece is whose. Its
    // colours change the room between signs, so only that is read from it.
    let marked = map_leaves(&formula.source, &parts, |i, words| {
        format!(
            "\\textcolor{{#{i:06x}}}{{{}}}",
            styled(words, formula.style)
        )
    });
    let marked = display(&framed(marked, formula.boxed))?;
    let same = |a: &DisplayItem, b: &DisplayItem| match (a, b) {
        (
            DisplayItem::GlyphPath {
                font,
                char_code,
                scale,
                ..
            },
            DisplayItem::GlyphPath {
                font: f,
                char_code: c,
                scale: s,
                ..
            },
        ) => font == f && char_code == c && (scale - s).abs() < 1e-6,
        (DisplayItem::GlyphPath { .. }, _) | (_, DisplayItem::GlyphPath { .. }) => false,
        _ => std::mem::discriminant(a) == std::mem::discriminant(b),
    };
    let mut free: Vec<bool> = vec![true; marked.items.len()];
    let whole = pieces
        .iter()
        .map(|(path, _)| path.bounding_box())
        .reduce(|a, b| a.union(b))
        .ok_or(FormulaError::Unreadable)?;
    let mut boxes: Vec<Option<Rect>> = vec![None; parts.len()];
    for (path, index) in &pieces {
        let item = &list.items[*index];
        let Some(twin) = (0..free.len()).find(|j| free[*j] && same(item, &marked.items[*j])) else {
            continue;
        };
        free[twin] = false;
        let mut part =
            part_of(&marked.items[twin]).filter(|i| parts.get(*i).is_some_and(|p| p.leaf));
        let bounds = path.bounding_box();
        while let Some(i) = part {
            boxes[i] = Some(boxes[i].map_or(bounds, |b| b.union(bounds)));
            part = parts[i].parent;
        }
    }
    let mut path = BezPath::new();
    for (piece, _) in pieces {
        path.extend(piece);
    }
    path.apply_affine(Affine::translate((-whole.x0, -whole.y0)));
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {:.4} {:.4}"><path d="{}"/></svg>"#,
        whole.width(),
        whole.height(),
        path.to_svg()
    );
    Ok(FormulaPreview {
        boxes: boxes
            .into_iter()
            .map(|b| {
                b.map(|b| {
                    [
                        b.x0 - whole.x0,
                        b.y0 - whole.y0,
                        b.x1 - whole.x0,
                        b.y1 - whole.y0,
                    ]
                })
            })
            .collect(),
        parts,
        size: (whole.width(), whole.height()),
        svg,
    })
}

fn laid(formula: &Formula) -> Result<(Vec<Part>, DisplayList), FormulaError> {
    if !formula.is_valid() {
        return Err(FormulaError::Unreadable);
    }
    let parts = parts(&formula.source).ok_or(FormulaError::Unreadable)?;
    let source = map_leaves(&formula.source, &parts, |_, words| {
        styled(words, formula.style)
    });
    let list = display(&framed(source, formula.boxed))?;
    Ok((parts, list))
}

fn framed(source: String, boxed: bool) -> String {
    if boxed {
        format!("\\boxed{{\\;{source}\\;}}")
    } else {
        source
    }
}

/// Functions written with their name and nothing under it.
const FUNCTIONS: [&str; 17] = [
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh",
    "ln", "log", "exp", "arg", "dim",
];

/// A leaf in the letters of `style`; signs keep theirs.
fn styled(leaf: &str, style: FormulaStyle) -> String {
    let letters = leaf
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | ','));
    let greek = leaf.starts_with('\\')
        && crate::formula_source::plain(leaf)
            .chars()
            .all(|c| ('α'..='ω').contains(&c) || ('Α'..='Ω').contains(&c));
    let text = leaf.strip_prefix("\\text{");
    let family = match style {
        FormulaStyle::Classic => return leaf.to_owned(),
        FormulaStyle::Upright => ["mathrm", "text"],
        FormulaStyle::Sans => ["mathsf", "textsf"],
        FormulaStyle::Bold => ["boldsymbol", "textbf"],
        FormulaStyle::Typewriter => ["mathtt", "texttt"],
    };
    // The functions follow the letters, or «sin» would look like another font.
    if let Some(name) = leaf.strip_prefix('\\')
        && FUNCTIONS.contains(&name)
    {
        let family = if style == FormulaStyle::Bold {
            "mathbf"
        } else {
            family[0]
        };
        return format!("\\operatorname{{\\{family}{{{name}}}}}");
    }
    match text {
        Some(inner) => format!("\\{}{{{inner}", family[1]),
        None if letters || (greek && style == FormulaStyle::Bold) => {
            format!("\\{}{{{leaf}}}", family[0])
        }
        None => leaf.to_owned(),
    }
}

fn display(source: &str) -> Result<DisplayList, FormulaError> {
    let nodes = ratex_parser::parser::Parser::new(source)
        .parse()
        .map_err(|_| FormulaError::Unreadable)?;
    Ok(to_display_list(&layout(&nodes, &LayoutOptions::default())))
}

fn part_of(item: &DisplayItem) -> Option<usize> {
    let (DisplayItem::GlyphPath { color, .. }
    | DisplayItem::Line { color, .. }
    | DisplayItem::Rect { color, .. }
    | DisplayItem::Path { color, .. }) = item;
    let Color { r, g, b, .. } = color;
    let byte = |v: &f32| (v * 255.0).round() as usize;
    let index = byte(r) << 16 | byte(g) << 8 | byte(b);
    (index > 0).then_some(index)
}

/// What each item of `list` draws, in ems with y down, and its index.
fn drawn(list: &DisplayList) -> Result<Vec<(BezPath, usize)>, FormulaError> {
    let mut out = Vec::with_capacity(list.items.len());
    for (index, item) in list.items.iter().enumerate() {
        let path = match item {
            DisplayItem::GlyphPath {
                x,
                y,
                scale,
                font,
                char_code,
                ..
            } => {
                let c = char::from_u32(*char_code).ok_or(FormulaError::Unreadable)?;
                Affine::translate((*x, *y))
                    * Affine::scale_non_uniform(*scale, -*scale)
                    * glyph(font, c)?
            }
            DisplayItem::Line {
                x,
                y,
                width,
                thickness,
                dashed,
                ..
            } => {
                let row = |x0: f64, x1: f64| {
                    Rect::new(x0, y - thickness / 2.0, x1, y + thickness / 2.0).to_path(1e-4)
                };
                if *dashed {
                    let step = thickness * 6.0;
                    let count = (width / step).ceil().clamp(0.0, 200.0) as usize;
                    (0..count)
                        .flat_map(|i| {
                            let from = x + step * i as f64;
                            row(from, (from + step / 2.0).min(x + width))
                        })
                        .collect()
                } else {
                    row(*x, x + width)
                }
            }
            DisplayItem::Rect {
                x,
                y,
                width,
                height,
                ..
            } => Rect::new(*x, *y, x + width, y + height).to_path(1e-4),
            DisplayItem::Path {
                x,
                y,
                commands,
                fill,
                ..
            } => {
                let mut path = BezPath::new();
                for order in commands {
                    match *order {
                        Order::MoveTo { x, y } => path.move_to((x, y)),
                        Order::LineTo { x, y } => path.line_to((x, y)),
                        Order::CubicTo {
                            x1,
                            y1,
                            x2,
                            y2,
                            x,
                            y,
                        } => {
                            path.curve_to((x1, y1), (x2, y2), (x, y));
                        }
                        Order::QuadTo { x1, y1, x, y } => path.quad_to((x1, y1), (x, y)),
                        Order::Close => path.close_path(),
                    }
                }
                let path = Affine::translate((*x, *y)) * path;
                if *fill {
                    facing(&path)
                } else {
                    facing(&kurbo::stroke(
                        path,
                        &kurbo::Stroke::new(0.04),
                        &kurbo::StrokeOpts::default(),
                        1e-3,
                    ))
                }
            }
        };
        if !path.elements().is_empty() {
            if !path.bounding_box().is_finite() {
                return Err(FormulaError::Unreadable);
            }
            out.push((path, index));
        }
    }
    Ok(out)
}

/// Each subpath turned the way letters are, so pieces that touch add up
/// instead of cutting each other.
fn facing(path: &BezPath) -> BezPath {
    let mut out = BezPath::new();
    for sub in path.subpaths() {
        let sub = BezPath::from_vec(sub.to_vec());
        out.extend(if sub.area() < 0.0 {
            sub.reverse_subpaths()
        } else {
            sub
        });
    }
    out
}

struct Pen(BezPath);

impl skrifa::outline::OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to((f64::from(x), f64::from(y)));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to((f64::from(x), f64::from(y)));
    }
    fn quad_to(&mut self, ax: f32, ay: f32, x: f32, y: f32) {
        self.0
            .quad_to((f64::from(ax), f64::from(ay)), (f64::from(x), f64::from(y)));
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.0.curve_to(
            (f64::from(ax), f64::from(ay)),
            (f64::from(bx), f64::from(by)),
            (f64::from(x), f64::from(y)),
        );
    }
    fn close(&mut self) {
        self.0.close_path();
    }
}

/// The outline of a character of a KaTeX font, one em high with y up.
fn glyph(font: &str, c: char) -> Result<BezPath, FormulaError> {
    let lost = FormulaError::Character(c);
    let bytes = ratex_katex_fonts::ttf_bytes(&format!("KaTeX_{font}.ttf")).ok_or(lost.clone())?;
    let face = skrifa::FontRef::new(&bytes).map_err(|_| lost.clone())?;
    let id = face.charmap().map(c).ok_or(lost)?;
    let mut pen = Pen(BezPath::new());
    if let Some(outline) = face.outline_glyphs().get(id) {
        let size = skrifa::instance::Size::new(1.0);
        let settings =
            skrifa::outline::DrawSettings::unhinted(size, skrifa::instance::LocationRef::default());
        outline
            .draw(settings, &mut pen)
            .map_err(|_| FormulaError::Unreadable)?;
    }
    Ok(pen.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(source: &str) -> Formula {
        Formula {
            source: source.to_owned(),
            ..Formula::default()
        }
    }

    const ROOTS: &str = r"x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}";

    // S166-01: an equation is one outline, in every style and with a frame.
    #[test]
    fn s166_01_an_equation_is_an_outline() {
        let plain = formula(&of(ROOTS)).expect("an outline");
        assert!(plain.aspect > 2.0 && plain.aspect < 6.0, "{}", plain.aspect);
        assert!(plain.size.0 > 5.0 && plain.size.1 > 1.5);
        let mut seen = vec![plain.path.clone()];
        for style in FormulaStyle::ALL.into_iter().skip(1) {
            let other = formula(&Formula { style, ..of(ROOTS) }).expect("an outline");
            assert!(!seen.contains(&other.path), "{style:?}");
            seen.push(other.path);
        }
        let boxed = formula(&Formula {
            boxed: true,
            ..of(ROOTS)
        })
        .expect("a frame");
        assert!(boxed.size.0 > plain.size.0 && boxed.size.1 > plain.size.1);
    }

    // S166-01: what is not well written says so, and never stops the app.
    #[test]
    fn s166_01_a_wrong_equation_is_an_error() {
        for wrong in ["", "  ", r"\frac", "}{", r"\nonsense", r"\begin{pmatrix}a"] {
            assert_eq!(
                formula(&of(wrong)),
                Err(FormulaError::Unreadable),
                "{wrong}"
            );
        }
        assert_eq!(
            formula(&of("\\text{\u{65e5}}")),
            Err(FormulaError::Character('\u{65e5}'))
        );
        assert_eq!(formula(&of(&"x+".repeat(900))), Err(FormulaError::TooLong));
    }

    // S166-01: «sin» is in the letters chosen, as the rest.
    #[test]
    fn s166_01_the_functions_follow_the_style() {
        let path = |style| {
            let made = formula(&Formula {
                style,
                ..of("\\sin")
            });
            made.expect("a function").path
        };
        for style in [
            FormulaStyle::Sans,
            FormulaStyle::Bold,
            FormulaStyle::Typewriter,
        ] {
            assert_ne!(path(style), path(FormulaStyle::Classic), "{style:?}");
        }
        let source = "\\log_2 x";
        let shown = formula_preview(&Formula {
            style: FormulaStyle::Sans,
            ..of(source)
        });
        let shown = shown.expect("a preview");
        assert!(shown.boxes.iter().flatten().count() >= 3);
    }

    // S166-03: each part has its place, in order, inside the drawing.
    #[test]
    fn s166_03_each_part_has_its_place() {
        let shown = formula_preview(&of(ROOTS)).expect("a preview");
        let at = |n: usize| {
            let i = (0..shown.parts.len())
                .filter(|i| shown.parts[*i].leaf)
                .nth(n)
                .expect("a leaf");
            shown.boxes[i].expect("its box")
        };
        let (x, equals, minus, two) = (at(0), at(1), at(2), at(11));
        assert!(x[2] < equals[0] && equals[2] < minus[0]);
        assert!(two[1] > minus[3], "the 2 of 2a is under the line");
        for b in shown.boxes.iter().flatten() {
            assert!(b[0] >= -1e-9 && b[2] <= shown.size.0 + 1e-9);
            assert!(b[1] >= -1e-9 && b[3] <= shown.size.1 + 1e-9);
        }
        // The limits of a sum are told apart.
        let sum = formula_preview(&of(r"\sum_{i=1}^{n} x_i")).expect("a preview");
        let place = |n: usize| {
            let i = (0..sum.parts.len())
                .filter(|i| sum.parts[*i].leaf)
                .nth(n)
                .expect("leaf");
            sum.boxes[i].expect("box")
        };
        let (sign, one, n) = (place(0), place(3), place(4));
        assert!(n[3] <= sign[1] + 0.1 && one[1] >= sign[3] - 0.1);
    }
}
