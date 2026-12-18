//! One Gafira at a time (spec 141): a second launch hands its files to the
//! Gafira already running, which opens each one in a tab, and exits. The
//! channel is a folder, `<data_dir>/instance/`, never a socket (ARQ-04):
//!
//! - `primary` is the running Gafira's marker; it touches it every
//!   [`HEARTBEAT`], so a marker older than [`STALE`] was left by a Gafira
//!   that is gone.
//! - `inbox/` holds the requests: one JSON file each, written to a hidden
//!   temporary name and renamed in. The running Gafira takes a request by
//!   renaming it (only one can), reads it and removes it.
//!
//! The second launch waits for its request to be taken; when nobody takes
//! it in time it removes it and opens the files itself, so a file is never
//! lost.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// How often the running Gafira proves it is alive.
pub const HEARTBEAT: Duration = Duration::from_secs(1);
/// A marker older than this belongs to a Gafira that is gone.
pub const STALE: Duration = Duration::from_secs(4);
/// How often the running Gafira looks at its inbox.
const POLL: Duration = Duration::from_millis(200);

/// What became of a launch's files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forward {
    /// The running Gafira took them: this launch can exit.
    Delivered,
    /// No Gafira is running: this launch is the one.
    NoPrimary,
    /// A Gafira seems to run but did not take them in time: this launch
    /// opens them itself.
    NotAnswered,
}

/// A request in the inbox: the files to open (none: only come to the
/// front).
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Request {
    #[serde(default)]
    paths: Vec<PathBuf>,
}

/// Hand `paths` to the Gafira running over `dir`, waiting up to `wait`
/// for it to take them.
///
/// # Errors
/// When the request cannot be written.
pub fn forward(dir: &Path, paths: &[PathBuf], wait: Duration) -> io::Result<Forward> {
    if !alive(&dir.join("primary")) {
        return Ok(Forward::NoPrimary);
    }
    let inbox = dir.join("inbox");
    fs::create_dir_all(&inbox)?;
    let id = format!("{}-{}", std::process::id(), unique());
    let tmp = inbox.join(format!(".{id}.tmp"));
    let request = inbox.join(format!("{id}.json"));
    let text = serde_json::to_vec(&Request {
        paths: paths.to_vec(),
    })
    .map_err(io::Error::other)?;
    fs::write(&tmp, text)?;
    fs::rename(&tmp, &request)?;
    let start = std::time::Instant::now();
    while start.elapsed() < wait {
        if !request.exists() {
            return Ok(Forward::Delivered);
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    // Not taken in time: take it back, unless it was taken just now.
    match fs::remove_file(&request) {
        Ok(()) => Ok(Forward::NotAnswered),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Forward::Delivered),
        Err(error) => Err(error),
    }
}

/// Whether the marker at `path` was touched within [`STALE`]. A time in
/// the future (a clock set back) counts as alive.
fn alive(marker: &Path) -> bool {
    fs::metadata(marker)
        .and_then(|m| m.modified())
        .is_ok_and(|time| time.elapsed().map_or(true, |age| age < STALE))
}

/// A number no other request of this process has used.
fn unique() -> u128 {
    static SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    nanos ^ u128::from(SERIAL.fetch_add(1, Ordering::Relaxed))
}

/// The running Gafira: while this lives it keeps its marker fresh and
/// hands each request's files to its callback, on a thread of its own.
/// Dropping it stops the thread and takes the marker away.
pub struct Primary {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
    marker: PathBuf,
}

/// Become the running Gafira over `dir`; `on_request` gets the files of
/// each request that comes in (empty: only come to the front).
///
/// # Errors
/// When the folder or the marker cannot be written.
pub fn become_primary(
    dir: &Path,
    on_request: impl Fn(Vec<PathBuf>) + Send + 'static,
) -> io::Result<Primary> {
    let inbox = dir.join("inbox");
    fs::create_dir_all(&inbox)?;
    let marker = dir.join("primary");
    let me = std::process::id().to_string();
    fs::write(&marker, &me)?;
    let stop = Arc::new(AtomicBool::new(false));
    let thread = {
        let stop = Arc::clone(&stop);
        let marker = marker.clone();
        std::thread::Builder::new()
            .name("gafira-instance".into())
            .spawn(move || {
                let mut beat = std::time::Instant::now();
                while !stop.load(Ordering::Relaxed) {
                    take_requests(&inbox, &on_request);
                    if beat.elapsed() >= HEARTBEAT {
                        beat = std::time::Instant::now();
                        touch(&marker, &me);
                    }
                    std::thread::sleep(POLL);
                }
            })?
    };
    Ok(Primary {
        stop,
        thread: Some(thread),
        marker,
    })
}

/// Keep the marker fresh; write it again if it went.
fn touch(marker: &Path, me: &str) {
    let fresh = fs::File::options()
        .write(true)
        .open(marker)
        .and_then(|f| f.set_modified(std::time::SystemTime::now()));
    if fresh.is_err() {
        let _ = fs::write(marker, me);
    }
}

/// Take every request in `inbox`, oldest name first, and hand its files on.
fn take_requests(inbox: &Path, on_request: &impl Fn(Vec<PathBuf>)) {
    let Ok(entries) = fs::read_dir(inbox) else {
        return;
    };
    let mut names: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    names.sort();
    for request in names {
        // Renaming takes it: of two running Gafiras only one succeeds.
        let mut taken = request.clone().into_os_string();
        taken.push(format!(".taken-{}", std::process::id()));
        let taken = PathBuf::from(taken);
        if fs::rename(&request, &taken).is_err() {
            continue;
        }
        let parsed = fs::read(&taken)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Request>(&bytes).ok());
        let _ = fs::remove_file(&taken);
        if let Some(request) = parsed {
            on_request(request.paths);
        }
    }
}

