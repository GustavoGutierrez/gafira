//! Where `gafira-bridge --install` keeps its copy of the Gafira Clip bridge
//! (spec 140): from an AppImage it copies itself to `<data_dir>/bridge/`,
//! because the AppImage's mount does not last, and the browsers' manifests
//! point at that copy.

use std::path::{Path, PathBuf};

/// The bridge's file name on this system.
const NAME: &str = if cfg!(windows) {
    "gafira-bridge.exe"
} else {
    "gafira-bridge"
};

/// Where `gafira-bridge --install` keeps its copy.
#[must_use]
pub fn bridge_copy(data_dir: &Path) -> PathBuf {
    data_dir.join("bridge").join(NAME)
}
