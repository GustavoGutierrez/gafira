//! Any edit of a page with sections, and the sections laid out again after
//! it, as one step (S177-14).

use std::any::Any;
use std::sync::Arc;

use gafira_doc::msg::CommandLabel;
use gafira_doc::{DocMut, Page, PageId, ValidationError, flow};

use crate::{Applied, Command, CommandError, DirtySet, MergeKey};

/// A command and the sections it moved.
#[derive(Debug)]
pub(crate) struct Flowed {
    inner: Box<dyn Command>,
    /// The pages as the command left them, before their sections were laid
    /// out: what it reverts.
    raw: Vec<(PageId, Arc<Page>)>,
}

impl Flowed {
    pub fn new(inner: Box<dyn Command>) -> Self {
        Self {
            inner,
            raw: Vec::new(),
        }
    }
}

/// Lays the sections of every page out; the pages that change, as they were.
fn settle(
    doc: &mut DocMut<'_>,
    before: &[(PageId, Arc<Page>)],
) -> Result<Vec<(PageId, Arc<Page>)>, CommandError> {
    let dpi = doc.as_doc().dpi();
    let mut raw = Vec::new();
    for at in 0..doc.as_doc().pages().len() {
        let now = Arc::clone(&doc.as_doc().pages()[at]);
        if now.flow.is_none() {
            continue;
        }
        let was = before.iter().find(|(id, _)| *id == now.id);
        if was.is_some_and(|(_, page)| Arc::ptr_eq(page, &now)) {
            continue;
        }
        let mut next = (*now).clone();
        if !flow::settle(&mut next, was.map(|(_, page)| &**page), dpi) {
            continue;
        }
        let page = next.id;
        next.size
            .check(dpi)
            .map_err(|error| ValidationError::PageSize { page, error })
            .map_err(CommandError::InvalidDocument)?;
        doc.pages_mut()[at] = Arc::new(next);
        raw.push((page, now));
    }
    Ok(raw)
}

impl Command for Flowed {
    fn label(&self) -> CommandLabel {
        self.inner.label()
    }

    fn apply(&mut self, doc: &mut DocMut<'_>) -> Result<Applied, CommandError> {
        let pages = doc.as_doc().pages().iter();
        let before: Vec<(PageId, Arc<Page>)> = pages.map(|p| (p.id, Arc::clone(p))).collect();
        let applied = self.inner.apply(doc)?;
        match settle(doc, &before) {
            Ok(raw) => {
                let changed = applied == Applied::Changed || !raw.is_empty();
                self.raw = raw;
                Ok(if changed {
                    Applied::Changed
                } else {
                    Applied::Unchanged
                })
            }
            Err(error) => {
                self.inner.revert(doc)?;
                Err(error)
            }
        }
    }

    fn revert(&mut self, doc: &mut DocMut<'_>) -> Result<(), CommandError> {
        for (id, page) in self.raw.drain(..) {
            let at = doc.as_doc().pages().iter().position(|p| p.id == id);
            let at = at.ok_or(CommandError::MissingPage(id))?;
            doc.pages_mut()[at] = page;
        }
        self.inner.revert(doc)?;
        // Several edits in one were laid out one by one.
        settle(doc, &[]).map(|_| ())
    }

    fn merge_key(&self) -> Option<MergeKey> {
        self.inner.merge_key()
    }

    fn merge(&mut self, next: Box<dyn Command>) -> Result<(), Box<dyn Command>> {
        if !(&*next as &dyn Any).is::<Self>() {
            return Err(next);
        }
        let any: Box<dyn Any + Send + Sync> = next;
        match any.downcast::<Self>() {
            Ok(next) => {
                let Self { inner, raw } = *next;
                match self.inner.merge(inner) {
                    Ok(()) => {
                        self.raw = raw;
                        Ok(())
                    }
                    Err(inner) => Err(Box::new(Self { inner, raw })),
                }
            }
            Err(_) => unreachable!("probed above"),
        }
    }

    fn touches(&self) -> DirtySet {
        let mut dirty = self.inner.touches();
        for (id, page) in &self.raw {
            dirty.pages.insert(*id);
            dirty.nodes.extend(page.nodes.keys().copied());
        }
        dirty
    }
}