impl Drop for Primary {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        // Only this Gafira's marker: another may have taken over.
        let me = std::process::id().to_string();
        if fs::read_to_string(&self.marker).is_ok_and(|text| text == me) {
            let _ = fs::remove_file(&self.marker);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::time::SystemTime;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("gafira-instance-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a folder");
        dir
    }

    type Got = Arc<Mutex<Vec<Vec<PathBuf>>>>;

    fn collector() -> (Got, impl Fn(Vec<PathBuf>) + Send + 'static) {
        let got: Got = Arc::default();
        let sink = Arc::clone(&got);
        (got, move |paths| sink.lock().expect("lock").push(paths))
    }

    fn inbox_files(dir: &Path) -> usize {
        fs::read_dir(dir.join("inbox")).map_or(0, Iterator::count)
    }

    // S141-01: with no Gafira running, the launch is the one, and it leaves
    // no request behind.
    #[test]
    fn s141_01_no_primary() {
        let dir = scratch("none");
        let a = dir.join("a.gaf");
        assert_eq!(
            forward(&dir, &[a], Duration::from_millis(300)).expect("runs"),
            Forward::NoPrimary
        );
        assert_eq!(inbox_files(&dir), 0);
        fs::remove_dir_all(dir).expect("clean up");
    }

    // S141-01: the running Gafira gets the files of a second launch, in
    // order; an empty request only brings it to the front.
    #[test]
    fn s141_01_a_second_launch_hands_its_files_over() {
        let dir = scratch("deliver");
        let (got, sink) = collector();
        let primary = become_primary(&dir, sink).expect("primary");
        let files = vec![dir.join("a.gaf"), dir.join("b.gafpack")];
        assert_eq!(
            forward(&dir, &files, Duration::from_secs(3)).expect("runs"),
            Forward::Delivered
        );
        assert_eq!(
            forward(&dir, &[], Duration::from_secs(3)).expect("runs"),
            Forward::Delivered
        );
        assert_eq!(*got.lock().expect("lock"), vec![files, Vec::new()]);
        assert_eq!(inbox_files(&dir), 0, "requests are removed");
        drop(primary);
        assert!(!dir.join("primary").exists(), "the marker goes with it");
        fs::remove_dir_all(dir).expect("clean up");
    }

    // S141-02: a marker left by a Gafira that died is ignored.
    #[test]
    fn s141_02_a_stale_marker_is_no_primary() {
        let dir = scratch("stale");
        let marker = dir.join("primary");
        fs::write(&marker, b"1").expect("marker");
        let old = SystemTime::now() - STALE - Duration::from_secs(5);
        fs::File::options()
            .write(true)
            .open(&marker)
            .and_then(|f| f.set_modified(old))
            .expect("aged");
        assert_eq!(
            forward(&dir, &[dir.join("a.gaf")], Duration::from_millis(300)).expect("runs"),
            Forward::NoPrimary
        );
        fs::remove_dir_all(dir).expect("clean up");
    }

    // S141-02: a fresh marker that nobody answers: the launch takes its
    // request back and opens the files itself.
    #[test]
    fn s141_02_an_unanswered_request_is_taken_back() {
        let dir = scratch("silent");
        fs::write(dir.join("primary"), b"1").expect("fresh marker");
        assert_eq!(
            forward(&dir, &[dir.join("a.gaf")], Duration::from_millis(300)).expect("runs"),
            Forward::NotAnswered
        );
        assert_eq!(inbox_files(&dir), 0, "no request left behind");
        fs::remove_dir_all(dir).expect("clean up");
    }

    // S141-03: with two running at once (two launches at the same time),
    // each request is opened by one of them only.
    #[test]
    fn s141_03_each_request_is_taken_once() {
        let dir = scratch("twice");
        let (got_a, sink_a) = collector();
        let (got_b, sink_b) = collector();
        let a = become_primary(&dir, sink_a).expect("a");
        let b = become_primary(&dir, sink_b).expect("b");
        for i in 0..6 {
            let file = dir.join(format!("{i}.gaf"));
            assert_eq!(
                forward(&dir, &[file], Duration::from_secs(3)).expect("runs"),
                Forward::Delivered
            );
        }
        drop((a, b));
        let total = got_a.lock().expect("lock").len() + got_b.lock().expect("lock").len();
        assert_eq!(total, 6);
        fs::remove_dir_all(dir).expect("clean up");
    }
}
