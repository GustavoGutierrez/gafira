//! What the export dialog shows before anything is written (spec 164): the
//! picture of each page and the weight of the files, off the window thread.

use std::collections::VecDeque;
use std::io::{self, Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use gafira_doc::contract::{CancelToken, NoProgress};
use gafira_doc::{Document, PageId};
use gafira_ports::export::{
    ExportError, ExportJob, ExportRequest, ExportScope, ExportSink, Exporter, ImageDecoder,
    PageRenderRequest, PageRenderer, PageRenderers,
};
use gafira_ports::render::{RenderError, RenderOp};
use gafira_ports::store::ContentStore;
use gafira_ports::system::WriteSeek;
use gafira_raster::{ImageBuf, PixelBuf};

use crate::engine::EngineError;
use crate::export::{PagePreview, decode_images_until, draw_page};

/// The most memory the drawn pages take, so trying another compression does
/// not draw them again.
const KEPT_BYTES: usize = 256 * 1024 * 1024;

/// One snapshot of the document with what draws and encodes it. It is
/// `Send + Sync`: the host asks it from threads of its own.
pub struct ExportDesk {
    pub(crate) document: Arc<Document>,
    pub(crate) exporters: Vec<Arc<dyn Exporter>>,
    pub(crate) pages: Arc<dyn PageRenderers>,
    pub(crate) images: Arc<dyn ImageDecoder>,
    pub(crate) store: Arc<dyn ContentStore>,
    pub(crate) last: Mutex<Option<Ready>>,
    pub(crate) drawn: Mutex<VecDeque<(PageRenderRequest, ImageBuf)>>,
}

/// The renderer of some pages, their images decoded.
pub(crate) type Ready = (Vec<PageId>, Arc<dyn PageRenderer>);

fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ExportDesk {
    /// The design it holds.
    #[must_use]
    pub fn document(&self) -> &Arc<Document> {
        &self.document
    }

    /// As [`ExportService::picture_document`](crate::ExportService::picture_document),
    /// away from the window thread (spec 172).
    ///
    /// # Errors
    /// Those of `ExportService::picture_document`.
    pub fn picture_document(
        &self,
        document: &Document,
        page: PageId,
        transparent: bool,
        fit: (u32, u32),
    ) -> Result<PagePreview, EngineError> {
        let ports = (&*self.pages, &*self.images, &*self.store);
        draw_page(ports, document, page, transparent, Some(fit))
    }

    /// As [`ExportService::preview`](crate::ExportService::preview), of the
    /// snapshot.
    ///
    /// # Errors
    /// Those of `ExportService::preview` but `NoSession`.
    pub fn preview(&self, page: PageId, transparent: bool) -> Result<PagePreview, EngineError> {
        let ports = (&*self.pages, &*self.images, &*self.store);
        draw_page(ports, &self.document, page, transparent, None)
    }

    /// The bytes the export of `request` would write, with the exporter that
    /// would write them and no file. A page drawn for a weight is kept, so
    /// the next one of the same page only encodes.
    ///
    /// # Errors
    /// [`EngineError::UnknownFormat`], [`EngineError::ExportBlocked`] and
    /// [`EngineError::Export`], as the export itself; its `Cancelled` when
    /// `cancel` fires.
    pub fn weigh(&self, request: &ExportRequest, cancel: &CancelToken) -> Result<u64, EngineError> {
        let mut scale = Scale::default();
        self.run(request, &mut scale, cancel)?;
        Ok(scale
            .0
            .iter()
            .map(|size| size.load(Ordering::Relaxed))
            .sum())
    }

    /// The files the export of `request` would write, in memory (spec 174).
    ///
    /// # Errors
    /// Those of [`weigh`](Self::weigh).
    pub fn files(
        &self,
        request: &ExportRequest,
        cancel: &CancelToken,
    ) -> Result<Vec<Vec<u8>>, EngineError> {
        let mut shelf = Shelf::default();
        self.run(request, &mut shelf, cancel)?;
        Ok(shelf
            .0
            .iter()
            .map(|file| std::mem::take(held(file).get_mut()))
            .collect())
    }

    /// Runs the export of `request` into `sink`.
    fn run(
        &self,
        request: &ExportRequest,
        sink: &mut dyn ExportSink,
        cancel: &CancelToken,
    ) -> Result<(), EngineError> {
        let exporter = self
            .exporters
            .iter()
            .find(|exporter| exporter.descriptor().id == request.format_id)
            .ok_or(EngineError::UnknownFormat)?;
        let issues = exporter.validate(request).into_iter();
        let blocking: Vec<_> = issues.filter(|issue| issue.blocks()).collect();
        if !blocking.is_empty() {
            return Err(EngineError::ExportBlocked(blocking));
        }
        let pages = Kept {
            desk: self,
            pages: match &request.scope {
                ExportScope::Pages(pages) => pages.clone(),
                ExportScope::Nodes { page, .. } | ExportScope::Pieces { page, .. } => vec![*page],
            },
            failed: Mutex::new(None),
        };
        let job = ExportJob {
            request,
            document: &self.document,
            store: &*self.store,
            pages: &pages,
        };
        let outcome = exporter
            .export(&job, sink, &NoProgress, cancel)
            .and_then(|_| cancel.check().map_err(Into::into));
        if let Some(error) = held(&pages.failed).take() {
            return Err(EngineError::Export(error));
        }
        outcome.map(|_| ()).map_err(EngineError::Export)
    }

    /// The renderer of `pages`, their images decoded once.
    fn renderer(
        &self,
        pages: &[PageId],
        cancel: &CancelToken,
    ) -> Result<Arc<dyn PageRenderer>, ExportError> {
        if let Some((of, ready)) = &*held(&self.last)
            && of == pages
        {
            return Ok(Arc::clone(ready));
        }
        let ports = (&*self.store, &*self.images);
        let images = decode_images_until(&self.document, pages, ports, None, cancel)?;
        let ready: Arc<dyn PageRenderer> =
            Arc::from(self.pages.for_document(&self.document, images));
        *held(&self.last) = Some((pages.to_vec(), Arc::clone(&ready)));
        Ok(ready)
    }

    fn keep(&self, request: PageRenderRequest, image: &ImageBuf) {
        let size = |image: &ImageBuf| match image.data() {
            PixelBuf::Rgba8(bytes) => bytes.len(),
            _ => image.width() as usize * image.height() as usize * 16,
        };
        if size(image) > KEPT_BYTES {
            return;
        }
        let mut drawn = held(&self.drawn);
        drawn.push_back((request, image.clone()));
        while drawn.iter().map(|(_, image)| size(image)).sum::<usize>() > KEPT_BYTES {
            drawn.pop_front();
        }
    }
}

/// The pages of a weight: those already drawn, or drawn and kept.
struct Kept<'a> {
    desk: &'a ExportDesk,
    pages: Vec<PageId>,
    /// An image that cannot be read, which a render cannot tell.
    failed: Mutex<Option<ExportError>>,
}

