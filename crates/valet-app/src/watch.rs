//! Reloads the config when its files change (launcher-ui design D4).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use tauri::{AppHandle, Manager};
use valet_core::config::{COMMANDS_DIR, MAIN_FILE};

use crate::engine::{self, AppState};

/// How often the config files are checked.
const INTERVAL: Duration = Duration::from_secs(1);

/// The config files and their modification times.
type Stamp = Vec<(PathBuf, Option<SystemTime>)>;

fn stamp(dir: &Path) -> Stamp {
    let modified = |path: &Path| fs::metadata(path).and_then(|meta| meta.modified()).ok();
    let main = dir.join(MAIN_FILE);
    let mut files = vec![(main.clone(), modified(&main))];
    if let Ok(entries) = fs::read_dir(dir.join(COMMANDS_DIR)) {
        let mut commands: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "toml"))
            .collect();
        commands.sort();
        files.extend(commands.into_iter().map(|path| {
            let time = modified(&path);
            (path, time)
        }));
    }
    files
}

/// Polls the config files and reloads when they change.
pub async fn watch(app: AppHandle) {
    let dir = app.state::<AppState>().paths.config.clone();
    let mut last = stamp(&dir);
    let mut interval = tokio::time::interval(INTERVAL);
    loop {
        interval.tick().await;
        let current = stamp(&dir);
        if current != last {
            last = current;
            engine::reload_config(&app);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::stamp;

    #[test]
    fn stamp_changes_with_files() {
        let dir = tempfile::TempDir::new().unwrap();
        let empty = stamp(dir.path());
        std::fs::write(dir.path().join("valet.toml"), "").unwrap();
        let main = stamp(dir.path());
        assert_ne!(empty, main);
        std::fs::create_dir(dir.path().join("commands")).unwrap();
        std::fs::write(dir.path().join("commands/a.toml"), "").unwrap();
        std::fs::write(dir.path().join("commands/notes.txt"), "").unwrap();
        let with_command = stamp(dir.path());
        assert_eq!(with_command.len(), 2);
    }
}
