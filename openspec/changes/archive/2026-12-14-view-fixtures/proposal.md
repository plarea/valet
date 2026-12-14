# Proposal

## Why

The frontend's view types are JSDoc copies of the Rust `View` types, and the
browser preview's screens were 400 lines of hand-written JSON-like data.
Nothing checked either against what the engine sends, so a renamed field or
a new state would only show up as a wrong render in the app.

## What Changes

- A valet-core test builds the twelve preview screens (root, typing,
  results, actions, pull requests, error, and the six split-pane states) by
  driving a real `Session` with fixed events and clock, and writes them to
  `crates/valet-app/fixtures/views.json`. It fails when the file is stale.
- `just fixtures` rewrites the file.
- `ui/dev.js` loads the fixtures instead of its own screens. Local image
  URLs are swapped for a stand-in, since a browser cannot load
  `valetpreview:`.
- The fixtures sit outside `ui/`, so they are not bundled into the app. The
  preview is served from `crates/valet-app`.
- Frontend tests (a later change) render the same fixtures.

## Capabilities

### Modified Capabilities

- `development-workflow`: engine view fixtures.

## Impact

- `valet-core`: `engine/fixtures.rs` (test only).
- `valet-app`: `fixtures/views.json`, `ui/dev.js`.
- `justfile`, `docs/reference/launcher.md`.