impl Kept<'_> {
    fn renderer(&self, cancel: &CancelToken) -> Result<Arc<dyn PageRenderer>, RenderError> {
        self.desk.renderer(&self.pages, cancel).map_err(|error| {
            *held(&self.failed) = Some(error);
            RenderError::DeviceLost
        })
    }
}

impl PageRenderer for Kept<'_> {
    fn render(
        &self,
        request: &PageRenderRequest,
        cancel: &CancelToken,
    ) -> Result<ImageBuf, RenderError> {
        let known = held(&self.desk.drawn)
            .iter()
            .find(|(of, _)| of == request)
            .map(|(_, image)| image.clone());
        if let Some(image) = known {
            return Ok(image);
        }
        let image = self.renderer(cancel)?.render(request, cancel)?;
        self.desk.keep(*request, &image);
        Ok(image)
    }

    fn vectors(
        &self,
        page: PageId,
        cancel: &CancelToken,
    ) -> Result<Option<Vec<RenderOp>>, RenderError> {
        self.renderer(cancel)?.vectors(page, cancel)
    }
}

/// Keeps what each file would hold.
#[derive(Default)]
struct Shelf(Vec<Arc<Mutex<io::Cursor<Vec<u8>>>>>);

impl ExportSink for Shelf {
    fn create(&mut self, _name: &str) -> io::Result<Box<dyn WriteSeek + Send>> {
        let file = Arc::new(Mutex::new(io::Cursor::new(Vec::new())));
        self.0.push(Arc::clone(&file));
        Ok(Box::new(Held(file)))
    }
}

struct Held(Arc<Mutex<io::Cursor<Vec<u8>>>>);

impl Write for Held {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        held(&self.0).write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for Held {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        held(&self.0).seek(to)
    }
}

/// Counts what each file would hold and keeps none of it.
#[derive(Default)]
struct Scale(Vec<Arc<AtomicU64>>);

impl ExportSink for Scale {
    fn create(&mut self, _name: &str) -> io::Result<Box<dyn WriteSeek + Send>> {
        let size = Arc::new(AtomicU64::new(0));
        self.0.push(Arc::clone(&size));
        Ok(Box::new(Counted { size, at: 0 }))
    }
}

struct Counted {
    size: Arc<AtomicU64>,
    at: u64,
}

impl Write for Counted {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.at += bytes.len() as u64;
        self.size.fetch_max(self.at, Ordering::Relaxed);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for Counted {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let (from, by) = match to {
            SeekFrom::Start(at) => (at, 0),
            SeekFrom::Current(by) => (self.at, by),
            SeekFrom::End(by) => (self.size.load(Ordering::Relaxed), by),
        };
        self.at = from
            .checked_add_signed(by)
            .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
        Ok(self.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // S164-11: a writer that goes back over what it wrote, as a ZIP does,
    // is not counted twice.
    #[test]
    fn s164_11_going_back_is_not_counted_twice() {
        let mut scale = Scale::default();
        let mut file = scale.create("a").expect("a file");
        file.write_all(&[0; 100]).expect("written");
        file.seek(SeekFrom::Start(10)).expect("back");
        file.write_all(&[1; 20]).expect("written");
        assert_eq!(file.seek(SeekFrom::End(0)).expect("the end"), 100);
        file.write_all(&[2; 5]).expect("written");
        assert!(file.seek(SeekFrom::Current(-200)).is_err());
        scale
            .create("b")
            .expect("a file")
            .write_all(&[0; 7])
            .expect("written");
        let sizes: Vec<u64> = scale.0.iter().map(|s| s.load(Ordering::Relaxed)).collect();
        assert_eq!(sizes, [105, 7]);
    }
}
