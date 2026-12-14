//! How often and how recently items were chosen (`ranking` spec).
//!
//! Each `(command, item id)` keeps a score that halves every
//! [`HALF_LIFE`] seconds and grows by 1 per use.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The file name in the data directory.
pub const FILE_NAME: &str = "frecency.json";

/// Seconds after which a use counts half: 7 days.
pub const HALF_LIFE: f64 = 7.0 * 86_400.0;

/// Entries kept when saving.
pub const MAX_ENTRIES: usize = 5_000;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Entry {
    score: f64,
    last: u64,
}

impl Entry {
    fn at(self, now: u64) -> f64 {
        #[allow(clippy::cast_precision_loss, reason = "ages in seconds fit easily")]
        let age = now.saturating_sub(self.last) as f64;
        self.score * 0.5_f64.powf(age / HALF_LIFE)
    }
}

#[derive(Serialize, Deserialize)]
struct Stored {
    command: String,
    id: String,
    score: f64,
    last: u64,
}

/// Use counts per command and item, in memory.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Frecency {
    entries: HashMap<(String, String), Entry>,
}

impl Frecency {
    /// No recorded uses.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads `path`. A missing or unreadable file is an empty store: losing
    /// rankings is better than failing to open.
    #[must_use]
    pub fn load(path: &Path) -> Self {
        let Ok(text) = fs::read_to_string(path) else {
            return Self::new();
        };
        let stored: Vec<Stored> = serde_json::from_str(&text).unwrap_or_default();
        let entries = stored
            .into_iter()
            .filter(|entry| entry.score.is_finite() && entry.score > 0.0)
            .map(|entry| {
                (
                    (entry.command, entry.id),
                    Entry {
                        score: entry.score,
                        last: entry.last,
                    },
                )
            })
            .collect();
        Self { entries }
    }

    /// Writes to `path` atomically (temporary file, then rename), keeping the
    /// [`MAX_ENTRIES`] highest entries as of `now`.
    ///
    /// # Errors
    ///
    /// If the directory cannot be created or the file written.
    pub fn save(&self, path: &Path, now: u64) -> io::Result<()> {
        let mut stored: Vec<Stored> = self
            .entries
            .iter()
            .map(|((command, id), entry)| Stored {
                command: command.clone(),
                id: id.clone(),
                score: entry.at(now),
                last: entry.last,
            })
            .collect();
        stored.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| (&a.command, &a.id).cmp(&(&b.command, &b.id)))
        });
        stored.truncate(MAX_ENTRIES);
        // Stored scores are decayed to `now`.
        for entry in &mut stored {
            entry.last = now.max(entry.last);
        }
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_vec(&stored).map_err(io::Error::other)?)?;
        fs::rename(&tmp, path)
    }

    /// Records a use of `id` in `command` at `now` (Unix seconds).
    pub fn record(&mut self, command: &str, id: &str, now: u64) {
        let entry = self
            .entries
            .entry((command.to_owned(), id.to_owned()))
            .or_insert(Entry {
                score: 0.0,
                last: now,
            });
        entry.score = entry.at(now) + 1.0;
        entry.last = entry.last.max(now);
    }

    /// The decayed score of `id` in `command` at `now`; 0 when never used.
    #[must_use]
    pub fn value(&self, command: &str, id: &str, now: u64) -> f64 {
        self.entries
            .get(&(command.to_owned(), id.to_owned()))
            .map_or(0.0, |entry| entry.at(now))
    }

    /// Learned scores for `query` in `namespace`, by id: uses recorded
    /// under [`query_namespace`] for the same query count fully, and those
    /// for a longer query that starts with it count half (typing `s` after
    /// choosing with `saf`). A shorter recorded query does not count: typing
    /// more is more specific (rank-root-by-use D2).
    #[must_use]
    pub fn learned(&self, namespace: &str, query: &str, now: u64) -> HashMap<&str, f64> {
        let mut scores: HashMap<&str, f64> = HashMap::new();
        let Some(query) = normalize(query) else {
            return scores;
        };
        let prefix = format!("{namespace}?");
        for ((command, id), entry) in &self.entries {
            let Some(recorded) = command.strip_prefix(&prefix) else {
                continue;
            };
            let weight = if recorded == query {
                1.0
            } else if recorded.starts_with(&query) {
                0.5
            } else {
                continue;
            };
            *scores.entry(id.as_str()).or_default() += weight * entry.at(now);
        }
        scores
    }

    /// Number of entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether nothing was recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// The namespace that records choices made after typing `query` in
