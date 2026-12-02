//! The open document and the version observers see it by (design P15).
//!
//! The session owns the `History`, the only place a command runs (ARQ-30).
//! `ProjectService` and `EditService` share it through one [`SessionCell`], so
//! `Gafira::projects(&self)` and `Gafira::edit(&mut self)` of 02 §5.4 both
//! hold. The version is not the session's: the engine owns it, so replacing
//! the session never resets it (owner decision O2).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use gafira_edit::{DirtySet, History};
use gafira_ports::repository::Version;

use crate::event::{EngineEvent, EventBus};
use crate::lock::FileLock;

/// The number of a document state an observer saw (02 §5.2 line 1317).
///
/// 0 when the engine is built, then one more on every state change of the
/// P15 table, for the whole life of the engine: `new` bumps it instead of
/// resetting it, so a cache keyed by version never confuses two documents,
/// and an undo bumps it too, because a version names a state the observer
/// saw, not a content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DocVersion(pub(crate) u64);

impl DocVersion {
    /// The number this version carries.
    #[must_use]
    pub fn get(self) -> u64 {
        self.0
    }
}

/// The open document: its history, where it lives, whether it may be saved
/// over, the version it was last clean at and its autosave state (design
/// P15).
pub(crate) struct Session {
    /// The document and its undo stack, with the default budget (§5.1).
    pub(crate) history: History,
    /// The document as its themes show it (spec 136), kept for the
    /// document it was made from: the canvas and the export read this
    /// one, a save writes the document itself.
    pub(crate) shown: Option<(Arc<gafira_doc::Document>, Arc<gafira_doc::Document>)>,
    /// The file `open` read and `save` writes; `None` after `new`.
    pub(crate) path: Option<PathBuf>,
    /// Set when the file's schema is newer: edits run, `save` refuses (ARQ-55).
    pub(crate) read_only: bool,
    /// The version of the last `new`, `open` or `save` (P15, "modified").
    pub(crate) clean_version: DocVersion,
    /// The version of this session's latest state (spec 111): the engine's
    /// counter moves with every session, so whether this one is modified is
    /// measured against its own.
    pub(crate) version: DocVersion,
    /// Names this session among every session of the engine, so a save that
    /// finishes after the session was replaced touches nothing (P13, P18).
    pub(crate) session_key: String,
    /// Where the recovery slots of this session stand (P13).
    pub(crate) autosave: Autosave,
    /// The lock file this session wrote and removes when it ends (spec 028).
    pub(crate) lock: Option<PathBuf>,
    /// Another instance's lock on the file, which made it read-only
    /// (spec 028).
    pub(crate) locked_by: Option<FileLock>,
    /// The versions the file keeps, oldest first (spec 031); every save
    /// writes them.
    pub(crate) versions: Vec<Version>,
}

/// The autosave state of one session (design P13); a new session starts with
/// nothing pending, no job in flight and slot 0.
#[derive(Default)]
pub(crate) struct Autosave {
    /// The monotonic instant of the first change no slot or save holds yet.
    pub(crate) pending_since: Option<Duration>,
    /// Whether a job was handed out and its outcome is not back yet.
    pub(crate) in_flight: bool,
    /// The slot the next job writes, `0`, `1` or `2`.
    pub(crate) slot: u8,
}

/// The session both services share; `None` until the first `new` or `open`.
pub(crate) type SessionCell = Arc<Mutex<Option<Session>>>;

/// What every service that changes the document holds: the session, the
/// sessions parked behind it (spec 111), the engine's version counter and
/// the bus the change is published on.
#[derive(Clone)]
pub(crate) struct Shared {
    session: SessionCell,
    parked: Arc<Mutex<Vec<Session>>>,
    version: Arc<AtomicU64>,
    bus: EventBus,
}

impl Shared {
    /// No session and version 0, publishing on `bus`.
    pub(crate) fn new(bus: EventBus) -> Self {
        Self {
            session: Arc::new(Mutex::new(None)),
            parked: Arc::new(Mutex::new(Vec::new())),
            version: Arc::new(AtomicU64::new(0)),
            bus,
        }
    }

    /// The session, ignoring lock poisoning as `bus.rs` does: a panic in
    /// another thread must not lose the open document.
    pub(crate) fn lock(&self) -> MutexGuard<'_, Option<Session>> {
        match self.session.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    /// The sessions open behind the active one (spec 111). Taken after
    /// [`Self::lock`] when both are held, never before it.
    pub(crate) fn parked(&self) -> MutexGuard<'_, Vec<Session>> {
        match self.parked.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    /// The bus the session's events go to.
    pub(crate) fn bus(&self) -> &EventBus {
        &self.bus
    }

    /// Bump the version by one and publish exactly one `DocumentChanged` with
    /// it and `dirty`. Callers hold the session lock, so the versions reach
    /// the bus in order.
    pub(crate) fn changed(&self, dirty: DirtySet) -> DocVersion {
        let version = DocVersion(self.version.fetch_add(1, Ordering::SeqCst) + 1);
        self.bus
            .publish(EngineEvent::DocumentChanged { version, dirty });
        version
    }
}

impl Session {
    /// The open document as the themes of its pages show it.
    pub(crate) fn shown(&mut self) -> Arc<gafira_doc::Document> {
        let stored = self.history.document();
        if let Some((from, shown)) = &self.shown
            && Arc::ptr_eq(from, stored)
        {
            return Arc::clone(shown);
        }
        let shown = stored.themed();
        self.shown = Some((Arc::clone(stored), Arc::clone(&shown)));
        shown
    }
}
