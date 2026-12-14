# Tasks

## 1. CLI

- [ ] 1.1 `valet source` subcommand: built-in lookup with optional prefix, `--query`, `--args`, exit codes (D1, D2)
- [ ] 1.2 Tests in `crates/valet-cli/tests/cli.rs` with a temporary config and data directory: clipboard entries round-trip through the protocol parser, an unknown built-in exits 2 with a suggestion; never read the real history (D3)

## 2. Environment

- [ ] 2.1 Append the bundle's `Contents/MacOS` to the default `PATH` directories when running from a `.app` (D4), with a unit test on a fake bundle path; `valet doctor` shows it as a default

## 3. Docs

- [ ] 3.1 CLI reference for `valet source`
- [ ] 3.2 Cookbook recipes: pinned clipboard entries only (a `bin/` script running `valet source builtin:clipboard | jq`, since commands never go through a shell) using the built-in clipboard actions, and apps as an exec source; recipes validate in the cookbook test
- [ ] 3.3 `just fmt`, `just docs-gen`, `just check`
