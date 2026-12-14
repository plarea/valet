//! What the running app reports about itself (`status.json` in the data
//! directory). Only the app can see its own macOS permissions, so it writes
//! them here for `valet setup` and `valet doctor` to read.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The status file's name in the data directory.
pub const FILE_NAME: &str = "status.json";

/// How often the app rewrites its status, in seconds.
pub const INTERVAL_SECS: u64 = 2;

/// A status older than this (seconds) means the app is not running.
pub const FRESH_SECS: u64 = 10;

/// The app's state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppStatus {
    /// The app's version.
    pub version: String,
    /// The `.app` bundle the app runs from; `None` outside a bundle.
    pub app_path: Option<PathBuf>,
    /// The app's process id.
    pub pid: u32,
    /// The config directory the app reads.
    #[serde(default)]
    pub config_dir: Option<PathBuf>,
    /// Whether the app may control the computer (paste).
    pub accessibility: bool,
    /// Whether the app is registered to start at login; `None` when it
    /// cannot tell (outside a bundle).
    pub launch_at_login: Option<bool>,
    /// When this was written, in seconds since the Unix epoch.
    pub updated_at: u64,
}

impl AppStatus {
    /// Whether the status was written recently enough that the app is
    /// running.
    #[must_use]
    pub fn is_fresh(&self, now: u64) -> bool {
        now.saturating_sub(self.updated_at) <= FRESH_SECS
    }
}

/// The `.app` bundle containing `exe`, e.g. `/Applications/Valet.app` for
/// `/Applications/Valet.app/Contents/MacOS/valet`.
#[must_use]
pub fn app_bundle(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let is_bundle = macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app";
    is_bundle.then(|| bundle.to_path_buf())
}

/// The status file in `data_dir`.
#[must_use]
pub fn path(data_dir: &Path) -> PathBuf {
    data_dir.join(FILE_NAME)
}

/// Writes `status` atomically (a temporary file renamed into place).
///
/// # Errors
///
/// When the directory or file cannot be written.
pub fn write(data_dir: &Path, status: &AppStatus) -> io::Result<()> {
    fs::create_dir_all(data_dir)?;
    let temporary = data_dir.join(format!(".{FILE_NAME}.tmp"));
    fs::write(&temporary, serde_json::to_vec_pretty(status)?)?;
    fs::rename(&temporary, path(data_dir))
}

/// The most recently written status among `data_dirs`. An app started from
/// Finder or at login does not see a shell's `XDG_DATA_HOME`, so the CLI
/// looks in both its own data directory and the default one.
#[must_use]
pub fn read_latest(data_dirs: &[PathBuf]) -> Option<AppStatus> {
    data_dirs
        .iter()
        .filter_map(|dir| read(dir))
        .max_by_key(|status| status.updated_at)
}

/// Reads the status; `None` when there is none or it cannot be parsed.
#[must_use]
pub fn read(data_dir: &Path) -> Option<AppStatus> {
    let text = fs::read(path(data_dir)).ok()?;
    serde_json::from_slice(&text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(updated_at: u64) -> AppStatus {
        AppStatus {
            version: "0.1.0".to_owned(),
            app_path: Some(PathBuf::from("/Applications/Valet.app")),
            pid: 42,
            config_dir: None,
            accessibility: true,
            launch_at_login: Some(false),
            updated_at,
        }
    }

    #[test]
    fn round_trip() {
        let dir = tempfile::TempDir::new().unwrap();
        assert_eq!(read(dir.path()), None);
        write(dir.path(), &status(100)).unwrap();
        assert_eq!(read(dir.path()), Some(status(100)));
    }

    #[test]
    fn bundle_of_an_executable() {
        assert_eq!(
            app_bundle(Path::new("/Applications/Valet.app/Contents/MacOS/valet")),
            Some(PathBuf::from("/Applications/Valet.app"))
        );
        assert_eq!(app_bundle(Path::new("/opt/homebrew/bin/valet")), None);
        assert_eq!(app_bundle(Path::new("valet")), None);
    }

    #[test]
    fn latest_of_several() {
        let old = tempfile::TempDir::new().unwrap();
        let new = tempfile::TempDir::new().unwrap();
        write(old.path(), &status(100)).unwrap();
        write(new.path(), &status(200)).unwrap();
        let dirs = [
            old.path().to_path_buf(),
            new.path().to_path_buf(),
            PathBuf::from("/nope"),
        ];
        assert_eq!(read_latest(&dirs).map(|s| s.updated_at), Some(200));
        assert_eq!(read_latest(&[]), None);
    }

    #[test]
    fn freshness() {
        assert!(status(100).is_fresh(110));
        assert!(!status(100).is_fresh(111));
        assert!(status(100).is_fresh(90));
    }
}
