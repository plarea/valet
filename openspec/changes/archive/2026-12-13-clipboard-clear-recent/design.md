# Design

## Decisions

### D1: Timed clears keep pinned entries; clearing all does not

Pinning means "keep this"; a timed clear is for something just copied by
mistake, so it deletes only unpinned entries with `copied_at` at or after
`now - duration`. Clearing all keeps its current meaning (everything,
pinned included), so `valet clipboard clear` behaves as before.

### D2: One action with `with`

`clipboard.clear` takes its scope from `with` (`5m`, `15m`, `all`, any
duration Valet's config accepts), so users can add other spans in their
own `actions`. The three defaults have no keys: they are rare and
destructive, so they live in the ⌘K palette. They need a selected entry
only because the palette acts on a selection; the entry is ignored.
