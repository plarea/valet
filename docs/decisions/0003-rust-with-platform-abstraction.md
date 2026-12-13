---
status: accepted
date: 2026-12-13
decision-makers: Valet maintainers
---

# Use Rust, with OS code isolated behind a platform layer

## Context and Problem Statement

macOS is the only required platform, but a Linux port should remain possible.
The launcher must feel instant and integrate deeply with the OS (hotkeys,
floating panels, clipboard, app activation). Which language should Valet be
written in, and how should OS-specific code be organized?

## Decision Drivers

* macOS required; Linux possible later without a rewrite
* Fast startup and low memory use for an always-running background app
* Good access to native OS APIs
* A headless core usable from a CLI and tests

## Considered Options

* Rust, Cargo workspace with a platform trait layer
* Swift (AppKit)
* Go
* TypeScript (Electron)

## Decision Outcome

Chosen option: "Rust, Cargo workspace with a platform trait layer", because it
runs on both target platforms, has bindings to macOS frameworks, and produces
small, fast binaries.

The workspace is split so that only one layer is per-platform:

* `valet-core`: item model, protocol, engine, ranking, config, environment. No OS code.
* `valet-platform`: traits (hotkeys, panel, clipboard, apps, focus, paste) with
  a `macos` implementation and, later, `linux`.
* `valet-builtins`, `valet-cli`, `valet-app` build on top.

### Consequences

* Good, because the core is portable and fully testable without a GUI.
* Good, because a Linux port only needs a new platform implementation.
* Bad, because calling AppKit from Rust needs more glue than Swift would.
* Bad, because the UI toolkit choice is harder in Rust and needs a spike
  ([ADR-0008](0008-launcher-ui-toolkit.md)).

### Confirmation

* `valet-core` and `valet-cli` build and test on Linux in CI.
* `valet-core` has no dependency on platform crates, enforced by
  `scripts/check-core-deps.sh` in `just lint`.
* `unsafe_code` is denied workspace-wide; only `valet-platform` allows it.

## Pros and Cons of the Options

### Rust

* Good, because it is cross-platform with native performance.
* Good, because the tooling supports strict, deterministic checks (ADR-0007).
* Bad, because native macOS UI work is less ergonomic than in Swift.

### Swift (AppKit)

* Good, because it has the best macOS integration and feel.
* Bad, because a Linux port would effectively be a rewrite.

### Go

* Good, because it is simple and builds quickly.
* Bad, because native GUI and macOS framework bindings are weak.

### TypeScript (Electron)

* Good, because UI development is fast.
* Bad, because startup time and memory use are poor for an always-on launcher.
