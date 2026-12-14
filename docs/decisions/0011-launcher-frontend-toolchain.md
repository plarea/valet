---
status: accepted
date: 2026-12-14
decision-makers: Valet maintainers
---

# Plain HTML, CSS and JavaScript for the launcher frontend

## Context and Problem Statement

The launcher UI is a Tauri webview (ADR-0008). All matching, ranking and
navigation happen in `valet-core`; the frontend renders a view snapshot and
forwards keys (`docs/design.md` §7). Which frontend toolchain should it use
(open question in design §15)?

## Decision Drivers

* Deterministic, pinned tooling with no extra package manager (ADR-0007)
* Small surface: one panel, a list, a palette, a banner
* Fast startup of the panel
* Checks that run in `just check`

## Considered Options

* Plain HTML, CSS and ES-module JavaScript, no build step; Biome for lint and format
* TypeScript with a bundler (Vite) and npm dependencies
* A Rust frontend framework compiled to WebAssembly (Leptos, Yew)

## Decision Outcome

Chosen option: "Plain HTML, CSS and JavaScript", because the frontend is a thin
renderer of a typed snapshot, a build step would add a package manager,
lockfile and node_modules for little gain, and Biome is a single pinned binary
installed by mise that lints and formats both JavaScript and CSS. Tauri's API
is used through `window.__TAURI__` (`withGlobalTauri`). Types are documented
with JSDoc against the Rust `View` type.

### Consequences

* Good, because there is nothing to build: `frontendDist` points at the
  source folder.
* Good, because the toolchain is one binary, pinned in `mise.toml`.
* Bad, because there is no compile-time type checking; mitigated by keeping
  logic in Rust and the frontend small.

### Confirmation

* `just check` runs `biome ci` on the frontend.
* The frontend has no `package.json`.

## Pros and Cons of the Options

### TypeScript with Vite

* Good, because types and a familiar ecosystem.
* Bad, because npm dependencies, a lockfile and a build step for one panel.

### Rust/WebAssembly framework

* Good, because one language.
* Bad, because slow builds, a larger payload and an extra toolchain target.
