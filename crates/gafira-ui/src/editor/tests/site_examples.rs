//! The editable examples of the website (spec 176, S176-03): each design is
//! made with the engine and the panels of the app, saved as a `.gaf` and
//! exported, so the page never shows something Gafira does not do.
//!
//! ```text
//! SITE_EXAMPLES=website/public/ejemplos SITE_RESULTS=<folder> \
//!   cargo test -p gafira-ui --lib site_examples -- --ignored
//! ```

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gafira_doc::{
    DataSource, FrameContent, Node, NodeId, NodeKind, PageBackground, PageId, PageSize, Placement,
    RichText, ShapeGeometry, ShapeNode, SpanStyle, TextAlign, TextNode, TextSizing,
};
use gafira_edit::{InsertNodes, InsertPage, NodeSpec, Property, SetData, SetProperty};
use gafira_engine::Gafira;
use gafira_geom::{Length, Unit};
use gafira_ports::i18n::Locale;
use gafira_render::GraphPageRenderers;
use gafira_render_cpu::CpuBackend;

use super::{Asked, Editor, ask, engine_drawn_by};
use crate::canvas::text_fonts;
use crate::format::StartFormat;
use crate::shell::start;
use crate::text::Texts;

const INK: u32 = 0x24_3B2F;
const CREAM: u32 = 0xF7_F1E3;
const LAVENDER: u32 = 0x7A_5FA8;
const LEAF: u32 = 0x5E_8B6A;

/// Px per mm at 96 dpi.
const MM: f64 = 96.0 / 25.4;
/// The label of the bottle, in mm: the shape of its print area.
const LABEL: (f64, f64) = (82.6, 80.0);

fn colour(hex: u32) -> gafira_color::Color {
    let part = |shift: u32| ((hex >> shift) & 0xFF) as f32 / 255.0;
    gafira_color::Color::Srgb(gafira_color::Rgba::new(part(16), part(8), part(0), 1.0))
}

fn shape(name: &str, geometry: ShapeGeometry, hex: u32, at: [f64; 4]) -> NodeSpec {
    let mut shape = ShapeNode::new(geometry);
    shape.fill = Some(colour(hex));
    let mut spec = NodeSpec::new(
        NodeKind::Shape(shape),
        Placement::new(at[0], at[1], at[2], at[3]),
    );
    spec.name = Some(name.to_owned());
    spec
}

/// Centred words `w` wide from `x`, `y`.
fn words(text: &str, font: (&str, f64, bool, u32), (x, y, w): (f64, f64, f64)) -> NodeSpec {
    let style = SpanStyle {
        font: font.0.to_owned(),
        size: font.1,
        color: colour(font.3),
        bold: font.2,
        italic: false,
        gradient: None,
    };
    let mut node = TextNode::plain(text, &style);
    node.align = TextAlign::Center;
    node.sizing = TextSizing::AutoHeight;
    let h = gafira_render::text_outline(&node, (w, 1.0), text_fonts())
        .map_or(font.1 * 1.2, |(_, _, height)| height);
    let mut spec = NodeSpec::new(NodeKind::Text(node), Placement::new(x, y, w, h));
    spec.name = Some(text.lines().next().unwrap_or_default().to_owned());
    spec
}

/// A sprig of lavender, the logo of the label, `s` px tall around `cx`.
fn logo(cx: f64, top: f64, s: f64, name: &str) -> NodeSpec {
    let mut parts = vec![shape(
        "Tallo",
        ShapeGeometry::Rect,
        LEAF,
        [cx - s * 0.012, top + s * 0.1, s * 0.024, s * 0.9],
    )];
    for (row, wide) in [0.10, 0.13, 0.15, 0.15, 0.13].into_iter().enumerate() {
        let y = top + s * (0.08 + 0.12 * row as f64);
        for side in [-1.0, 1.0] {
            let (w, h) = (s * wide, s * 0.085);
            let mut bud = shape(
                "Flor",
                ShapeGeometry::Ellipse,
                LAVENDER,
                [cx + side * w * 0.52 - w / 2.0, y, w, h],
            );
            bud.placement.rotation_deg = -28.0 * side;
            parts.push(bud);
        }
    }
    parts.push(shape(
        "Flor",
        ShapeGeometry::Ellipse,
        LAVENDER,
        [cx - s * 0.04, top, s * 0.08, s * 0.12],
    ));
    for side in [-1.0, 1.0] {
        let mut leaf = shape(
            "Hoja",
            ShapeGeometry::Ellipse,
            LEAF,
            [
                cx + side * s * 0.13 - s * 0.14,
                top + s * 0.77,
                s * 0.28,
                s * 0.07,
            ],
        );
        leaf.placement.rotation_deg = -38.0 * side;
        parts.push(leaf);
    }
    let placement = Placement::new(cx - s * 0.27, top, s * 0.54, s);
    let mut group = NodeSpec::new(NodeKind::Group(gafira_doc::GroupNode::default()), placement);
    group.name = Some(name.to_owned());
    group.with_children(parts)
}

