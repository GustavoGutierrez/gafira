//! Spec 145: a page exported as a poster over several sheets.

use std::io::{self, Cursor};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gafira_color::{Color, Rgba};
use gafira_doc::contract::{CancelToken, NoProgress, ParamValue, ParamValues};
use gafira_doc::{
    Document, Dpi, ElementBase, Node, NodeId, NodeKind, Page, PageId, PageSize, Placement,
    ShapeGeometry, ShapeNode,
};
use gafira_geom::{Length, Unit};
use gafira_io_pdf::FLATTEN;
use gafira_io_pdf::poster::{
    MARGIN_MM, ORIENTATION, OVERLAP_MM, PAPER, POSTER_FORMAT, PosterExporter, SIZE_MM, SIZE_MODE,
};
use gafira_ports::common::UnixTime;
use gafira_ports::export::{
    ExportError, ExportJob, ExportReport, ExportRequest, ExportScope, ExportSink, Exporter,
    ImagePixels, PageRenderers,
};
use gafira_ports::store::{ContentStore, StoreError};
use gafira_ports::system::{Clock, ReadSeek, WriteSeek};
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

fn request(options: &[(&'static str, ParamValue)]) -> ExportRequest {
    let mut values = ParamValues::new();
    for (id, value) in options {
        values.set(*id, value.clone());
    }
    ExportRequest {
        format_id: POSTER_FORMAT.id.to_owned(),
        scope: ExportScope::Pages(vec![PageId::new(1)]),
        options: values,
    }
}

fn export(request: &ExportRequest, sink: &mut MemSink) -> Result<ExportReport, ExportError> {
    let document = Document::from_parts(4, Dpi::default(), vec![page(1, 4000.0, 3000.0, Some(3))])
        .expect("the document validates");
    let renderers = GraphPageRenderers::new(
        Box::new(|| Box::new(CpuBackend::new())),
        Arc::new(FixedClock),
        Arc::new(FontBook::new().with("Inter", gafira_testkit::fonts::INTER.bytes)),
    );
    let pages = renderers.for_document(&document, ImagePixels::new());
    let job = ExportJob {
        request,
        document: &document,
        store: &NoStore,
        pages: pages.as_ref(),
    };
    PosterExporter::new().export(&job, sink, &NoProgress, &CancelToken::new())
}

fn sizes(sink: &MemSink) -> Vec<(f32, f32)> {
    let bytes = sink.files[0].1.lock().unwrap().get_ref().clone();
    let pdf = hayro_syntax::Pdf::new(bytes).expect("a reader parses the PDF");
    pdf.pages().iter().map(|p| p.base_dimensions()).collect()
}

fn example() -> Vec<(&'static str, ParamValue)> {
    vec![
        (PAPER, ParamValue::Choice("letter".to_owned())),
        (ORIENTATION, ParamValue::Choice("portrait".to_owned())),
        (SIZE_MODE, ParamValue::Choice("width".to_owned())),
        (SIZE_MM, ParamValue::Float(600.0)),
        (MARGIN_MM, ParamValue::Float(5.0)),
        (OVERLAP_MM, ParamValue::Float(5.0)),
    ]
}

// S145-01: the 60 × 45 cm example is six Letter pages of 612 × 792 pt,
// the last one too, in vectors and flattened.
#[test]
fn s145_01_six_letter_sheets() {
    for flatten in [false, true] {
        let mut options = example();
        options.push((FLATTEN, ParamValue::Bool(flatten)));
        let mut sink = MemSink::default();
        export(&request(&options), &mut sink).expect("the export");
        assert_eq!(sink.files.len(), 1);
        assert_eq!(sizes(&sink), vec![(612.0, 792.0); 6], "flatten {flatten}");
    }
}

// S145-01: landscape turns the sheet, not the art: nine sheets.
#[test]
fn s145_01_landscape_sheets() {
    let mut options = example();
    options[1].1 = ParamValue::Choice("landscape".to_owned());
    let mut sink = MemSink::default();
    export(&request(&options), &mut sink).expect("the export");
    assert_eq!(sizes(&sink), vec![(792.0, 612.0); 9]);
}

// S145-11: settings the plan refuses block the export.
#[test]
fn s145_11_a_wrong_setting_blocks() {
    let mut options = example();
    // 20 m wide: thousands of sheets.
    options[3].1 = ParamValue::Float(20_000.0);
    let exporter = PosterExporter::new();
    let issues = exporter.validate(&request(&options));
    assert!(issues.iter().any(|i| i.blocks()), "{issues:?}");
}
