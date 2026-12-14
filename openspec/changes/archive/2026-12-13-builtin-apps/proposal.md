# Proposal

## Why

Opening apps is one of the four motivating workflows (`docs/design.md` §2),
and `builtin:apps` still fails with "not available yet".

## What Changes

- `builtin:apps` lists installed applications from the Applications folders.
- Actions `builtin:app.open` (opens the app, or brings it forward if it is
  running), `builtin:app.reveal` (Finder) and `builtin:app.quit`.
- A command whose source is a built-in MAY omit `actions` and gets that
  source's default actions; for apps: Open (↵), Reveal in Finder (⌘⇧F),
  Quit (palette only).
- Apps mixed into root search (the canvas's "Applications" section) are a
  separate, later change (`root-apps`).

## Capabilities

### New Capabilities

- `builtin-apps`: the apps source and its actions.

### Modified Capabilities

- `configuration`: default actions for built-in sources (new requirement).

## Impact

- `valet-builtins` scans folders and runs `open`/`osascript`; no new
  dependencies.
