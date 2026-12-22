use std::collections::BTreeSet;

use gafira_doc::{NodeKind, ShapeGeometry, ShapeText, TextNode};
use kurbo::Shape as _;

use super::*;

const LOCALES: [Locale; 2] = [Locale::Es, Locale::En];

// S153-02: at least 36 diagrams, all nine groups filled, every name its own
// in both languages, and words in both.
#[test]
fn s153_02_the_catalogue_is_whole() {
    assert!(TEMPLATES.len() >= 36);
    for locale in LOCALES {
        let texts = Texts::new(locale);
        let names: BTreeSet<String> = TEMPLATES.iter().map(|t| plain(&texts, t.key)).collect();
        assert_eq!(names.len(), TEMPLATES.len());
        assert!(names.iter().all(|name| !name.contains("diagram.")));
    }
    for group in Group::ALL {
        assert!(in_group(group).len() >= 3, "{group:?}");
    }
    for template in TEMPLATES {
        let [es, en] = LOCALES.map(|locale| words(&template.sheet(locale)));
        assert!(!es.is_empty(), "{}", template.key);
        assert_eq!(es.len(), en.len(), "{}", template.key);
        assert_ne!(es, en, "{}: one language alone", template.key);
    }
}

// S153-01: the search finds a diagram by its name and by its group.
#[test]
fn s153_01_the_search_finds_names_and_groups() {
    let texts = Texts::new(Locale::Es);
    assert_eq!(found(&texts, "organigrama").len(), 1);
    assert!(found(&texts, "medidores").len() >= 5);
    assert!(found(&texts, "xyz").is_empty());
}

fn words(sheet: &Sheet) -> Vec<String> {
    sheet
        .parts()
        .iter()
        .filter_map(|part| match &part.kind {
            NodeKind::Shape(shape) => shape.text.as_ref().map(|t| t.content.plain_text()),
            NodeKind::Text(text) => Some(text.content.plain_text()),
            NodeKind::Line(line) => line.label.as_ref().map(|t| t.content.plain_text()),
            _ => None,
        })
        .collect()
}

// S153-03: every diagram, in every language and on pages of any shape, is
// valid as a document, with its parts inside the page and its connectors
// stuck at both ends to shapes of its own.
#[test]
fn s153_03_every_diagram_is_valid() {
    for locale in LOCALES {
        for template in TEMPLATES {
            for size in [(1080.0, 1080.0), (2480.0, 3508.0), (300.0, 90.0)] {
                let page = page_of(template, locale, size);
                for (id, node) in &page.nodes {
                    let p = &node.base.placement;
                    let what = format!("{} {id:?}", template.key);
                    assert!([p.x, p.y, p.w, p.h].iter().all(|v| v.is_finite()), "{what}");
                    assert!(p.x >= -1e-6 && p.y >= -1e-6, "{what}");
                    assert!(p.x + p.w <= size.0 + 1e-6, "{what}");
                    assert!(p.y + p.h <= size.1 + 1e-6, "{what}");
                    let NodeKind::Line(line) = &node.kind else {
                        assert!(p.w > 0.0 && p.h > 0.0, "{what}");
                        continue;
                    };
                    let ends = [&line.start, &line.end].map(|e| e.attached.expect("stuck").node);
                    assert_ne!(ends[0], ends[1], "{what}");
                    for end in ends {
                        let to = &page.nodes.get(&end).expect("a part").kind;
                        assert!(matches!(to, NodeKind::Shape(_)), "{what}");
                    }
                }
            }
        }
    }
}

/// The ink of `text` in the box of a shape `w` × `h`, laid out as the
/// render does (a tenth of the shorter side free all round), and the height
/// and width there is for it.
fn ink(text: &ShapeText, (w, h): (f64, f64)) -> Option<(kurbo::Rect, (f64, f64))> {
    let pad = w.min(h) / 10.0;
    let room = (w - 2.0 * pad, h - 2.0 * pad);
    let node = TextNode {
        content: text.content.clone(),
        align: text.align,
        ..TextNode::plain("", text.content.first_style()?)
    };
    let (path, _, height) = gafira_render::text_outline(&node, room, canvas::text_fonts())?;
    let down = match text.valign {
        gafira_doc::VerticalAlign::Top => 0.0,
        gafira_doc::VerticalAlign::Middle => (room.1 - height) / 2.0,
        gafira_doc::VerticalAlign::Bottom => room.1 - height,
    };
    Some((
        path.bounding_box() + kurbo::Vec2::new(pad, pad + down),
        room,
    ))
}

