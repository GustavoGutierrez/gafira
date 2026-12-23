//! The PDF exporter over the real pipeline, read back by a PDF parser
//! (spec 030, FD-56).

use std::io::{self, Cursor};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gafira_color::{Color, Rgba};
use gafira_doc::contract::{CancelToken, NoProgress, ParamValue, ParamValues};
use gafira_doc::{
    AssetEntry, AssetRef, AssetStorage, AssetTable, ContentHash, Document, Dpi, ElementBase,
    ImageNode, Node, NodeId, NodeKind, Page, PageId, PageSize, Placement, ShapeGeometry, ShapeNode,
};
use gafira_geom::{Length, Unit};
use gafira_io_pdf::{COLOR_PROFILE, FILE_NAME, FLATTEN, PASSWORD, PdfExporter, SCALE, page_points};
use gafira_ports::common::UnixTime;
use gafira_ports::export::{
    ExportError, ExportJob, ExportPiece, ExportReport, ExportRequest, ExportScope, ExportSink,
    Exporter, ImagePixels, PageRenderers,
};
use gafira_ports::store::{ContentStore, StoreError};
use gafira_ports::system::{Clock, ReadSeek, WriteSeek};
use gafira_raster::{ImageBuf, PixelBuf};
use gafira_render::{FontBook, GraphPageRenderers};
use gafira_render_cpu::CpuBackend;

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> UnixTime {
        UnixTime(0)
    }

    fn monotonic(&self) -> Duration {
        Duration::ZERO
    }
}

struct NoStore;

impl ContentStore for NoStore {
    fn put(&self, _src: &mut dyn io::Read) -> Result<gafira_doc::ContentHash, StoreError> {
        Err(StoreError::Io(io::Error::other("unused")))
    }
    fn open(&self, hash: gafira_doc::ContentHash) -> Result<Box<dyn ReadSeek + Send>, StoreError> {
        Err(StoreError::NotFound { hash })
    }
    fn contains(&self, _hash: gafira_doc::ContentHash) -> Result<bool, StoreError> {
        Ok(false)
    }
}

/// One file in memory, shared by the sink and its writer.
type MemFile = Arc<Mutex<Cursor<Vec<u8>>>>;

#[derive(Default)]
struct MemSink {
    files: Vec<(String, MemFile)>,
}

struct Shared(MemFile);

