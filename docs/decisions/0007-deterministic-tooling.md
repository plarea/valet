---
status: accepted
date: 2026-12-13
decision-makers: Valet maintainers
---

# Pinned, scripted tooling with `just` as the single entry point

## Context and Problem Statement

We want as much as possible to be deterministic and scripted: formatting,
linting, dependency policy, tests and docs checks should give the same result
locally, in agent sessions and in CI. Which tools do we adopt, and how are they
pinned and invoked?

## Decision Drivers

* Same results everywhere, from one command
* Minimal, clean dependencies
* Agents can run every check without special knowledge
* Fast feedback locally

## Considered Options

* `just` + mise + pinned Rust toolchain + a broad set of checkers
* `just` + asdf + pinned Rust toolchain + a broad set of checkers
* `cargo xtask` for all automation
* Makefile + ad-hoc tool installs

## Decision Outcome

Chosen option: "`just` + mise + pinned Rust toolchain", because it gives one
discoverable command surface (`just --list`) and reproducible tool versions.

* **Pinning:** rustup owns Rust via `rust-toolchain.toml` (Rust, `rustfmt`,
  `clippy`); mise owns every other dev CLI via `mise.toml`, using prebuilt
  binaries where the registry offers them. `Cargo.lock` is committed and CI
  uses `--locked`.
* **Checks:** `rustfmt`, `clippy` (lints in `[workspace.lints]`, warnings are
  errors in CI), `cargo-nextest` (plus `insta` once snapshot tests exist),
  `cargo-llvm-cov`, `cargo-deny`,
  `cargo-machete`, `taplo`, `typos`, `rumdl` (Markdown; a single native
  binary, chosen over markdownlint-cli2 to avoid a Node runtime for linting),
  `lychee` (offline, local links only), `shellcheck` + `shfmt`, `actionlint`,
  `editorconfig-checker`, `openspec validate --all --strict`, and `committed`
  for Conventional Commits. The OpenSpec CLI is an npm package, so Node is
  pinned in `mise.toml` for that tool only.
* **Architecture rule:** `scripts/check-core-deps.sh` fails if `valet-core`
  depends on a platform crate (ADR-0003).
* **Entry points:** `just setup | fmt | fmt-check | lint | test | docs | check | ci`.
  `./scripts/setup.sh` bootstraps a fresh clone; `./scripts/just` runs recipes
  when mise is not activated in the shell. Both read only the project's
  `mise.toml` (via `MISE_CEILING_PATHS`), never global mise/asdf configs.
* **Offline:** `just check` needs no network; the advisory database is fetched
  by setup and refreshed by `just ci`.
* **Hooks:** `lefthook` runs `fmt-check` and `typos` on commit, `committed` on
  the commit message, and `just check` on push.

### Consequences

* Good, because "does it pass?" has a single answer: `just check`.
* Good, because new contributors and agents run `just setup` and are ready.
* Bad, because there are many tools to keep updated; mitigated by pinning them
  in one file and updating deliberately.

### Confirmation

* CI runs only `just ci`; no CI step duplicates logic outside the `justfile`.
* The `bootstrap-workspace` OpenSpec change is done when `just check` passes.

## Pros and Cons of the Options

### `just` + mise

* Good, because recipes are readable and discoverable.
* Good, because one file pins every non-Rust tool, mostly as prebuilt binaries.
* Neutral, because the maintainer already uses asdf; mise is installed alongside it.

### `just` + asdf

* Good, because asdf is the maintainer's existing version manager.
* Bad, because 8 of the tools have no asdf plugin, requiring a second pin file,
  a custom install script and compiling from source.
* Neutral, because it adds two small tools to install.

### `cargo xtask`

* Good, because it is pure Rust with no extra tools.
* Bad, because it is more code to maintain for simple command sequences.

### Makefile + ad-hoc installs

* Good, because `make` is preinstalled.
* Bad, because tool versions drift between machines.
