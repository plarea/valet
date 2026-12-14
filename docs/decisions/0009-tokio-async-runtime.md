---
status: accepted
date: 2026-12-13
decision-makers: Valet maintainers
---

# Use Tokio as the async runtime

## Context and Problem Statement

`valet-core` runs plugins as child processes: it streams their stdout,
enforces timeouts, cancels runs when the query changes, and runs several
sources at once without blocking the UI thread (`docs/design.md` §7). Which
async runtime should it use?

## Decision Drivers

* Child processes with async stdin/stdout, timeouts and cancellation
* Works with the UI toolkit (Tauri, ADR-0008) without a second runtime
* Maturity and maintenance
* Dependency weight

## Considered Options

* Tokio
* smol (async-process, async-io)
* Threads and blocking I/O, no async runtime

## Decision Outcome

Chosen option: "Tokio", because Tauri already runs on Tokio, so the app has a
single runtime, and `tokio::process` covers process groups, piped I/O, timeouts
and cancellation by dropping a future. `valet-core` enables only the features
it uses (`process`, `io-util`, `time`, `rt`, `sync`, `macros`); binaries choose the
scheduler.

### Consequences

* Good, because cancellation is uniform: dropping a run's future stops it.
* Good, because the CLI, tests and app share one runtime model.
* Bad, because Tokio is a large dependency; feature flags keep it smaller.

### Confirmation

`cargo tree -p valet-core` shows Tokio with only the features listed above;
the `plugin-protocol` tests run processes under `#[tokio::test]`.

## Pros and Cons of the Options

### Tokio

* Good, because it is the de-facto standard and used by Tauri.
* Bad, because it is heavier than smol.

### smol

* Good, because it is small.
* Bad, because the app would run two runtimes (Tauri's Tokio and smol).

### Threads and blocking I/O

* Good, because it has no dependency.
* Bad, because timeouts and cancellation of many concurrent runs need
  hand-written thread management.
