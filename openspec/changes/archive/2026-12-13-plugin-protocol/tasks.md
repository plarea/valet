# Tasks

## 1. Setup

- [x] 1.1 Add `tokio` (process, io-util, time, rt, sync) and Unix-only `nix` (signal) to the workspace and `valet-core`, plus `tempfile` as a dev-dependency; verify `just lint` passes (`cargo deny`, `check-core-deps.sh`)
- [x] 1.2 Add ADR-0009 to `docs/decisions/` and its index; verify `just docs` passes

## 2. Line accumulator

- [x] 2.1 Extract `LineAccumulator` from `JsonLines` and rebuild `JsonLines` on it; verify all existing `jsonl` and fixture tests still pass

## 3. Running plugins

- [x] 3.1 Implement `resolve_program` with tests for "Found on PATH", "Not found" and `~/` paths
- [x] 3.2 Implement spawning with the plugin environment, process groups and the termination guard; verify the "Context variables", "No inherited environment" and "Arguments are not interpreted" scenario tests
- [x] 3.3 Implement `run_source` (async line reading, stderr ring buffer, exit status, timeout); verify the "First item before exit", "Non-zero exit", "Noisy stderr", "Hanging source" and "Query changes while a source runs" scenario tests
- [x] 3.4 Implement directive parsing and `run_action` (stdin, results, notifications); verify the "Two items selected", "Action ignores stdin", action result and directive scenario tests

## 4. Documentation

- [x] 4.1 Write `docs/reference/protocol.md` (environment, sources, actions, directives, timeouts, cancellation) and link it from `docs/design.md` §4.4 and `docs/README.md`; verify `just docs` passes
- [x] 4.2 Run `just check` and verify it passes

## Workflow follow-up

- Archive the change and commit.
