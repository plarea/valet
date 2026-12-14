//! `builtin:apps`: installed applications from the standard folders.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use valet_core::item::{Icon, Item, ItemId};

/// The folders scanned on macOS, in order.
pub fn system_dirs(home: Option<PathBuf>) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = [
        "/Applications",
        "/Applications/Utilities",
        "/System/Applications",
        "/System/Applications/Utilities",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    if let Some(home) = home {
        dirs.push(home.join("Applications"));
    }
    dirs
}

fn is_app(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "app")
}

/// The `.app` bundles in `dirs`, and in folders directly inside them (e.g.
/// `/Applications/Microsoft Office/`), sorted by title. Missing folders are
/// skipped; a bundle found twice is listed once.
pub fn list(dirs: &[PathBuf]) -> Vec<Item> {
    let mut paths: Vec<PathBuf> = Vec::new();
    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
            if is_app(&path) {
                paths.push(path);
            } else if path.is_dir()
                && !dirs.contains(&path)
                && let Ok(inner) = fs::read_dir(&path)
            {
                paths.extend(
                    inner
                        .filter_map(Result::ok)
                        .map(|entry| entry.path())
                        .filter(|p| is_app(p)),
                );
            }
        }
    }
    paths.sort();
    paths.dedup();
    let mut items: Vec<Item> = paths.iter().filter_map(|path| item(path)).collect();
    items.sort_by_cached_key(|item| item.title.to_lowercase());
    items
}

fn item(path: &Path) -> Option<Item> {
    let text = path.to_str()?;
    let title = path.file_stem()?.to_str()?;
    let mut item = Item::new(ItemId::new(text)?, title);
    item.subtitle = path.parent().and_then(Path::to_str).map(str::to_owned);
    item.icon = Some(Icon::App(text.to_owned()));
    item.data = Some(json!({ "path": text }));
    Some(item)
}

/// `osascript` arguments that quit the app at `target`, passed as an
/// argument so it is never read as script text.
pub fn quit_args(target: String) -> Vec<String> {
    [
        "-e",
        "on run argv",
        "-e",
        "tell application (item 1 of argv) to quit",
        "-e",
        "end run",
    ]
    .iter()
    .map(|arg| (*arg).to_owned())
    .chain([target])
    .collect()
}
