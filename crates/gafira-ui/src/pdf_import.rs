//! Spec 126: a PDF page read by `gafira-io-vector` as nodes to insert —
//! its text boxes, shapes and pictures, scaled by `k` from `origin` — and
//! the families a PDF's fonts are matched against.

use gafira_doc::{
    AssetRef, ImageNode, NodeKind, PageBackground, Placement, ShapeGeometry, ShapeNode, ShapeStroke,
};
use gafira_edit::NodeSpec;
use gafira_io_vector::{Fill, PdfImage, PdfItem, PdfPage};

/// The family a PDF font is set in when nothing closer is found (S126-05).
pub(crate) const FALLBACK_FONT: &str = "Inter";

/// The kind of letter a font draws, guessed from its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Sans,
    Serif,
    Script,
}

/// The kind of a font from its family name (S126-05).
pub(crate) fn kind_of(family: &str) -> Kind {
    let name = family.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    if has(&["script", "signature", "hand", "brush", "callig", "cursive"]) {
        Kind::Script
    } else if has(&[
        "serif",
        "times",
        "garamond",
        "roman",
        "georgia",
        "baskerville",
        "bodoni",
        "didot",
        "caslon",
        "palatino",
        "antiqua",
        "minion",
        "cambria",
        "merriweather",
        "playfair",
        "lora",
    ]) {
        Kind::Serif
    } else {
        Kind::Sans
    }
}

/// The families of Gafira's library a missing PDF font may become: text
/// faces by kind, never the display ones (S126-05).
pub(crate) const CANDIDATES: [(&str, Kind); 29] = [
    ("Inter", Kind::Sans),
    ("Roboto", Kind::Sans),
    ("Open Sans", Kind::Sans),
    ("Lato", Kind::Sans),
    ("DM Sans", Kind::Sans),
    ("Arimo", Kind::Sans),
    ("Manrope", Kind::Sans),
    ("Poppins", Kind::Sans),
    ("Montserrat", Kind::Sans),
    ("Questrial", Kind::Sans),
    ("League Spartan", Kind::Sans),
    ("Source Serif 4", Kind::Serif),
    ("EB Garamond", Kind::Serif),
    ("Cormorant Garamond", Kind::Serif),
    ("Alice", Kind::Serif),
    ("Bree Serif", Kind::Serif),
    ("Great Vibes", Kind::Script),
    ("Allura", Kind::Script),
    ("Alex Brush", Kind::Script),
    ("Mr Dafoe", Kind::Script),
    ("Herr Von Muellerhoff", Kind::Script),
    ("Monsieur La Doulaise", Kind::Script),
    ("Mrs Saint Delafield", Kind::Script),
    ("Pinyon Script", Kind::Script),
    ("Dancing Script", Kind::Script),
    ("Satisfy", Kind::Script),
    ("Damion", Kind::Script),
    ("Kaushan Script", Kind::Script),
    ("Courgette", Kind::Script),
];

/// S126-05: the family of Gafira's library closest to `missing`, measured
/// on the regular faces of [`CANDIDATES`].
pub(crate) fn similar(missing: &gafira_io_vector::MissingFont) -> String {
    let width = |family: &str, c: char| {
        gafira_theme::library()
            .iter()
            .find(|face| face.family == family && !face.bold && !face.italic)
            .and_then(|face| gafira_io_vector::char_width(face.bytes, c))
    };
    closest(missing, &CANDIDATES, &width)
}

