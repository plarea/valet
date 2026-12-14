# Proposal

## Why

Sources and actions are executables (ADR-0004). Before configuration, the
engine or the launcher can do anything useful, Valet must run those
executables safely: find them, give them context, stream their output into
items, stop them on timeout or cancellation, and turn an action's output into
"close", "stay" or "push a list". `docs/design.md` §4.4 left these rules "to
be finalized in the `plugin-protocol` spec".

## What Changes

- Resolve a plugin's program through the `PATH` of the run's environment, or
  as an explicit path; never through a shell.
- Run sources: pass context in `VALET_*` variables, stream stdout through the
  item-model line parser as lines arrive, capture stderr, report exit status.
- Run actions: write the selected items as a JSON array to stdin and interpret
  stdout as a pushed list, directives, or nothing (close).
- Timeouts (10 s sources, 30 s actions by default) and cancellation, both of
  which terminate the plugin's whole process group.
- Define protocol version 1 directives: `notify`, `set-query`, `stay`.
- Add Tokio as the async runtime ([ADR-0009](../../../docs/decisions/0009-tokio-async-runtime.md)).

## Capabilities

### New Capabilities

- `plugin-protocol`: how Valet runs plugin executables and exchanges data with
  them: program resolution, environment, streaming, exit status, timeouts,
  cancellation, action results and directives.

### Modified Capabilities

None. The `item-model` rules for parsing lines are used unchanged.

## Impact

- **Code:** new `protocol` module in `valet-core`; `jsonl` gains a reusable
  line accumulator so the sync and async readers share one implementation.
- **Dependencies:** `tokio` (ADR-0009) and, on Unix, `nix` with only the
  `signal` feature for signalling process groups without `unsafe` code.
- **Docs:** `docs/reference/protocol.md` for plugin authors; `docs/design.md`
  §4.4 points to the spec.