/// The flat label in a box of `w` × `h` px.
fn label((w, h): (f64, f64), locale: Locale) -> Vec<NodeSpec> {
    let es = in_spanish(locale);
    let k = w / 1000.0;
    let say = |a: &'static str, b: &'static str| if es { a } else { b };
    let band = h * 0.2;
    vec![
        shape(
            say("Fondo", "Ground"),
            ShapeGeometry::Rect,
            CREAM,
            [0.0, 0.0, w, h],
        ),
        shape(
            say("Franja", "Band"),
            ShapeGeometry::Rect,
            LAVENDER,
            [0.0, h - band, w, band],
        ),
        logo(w / 2.0, h * 0.07, h * 0.3, "Logo"),
        words(
            "BRUMA",
            ("Manrope", 150.0 * k, true, INK),
            (0.0, h * 0.39, w),
        ),
        words(
            say("Jabón de manos", "Hand soap"),
            ("Inter", 58.0 * k, false, INK),
            (0.0, h * 0.585, w),
        ),
        words(
            say("Lavanda y avena", "Lavender and oat"),
            ("Inter", 44.0 * k, false, LEAF),
            (0.0, h * 0.675, w),
        ),
        words(
            "250 ml",
            ("Manrope", 64.0 * k, true, CREAM),
            (0.0, h - band * 0.72, w),
        ),
    ]
}

/// `spec` and what is in it, `x` and `y` px further.
fn moved(mut spec: NodeSpec, x: f64, y: f64) -> NodeSpec {
    spec.placement.x += x;
    spec.placement.y += y;
    spec.children = spec
        .children
        .into_iter()
        .map(|child| moved(child, x, y))
        .collect();
    spec
}

/// Where the files go; `None` leaves the test with nothing to do.
struct Out {
    files: PathBuf,
    results: PathBuf,
}

fn out() -> Option<Out> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folder = |name| std::env::var_os(name).map(|p| root.join(p));
    Some(Out {
        files: folder("SITE_EXAMPLES")?,
        results: folder("SITE_RESULTS")?,
    })
}

fn code(locale: Locale) -> &'static str {
    locale.tag()
}

/// The examples are written in two languages; a third one has to choose here.
fn in_spanish(locale: Locale) -> bool {
    match locale {
        Locale::Es => true,
        Locale::En => false,
    }
}

struct Studio {
    engine: Option<Gafira>,
    editor: Editor,
    dir: PathBuf,
}

