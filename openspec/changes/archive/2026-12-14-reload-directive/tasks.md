# Tasks

## 1. Protocol

- [x] 1.1 Parse `reload` as a directive allowed only in actions (`protocol.rs`), with tests: in an action, in a source (warning), and alongside items (warning, items pushed)
- [x] 1.2 Add a `reload` flag to the action report and carry it into the engine's action outcome

## 2. Engine

- [x] 2.1 Reload the top source frame on an exec action's `reload`, apply `set-query` first, and stay open on non-source frames; engine tests for each case

## 3. Docs and recipe

- [x] 3.1 Add `reload` to the directive table and the action result rules in `docs/reference/protocol.md`
- [x] 3.2 Make `docs/cookbook/bin/browser-tabs close` print `reload`, update the recipe text ("Closing a tab closes the launcher" goes away), and copy the script to `~/.config/valet/bin/`
- [x] 3.3 `just fmt`, `just docs-gen`, `just check`