/// S126-05: the family of `candidates` of the same kind as `missing` whose
/// letters are closest in width to those it drew; `width(family, c)` is the
/// advance of `c` in `family`, in em.
pub(crate) fn closest(
    missing: &gafira_io_vector::MissingFont,
    candidates: &[(&str, Kind)],
    width: &dyn Fn(&str, char) -> Option<f64>,
) -> String {
    let kind = kind_of(&missing.family);
    let same: Vec<&str> = candidates
        .iter()
        .filter(|(_, k)| *k == kind)
        .map(|(family, _)| *family)
        .collect();
    // How far, on average, its letters are from those the PDF drew.
    let distance = |family: &str| {
        let gaps: Vec<f64> = missing
            .widths
            .iter()
            .filter_map(|(c, w)| width(family, *c).map(|ours| (ours - w).abs()))
            .collect();
        if gaps.is_empty() {
            f64::INFINITY
        } else {
            gaps.iter().sum::<f64>() / gaps.len() as f64
        }
    };
    // Those that have every letter it drew come first (S126-05).
    let complete: Vec<&str> = same
        .iter()
        .copied()
        .filter(|family| {
            missing
                .widths
                .iter()
                .all(|(c, _)| width(family, *c).is_some())
        })
        .collect();
    let pool = if complete.is_empty() {
        &same
    } else {
        &complete
    };
    let best = pool
        .iter()
        .map(|family| (distance(family), *family))
        .filter(|(d, _)| d.is_finite())
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, family)| family);
    best.or_else(|| same.first().copied())
        .unwrap_or(FALLBACK_FONT)
        .to_owned()
}

/// Whether `path` is a PDF, by its extension.
pub(crate) fn is_pdf(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
}

/// The families a PDF's fonts are matched against: Gafira's own, then the
/// system's (spec 062).
pub(crate) fn families() -> Vec<String> {
    let library = gafira_theme::library_families();
    let mut out: Vec<String> = library.iter().map(|f| (*f).to_owned()).collect();
    let system = crate::system_fonts::catalogue();
    if system.ready() {
        out.extend(system.families(&library));
    }
    out
}

/// A picture of a page as PNG bytes, to keep in the project (S126-08).
pub(crate) fn png(image: &PdfImage) -> Option<Vec<u8>> {
    use image::ImageEncoder as _;
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            &image.rgba,
            image.width,
            image.height,
            image::ExtendedColorType::Rgba8,
        )
        .ok()?;
    Some(bytes)
}

/// The page's background as a page background (S126-07).
pub(crate) fn background(page: &PdfPage) -> Option<PageBackground> {
    page.background.map(PageBackground::Solid)
}

/// The nodes of `page`, bottom to top, each `k` times its size from
/// `origin` (page px of the page they go on). `images` are the assets of
/// its pictures, in order; a picture without one is left out.
pub(crate) fn specs(
    page: &PdfPage,
    k: f64,
    origin: (f64, f64),
    images: &[Option<AssetRef>],
) -> Vec<NodeSpec> {
    let place = |(x, y, w, h): (f64, f64, f64, f64)| {
        Placement::new(
            origin.0 + x * k,
            origin.1 + y * k,
            (w * k).max(0.01),
            (h * k).max(0.01),
        )
    };
    let mut pictures = images.iter();
    let mut out = Vec::new();
    for item in &page.items {
        match item {
            PdfItem::Shape(shape, opacity) => {
                let mut node = ShapeNode::new(ShapeGeometry::Path(shape.path.clone()));
                node.fill = None;
                match &shape.fill {
                    Some(Fill::Solid(color)) => node.fill = Some(*color),
                    Some(Fill::Gradient(gradient)) => node.gradient = Some(gradient.clone()),
                    None => {}
                }
                node.stroke = shape.stroke.map(|(color, width)| {
                    ShapeStroke::new(color, (width * k).min(ShapeStroke::MAX_WIDTH))
                });
                let mut spec = NodeSpec::new(NodeKind::Shape(node), place(shape.bounds));
                spec.opacity = *opacity;
                out.push(spec);
            }
            PdfItem::Text(text) => {
                let mut node = text.node.clone();
                for span in node
                    .content
                    .paragraphs
                    .iter_mut()
                    .flat_map(|p| p.spans.iter_mut())
                {
                    span.style.size =
                        (span.style.size * k).clamp(0.1, gafira_doc::TextNode::MAX_SIZE);
                }
                let placement = fitted(&node, place(text.bounds));
                let mut spec = NodeSpec::new(NodeKind::Text(node), placement);
                spec.opacity = text.opacity;
                out.push(spec);
            }
            PdfItem::Image(image) => {
                let Some(Some(asset)) = pictures.next() else {
                    continue;
                };
                let mut spec =
                    NodeSpec::new(NodeKind::Image(ImageNode::new(*asset)), place(image.bounds));
                spec.opacity = image.opacity;
                out.push(spec);
            }
        }
    }
    out
}

