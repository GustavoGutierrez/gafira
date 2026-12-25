//! Pictures of pages drawn one at a time away from the window thread (spec
//! 172), so neither writing nor presenting waits for them.

use std::sync::{Arc, mpsc};

use egui::ColorImage;
use gafira_doc::PageId;
use gafira_engine::ExportDesk;

/// What is being drawn, with the mark `T` it was asked for under.
pub(crate) struct Shot<T> {
    pub(crate) of: T,
    from: mpsc::Receiver<Option<ColorImage>>,
}

impl<T> Shot<T> {
    /// Starts drawing `page` as it is in `desk`, to fit `fit` pixels.
    pub(crate) fn start(
        ctx: &egui::Context,
        desk: Arc<ExportDesk>,
        page: PageId,
        fit: (u32, u32),
        of: T,
    ) -> Option<Self> {
        let (tx, from) = mpsc::channel();
        let ctx = ctx.clone();
        let work = move || {
            let made = desk.picture_document(desk.document(), page, false, fit);
            let image = made.ok().map(|made| {
                ColorImage::from_rgba_unmultiplied(
                    [made.width as usize, made.height as usize],
                    &made.rgba,
                )
            });
            let _ = tx.send(image);
            ctx.request_repaint();
        };
        std::thread::Builder::new()
            .name("page-shot".to_owned())
            .spawn(work)
            .ok()?;
        Some(Self { of, from })
    }

    /// The picture once it is drawn; `Some(None)` when it could not be.
    pub(crate) fn poll(&self) -> Option<Option<ColorImage>> {
        match self.from.try_recv() {
            Ok(image) => Some(image),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(None),
        }
    }
}