/// `namespace`; `None` for an empty query.
#[must_use]
pub fn query_namespace(namespace: &str, query: &str) -> Option<String> {
    normalize(query).map(|query| format!("{namespace}?{query}"))
}

fn normalize(query: &str) -> Option<String> {
    let query = query.trim().to_lowercase();
    (!query.is_empty()).then_some(query)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86_400;
    const NOW: u64 = 1_800_000_000;

    #[test]
    fn recent_use_wins() {
        let mut frecency = Frecency::new();
        frecency.record("repos", "a", NOW);
        frecency.record("repos", "b", NOW - 30 * DAY);
        assert!(frecency.value("repos", "a", NOW) > frecency.value("repos", "b", NOW));
        assert_eq!(frecency.value("other", "a", NOW), 0.0);
    }

    #[test]
    fn half_life() {
        let mut frecency = Frecency::new();
        frecency.record("c", "a", NOW);
        frecency.record("c", "a", NOW);
        let later = frecency.value("c", "a", NOW + 7 * DAY);
        assert!((later - 1.0).abs() < 1e-9, "{later}");
    }

    #[test]
    fn save_and_load() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("data").join(FILE_NAME);
        let mut frecency = Frecency::new();
        frecency.record("c", "a", NOW);
        frecency.record("c", "b", NOW - 7 * DAY);
        frecency.save(&path, NOW).unwrap();
        let loaded = Frecency::load(&path);
        assert_eq!(loaded.len(), 2);
        assert!((loaded.value("c", "a", NOW) - 1.0).abs() < 1e-9);
        assert!((loaded.value("c", "b", NOW) - 0.5).abs() < 1e-9);
        assert!(!path.with_extension("json.tmp").exists());
    }

    #[test]
    fn missing_or_corrupt_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(FILE_NAME);
        assert!(Frecency::load(&path).is_empty());
        fs::write(&path, "not json").unwrap();
        assert!(Frecency::load(&path).is_empty());
    }

    #[test]
    fn pruning_keeps_the_highest() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(FILE_NAME);
        let mut frecency = Frecency::new();
        for i in 0..=MAX_ENTRIES as u64 {
            frecency.record("c", &i.to_string(), NOW - i);
        }
        frecency.record("c", "0", NOW);
        frecency.save(&path, NOW).unwrap();
        let loaded = Frecency::load(&path);
        assert_eq!(loaded.len(), MAX_ENTRIES);
        assert!(loaded.value("c", "0", NOW) > 1.5);
        assert_eq!(loaded.value("c", &MAX_ENTRIES.to_string(), NOW), 0.0);
    }

    #[test]
    fn learned_queries() {
        let mut frecency = Frecency::new();
        let saf = query_namespace("root", " SAF ").unwrap();
        assert_eq!(saf, "root?saf");
        frecency.record(&saf, "safari", NOW);
        frecency.record(&saf, "safari", NOW);
        frecency.record(&query_namespace("root", "s").unwrap(), "slack", NOW);
        frecency.record(&query_namespace("root", "xcode").unwrap(), "xcode", NOW);
        frecency.record("root", "safari", NOW);

        let exact = frecency.learned("root", "saf", NOW);
        assert!((exact["safari"] - 2.0).abs() < 1e-9);
        // `s` is a prefix of `saf`: half weight; `slack` was chosen with `s`.
        let prefix = frecency.learned("root", "S", NOW);
        assert!((prefix["safari"] - 1.0).abs() < 1e-9);
        assert!((prefix["slack"] - 1.0).abs() < 1e-9);
        assert!(!prefix.contains_key("xcode"));
        // Typing further than the recorded query does not count.
        assert!(
            !frecency
                .learned("root", "safari", NOW)
                .contains_key("safari")
        );
        assert_eq!(frecency.learned("root", "  ", NOW), HashMap::new());
        assert_eq!(query_namespace("root", ""), None);
    }
}
