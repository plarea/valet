# Proposal

## Why

The frontend's logic (key handling, highlighting, the details pane's parts)
had no tests, and its JSDoc view types could drift from Rust unnoticed.
Browser tests would bring npm, a downloaded browser and flaky timing.

## What Changes

- The decisions move from `ui/main.js` into `ui/model.js`, which does not
  touch the DOM: `inputFor`, `segments`, `paneParts`, and the lists of
  preview and body kinds.
- `crates/valet-app/test/ui.test.mjs` tests them with Node's built-in test
  runner against the engine view fixtures. It checks the `View` fields
  against the typedef in `main.js`, that every preview kind is handled,
  highlight positions (including after an emoji), key symbols, and key
  inputs.
- A fixture screen with a highlighted non-ASCII title.
- ADR-0015 records the choice.

## Capabilities

### Modified Capabilities

- `development-workflow`: frontend tests in `just test`.

## Impact

- `valet-app`: `ui/model.js`, `ui/main.js`, `test/ui.test.mjs`.
- `valet-core`: one more fixture screen.
- `justfile`, `biome.json`, `mise.toml` comment, `AGENTS.md`,
  `docs/design.md`, `docs/reference/launcher.md`, ADR-0015.
