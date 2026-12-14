# Proposal

## Why

Agents and people copy examples better than they read reference prose
(docs/design.md §10). The workflows Valet was started for (GitHub repos and
pull requests for an organisation, browser tabs, clipboard, apps) should each
have a recipe that works when pasted, and recipes must not rot.

## What Changes

- `docs/cookbook.md`: short recipes, each a TOML block plus a sentence on
  what it needs: GitHub organisation repos (open, copy SSH clone URL, browse
  pull requests), searching pull requests across an organisation, browser
  tabs, clipboard history, recent downloads (a shell script plugin), web
  search (a query source) and reloading the environment.
- Scripts used by recipes live in `docs/cookbook/bin/` and are checked by
  shellcheck and shfmt.
- A test loads every TOML block in the cookbook as its own config and
  requires no problems.
- `valet docs cookbook` prints the cookbook; it is part of `valet docs all`
  and `docs/llms.txt`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `agent-docs`: the cookbook topic and its checks.

## Impact

Docs, a test in `valet-core/tests/docs.rs`, the `justfile` shell globs and
`valet-cli/src/docs.rs`.