/// The box of an imported text laid out with Gafira's own fonts (S126-03):
/// a single line as wide as its words (spec 095), and every box as tall as
/// its lines, so a font wider than the PDF's never breaks a word.
fn fitted(text: &gafira_doc::TextNode, mut placement: Placement) -> Placement {
    if text.sizing == gafira_doc::TextSizing::AutoWidth
        && let Some(natural) = crate::canvas::natural_width(text)
        && let Some(wide) = crate::canvas::text_width_fit(text.align, &placement, natural)
    {
        placement = wide;
    }
    if let Some((_, _, laid)) = gafira_render::text_outline(
        text,
        (placement.w, placement.h * 100.0),
        crate::canvas::text_fonts(),
    ) && laid.is_finite()
        && laid > 0.0
    {
        placement.h = laid;
    }
    placement
}

/// How much a page of `size` is scaled to fit a page of `target`, and the
/// top left it starts at so it sits centred (S126-10).
pub(crate) fn fit(size: (f64, f64), target: (f64, f64)) -> (f64, (f64, f64)) {
    if !(size.0 > 0.0 && size.1 > 0.0) {
        return (1.0, (0.0, 0.0));
    }
    let k = (target.0 / size.0).min(target.1 / size.1);
    (
        k,
        ((target.0 - size.0 * k) / 2.0, (target.1 - size.1 * k) / 2.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_color::{Color, Rgba};
    use gafira_doc::{PathCommand, ShapePath, SpanStyle, TextNode};
    use gafira_io_vector::{PdfText, VectorShape};

    fn page() -> PdfPage {
        let black = Color::Srgb(Rgba::new(0.0, 0.0, 0.0, 1.0));
        let style = SpanStyle {
            font: "Inter".into(),
            size: 20.0,
            color: black,
            bold: false,
            italic: false,
            gradient: None,
        };
        PdfPage {
            size: (200.0, 100.0),
            background: Some(Color::Srgb(Rgba::new(1.0, 1.0, 1.0, 1.0))),
            items: vec![
                PdfItem::Shape(
                    VectorShape {
                        bounds: (0.0, 0.0, 100.0, 50.0),
                        path: ShapePath {
                            commands: vec![
                                PathCommand::MoveTo([0.0, 0.0]),
                                PathCommand::LineTo([1.0, 0.0]),
                                PathCommand::LineTo([1.0, 1.0]),
                                PathCommand::Close,
                            ],
                        },
                        fill: Some(Fill::Solid(black)),
                        stroke: Some((black, 2.0)),
                    },
                    0.5,
                ),
                PdfItem::Image(PdfImage {
                    bounds: (10.0, 10.0, 20.0, 20.0),
                    rgba: vec![0; 16],
                    width: 2,
                    height: 2,
                    opacity: 1.0,
                }),
                PdfItem::Text(PdfText {
                    bounds: (100.0, 50.0, 80.0, 24.0),
                    node: TextNode::plain("Hi", &style),
                    opacity: 1.0,
                }),
            ],
            missing_fonts: Default::default(),
            truncated: false,
        }
    }

    // S126-10: fitted and centred, every element keeps its place, size,
    // stroke, opacity and text size at the same scale.
    #[test]
    fn s126_10_a_page_becomes_nodes_at_scale() {
        let (k, origin) = fit((200.0, 100.0), (400.0, 400.0));
        assert_eq!((k, origin), (2.0, (0.0, 100.0)));
        let asset = AssetRef::new(gafira_doc::ContentHash([7; 32]));
        let got = specs(&page(), k, origin, &[Some(asset)]);
        assert_eq!(got.len(), 3);
        assert_eq!(got[0].placement, Placement::new(0.0, 100.0, 200.0, 100.0));
        assert!((got[0].opacity - 0.5).abs() < 1e-6);
        let NodeKind::Shape(shape) = &got[0].kind else {
            panic!("a shape")
        };
        assert!((shape.stroke.as_ref().unwrap().width - 4.0).abs() < 1e-9);
        let NodeKind::Image(image) = &got[1].kind else {
            panic!("an image")
        };
        assert_eq!(image.asset, asset);
        assert_eq!(got[1].placement, Placement::new(20.0, 120.0, 40.0, 40.0));
        let NodeKind::Text(text) = &got[2].kind else {
            panic!("a text")
        };
        assert!((text.content.paragraphs[0].spans[0].style.size - 40.0).abs() < 1e-9);
        // A picture whose bytes could not be kept is left out.
        assert_eq!(specs(&page(), 1.0, (0.0, 0.0), &[None]).len(), 2);
    }

    #[test]
    fn s126_05_kind_from_the_name() {
        assert_eq!(kind_of("Revive80Signature"), Kind::Script);
        assert_eq!(
            kind_of("GreatVibes"),
            Kind::Sans,
            "a name alone says nothing"
        );
        assert_eq!(kind_of("DancingScript"), Kind::Script);
        assert_eq!(kind_of("BrushHand"), Kind::Script);
        assert_eq!(kind_of("TimesNewRomanPS"), Kind::Serif);
        assert_eq!(kind_of("SourceSerifPro"), Kind::Serif);
        assert_eq!(kind_of("EBGaramond"), Kind::Serif);
        assert_eq!(kind_of("Catamaran"), Kind::Sans);
        assert_eq!(kind_of("OpenSans"), Kind::Sans, "«Sans» is not «serif»");
    }

    #[test]
    fn s126_05_the_closest_width_of_the_same_kind() {
        let missing = gafira_io_vector::MissingFont {
            family: "Catamaran".into(),
            widths: vec![('a', 0.50), ('b', 0.55)],
        };
        let candidates = [
            ("Wide", Kind::Sans),
            ("Narrow", Kind::Sans),
            ("Hand", Kind::Script),
        ];
        let width = |family: &str, c: char| match (family, c) {
            ("Wide", _) => Some(0.70),
            ("Narrow", 'a') => Some(0.49),
            ("Narrow", _) => Some(0.57),
            ("Hand", _) => Some(0.52),
            _ => None,
        };
        assert_eq!(closest(&missing, &candidates, &width), "Narrow");
        let script = gafira_io_vector::MissingFont {
            family: "Revive80Signature".into(),
            widths: vec![('a', 0.3)],
        };
        assert_eq!(closest(&script, &candidates, &width), "Hand");
        // A family that lacks a letter the PDF drew loses to one that has
        // them all, even if a bit farther in width.
        let accented = gafira_io_vector::MissingFont {
            family: "Catamaran".into(),
            widths: vec![('a', 0.50), ('é', 0.50)],
        };
        let width = |family: &str, c: char| match (family, c) {
            ("Narrow", 'a') => Some(0.50),
            ("Wide", _) => Some(0.60),
            _ => None,
        };
        assert_eq!(closest(&accented, &candidates, &width), "Wide");
        // Nothing to compare: the first of its kind, else the fallback.
        let empty = gafira_io_vector::MissingFont {
            family: "Mystery".into(),
            widths: vec![],
        };
        assert_eq!(closest(&empty, &candidates, &width), "Wide");
        assert_eq!(closest(&empty, &[], &width), FALLBACK_FONT);
    }

    #[test]
    fn s126_05_every_candidate_is_in_the_library() {
        let library = gafira_theme::library_families();
        for (family, _) in CANDIDATES {
            assert!(library.contains(&family), "{family}");
        }
        // A narrow sans and a signature find their own kind.
        let narrow = gafira_io_vector::MissingFont {
            family: "Catamaran".into(),
            widths: "abcdefghijklmnopqrstuvwxyz"
                .chars()
                .map(|c| (c, 0.45))
                .collect(),
        };
        assert_eq!(kind_of(&similar(&narrow)), Kind::Sans);
        let signature = gafira_io_vector::MissingFont {
            family: "Revive80Signature".into(),
            widths: vec![('G', 0.6), ('u', 0.3)],
        };
        let picked = similar(&signature);
        assert!(
            CANDIDATES.contains(&(picked.as_str(), Kind::Script)),
            "{picked}"
        );
    }

    #[test]
    fn s126_07_the_background_is_the_pages() {
        assert!(matches!(
            background(&page()),
            Some(PageBackground::Solid(_))
        ));
    }
}
