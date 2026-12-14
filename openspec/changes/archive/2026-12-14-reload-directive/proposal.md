# Proposal

## Why

An exec action cannot refresh the list it ran from. Built-in actions can, for
example deleting a clipboard entry. Without this, the browser tabs recipe's
⌘W closes the launcher instead of showing the remaining tabs. That makes the
plugin version worse than the built-in, which breaks the rule in
[ADR-0013](../../../docs/decisions/0013-primitives-over-built-in-features.md)
that every built-in feature must be reproducible as a recipe.

## What Changes

- New directive `{"$valet": "reload"}`, allowed in actions only. The launcher
  stays open and re-runs the current list's source, keeping the query.
- Precedence when an action prints several things: pushed items, then
  `reload`, then `stay`, then close.
- The cookbook's `browser-tabs close` prints `reload`, so ⌘W keeps the list
  open with the tab gone.

## Capabilities

### Modified Capabilities

- `plugin-protocol`: the `reload` directive and the action result precedence.

## Impact

- Code: `valet-core` (`protocol.rs`, which builds the action report, and the
  engine's handling of action outcomes).
- Docs: `docs/reference/protocol.md` and the cookbook `browser-tabs` script.
- Compatibility: protocol version 1 is unchanged. Older Valet versions
  already report an unknown directive as a warning and ignore it, so their
  launcher just closes.
