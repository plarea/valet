//! Clipboard history (`builtin:clipboard`): a SQLite table of copied text.

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, params};
use serde_json::json;
use valet_core::engine::Failure;
use valet_core::item::{Item, ItemId};

/// The history file's name in the data directory.
pub const FILE_NAME: &str = "clipboard.sqlite";

/// Pasteboard types that password managers set on secrets
/// (<http://nspasteboard.org>); such changes are never recorded.
pub const PRIVATE_TYPES: &[&str] = &[
    "org.nspasteboard.ConcealedType",
    "org.nspasteboard.TransientType",
];

/// The longest item title, in characters.
const TITLE_LIMIT: usize = 200;

/// The most characters of an entry shown in the details pane.
const PREVIEW_LIMIT: usize = 20_000;

/// Whether a clipboard change with `text` and pasteboard `types` is recorded.
#[must_use]
pub fn should_record(text: &str, types: &[String]) -> bool {
    !text.trim().is_empty()
        && !types
            .iter()
            .any(|kind| PRIVATE_TYPES.contains(&kind.as_str()))
}

/// One history entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Stable id; kept when the same text is copied again.
    pub id: i64,
    /// The copied text.
    pub text: String,
    /// When it was last copied (Unix seconds).
    pub copied_at: u64,
    /// Pinned entries are listed first and never pruned.
    pub pinned: bool,
}

/// An open history database.
#[derive(Debug)]
pub struct History {
    conn: Connection,
}

/// A database error, as an action or source failure.
fn failure(err: &rusqlite::Error) -> Failure {
    Failure::new(format!("clipboard history: {err}"))
}

impl History {
    /// Opens (creating if needed) the history at `path`.
    ///
    /// # Errors
    ///
    /// When the file cannot be created or read as a history.
    pub fn open(path: &Path) -> Result<Self, Failure> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|err| Failure::new(format!("cannot create {}: {err}", dir.display())))?;
        }
        let conn = Connection::open(path).map_err(|err| failure(&err))?;
        conn.busy_timeout(Duration::from_secs(2))
            .map_err(|err| failure(&err))?;
        // WAL lets `valet run clipboard` read while the app writes.
        conn.pragma_update(None, "journal_mode", "wal")
            .map_err(|err| failure(&err))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS entries (
                id INTEGER PRIMARY KEY,
                text TEXT NOT NULL UNIQUE,
                copied_at INTEGER NOT NULL,
                seq INTEGER NOT NULL,
                pinned INTEGER NOT NULL DEFAULT 0
            );",
        )
        .map_err(|err| failure(&err))?;
        Ok(Self { conn })
    }

    /// Records `text` as the newest entry (moving it if present), then
    /// prunes unpinned entries beyond `limit`. `limit` 0 records nothing.
    ///
    /// # Errors
    ///
    /// On database errors.
    pub fn record(&self, text: &str, now: u64, limit: u32) -> Result<(), Failure> {
        if limit == 0 {
            return Ok(());
        }
        let now = i64::try_from(now).unwrap_or(i64::MAX);
        self.conn
            .execute(
                concat!(
                    "INSERT INTO entries (text, copied_at, seq) ",
                    "VALUES (?1, ?2, (SELECT coalesce(max(seq), 0) + 1 FROM entries)) ",
                    "ON CONFLICT (text) DO UPDATE SET copied_at = excluded.copied_at, seq = excluded.seq",
                ),
                params![text, now],
            )
            .map_err(|err| failure(&err))?;
        self.conn
            .execute(
                concat!(
                    "DELETE FROM entries WHERE pinned = 0 AND id NOT IN ",
                    "(SELECT id FROM entries WHERE pinned = 0 ORDER BY seq DESC LIMIT ?1)",
                ),
                params![limit],
            )
            .map_err(|err| failure(&err))?;
        Ok(())
    }

    /// Every entry: pinned first, then newest first.
    ///
    /// # Errors
    ///
    /// On database errors.
    pub fn entries(&self) -> Result<Vec<Entry>, Failure> {
        let mut statement = self
            .conn
            .prepare(
                "SELECT id, text, copied_at, pinned FROM entries ORDER BY pinned DESC, seq DESC",
            )
            .map_err(|err| failure(&err))?;
        statement
            .query_map([], |row| {
                Ok(Entry {
                    id: row.get(0)?,
                    text: row.get(1)?,
                    copied_at: u64::try_from(row.get::<_, i64>(2)?).unwrap_or(0),
                    pinned: row.get(3)?,
                })
            })
            .and_then(Iterator::collect)
            .map_err(|err| failure(&err))
    }

    /// Pins the entry, or unpins it if pinned.
    ///
    /// # Errors
    ///
    /// On database errors.
    pub fn toggle_pin(&self, id: i64) -> Result<(), Failure> {
        self.conn
            .execute(
                "UPDATE entries SET pinned = 1 - pinned WHERE id = ?1",
                params![id],
            )
            .map(drop)
            .map_err(|err| failure(&err))
    }

    /// Deletes the entry.
    ///
    /// # Errors
    ///
    /// On database errors.
    pub fn delete(&self, id: i64) -> Result<(), Failure> {
        self.conn
            .execute("DELETE FROM entries WHERE id = ?1", params![id])
            .map(drop)
            .map_err(|err| failure(&err))
    }

    /// Deletes every entry, pinned ones included; returns how many.
    ///
    /// # Errors
    ///
    /// On database errors.
    pub fn clear(&self) -> Result<usize, Failure> {
        self.conn
            .execute("DELETE FROM entries", [])
            .map_err(|err| failure(&err))
    }

    /// Deletes unpinned entries copied at or after `since` (seconds since
    /// the epoch); returns how many.
    ///
    /// # Errors
    ///
    /// On database errors.
    pub fn clear_since(&self, since: u64) -> Result<usize, Failure> {
        let since = i64::try_from(since).unwrap_or(i64::MAX);
        self.conn
            .execute(
                "DELETE FROM entries WHERE pinned = 0 AND copied_at >= ?1",
                params![since],
            )
            .map_err(|err| failure(&err))
    }

    /// Clears `scope` as of `now`; returns how many entries were deleted.
    ///
    /// # Errors
    ///
    /// On database errors.
    pub fn clear_scope(&self, scope: ClearScope, now: u64) -> Result<usize, Failure> {
        match scope {
            ClearScope::All => self.clear(),
            ClearScope::Last(span) => self.clear_since(now.saturating_sub(span.as_secs())),
        }
    }
}

