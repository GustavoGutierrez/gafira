use std::collections::BTreeSet;

use gafira_doc::{ElementBase, Node, NodeId, NodeKind, ShapeGeometry, ShapeText, TextNode};
use kurbo::Shape as _;

use super::*;

const LOCALES: [Locale; 2] = Locale::ALL;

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
    assert_eq!(found(&texts, "organigrama", &[]).len(), 1);
    assert!(found(&texts, "medidores", &[]).len() >= 5);
    assert!(found(&texts, "xyz", &[]).is_empty());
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
                let page = page_of(&Item::BuiltIn(template), locale, size);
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
        let made = thumb(&Item::BuiltIn(template), Locale::Es).expect("a picture");
        let inked = made.pixels.iter().filter(|p| p.a() > 0).count();
        assert!(inked * 20 > made.pixels.len(), "{}", template.key);
        let Some(folder) = &folder else { continue };
        for (locale, tag) in LOCALES.into_iter().zip(["es", "en"]) {
            let large =
                picture(&Item::BuiltIn(template), locale, (1000.0, 750.0)).expect("a picture");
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

/// The page of a template with its group, as it is inserted, on 1920 × 1080.
fn inserted(template: Template) -> Page {
    let mut group = template
        .sheet(Locale::Es)
        .spec((1920.0, 1080.0), None, 2, String::new());
    link(&mut group);
    let mut page = page_of(&Item::BuiltIn(template), Locale::Es, (1920.0, 1080.0));
    page.roots = vec![NodeId::new(2)];
    let children: Vec<NodeId> = (0..group.children.len())
        .map(|i| NodeId::new(i as u64 + 3))
        .collect();
    page.nodes.clear();
    for (id, part) in children.iter().zip(&group.children) {
        let mut base = ElementBase::new(*id, part.placement);
        base.opacity = part.opacity;
        base.theme = part.theme.clone();
        page.nodes
            .insert(*id, Arc::new(Node::new(base, part.kind.clone())));
    }
    let base = ElementBase::new(NodeId::new(2), group.placement);
    let mut top = Node::new(base, group.kind);
    top.children = children;
    page.nodes.insert(NodeId::new(2), Arc::new(top));
    page
}

const ROOT: NodeId = NodeId::new(2);

fn blend(top: gafira_color::Color, under: [f32; 3], opacity: f32) -> [f32; 3] {
    let gafira_color::Color::Srgb(c) = top else {
        panic!("srgb")
    };
    let top = [c.r, c.g, c.b];
    [0, 1, 2].map(|i| under[i] + (top[i] - under[i]) * opacity)
}

fn contrast(a: [f32; 3], b: [f32; 3]) -> f64 {
    let code = |c: [f32; 3]| {
        c.iter()
            .fold(0u32, |n, v| (n << 8) | (v * 255.0).round() as u32)
    };
    crate::design_themes::contrast(code(a), code(b))
}

/// The words of a page and how well each reads on what is under it.
fn reading(page: &Page, ground: [f32; 3]) -> Vec<(String, f64)> {
    let ids = links::below(page, ROOT);
    let nodes: Vec<&Node> = ids.iter().filter_map(|id| page.node(*id)).collect();
    let mut out = Vec::new();
    for (i, node) in nodes.iter().enumerate() {
        let (text, last) = match &node.kind {
            NodeKind::Shape(s) => (s.text.as_ref().map(|t| &t.content), i + 1),
            NodeKind::Text(t) => (Some(&t.content), i),
            NodeKind::Line(l) => (l.label.as_ref().map(|t| &t.content), i),
            _ => (None, i),
        };
        let Some(style) = text.and_then(|t| t.first_style()) else {
            continue;
        };
        let p = &node.base.placement;
        let c = kurbo::Point::new(p.x + p.w / 2.0, p.y + p.h / 2.0);
        let mut under = ground;
        for below in &nodes[..last] {
            let NodeKind::Shape(shape) = &below.kind else {
                continue;
            };
            let q = &below.base.placement;
            let outline = match &shape.geometry {
                ShapeGeometry::Path(path) => crate::shapes::bez(path, q.w, q.h),
                ShapeGeometry::Ellipse => kurbo::Rect::new(0.0, 0.0, q.w, q.h)
                    .to_ellipse()
                    .to_path(0.1),
                ShapeGeometry::Rect => kurbo::Rect::new(0.0, 0.0, q.w, q.h).to_path(0.1),
            };
            if let Some(fill) = shape.fill
                && outline.winding(c - kurbo::Vec2::new(q.x, q.y)) != 0
            {
                under = blend(fill, under, below.base.opacity);
            }
        }
        out.push((
            text.expect("words").plain_text(),
            contrast(blend(style.color, under, 1.0), under),
        ));
    }
    out
}

// S154-03: without a theme a diagram looks as it was drawn; with any theme
// its words read on what is under them, or as well as they did.
#[test]
fn s154_03_the_words_read_in_every_theme() {
    let mut wrong = Vec::new();
    for template in TEMPLATES {
        let page = inserted(template);
        assert!(follows(&page, ROOT), "{}", template.key);
        assert!(page.themed().is_none(), "{}", template.key);
        let before = reading(&page, [1.0; 3]);
        for preset in &crate::design_themes::PRESETS {
            let mut themed = page.clone();
            let theme = crate::design_themes::theme_of(
                preset,
                None,
                crate::design_themes::Mode::Full,
                None,
            );
            let ground = theme.colors[&gafira_doc::ColorRole::Canvas];
            themed.theme = Some(theme);
            let shown = themed.themed().unwrap_or(themed);
            let after = reading(&shown, blend(ground, [1.0; 3], 1.0));
            for ((words, was), (_, now)) in before.iter().zip(&after) {
                if *now < was.min(3.0) - 1e-6 {
                    wrong.push(format!(
                        "{} {}: «{words}» {now:.1} (was {was:.1})",
                        template.key, preset.id
                    ));
                }
            }
        }
    }
    let total = wrong.len();
    wrong.sort();
    wrong.dedup_by(|a, b| a.split(':').next_back() == b.split(':').next_back());
    assert!(wrong.is_empty(), "{total}\n{}", wrong.join("\n"));
}

// S154-03: a diagram can stop following the theme and follow it again, and
// the bands of a gauge never do.
#[test]
fn s154_03_following_is_turned_off_and_on() {
    for template in TEMPLATES {
        let page = inserted(template);
        assert!(follow(&page, ROOT, true).is_empty(), "{}", template.key);
        let mut off = page.clone();
        for (id, links) in follow(&page, ROOT, false) {
            Arc::make_mut(off.nodes.get_mut(&id).expect("a part"))
                .base
                .theme = links;
        }
        assert!(!follows(&off, ROOT));
        for (id, links) in follow(&off, ROOT, true) {
            Arc::make_mut(off.nodes.get_mut(&id).expect("a part"))
                .base
                .theme = links;
        }
        assert_eq!(off, page, "{}", template.key);
        for node in page.nodes.values() {
            if let NodeKind::Shape(shape) = &node.kind
                && shape
                    .gauge
                    .as_ref()
                    .is_some_and(|g| g.role == gafira_doc::GaugeRole::Band)
            {
                assert!(node.base.theme.is_empty(), "{}", template.key);
            }
        }
    }
}

/// The page after `changes`.
fn with(page: &Page, changes: Vec<(NodeId, gafira_edit::Property)>) -> Page {
    use gafira_edit::Property;
    let mut out = page.clone();
    for (id, value) in changes {
        let node = Arc::make_mut(out.nodes.get_mut(&id).expect("a part"));
        match (value, &mut node.kind) {
            (Property::Gauge(placement, geometry, part), NodeKind::Shape(shape)) => {
                node.base.placement = placement;
                (shape.geometry, shape.gauge) = (geometry, part);
            }
            (Property::TextContent(content), NodeKind::Text(text)) => text.content = content,
            other => panic!("{other:?}"),
        }
    }
    out
}

// S154-02: every gauge has a value; another one moves its pieces and its
// number, of its own dial alone, and going back leaves it as it was.
#[test]
fn s154_02_a_gauge_shows_another_value() {
    let said = |page: &Page| -> Vec<String> {
        page.nodes
            .values()
            .filter_map(|n| match &n.kind {
                NodeKind::Text(t) => Some(t.content.plain_text()),
                _ => None,
            })
            .collect()
    };
    for template in in_group(Group::Gauges) {
        let page = inserted(template);
        let found = dials(&page, ROOT);
        let count = if template.key == "diagram.trio" { 3 } else { 1 };
        assert_eq!(found.len(), count, "{}", template.key);
        for dial in &found {
            let set = with(&page, show(&page, ROOT, dial.index, 42.0));
            let now = dials(&set, ROOT);
            for (was, now) in found.iter().zip(&now) {
                let want = if was.index == dial.index {
                    42.0
                } else {
                    was.shown
                };
                assert!((now.shown - want).abs() < 1e-9, "{}", template.key);
            }
            let old = format!("{:.0}", dial.shown);
            let (before, after) = (said(&page), said(&set));
            if before.iter().any(|t| t.contains(&old)) {
                let moved = before.iter().zip(&after).filter(|(a, b)| a != b);
                assert_eq!(moved.count(), 1, "{}", template.key);
                assert!(after.iter().any(|t| t.contains("42")), "{}", template.key);
            }
            let back = with(&set, show(&set, ROOT, dial.index, dial.shown));
            assert_eq!(said(&back), before);
        }
    }
}

/// The boxes of the shapes a connector sticks to.
fn joined(page: &Page) -> Vec<(NodeId, kurbo::Rect)> {
    let mut ids = BTreeSet::new();
    for node in page.nodes.values() {
        if let NodeKind::Line(line) = &node.kind {
            ids.extend([&line.start, &line.end].map(|e| e.attached.expect("stuck").node));
        }
    }
    ids.into_iter()
        .map(|id| {
            let p = page.node(id).expect("a shape").base.placement;
            (id, kurbo::Rect::new(p.x, p.y, p.x + p.w, p.y + p.h))
        })
        .collect()
}

fn overlaps(page: &Page) -> usize {
    let all = joined(page);
    all.iter()
        .enumerate()
        .flat_map(|(i, a)| all[i + 1..].iter().map(move |b| (a, b)))
        .filter(|((_, a), (_, b))| {
            let common = a.intersect(*b);
            common.width() > 1.0 && common.height() > 1.0
        })
        .count()
}

// S154-04: a step or a branch after any shape of any diagram adds one shape,
// joined to it, puts nothing over anything and stays on the page.
#[test]
fn s154_04_a_new_step_makes_its_room() {
    let size = (1920.0, 1080.0);
    let mut tried = 0;
    let mut wrong = Vec::new();
    for template in TEMPLATES {
        let page = inserted(template);
        let had = joined(&page);
        for (id, _) in &had {
            for step in [Step::Next, Step::Branch] {
                if !can(&page, *id, step) {
                    // The middle of the five forces and the bones of a fish.
                    let odd = ["diagram.forces", "diagram.fishbone"];
                    assert!(odd.contains(&template.key), "{}", template.key);
                    continue;
                }
                let (after, new) = steps::after(&page, *id, step, size).expect("a step");
                tried += 1;
                let what = format!("{} {id:?} {step:?}", template.key);
                let now = joined(&after);
                if now.len() != had.len() + 1 || !now.iter().any(|(n, _)| *n == new) {
                    wrong.push(format!("{what}: not joined"));
                }
                if overlaps(&after) > overlaps(&page) {
                    wrong.push(format!("{what}: overlaps"));
                }
                for (_, b) in &now {
                    if b.x0 < -0.5 || b.y0 < -0.5 || b.x1 > size.0 + 0.5 || b.y1 > size.1 + 0.5 {
                        wrong.push(format!("{what}: leaves the page"));
                        break;
                    }
                }
                // No connector but its own runs through it.
                let area = now.iter().find(|(n, _)| *n == new).expect("it").1;
                for node in after.nodes.values() {
                    if let NodeKind::Line(line) = &node.kind
                        && [&line.start, &line.end]
                            .iter()
                            .all(|e| e.attached.is_none_or(|a| a.node != new))
                        && steps::through(&after, node.base.id, area.inset(-2.0))
                    {
                        wrong.push(format!("{what}: under a connector"));
                    }
                }
                let NodeKind::Shape(shape) = &after.node(new).expect("the shape").kind else {
                    panic!("a shape")
                };
                if let Some(text) = &shape.text {
                    assert_eq!(text.content.plain_text(), "Paso");
                }
            }
        }
    }
    assert!(tried > 200, "{tried}");
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
}

// S154-05: a step taken out leaves the ones around it joined, and a step
// added and taken out leaves the diagram as it was.
#[test]
fn s154_05_a_step_taken_out_closes_its_room() {
    // Large, so nothing is made smaller to fit.
    let size = (9000.0, 9000.0);
    let mut wrong = Vec::new();
    for key in ["diagram.request", "diagram.order", "diagram.purchase"] {
        let template = TEMPLATES
            .into_iter()
            .find(|t| t.key == key)
            .expect("a template");
        let page = inserted(template);
        for (of, _) in joined(&page) {
            let id = of;
            // After an end the room is not between two shapes: it stays.
            let goes_on = page.nodes.values().any(|n| {
                matches!(&n.kind, NodeKind::Line(l)
                    if l.start.attached.is_some_and(|a| a.node == id))
            });
            if !goes_on {
                continue;
            }
            let Some((more, new)) = steps::after(&page, id, Step::Next, size) else {
                panic!("{key} {id:?}")
            };
            let (back, _) = steps::after(&more, new, Step::Remove, size).expect("out");
            assert_eq!(back.nodes.len(), page.nodes.len());
            // Kept on the page, all of it may have moved together.
            let at = |page: &Page, id: &NodeId| page.node(*id).expect("kept").base.placement;
            let (was, now) = (at(&page, &id), at(&back, &id));
            let (dx, dy) = (now.x - was.x, now.y - was.y);
            for (id, node) in &page.nodes {
                let (a, b) = (at(&page, id), at(&back, id));
                if !matches!(node.kind, NodeKind::Line(_)) {
                    let far = (a.x + dx - b.x).abs() + (a.y + dy - b.y).abs() + (a.w - b.w).abs();
                    if far > 1.0 {
                        wrong.push(format!("{key} after {of:?}: {id:?} {far:.0}"));
                    }
                }
            }
            assert_eq!(overlaps(&back), overlaps(&page));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every built-in diagram as one the person saved, on an HD page.
fn all_saved() -> Vec<(Template, Page, Saved)> {
    TEMPLATES
        .into_iter()
        .map(|template| {
            let page = inserted(template);
            let saved = save(&page, &[ROOT], template.key, template.group).expect("a diagram");
            (template, page, saved)
        })
        .collect()
}

// S154-06: every built-in diagram goes to a file and comes back the same,
// and goes on the page as it was.
#[test]
fn s154_06_a_diagram_goes_to_a_file_and_back() {
    for (template, page, saved) in all_saved() {
        let bytes = write(&saved).expect("a file");
        assert!(bytes.len() < file::MOST_BYTES / 4, "{}", template.key);
        let back = read(&bytes).unwrap_or_else(|| panic!("{} is refused", template.key));
        assert_eq!(back, saved, "{}", template.key);
        let mut again = back.clone();
        // As large as it was, to compare.
        again.share = template.sheet(Locale::Es).share;
        let group = again.spec(Locale::Es, ((1920.0, 1080.0), None), 2, String::new());
        let was = &page.node(ROOT).expect("the group").children;
        assert_eq!(group.children.len(), was.len());
        for (part, id) in group.children.iter().zip(was) {
            let node = page.node(*id).expect("a part");
            let (a, b) = (part.placement, node.base.placement);
            let far = (a.x - b.x).abs() + (a.y - b.y).abs() + (a.w - b.w).abs();
            assert!(far < 1e-6, "{}: {a:?} {b:?}", template.key);
            assert_eq!(part.theme, node.base.theme, "{}", template.key);
            if let (NodeKind::Line(a), NodeKind::Line(b)) = (&part.kind, &node.kind) {
                assert_eq!(a.start.attached, b.start.attached, "{}", template.key);
                assert_eq!(a.end.attached, b.end.attached, "{}", template.key);
            }
        }
    }
}

// S154-06: what is not a diagram of this version is refused.
#[test]
fn s154_06_a_bad_file_is_refused() {
    use serde_json::{Value, json};
    let page = inserted(TEMPLATES[0]);
    let saved = save(&page, &[ROOT], "Uno", Group::Process).expect("a diagram");
    let good: Value = serde_json::from_slice(&write(&saved).expect("a file")).expect("JSON");
    let refused = |what: &str, change: &dyn Fn(&mut Value)| {
        let mut bad = good.clone();
        change(&mut bad);
        assert_ne!(bad, good, "{what}");
        assert!(
            read(&serde_json::to_vec(&bad).expect("JSON")).is_none(),
            "{what}"
        );
    };
    assert!(read(&serde_json::to_vec(&good).expect("JSON")).is_some());
    refused("schema", &|v| v["schema"] = json!("other"));
    refused("version", &|v| v["version"] = json!(2));
    refused("group", &|v| v["group"] = json!("other"));
    refused("share", &|v| v["share"] = json!(1.5));
    refused("no nodes", &|v| {
        v["nodes"] = json!([]);
        v["roots"] = json!([]);
    });
    refused("a root that is not there", &|v| {
        v["roots"][0] = json!(99_999)
    });
    fn cut(value: &mut Value) -> bool {
        match value {
            Value::Object(map) => {
                if let Some(attached) = map.get_mut("attached") {
                    attached["node"] = json!(99_999);
                    return true;
                }
                map.values_mut().any(cut)
            }
            Value::Array(list) => list.iter_mut().any(cut),
            _ => false,
        }
    }
    refused("a connector to nothing", &|v| assert!(cut(v)));
    refused("an id twice", &|v| {
        let node = v["nodes"][1].clone();
        v["nodes"].as_array_mut().expect("nodes").push(node);
    });
    refused("too many", &|v| {
        let node = v["nodes"][1].clone();
        for n in 0..=file::MOST_NODES {
            let mut node = node.clone();
            node["base"]["id"] = json!(n + 1000);
            v["roots"]
                .as_array_mut()
                .expect("roots")
                .push(json!(n + 1000));
            v["nodes"].as_array_mut().expect("nodes").push(node);
        }
    });
    assert!(read(b"{}").is_none());
    assert!(read(&vec![b' '; file::MOST_BYTES + 1]).is_none());
}

// S154-06: the words of a file in another language.
#[test]
fn s154_06_a_file_speaks_two_languages() {
    let page = inserted(TEMPLATES[0]);
    let mut saved = save(&page, &[ROOT], "Uno", Group::Process).expect("a diagram");
    let said = |saved: &Saved, spanish| {
        let group = saved.spec(spanish, ((800.0, 600.0), None), 2, String::new());
        let texts = group.children.iter().filter_map(|part| match &part.kind {
            NodeKind::Shape(shape) => shape.text.as_ref().map(|t| t.content.plain_text()),
            _ => None,
        });
        texts.collect::<Vec<_>>()
    };
    let first = said(&saved, Locale::Es)[0].clone();
    let words = [(first.clone(), "Something else".to_owned())].into();
    saved.words.insert("en".to_owned(), words);
    let saved = read(&write(&saved).expect("a file")).expect("a diagram");
    assert_eq!(said(&saved, Locale::Es)[0], first);
    assert_eq!(said(&saved, Locale::En)[0], "Something else");
    assert_eq!(said(&saved, Locale::Es)[1..], said(&saved, Locale::En)[1..]);
}

fn entry(id: &str, saved: Saved) -> Arc<Entry> {
    Arc::new(Entry {
        id: id.to_owned(),
        own: true,
        words: String::new(),
        saved,
    })
}

// S154-07 and S154-09: the package Gafira makes passes its own checks, an
// older manifest with diagrams does not, and a broken diagram is refused.
#[test]
fn s154_09_the_package_it_makes_is_a_good_one() {
    use crate::packs::{PackManifest, Version, file_problems, manifest_problems};
    let made: Vec<Arc<Entry>> = all_saved()
        .into_iter()
        .step_by(9)
        .map(|(t, _, saved)| entry(t.key, saved))
        .collect();
    let chosen: Vec<&Arc<Entry>> = made.iter().collect();
    for license in 0..4 {
        let about = About {
            name: crate::packs::Localized {
                es: "Diagramas de año".to_owned(),
                en: "Year diagrams".to_owned(),
                ..crate::packs::Localized::default()
            },
            description: crate::packs::Localized {
                es: "Unos diagramas de prueba.".to_owned(),
                en: "Some test diagrams.".to_owned(),
                ..crate::packs::Localized::default()
            },
            author: "Ana Núñez".to_owned(),
            license,
        };
        let files = maker::test_files(&chosen, &about, "2.2.0").expect("the files");
        let present: BTreeSet<String> = files
            .iter()
            .map(|(name, _)| name.clone())
            .filter(|name| name != "manifest.json")
            .collect();
        let mut manifest: PackManifest = serde_json::from_slice(&files[0].1).expect("a manifest");
        assert_eq!(manifest.id, "user.ana-nunez.diagramas-de-ano");
        let app = Version::parse("2.2.0").expect("a version");
        let read = |name: &str| {
            let found = files.iter().find(|(n, _)| n == name);
            found.map(|(_, bytes)| bytes.clone())
        };
        assert_eq!(manifest_problems(&manifest, &present, &app), []);
        assert_eq!(file_problems(&manifest, &present, read), []);
        let broken = |name: &str| {
            read(name).map(|bytes| {
                if name.ends_with(".json") {
                    b"{}".to_vec()
                } else {
                    bytes
                }
            })
        };
        let found = file_problems(&manifest, &present, broken);
        assert_eq!(found.len(), chosen.len());
        assert!(found.iter().all(|p| p.key == "packs.bad_descriptor"));
        for old in ["1.1", "1.2"] {
            manifest.format_version = old.to_owned();
            let found = manifest_problems(&manifest, &present, &app);
            assert!(found.iter().any(|p| p.key == "packs.bad_format_version"));
        }
    }
}

/// Where the connectors out of `id` go.
fn next_of(page: &Page, id: NodeId) -> BTreeSet<NodeId> {
    page.nodes
        .values()
        .filter_map(|n| match &n.kind {
            NodeKind::Line(l) if l.start.attached?.node == id => Some(l.end.attached?.node),
            _ => None,
        })
        .collect()
}

// S154-04 and S154-05: with several shapes after one, a step between takes
// them all, and one taken out leaves none of them loose.
#[test]
fn s154_05_the_branches_follow_the_step() {
    let size = (1920.0, 1080.0);
    for key in ["diagram.org_chart", "diagram.mind_map"] {
        let page = inserted(TEMPLATES.into_iter().find(|t| t.key == key).expect("one"));
        let parted = joined(&page)
            .into_iter()
            .map(|(id, _)| id)
            .filter(|id| next_of(&page, *id).len() == 2);
        for id in parted {
            let after = next_of(&page, id);
            let (more, new) = steps::after(&page, id, Step::Next, size).expect("a step");
            assert_eq!(next_of(&more, id), BTreeSet::from([new]), "{key}");
            assert_eq!(next_of(&more, new), after, "{key}");
            let (less, before) = steps::after(&page, id, Step::Remove, size).expect("out");
            assert!(next_of(&less, before).is_superset(&after), "{key}");
        }
    }
}

// S154-05: the first of a column taken out leaves the others where they were.
#[test]
fn s154_05_the_first_of_several_leaves_no_gap_to_close() {
    let key = "diagram.cause_effect";
    let page = inserted(TEMPLATES.into_iter().find(|t| t.key == key).expect("one"));
    let firsts = joined(&page).into_iter().map(|(id, _)| id).filter(|id| {
        !next_of(&page, *id).is_empty()
            && joined(&page)
                .iter()
                .all(|(other, _)| !next_of(&page, *other).contains(id))
    });
    let mut tried = 0;
    for id in firsts {
        tried += 1;
        let (less, _) = steps::after(&page, id, Step::Remove, (1920.0, 1080.0)).expect("out");
        for (other, area) in joined(&page).into_iter().filter(|(other, _)| *other != id) {
            let now = less.node(other).expect("kept").base.placement;
            assert!((now.x - area.x0).abs() < 1e-6 && (now.y - area.y0).abs() < 1e-6);
        }
    }
    assert_eq!(tried, 3);
}

// S154-04: a curve that was an S is one again wherever its ends go.
#[test]
fn s154_04_the_curves_keep_their_form() {
    let key = "diagram.mind_map";
    let page = inserted(TEMPLATES.into_iter().find(|t| t.key == key).expect("one"));
    for (id, _) in joined(&page) {
        for step in [Step::Next, Step::Branch, Step::Remove] {
            let Some((after, _)) = steps::after(&page, id, step, (1920.0, 1080.0)) else {
                continue;
            };
            for node in after.nodes.values() {
                let NodeKind::Line(line) = &node.kind else {
                    continue;
                };
                let [a, b] = line.ends(&after, &node.base.placement);
                let area = kurbo::Rect::from_points((a.x, a.y), (b.x, b.y)).inset(12.0);
                for p in line.route(&after, &node.base.placement).outline(0.0) {
                    let inside = area.contains(kurbo::Point::new(p.x, p.y));
                    assert!(inside, "{id:?} {step:?} {:?}", node.base.id);
                }
            }
        }
    }
}

fn said_by(page: &Page, id: NodeId) -> Option<String> {
    match &page.node(id)?.kind {
        NodeKind::Shape(shape) => shape.text.as_ref().map(|t| t.content.plain_text()),
        NodeKind::Text(text) => Some(text.content.plain_text()),
        _ => None,
    }
}

/// The page of a list after one item more, or one less.
fn itemised(page: &Page, more: bool) -> Option<(Page, Vec<NodeId>)> {
    let next = page.nodes.keys().map(|id| id.get()).max()? + 1;
    let around = ((1920.0, 1080.0), next, ("Nuevo", "Una frase"));
    items::changed(page, ROOT, more, around)
}

fn parts_of(page: &Page) -> &[NodeId] {
    &page.node(ROOT).expect("the list").children
}

/// Pairs of shapes of a page one partly over the other.
fn crossed(page: &Page) -> usize {
    let boxes: Vec<kurbo::Rect> = parts_of(page)
        .iter()
        .map(|id| page.node(*id).expect("a part").base.placement)
        .map(|p| kurbo::Rect::new(p.x, p.y, p.x + p.w, p.y + p.h))
        .collect();
    let within = |a: &kurbo::Rect, b: &kurbo::Rect| {
        let both = a.intersect(*b).area();
        both <= 1.0 || both >= 0.98 * a.area().min(b.area())
    };
    let pairs = boxes
        .iter()
        .enumerate()
        .flat_map(|(i, a)| boxes[i + 1..].iter().map(move |b| (a, b)));
    pairs.filter(|(a, b)| !within(a, b)).count()
}

// S177-20: the lists are found by what they are for, in both languages.
#[test]
fn s177_20_the_lists_are_found() {
    let lists = in_group(Group::Lists).len();
    assert_eq!(lists, 8);
    for (locale, words) in [
        (Locale::Es, ["consejos", "viñetas"]),
        (Locale::En, ["tips", "bullets"]),
    ] {
        for word in words {
            assert_eq!(found(&Texts::new(locale), word, &[]).len(), lists, "{word}");
        }
    }
}

// S177-21: every list takes ten items more, each like the others, with its
// number, in its place and inside the page; and gives them back.
#[test]
fn s177_21_a_list_takes_more_items() {
    for template in in_group(Group::Lists) {
        let what = template.key;
        let first = inserted(template);
        let had = count(&first, ROOT).expect(what);
        let size = parts_of(&first).len() / had;
        let mut page = first.clone();
        for more in 1..=10 {
            let (after, gone) = itemised(&page, true).expect(what);
            assert!(gone.is_empty());
            assert_eq!(count(&after, ROOT), Some(had + more), "{what}");
            assert_eq!(parts_of(&after).len(), (had + more) * size, "{what}");
            assert_eq!(crossed(&after), 0, "{what} {more}");
            for id in parts_of(&after) {
                let p = after.node(*id).expect("a part").base.placement;
                assert!(p.x >= -0.01 && p.y >= -0.01, "{what}");
                assert!(p.x + p.w <= 1920.01 && p.y + p.h <= 1080.01, "{what}");
            }
            let last: Vec<String> = parts_of(&after)[(had + more - 1) * size..]
                .iter()
                .filter_map(|id| said_by(&after, *id))
                .collect();
            assert!(last.contains(&"Nuevo".to_owned()), "{what}: {last:?}");
            if ["diagram.list_steps", "diagram.list_bands"].contains(&what) {
                assert_eq!(last[0], (had + more).to_string());
            }
            if what == "diagram.list_numbers" {
                assert_eq!(last[0], format!("{:02}", had + more));
            }
            page = after;
        }
        let mut left = first;
        for n in (2..had).rev() {
            left = itemised(&left, false).expect(what).0;
            assert_eq!(count(&left, ROOT), Some(n), "{what}");
        }
        assert!(itemised(&left, false).is_none(), "{what}: two are left");
    }
}

// S177-21: one added and taken out leaves the list as it was.
#[test]
fn s177_21_an_item_more_and_less_is_the_same_list() {
    for template in in_group(Group::Lists) {
        // Half the page, so it does not have to be made smaller.
        let mut page = inserted(template);
        for id in parts_of(&page).to_vec().into_iter().chain([ROOT]) {
            let node = Arc::make_mut(page.nodes.get_mut(&id).expect("a part"));
            let p = &mut node.base.placement;
            (p.x, p.y, p.w, p.h) = (p.x * 0.4, p.y * 0.4, p.w * 0.4, p.h * 0.4);
        }
        let before = page.clone();
        let more = itemised(&page, true).expect(template.key).0;
        let back = itemised(&more, false).expect(template.key).0;
        assert_eq!(parts_of(&back), parts_of(&before), "{}", template.key);
        for id in parts_of(&before) {
            let [a, b] = [&before, &back].map(|p| p.node(*id).expect("a part").base.placement);
            assert!(
                (a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6,
                "{}",
                template.key
            );
        }
    }
}

// S177-21: a list with an item moved away is a drawing, and is left alone.
#[test]
fn s177_21_a_list_taken_apart_is_left_alone() {
    let mut page = inserted(in_group(Group::Lists)[0]);
    let last = *parts_of(&page).last().expect("a part");
    Arc::make_mut(page.nodes.get_mut(&last).expect("a part"))
        .base
        .placement
        .x += 200.0;
    assert_eq!(count(&page, ROOT), None);
    assert!(itemised(&page, true).is_none());
}
