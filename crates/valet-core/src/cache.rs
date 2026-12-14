//! Stale-while-revalidate cache of source results (`engine` spec).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use crate::item::{Item, item_from_value};

/// Cached items and when they were fetched (Unix seconds).
#[derive(Debug, Clone, PartialEq)]
pub struct Cached {
    /// The items.
    pub items: Vec<Item>,
    /// When the source produced them.
    pub fetched_at: u64,
}

/// A directory of cached source results.
#[derive(Debug, Clone)]
pub struct Cache {
    dir: PathBuf,
}

/// A stable key for a source run: hex FNV-1a 64 of its parts.
#[must_use]
pub fn key<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        // Length-prefix each part so ["ab", "c"] and ["a", "bc"] differ.
        for byte in part.len().to_le_bytes().iter().chain(part.as_bytes()) {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    format!("{hash:016x}")
}

#[derive(Serialize)]
struct Stored<'a> {
    fetched_at: u64,
    items: &'a [Item],
}

impl Cache {
    /// A cache in `dir` (created on first write).
    #[must_use]
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn path(&self, command: &str, key: &str) -> PathBuf {
        self.dir
            .join("sources")
            .join(command)
            .join(format!("{key}.json"))
    }

    /// The cached items of `command` under `key`, if any and readable.
    #[must_use]
    pub fn get(&self, command: &str, key: &str) -> Option<Cached> {
        let text = fs::read(self.path(command, key)).ok()?;
        let value: Value = serde_json::from_slice(&text).ok()?;
        let fetched_at = value.get("fetched_at")?.as_u64()?;
        let items = value
            .get("items")?
            .as_array()?
            .iter()
            .filter_map(|item| item_from_value(item.clone()).ok().map(|(item, _)| item))
            .collect();
        Some(Cached { items, fetched_at })
    }

    /// Stores `items` for `command` under `key`, atomically.
    ///
    /// # Errors
    ///
    /// If the directory or file cannot be written.
    pub fn put(&self, command: &str, key: &str, items: &[Item], fetched_at: u64) -> io::Result<()> {
        let path = self.path(command, key);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let bytes = serde_json::to_vec(&Stored { fetched_at, items }).map_err(io::Error::other)?;
        write_atomic(&path, &bytes)
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::ItemId;

    #[test]
    fn keys_are_stable_and_distinct() {
        assert_eq!(key(["gh", "repo", "list"]), key(["gh", "repo", "list"]));
        assert_ne!(key(["ab", "c"]), key(["a", "bc"]));
        assert_eq!(key([]), "cbf29ce484222325");
        assert_eq!(key(["gh"]).len(), 16);
    }

    #[test]
    fn put_and_get() {
        let dir = tempfile::TempDir::new().unwrap();
        let cache = Cache::new(dir.path().to_path_buf());
        assert_eq!(cache.get("repos", "k"), None);
        let mut item = Item::new(ItemId::new("a").unwrap(), "A");
        item.data = Some(serde_json::json!({"url": "https://a"}));
        cache.put("repos", "k", &[item.clone()], 100).unwrap();
        assert_eq!(
            cache.get("repos", "k"),
            Some(Cached {
                items: vec![item],
                fetched_at: 100
            })
        );
        assert_eq!(cache.get("other", "k"), None);
    }
}
