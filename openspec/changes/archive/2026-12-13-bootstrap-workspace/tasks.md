# Tasks

## 1. Toolchains and pinning

- [x] 1.1 Add `rust-toolchain.toml` pinning the latest stable Rust with `rustfmt`, `clippy` and `llvm-tools-preview`; verify `rustup show` in the repo reports that exact version
- [x] 1.2 Add `mise.toml` pinning exact versions and explicit backends for just, lefthook, cargo-nextest, cargo-deny, cargo-machete, cargo-llvm-cov, taplo, typos, rumdl, lychee, shellcheck, shfmt, actionlint, editorconfig-checker and committed (per D1); verify `mise install` succeeds and `mise ls --current` shows every tool at its pinned version
- [x] 1.3 Add `.editorconfig` (UTF-8, LF, final newline, trim trailing whitespace; 4-space Rust, 2-space TOML/YAML/Markdown) and `.gitignore` (`target/`); verify `editorconfig-checker` passes on the repo

## 2. Cargo workspace

- [x] 2.1 Add root `Cargo.toml` (resolver 3, edition 2024, shared `[workspace.package]` metadata, `[workspace.lints]` per D3) and the five crates under `crates/` (`valet-core`, `valet-platform`, `valet-builtins` as libraries; `valet-cli` producing a `valet` binary; `valet-app` binary), each with `lints.workspace = true`; verify `cargo build --workspace` succeeds and commit `Cargo.lock`
- [x] 2.2 Add `rustfmt.toml`; verify `cargo fmt --all --check` passes
- [x] 2.3 Verify `cargo clippy --workspace --all-targets --all-features -- -D warnings` passes, adding any allowed pedantic lints to `[workspace.lints]` with a comment each

## 3. Checkers and configs

- [x] 3.1 Add `deny.toml` (license allowlist, advisories, ban duplicates as warnings, crates.io only as source); verify `cargo deny check` passes
- [x] 3.2 Add `taplo.toml`, `_typos.toml`, `.rumdl.toml`, `lychee.toml` (offline, per D7) and `committed.toml`; verify each tool passes on the current repo, fixing any existing issues in `docs/` it reports
- [x] 3.3 Add `scripts/check-core-deps.sh` per D6; verify it passes now, and fails naming the crate when `valet-platform` is temporarily added as a dependency of `valet-core` (then revert)
- [x] 3.4 Verify `shellcheck` and `shfmt -d` pass on `scripts/`

## 4. justfile

- [x] 4.1 Add `justfile` with `setup`, `fmt`, `lint`, `test`, `check`, `ci` per D2 and D10, with a `default` recipe listing recipes; verify `just --list` shows them with descriptions
- [x] 4.2 Verify `just check` passes, then introduce one violation at a time (misformatted Rust, misspelling, broken relative link in `docs/`, invalid OpenSpec delta) and confirm each makes `just check` fail naming the check, reverting after each
- [x] 4.3 Verify `just fmt` fixes a deliberately misformatted Rust, TOML and Markdown file so that `just check` passes again
- [x] 4.4 Verify `just check` completes with networking disabled after setup

## 5. Git hooks

- [x] 5.1 Add `lefthook.yml` per D8 and wire `lefthook install` into `just setup`; verify a commit with message "fixed stuff" is rejected and `chore: test` is accepted

## 6. Continuous integration

- [x] 6.1 Add `.github/workflows/ci.yml` per D9 (macOS job running `just ci` with caching and full fetch depth; Linux job building and testing `valet-core` and `valet-cli`); verify `actionlint` passes and `just check` includes it

## 7. Documentation

- [x] 7.1 Update `AGENTS.md` with prerequisites (rustup, mise), `just setup`, and the recipe list; verify every command in it runs as written
- [x] 7.2 Update ADR-0007 and ADR-0003 to `accepted` with final choices (rumdl, committed, dependency check script), update `docs/decisions/README.md` and `docs/design.md` §13/§15; verify `just check` passes (lint and links)

## 8. Integration check

- [x] 8.1 From a fresh clone, run `just setup` then `just check`; verify both succeed with no manual steps beyond installing rustup and mise

## Workflow follow-up

- Push to a GitHub remote and confirm both CI jobs pass.
- Archive the change with `openspec archive bootstrap-workspace` after review.