impl Studio {
    /// An engine as the app composes it, with every bundled font.
    fn new(name: &str, locale: Locale) -> Self {
        let dir = std::env::temp_dir().join(format!("gafira-site-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let store = Arc::new(gafira_assets::FsStore::new(dir.join("store")));
        let pages = Arc::new(GraphPageRenderers::new(
            Box::new(|| Box::new(CpuBackend::new())),
            Arc::new(gafira_platform::SystemClock::new()),
            Arc::new(text_fonts().clone()),
        ));
        let repository = Arc::new(gafira_format::GafRepository::new(
            gafira_format::Limits::default(),
            store.clone(),
        ));
        let engine = engine_drawn_by(&dir, repository, store, pages);
        engine
            .settings()
            .set_language(locale.into())
            .expect("the language");
        Self {
            engine: Some(engine),
            editor: Editor::default(),
            dir,
        }
    }

    fn engine(&mut self) -> &mut Gafira {
        self.engine.as_mut().expect("an engine until dropped")
    }

    fn run(&mut self, command: Box<dyn gafira_edit::Command>) {
        self.engine().edit().execute(command).expect("a command");
    }

    fn page(&mut self, at: usize) -> PageId {
        let document = self.engine().edit().document().expect("a document");
        document.pages()[at].id
    }

    fn insert(&mut self, page: PageId, specs: Vec<NodeSpec>) {
        let document = self.engine().edit().document().expect("a document");
        let at = document.page(page).expect("the page").roots.len();
        self.run(Box::new(InsertNodes::new(page, None, at, specs)));
    }

    /// A document with one page of `size` for each name.
    fn pages(&mut self, pages: &[(&str, PageSize)]) {
        start(self.engine(), StartFormat::Social).expect("a document");
        let first = self.page(0);
        for (at, (name, size)) in pages.iter().enumerate() {
            self.run(Box::new(InsertPage::new(at + 1, (*name).to_owned(), *size)));
        }
        self.run(Box::new(gafira_edit::RemovePage::new(first)));
    }

    /// The page at `at` as an image, `scale` times its size.
    fn png(&mut self, at: usize, scale: f64) -> Vec<u8> {
        let page = self.page(at);
        let dir = self.dir.clone();
        let engine = self.engine();
        let mut dialog = crate::export::tests::dialog_on(engine, "png", Some(page));
        dialog
            .values
            .set("scale", gafira_doc::contract::ParamValue::Float(scale));
        let path = dir.join("page.png");
        crate::export::export_to(engine, &dialog, &path).expect("the image");
        std::fs::read(path).expect("the image")
    }

    fn save(&mut self, out: &Out, name: &str) {
        std::fs::create_dir_all(&out.files).expect("the folder");
        let path = out.files.join(name);
        let _ = std::fs::remove_file(&path);
        self.engine().projects().save_as(&path).expect("saves");
        for left in ["bak", "lock"] {
            let _ = std::fs::remove_file(out.files.join(format!("{name}.{left}")));
        }
    }

    fn result(&self, out: &Out, name: &str, bytes: &[u8]) {
        std::fs::create_dir_all(&out.results).expect("the folder");
        std::fs::write(out.results.join(name), bytes).expect("the result");
    }

    fn texts(&mut self, page: PageId) -> Vec<(NodeId, Node)> {
        let document = self.engine().edit().document().expect("a document");
        let on = document.page(page).expect("the page");
        on.nodes
            .iter()
            .filter(|(_, n)| matches!(n.kind, NodeKind::Text(_)))
            .map(|(id, n)| (*id, (**n).clone()))
            .collect()
    }
}

impl Drop for Studio {
    fn drop(&mut self) {
        drop(self.engine.take());
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn mm(w: f64, h: f64) -> PageSize {
    PageSize {
        width: Length::new(w, Unit::Mm),
        height: Length::new(h, Unit::Mm),
    }
}

fn px(w: f64, h: f64) -> PageSize {
    PageSize {
        width: Length::new(w, Unit::Px),
        height: Length::new(h, Unit::Px),
    }
}

/// The label on its own page, to print, and beside the bottle on another.
#[test]
#[ignore = "writes the examples of the website"]
fn s176_03_the_label_and_its_bottle() {
    let Some(out) = out() else { return };
    for locale in [Locale::Es, Locale::En] {
        let es = in_spanish(locale);
        let say = |a: &'static str, b: &'static str| if es { a } else { b };
        let mut s = Studio::new(&format!("label-{}", code(locale)), locale);
        s.pages(&[
            (say("Envase", "Bottle"), px(1600.0, 1000.0)),
            (say("Etiqueta", "Label"), mm(LABEL.0, LABEL.1)),
        ]);
        let (scene, flat) = (s.page(0), s.page(1));
        s.insert(flat, label((LABEL.0 * MM, LABEL.1 * MM), locale));
        let art = s.png(1, 4.0);
        s.run(Box::new(SetProperty::new(
            scene,
            Vec::new(),
            Property::PageBackground(Some(PageBackground::Solid(colour(0xEC_E7F3)))),
            None,
        )));
        let w = 520.0;
        let h = w * LABEL.1 / LABEL.0;
        let (x, y) = (110.0, 250.0);
        let mut group = NodeSpec::new(
            NodeKind::Group(gafira_doc::GroupNode::default()),
            Placement::new(x, y, w, h),
        );
        group.name = Some(say("Etiqueta plana", "Flat label").to_owned());
        let mut parts = label((w, h), locale);
        parts = parts.into_iter().map(|p| moved(p, x, y)).collect();
        s.insert(scene, vec![group.with_children(parts)]);
        s.insert(
            scene,
            vec![words(
                say("Etiqueta para imprimir", "Label to print"),
                ("Inter", 26.0, false, INK),
                (x, y + h + 28.0, w),
            )],
        );
        let asked = Asked {
            insert_mockup: Some((
                crate::mockups::Source::Bundled(20),
                Some((scene, (1130.0, 500.0))),
            )),
            ..Asked::default()
        };
        let Studio { engine, editor, .. } = &mut s;
        ask(engine.as_mut().expect("an engine"), editor, asked);
        let (page, node) = s.editor.selected.single().expect("the mockup");
        assert_eq!(page, scene);
        let asset = s
            .engine()
            .assets()
            .import_bytes(say("etiqueta.png", "label.png"), &art)
            .expect("the label");
        let size = image::load_from_memory(&art).expect("an image");
        let document = s.engine().edit().document().expect("a document");
        let placed = document.page(scene).and_then(|p| p.node(node)).expect("it");
        let NodeKind::Mockup(mockup) = &placed.kind else {
            panic!("a mockup")
        };
        let mut next = (**mockup).clone();
        next.surfaces[0].art = Some(FrameContent {
            asset,
            natural: (size.width(), size.height()),
        });
        next.surfaces[0].settings.fit = gafira_doc::MockupFit::Cover;
        let asked = Asked {
            mockup_set: Some((page, node, Box::new(next))),
            ..Asked::default()
        };
        let Studio { engine, editor, .. } = &mut s;
        ask(engine.as_mut().expect("an engine"), editor, asked);
        s.run(Box::new(SetProperty::new(
            scene,
            vec![node],
            Property::Placement(Placement::new(730.0, 60.0, 800.0, 880.0)),
            None,
        )));
        let name = say("etiqueta-envase", "label-bottle");
        s.save(&out, &format!("{name}.{}.gaf", code(locale)));
        s.result(&out, &format!("{name}-1.{}.png", code(locale)), &art);
        let scene = s.png(0, 1.0);
        s.result(&out, &format!("{name}-2.{}.png", code(locale)), &scene);
    }
}

/// The water cycle on a sheet, ready for one more step.
#[test]
#[ignore = "writes the examples of the website"]
fn s176_03_the_water_cycle() {
    use crate::diagrams::{Act, Item, Step, TEMPLATES};
    let Some(out) = out() else { return };
    for locale in [Locale::Es, Locale::En] {
        let es = in_spanish(locale);
        let say = |a: &'static str, b: &'static str| if es { a } else { b };
        let mut s = Studio::new(&format!("water-{}", code(locale)), locale);
        s.pages(&[(
            say("El ciclo del agua", "The water cycle"),
            mm(297.0, 210.0),
        )]);
        let page = s.page(0);
        s.insert(
            page,
            vec![
                words(
                    say("El ciclo del agua", "The water cycle"),
                    ("Manrope", 52.0, true, 0x0C_3B4F),
                    (60.0, 44.0, 1002.0),
                ),
                words(
                    say(
                        "¿Por dónde pasa una gota antes de volver al mar?",
                        "Where does a drop go before it returns to the sea?",
                    ),
                    ("Inter", 24.0, false, 0x33_4155),
                    (60.0, 116.0, 1002.0),
                ),
            ],
        );
        let water = TEMPLATES
            .into_iter()
            .find(|t| t.key == "diagram.water_cycle")
            .expect("the diagram");
        let document = s.engine().edit().document().expect("a document");
        // Under the title, with room for one more step to come in.
        let spec = Item::BuiltIn(water).spec(
            locale,
            ((1122.0, 470.0), Some((561.0, 235.0))),
            document.next_id(),
            say("El ciclo del agua", "The water cycle").to_owned(),
        );
        let group = NodeId::new(document.next_id());
        s.insert(page, vec![moved(spec, 0.0, 197.0)]);
        let name = say("ciclo-del-agua", "water-cycle");
        s.save(&out, &format!("{name}.{}.gaf", code(locale)));
        let png = s.png(0, 1.5);
        s.result(&out, &format!("{name}-1.{}.png", code(locale)), &png);

        // The exercise of the page: one more step, and the connectors join.
        let document = s.engine().edit().document().expect("a document");
        let on = document.page(page).expect("the page");
        let last = say("Precipitación", "Precipitation");
        let of = on
            .node(group)
            .expect("the group")
            .children
            .iter()
            .copied()
            .find(|id| match &on.node(*id).expect("a part").kind {
                NodeKind::Shape(shape) => shape
                    .text
                    .as_ref()
                    .is_some_and(|t| t.content.plain_text() == last),
                _ => false,
            })
            .expect("the step");
        s.editor.selected = crate::selection::Selection::one(page, of);
        let asked = Asked {
            diagram_act: Some(Act::Step(of, Step::Next)),
            controls_rest: true,
            ..Asked::default()
        };
        let Studio { engine, editor, .. } = &mut s;
        ask(engine.as_mut().expect("an engine"), editor, asked);
        let png = s.png(0, 1.5);
        s.result(&out, &format!("{name}-2.{}.png", code(locale)), &png);
    }
}

/// The certificate template connected to a sheet of made-up names.
#[test]
#[ignore = "writes the examples of the website"]
fn s176_03_the_certificates_from_excel() {
    let Some(out) = out() else { return };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for locale in [Locale::Es, Locale::En] {
        let es = in_spanish(locale);
        let say = |a: &'static str, b: &'static str| if es { a } else { b };
        let mut s = Studio::new(&format!("certificates-{}", code(locale)), locale);
        let template = root.join(format!(
            "assets/templates/print/certificate-attendance.{}.gaf",
            code(locale)
        ));
        let copy = s.dir.join("template.gaf");
        std::fs::copy(template, &copy).expect("a copy");
        s.engine().projects().open(&copy).expect("opens");
        let file = say("participantes.es.xlsx", "participants.en.xlsx");
        let bytes = std::fs::read(out.files.join(file)).expect("the sheet");
        let words = gafira_io_xlsx::Locale {
            comma: es,
            yes: say("Sí", "Yes"),
            no: "No",
        };
        let sheet = gafira_io_xlsx::read(&bytes, words)
            .expect("a workbook")
            .remove(0);
        let source = DataSource {
            kind: "xlsx".to_owned(),
            file_name: file.to_owned(),
            sheet: Some(sheet.name.clone()),
            header_row: None,
        };
        let texts = Texts::new(locale);
        let stem = say("participantes", "participants").to_owned();
        let mut set = crate::bulk::Pending::new(sheet.data, source, stem, &texts).table();
        set.profile.file_name = say("diploma_{{nombre}}", "certificate_{{name}}").to_owned();
        let row = set.rows[3].values.clone();
        s.run(Box::new(SetData::new(Some(Arc::new(set)))));
        let page = s.page(0);
        let found = s.texts(page);
        let (person, body, date) = (
            say("{{nombre}}", "{{name}}"),
            say(
                "Por haber participado con entusiasmo y compromiso en el taller\n«{{curso}}», de 16 horas.",
                "For taking part with enthusiasm and commitment in the\n“{{course}}” workshop, 16 hours long.",
            ),
            say("{{fecha}}", "{{date}}"),
        );
        // By their order on the page: the name, the text and the date.
        for (id, words) in [(12, person), (14, body), (15, date)] {
            let (id, node) = found
                .iter()
                .find(|(n, _)| n.get() == id)
                .expect("a text of the template");
            let NodeKind::Text(text) = &node.kind else {
                panic!("a text")
            };
            let mut style = text.content.first_style().expect("a style").clone();
            if words == person {
                // The longest name of the sheet fits beside the seal.
                style.size = 41.0;
            }
            s.run(Box::new(SetProperty::new(
                page,
                vec![*id],
                Property::TextContent(RichText::plain(words, &style)),
                None,
            )));
        }
        let document = s.engine().edit().document().expect("a document");
        let on = document.page(page).expect("the page");
        let of = |id: u64| on.node(NodeId::new(id)).expect("it").base.placement;
        let (mut seal, mut person) = (of(8), of(12));
        seal.y -= 36.0;
        person.y += 24.0;
        for (id, placement) in [(8, seal), (12, person)] {
            s.run(Box::new(SetProperty::new(
                page,
                vec![NodeId::new(id)],
                Property::Placement(placement),
                None,
            )));
        }
        let name = say("diplomas-excel", "certificates-excel");
        s.save(&out, &format!("{name}.{}.gaf", code(locale)));
        let png = s.png(0, 1.0);
        s.result(&out, &format!("{name}-1.{}.png", code(locale)), &png);
        // The longest name, as the batch writes it.
        for (key, value) in ["nombre", "curso", "fecha"]
            .iter()
            .zip(["name", "course", "date"])
            .map(|(a, b)| if es { *a } else { b })
            .zip(&row)
        {
            for (id, node) in s.texts(page) {
                let NodeKind::Text(text) = &node.kind else {
                    continue;
                };
                let mut content = text.content.clone();
                for paragraph in &mut content.paragraphs {
                    for span in &mut paragraph.spans {
                        span.text = span.text.replace(&format!("{{{{{key}}}}}"), value);
                    }
                }
                if content != text.content {
                    s.run(Box::new(SetProperty::new(
                        page,
                        vec![id],
                        Property::TextContent(content),
                        None,
                    )));
                }
            }
        }
        let png = s.png(0, 1.0);
        s.result(&out, &format!("{name}-2.{}.png", code(locale)), &png);
    }
}