// S153-03: the words of every shape stay inside its outline and none is cut
// in two to fit.
#[test]
fn s153_03_the_words_fit_their_shapes() {
    let mut wrong = Vec::new();
    for locale in LOCALES {
        for template in TEMPLATES {
            for part in template.sheet(locale).parts() {
                let p = &part.placement;
                let (content, wide) = match &part.kind {
                    NodeKind::Shape(shape) => {
                        let Some(text) = &shape.text else { continue };
                        let said = text.content.plain_text();
                        let (ink, room) = ink(text, (p.w, p.h)).expect("words");
                        let outline = match &shape.geometry {
                            ShapeGeometry::Rect => {
                                kurbo::Rect::new(0.0, 0.0, p.w, p.h).to_path(0.1)
                            }
                            ShapeGeometry::Ellipse => kurbo::Rect::new(0.0, 0.0, p.w, p.h)
                                .to_ellipse()
                                .to_path(0.1),
                            ShapeGeometry::Path(path) => crate::shapes::bez(path, p.w, p.h),
                        };
                        let corners = [
                            (ink.x0, ink.y0),
                            (ink.x1, ink.y0),
                            (ink.x0, ink.y1),
                            (ink.x1, ink.y1),
                        ];
                        if corners.iter().any(|c| outline.winding((*c).into()) == 0) {
                            wrong.push(format!("{} {locale:?}: «{said}» leaves", template.key));
                        }
                        (&text.content, room.0)
                    }
                    NodeKind::Text(text) => (&text.content, p.w),
                    _ => continue,
                };
                let style = content.first_style().expect("a style");
                for word in content.plain_text().split_whitespace() {
                    let node = TextNode::plain(word, style);
                    let laid =
                        gafira_render::text_outline(&node, (9999.0, 1.0), canvas::text_fonts());
                    let w = laid.expect("a word").0.bounding_box().width();
                    if w > wide {
                        wrong.push(format!(
                            "{} {locale:?}: «{word}» {w:.0} > {wide:.0}",
                            template.key
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// S153-05: every diagram has a picture with ink in it. With
// GAFIRA_DIAGRAMS=<folder> each is also written there, to look at.
#[test]
fn s153_05_every_diagram_has_a_picture() {
    let folder = std::env::var_os("GAFIRA_DIAGRAMS").map(std::path::PathBuf::from);
    for template in TEMPLATES {
        let made = thumb(template, Locale::Es).expect("a picture");
        let inked = made.pixels.iter().filter(|p| p.a() > 0).count();
        assert!(inked * 20 > made.pixels.len(), "{}", template.key);
        let Some(folder) = &folder else { continue };
        for (locale, tag) in LOCALES.into_iter().zip(["es", "en"]) {
            let large = picture(template, locale, (1000.0, 750.0)).expect("a picture");
            let mut paper = tiny_skia::Pixmap::new(1000, 750).expect("paper");
            paper.fill(tiny_skia::Color::WHITE);
            let paint = tiny_skia::PixmapPaint::default();
            let identity = tiny_skia::Transform::identity();
            paper.draw_pixmap(0, 0, large.as_ref(), &paint, identity, None);
            let at = folder.join(format!("{}.{tag}.png", template.key));
            image::save_buffer(at, paper.data(), 1000, 750, image::ColorType::Rgba8)
                .expect("a file");
        }
    }
}

// S153-06: the pieces of a gauge cover its arc in order, a gap apart and
// without going over each other.
#[test]
fn s153_06_the_pieces_of_a_gauge_cover_its_arc() {
    for (n, gap) in [(1, 0.0), (3, 2.0), (5, 0.0), (15, 3.0)] {
        let dial = gauges::Dial {
            at: (0.0, 0.0),
            outer: 100.0,
            inner: 60.0,
            from: 140.0,
            to: 400.0,
            gap,
        };
        let pieces = dial.pieces(n);
        assert_eq!(pieces.len(), n);
        assert!((pieces[0].0 - dial.from).abs() < 1e-9);
        assert!((pieces[n - 1].1 - dial.to).abs() < 1e-9);
        assert!(pieces.iter().all(|(from, to)| to > from));
        for pair in pieces.windows(2) {
            assert!((pair[1].0 - pair[0].1 - gap).abs() < 1e-9);
        }
    }
}
