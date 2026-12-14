# Architecture decision records

Decisions are recorded in [MADR 4](https://adr.github.io/madr/) format
([ADR-0001](0001-use-madr-for-architecture-decisions.md)).

## Adding a decision

1. Copy [`adr-template.md`](adr-template.md) to `NNNN-title-with-dashes.md`,
   using the next number.
2. Fill it in, starting with `status: proposed`. The template is MADR 4.0.0, unmodified.
3. Add it to the index below.
4. When the decision is made, set `status: accepted` (or `rejected`) and update
   `date`. To replace a decision, write a new ADR and set the old one to
   `superseded by ADR-NNNN`.

ADRs record **why** a technical option was chosen. **What** the system does is
specified in [`/openspec/specs`](../../openspec/specs/)
([ADR-0002](0002-use-openspec-for-spec-driven-development.md)).

## Index

| ADR | Title | Status |
| --- | --- | --- |
| [0001](0001-use-madr-for-architecture-decisions.md) | Use MADR for architecture decision records | accepted |
| [0002](0002-use-openspec-for-spec-driven-development.md) | Use OpenSpec for spec-driven development | accepted |
| [0003](0003-rust-with-platform-abstraction.md) | Use Rust, with OS code isolated behind a platform layer | accepted |
| [0004](0004-json-lines-plugin-protocol.md) | Plugins are executables speaking JSON Lines over stdin/stdout | accepted |
| [0005](0005-layered-configuration.md) | Layered configuration: protocol, declarative TOML, optional SDKs | accepted |
| [0006](0006-resolve-login-shell-environment.md) | Run plugins with the user's login shell environment | accepted |
| [0007](0007-deterministic-tooling.md) | Pinned, scripted tooling with `just` as the single entry point | accepted |
| [0008](0008-launcher-ui-toolkit.md) | Launcher UI toolkit: Tauri | accepted |
| [0009](0009-tokio-async-runtime.md) | Use Tokio as the async runtime | accepted |
| [0010](0010-fuzzy-matching.md) | Implement fuzzy matching in valet-core | accepted |
| [0011](0011-launcher-frontend-toolchain.md) | Plain HTML, CSS and JavaScript for the launcher frontend | accepted |
| [0012](0012-macos-packaging-and-distribution.md) | Package Valet with the Tauri bundler and distribute it through a Homebrew cask | accepted |
| [0013](0013-primitives-over-built-in-features.md) | Build features as plugins on native primitives, not as built-ins | accepted |
| [0014](0014-render-markdown-previews-in-rust.md) | Render Markdown previews in Rust with pulldown-cmark | accepted |
| [0015](0015-test-frontend-logic-with-node.md) | Test the frontend's logic with Node's built-in test runner | accepted |