impl io::Write for Shared {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl io::Seek for Shared {
    fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64> {
        self.0.lock().unwrap().seek(pos)
    }
}

impl ExportSink for MemSink {
    fn create(&mut self, name: &str) -> io::Result<Box<dyn WriteSeek + Send>> {
        let file = Arc::new(Mutex::new(Cursor::new(Vec::new())));
        self.files.push((name.to_owned(), Arc::clone(&file)));
        Ok(Box::new(Shared(file)))
    }
}

fn page(id: u64, width: f64, height: f64, square: Option<u64>) -> Arc<Page> {
    let mut page = Page::new(
        PageId::new(id),
        "P".to_owned(),
        PageSize {
            width: Length::new(width, Unit::Px),
            height: Length::new(height, Unit::Px),
        },
    );
    if let Some(node) = square {
        let id = NodeId::new(node);
        let base = ElementBase::new(id, Placement::new(10.0, 10.0, 20.0, 20.0));
        let kind = NodeKind::Shape(ShapeNode {
            stroke_gradient: None,
            geometry: ShapeGeometry::Ellipse,
            fill: Some(Color::Srgb(Rgba::new(0.0, 0.5, 1.0, 0.5))),
            stroke: None,
            corner_radius: 0.0,
            text: None,
            gradient: None,
            effect: None,
            drawn_with: None,
            pattern: None,
            gauge: None,
            formula: None,
        });
        page.nodes.insert(id, Arc::new(Node::new(base, kind)));
        page.roots.push(id);
    }
    Arc::new(page)
}

fn document() -> Document {
    Document::from_parts(
        4,
        Dpi::default(),
        vec![page(1, 100.0, 50.0, Some(3)), page(2, 200.0, 100.0, None)],
    )
    .expect("the document validates")
}

fn request(pages: &[u64], scale: f64) -> ExportRequest {
    let mut options = ParamValues::new();
    options.set(SCALE, ParamValue::Float(scale));
    ExportRequest {
        format_id: "pdf".to_owned(),
        scope: ExportScope::Pages(pages.iter().map(|p| PageId::new(*p)).collect()),
        options,
    }
}

fn export(
    document: &Document,
    request: &ExportRequest,
    sink: &mut MemSink,
) -> Result<ExportReport, ExportError> {
    export_with(document, ImagePixels::new(), request, sink)
}

fn export_with(
    document: &Document,
    images: ImagePixels,
    request: &ExportRequest,
    sink: &mut MemSink,
) -> Result<ExportReport, ExportError> {
    let renderers = GraphPageRenderers::new(
        Box::new(|| Box::new(CpuBackend::new())),
        Arc::new(FixedClock),
        Arc::new(FontBook::new().with("Inter", gafira_testkit::fonts::INTER.bytes)),
    );
    let pages = renderers.for_document(document, images);
    let job = ExportJob {
        request,
        document,
        store: &NoStore,
        pages: pages.as_ref(),
    };
    PdfExporter::new().export(&job, sink, &NoProgress, &CancelToken::new())
}

// S30-04: a document of two pages is one PDF of two pages, each the size of
// its page in points, that a reader parses.
#[test]
fn s30_04_the_document_exports_as_one_pdf_page_per_page() {
    let mut sink = MemSink::default();
    let report = export(&document(), &request(&[1, 2], 2.0), &mut sink).expect("the export");
    assert_eq!(sink.files.len(), 1);
    assert_eq!(sink.files[0].0, FILE_NAME);
    let bytes = sink.files[0].1.lock().unwrap().get_ref().clone();
    assert_eq!(report.files[0].bytes, bytes.len() as u64);
    assert!(bytes.starts_with(b"%PDF-"));
    let pdf = hayro_syntax::Pdf::new(bytes).expect("a reader parses the PDF");
    let pages = pdf.pages();
    assert_eq!(pages.len(), 2);
    // 96 dpi: 100 × 50 px are 75 × 37.5 pt, 200 × 100 px are 150 × 75 pt.
    let sizes: Vec<(f32, f32)> = pages.iter().map(|p| p.base_dimensions()).collect();
    assert_eq!(sizes, [(75.0, 37.5), (150.0, 75.0)]);
}

// S30-04: the size in points follows the dpi of the document.
#[test]
fn s30_04_page_points_follow_the_dpi() {
    let page = page(1, 300.0, 150.0, None);
    assert_eq!(page_points(&page, Dpi::default()).unwrap(), (225.0, 112.5));
    let print = Dpi::new(300);
    assert_eq!(page_points(&page, print).unwrap(), (72.0, 36.0));
}

// FD-58: a resolution out of range or a selection block the export; a page
// outside the document writes nothing.
#[test]
fn s30_04_what_blocks_the_export_writes_nothing() {
    let exporter = PdfExporter::new();
    assert!(exporter.validate(&request(&[1, 2], 2.0)).is_empty());
    assert!(
        exporter
            .validate(&request(&[1], 9.0))
            .iter()
            .any(|issue| issue.blocks())
    );
    assert!(
        exporter
            .validate(&ExportRequest {
                format_id: "pdf".to_owned(),
                scope: ExportScope::Nodes {
                    page: PageId::new(1),
                    nodes: vec![NodeId::new(3)],
                },
                options: ParamValues::new(),
            })
            .iter()
            .any(|issue| issue.blocks())
    );
    let mut sink = MemSink::default();
    assert!(export(&document(), &request(&[1, 9], 1.0), &mut sink).is_err());
    assert!(sink.files.is_empty());
}

// S32-06: a page with an image element exports as one PDF page of the size
// of the page in points (its pixels are checked through the PNG path, whose
// render is the same).
#[test]
fn s32_06_a_page_with_an_image_exports_as_one_pdf_page() {
    let photo = AssetRef::new(ContentHash([7; 32]));
    let base = ElementBase::new(NodeId::new(2), Placement::new(10.0, 10.0, 40.0, 20.0));
    let image = Arc::new(Node::new(base, NodeKind::Image(ImageNode::new(photo))));
    let mut page = Arc::unwrap_or_clone(page(1, 100.0, 50.0, None));
    page.roots.push(image.base.id);
    page.nodes.insert(image.base.id, image);
    let mut assets = AssetTable::new();
    assets.insert(
        photo,
        AssetEntry {
            name: "photo.png".to_owned(),
            storage: AssetStorage::Embedded,
        },
    );
    let document =
        Document::from_parts_with_assets(3, Dpi::default(), vec![Arc::new(page)], assets)
            .expect("the document validates");
    let red = ImageBuf::new(2, 1, PixelBuf::Rgba8(vec![255, 0, 0, 255, 255, 0, 0, 255]))
        .expect("an image");
    let images = ImagePixels::from([(photo, Arc::new(red))]);
    let mut sink = MemSink::default();
    export_with(&document, images, &request(&[1], 2.0), &mut sink).expect("the export");
    let bytes = sink.files[0].1.lock().unwrap().get_ref().clone();
    let pdf = hayro_syntax::Pdf::new(bytes).expect("a reader parses the PDF");
    let sizes: Vec<(f32, f32)> = pdf.pages().iter().map(|p| p.base_dimensions()).collect();
    assert_eq!(sizes, [(75.0, 37.5)]);
}

/// A page with a shape and the words «Hola mundo» in Inter.
fn text_document() -> Document {
    let mut page = (*page(1, 300.0, 120.0, Some(3))).clone();
    let style = gafira_doc::SpanStyle {
        font: "Inter".to_owned(),
        size: 32.0,
        color: Color::Srgb(Rgba::new(0.1, 0.2, 0.3, 1.0)),
        bold: false,
        italic: false,
        gradient: None,
    };
    let id = NodeId::new(4);
    let base = ElementBase::new(id, Placement::new(10.0, 40.0, 280.0, 60.0));
    let kind = NodeKind::Text(gafira_doc::TextNode::plain("Hola mundo", &style));
    page.nodes.insert(id, Arc::new(Node::new(base, kind)));
    page.roots.push(id);
    Document::from_parts(5, Dpi::default(), vec![Arc::new(page)]).expect("valid")
}

/// The PDF of `document` with `options` set on top of the defaults.
fn pdf_of(document: &Document, options: &[(&'static str, ParamValue)]) -> Vec<u8> {
    let mut request = request(&[1], 2.0);
    for (id, value) in options {
        request.options.set(*id, value.clone());
    }
    let mut sink = MemSink::default();
    export(document, &request, &mut sink).expect("the export");
    sink.files[0].1.lock().unwrap().get_ref().clone()
}

fn holds(bytes: &[u8], what: &[u8]) -> bool {
    bytes.windows(what.len()).any(|w| w == what)
}

// S73-01: by default the text is real text, its font embedded, with the
// map back to its letters; the shapes are vectors, no page image.
#[test]
fn s73_01_text_stays_text() {
    let bytes = pdf_of(&text_document(), &[]);
    assert!(holds(&bytes, b"/FontFile2"), "the font is embedded");
    assert!(holds(&bytes, b"/ToUnicode"), "the text can be read back");
    assert!(hayro_syntax::Pdf::new(bytes).is_ok());
}

// S117-08, S121-08: a text with a soft shadow alone keeps its text and its
// vectors: the shadow is one image under them, the page is not flattened.
#[test]
fn s121_08_pdf_keeps_text_with_a_soft_shadow() {
    let mut document = text_document();
    let page = document.pages()[0].clone();
    let mut page = (*page).clone();
    let id = NodeId::new(4);
    let mut node = (**page.nodes.get(&id).expect("the text")).clone();
    node.base.finish.shadow = Some(gafira_doc::ShadowFinish::default());
    page.nodes.insert(id, Arc::new(node));
    document = Document::from_parts(5, Dpi::default(), vec![Arc::new(page)]).expect("valid");
    let bytes = pdf_of(&document, &[]);
    assert!(holds(&bytes, b"/FontFile2"), "the text stays text");
    assert!(holds(&bytes, b"/ToUnicode"));
    // One image more than without the shadow: the shadow, not the page.
    let images = |b: &[u8]| b.windows(6).filter(|w| *w == b"/Image").count();
    let (with, without) = (images(&bytes), images(&pdf_of(&text_document(), &[])));
    // An image names itself twice: its object and its use on the page.
    assert!(
        with > without && with - without <= 2,
        "one image: the shadow"
    );
}

// S123-05: an outline is kept as paths: the text stays text and no image
// is added for it.
#[test]
fn s123_05_pdf_keeps_the_outline_as_a_path() {
    let mut document = text_document();
    let page = document.pages()[0].clone();
    let mut page = (*page).clone();
    let id = NodeId::new(4);
    let mut node = (**page.nodes.get(&id).expect("the text")).clone();
    node.base.finish.outline = Some(gafira_doc::OutlineFinish::default());
    page.nodes.insert(id, Arc::new(node));
    document = Document::from_parts(5, Dpi::default(), vec![Arc::new(page)]).expect("valid");
    let bytes = pdf_of(&document, &[]);
    assert!(holds(&bytes, b"/FontFile2"), "the text stays text");
    let images = |b: &[u8]| b.windows(6).filter(|w| *w == b"/Image").count();
    let plain = pdf_of(&text_document(), &[]);
    assert_eq!(images(&bytes), images(&plain), "no image for the outline");
    assert!(bytes.len() > plain.len(), "the outline is in it");
}

// S73-02: «Aplanar» draws the page as one image, with no font.
#[test]
fn s73_02_flatten_draws_pixels() {
    let bytes = pdf_of(&text_document(), &[(FLATTEN, ParamValue::Bool(true))]);
    assert!(!holds(&bytes, b"/FontFile2"));
    assert!(holds(&bytes, b"/Image"));
}

// S73-03: a password encrypts the PDF: it does not open without it, and
// opens with it.
#[test]
fn s73_03_a_password_protects_the_pdf() {
    let bytes = pdf_of(
        &text_document(),
        &[(PASSWORD, ParamValue::Text("clave-123".to_owned()))],
    );
    assert!(holds(&bytes, b"/Encrypt"));
    let with = |password: &str| {
        lopdf::Document::load_mem_with_options(&bytes, lopdf::LoadOptions::with_password(password))
    };
    let opened = with("clave-123");
    assert!(opened.is_ok(), "opens with its password");
    let wrong = with("otra");
    assert!(wrong.is_err(), "not with another");
}

// S73-04: CMYK writes its colours in the CMYK space.
#[test]
fn s73_04_cmyk_colours() {
    let rgb = pdf_of(&text_document(), &[]);
    let cmyk = pdf_of(
        &text_document(),
        &[(COLOR_PROFILE, ParamValue::Choice("cmyk".to_owned()))],
    );
    // The page's drawing, decompressed: CMYK fills (` k`) and no RGB ones
    // (` rg`) in CMYK; the other way round in RGB.
    let content = |bytes: &[u8]| {
        let document = lopdf::Document::load_mem(bytes).expect("reads");
        let page = *document.get_pages().values().next().expect("a page");
        document.get_page_content(page)
    };
    let (rgb, cmyk) = (content(&rgb), content(&cmyk));
    assert!(holds(&cmyk, b" k\n") || holds(&cmyk, b" k "), "CMYK fills");
    assert!(
        !holds(&cmyk, b" rg\n") && !holds(&cmyk, b" rg "),
        "no RGB fill"
    );
    assert!(holds(&rgb, b" rg\n") || holds(&rgb, b" rg "), "RGB fills");
}

// S156-05: one PDF per piece, of the size of the piece, flattened or not.
#[test]
fn s156_05_each_piece_is_a_pdf_of_its_size() {
    for flatten in [false, true] {
        let mut request = request(&[1], 2.0);
        request.options.set(FLATTEN, ParamValue::Bool(flatten));
        request.scope = ExportScope::Pieces {
            page: PageId::new(1),
            pieces: gafira_geom::cuts::pieces((100.0, 50.0), &[20.0], &[])
                .into_iter()
                .map(|area| ExportPiece {
                    name: format!("x{}", area.x0),
                    area: Some(area),
                })
                .collect(),
        };
        assert!(PdfExporter::new().validate(&request).is_empty());
        let mut sink = MemSink::default();
        export(&document(), &request, &mut sink).expect("the export");
        assert_eq!(sink.files[1].0, "x20.pdf");
        let sizes: Vec<(f32, f32)> = sink
            .files
            .iter()
            .map(|(_, file)| {
                let pdf = hayro_syntax::Pdf::new(file.lock().unwrap().get_ref().clone())
                    .expect("a reader parses the PDF");
                assert_eq!(pdf.pages().len(), 1);
                pdf.pages()[0].base_dimensions()
            })
            .collect();
        assert_eq!(sizes, [(15.0, 37.5), (60.0, 37.5)], "flatten {flatten}");
    }
}