/// What to clear: everything, or unpinned entries copied recently
/// (clipboard-clear-recent D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClearScope {
    /// Every entry, pinned ones included.
    All,
    /// Unpinned entries copied within this long.
    Last(std::time::Duration),
}

impl ClearScope {
    /// `all`, or a duration such as `5m`, `15m` or `1h`.
    ///
    /// # Errors
    ///
    /// When `text` is neither.
    pub fn parse(text: &str) -> Result<Self, Failure> {
        let text = text.trim();
        if text.eq_ignore_ascii_case("all") {
            return Ok(Self::All);
        }
        text.parse::<valet_core::config::HumanDuration>()
            .map(|duration| Self::Last(duration.0))
            .map_err(|err| {
                Failure::new(format!(
                    "clipboard.clear needs `all` or a duration such as 5m: {err}"
                ))
            })
    }

    /// `all clipboard history`, `the last 5 minutes`.
    #[must_use]
    pub fn describe(self) -> String {
        let Self::Last(span) = self else {
            return "all clipboard history".to_owned();
        };
        let seconds = span.as_secs();
        let (count, unit) = if seconds >= 3600 && seconds % 3600 == 0 {
            (seconds / 3600, "hour")
        } else if seconds >= 60 && seconds % 60 == 0 {
            (seconds / 60, "minute")
        } else {
            (seconds, "second")
        };
        if count == 1 {
            format!("the last {unit}")
        } else {
            format!("the last {count} {unit}s")
        }
    }
}

/// `1 entry`, `3 entries`.
#[must_use]
pub fn entries_text(count: usize) -> String {
    if count == 1 {
        "1 entry".to_owned()
    } else {
        format!("{count} entries")
    }
}

/// The entry ids of `items`.
///
/// # Errors
///
/// When an item is not a history entry.
pub fn ids(items: &[Item]) -> Result<Vec<i64>, Failure> {
    if items.is_empty() {
        return Err(Failure::new("no item to act on"));
    }
    items
        .iter()
        .map(|item| {
            item.id.as_str().parse().map_err(|_| {
                Failure::new(format!(
                    "`{}` is not a clipboard history entry",
                    item.id.as_str()
                ))
            })
        })
        .collect()
}

/// The text of the first item: `data.text`, else its title.
#[must_use]
pub fn text(items: &[Item]) -> Option<String> {
    let item = items.first()?;
    let text = item
        .data
        .as_ref()
        .and_then(|data| data.get("text"))
        .and_then(serde_json::Value::as_str);
    Some(text.map_or_else(|| item.title.clone(), str::to_owned))
}

/// The entries as items.
#[must_use]
pub fn items(entries: &[Entry], now: u64) -> Vec<Item> {
    entries
        .iter()
        .filter_map(|entry| item(entry, now))
        .collect()
}

fn item(entry: &Entry, now: u64) -> Option<Item> {
    let line = entry
        .text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())?;
    let title: String = line.chars().take(TITLE_LIMIT).collect();
    let mut item = Item::new(ItemId::new(entry.id.to_string())?, title);
    let mut subtitle = Vec::new();
    if entry.pinned {
        subtitle.push("Pinned".to_owned());
    }
    subtitle.push(ago(now.saturating_sub(entry.copied_at)));
    let lines = entry.text.lines().count();
    if lines > 1 {
        subtitle.push(format!("{lines} lines"));
    }
    item.subtitle = Some(subtitle.join(" · "));
    item.data = Some(json!({ "text": &entry.text, "pinned": entry.pinned }));
    item.preview = preview(entry, lines, now);
    Some(item)
}

/// The whole entry as text, with its size and age (`preview-pane` D9).
fn preview(
    entry: &Entry,
    lines: usize,
    now: u64,
) -> Option<serde_json::Map<String, serde_json::Value>> {
    let characters = entry.text.chars().count();
    let mut text: String = entry.text.chars().take(PREVIEW_LIMIT).collect();
    if characters > PREVIEW_LIMIT {
        text.push('…');
    }
    let mut meta = vec![
        json!({"label": "Characters", "value": characters.to_string()}),
        json!({"label": "Lines", "value": lines.max(1).to_string()}),
        json!({"label": "Copied", "value": ago(now.saturating_sub(entry.copied_at))}),
    ];
    if entry.pinned {
        meta.push(json!({"label": "Pinned", "value": "Yes"}));
    }
    json!({ "text": text, "meta": meta }).as_object().cloned()
}

/// `just now`, `5 min ago`, `3 h ago`, `2 days ago`.
fn ago(seconds: u64) -> String {
    match seconds {
        0..60 => "just now".to_owned(),
        60..3600 => format!("{} min ago", seconds / 60),
        3600..86_400 => format!("{} h ago", seconds / 3600),
        86_400..172_800 => "yesterday".to_owned(),
        _ => format!("{} days ago", seconds / 86_400),
    }
}
