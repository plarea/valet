# Design

## Context

macOS has no clipboard change notification; `NSPasteboard.changeCount` must be
polled (docs/design.md §8). The CLI and the app must see the same history.

## Decisions

### D1: Crate split

- `valet-platform::pasteboard`: `change_count()` and `read()` returning the
  text and whether the change is concealed or transient
  (`org.nspasteboard.ConcealedType`, `org.nspasteboard.TransientType`).
- `valet-builtins::clipboard::History`: the SQLite store (open, record, list,
  pin, delete, clear) and a pure `should_record` filter, all tested with
  temporary databases; no test touches the real pasteboard.
- `valet-app`: a 500 ms poll loop that records changes while the app runs.

### D2: SQLite, one row per distinct text

Table `entries(id INTEGER PRIMARY KEY, text TEXT UNIQUE, copied_at INTEGER,
pinned INTEGER)`, WAL journal so the CLI can read while the app writes.
Copying the same text again updates `copied_at`, so it moves to the top and
keeps its id (frecency and selection stay stable). `clipboard.set` therefore
needs no special case: the watcher sees Valet's own write and bumps the entry.
After each insert, unpinned entries beyond the limit are deleted, oldest first.

### D3: Items

id = the row id; title = the first non-blank line, trimmed, at most 200
characters; subtitle = `Pinned ·` (when pinned) + the relative copy time and
line count; `data = {"text": …}`. `clipboard.set` copies `data.text`, so
multi-line entries are copied whole.

### D4: Reload outcome

`ActionOutcome` gains `reload: bool`. When set and the action's frame is on
top, the session reruns that frame's source (bypassing the cache) and keeps
the selection index, clamped.

### D5: Default actions

Copy to clipboard (enter), Pin (cmd+p), Delete from history (ctrl+backspace,
since cmd+backspace is the text field's "delete line").
