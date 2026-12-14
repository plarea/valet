# Proposal

## Why

A list whose previews come inline in its items, such as clipboard history
or browser tabs, opened by hotkey at 720 points and widened a moment later,
when its items arrived. The launcher cannot know a list has previews before
it sees its items.

## What Changes

- The session remembers which commands' lists had items with a `preview`.
  While such a list loads again, it counts as able to preview, so the panel
  opens at 960 points.
- The first open after the launcher starts can still widen once. The spec
  now says so.
- The window keeps its center by moving half the width change, computed
  from the two known widths, instead of reading the size back from the
  window.

## Capabilities

### Modified Capabilities

- `preview-pane`: when a loading list shows the pane.

## Impact

- `valet-core`: `engine/preview.rs` (`can_preview`, `note_previews`) and
  `engine/session.rs` (the set, noted when items arrive).
- `valet-app`: `panel::fit`.
