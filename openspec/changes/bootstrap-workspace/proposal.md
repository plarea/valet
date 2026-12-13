# Proposal

## Why

Valet has a design and ADRs but no code or tooling yet. Before any feature
work starts, the repository needs a workspace skeleton and a single,
deterministic quality gate, so that every later change (written by humans or
agents) is checked the same way locally and in CI. This change also settles the
proposed tooling decision (ADR-0007) and makes the Rust/platform-layer
decision (ADR-0003) concrete and enforced.

## What Changes

- Add a Cargo workspace with five empty crates matching the architecture in
  `docs/design.md` §7: `valet-core`, `valet-platform`, `valet-builtins`,
  `valet-cli`, `valet-app`.
- Pin the Rust toolchain and every other development tool to exact versions.
- Add a `justfile` as the single entry point: `setup`, `fmt`, `lint`, `test`,
  `check`, `ci`.
- Configure formatters and checkers: Rust formatting and lints, dependency
  policy (licenses, advisories, duplicates, sources), unused dependencies,
  TOML formatting, spelling, Markdown lint, offline link checking, shell
  script lint and formatting, CI workflow lint, `.editorconfig` conformance,
  `openspec validate`, and Conventional Commits.
- Add an automated check that `valet-core` does not depend on any platform crate.
- Add git hooks: fast checks on commit, commit message check, full check on push.
- Add a GitHub Actions workflow that runs `just ci` on macOS, plus a Linux job
  that builds and tests the platform-independent crates.
- Update ADR-0007 (and ADR-0003) to `accepted` with the final tool choices, and
  update `AGENTS.md` and `docs/design.md` to match.

## Capabilities

### New Capabilities

- `development-workflow`: the contributor-facing contract of the repository:
  one command to set up, one to format, and one quality gate that gives the
  same result locally and in CI, plus enforced architectural boundaries.

### Modified Capabilities

None.

## Impact

- New files at the repository root: `Cargo.toml`, `Cargo.lock`,
  `rust-toolchain.toml`, `mise.toml`, `justfile`, tool configs, `.editorconfig`,
  `lefthook.yml`, `.github/workflows/ci.yml`, `scripts/`.
- New `crates/` directory with five empty crates (no runtime behavior yet).
- Contributors need `rustup` and `mise` installed; everything else is installed
  by `just setup`.
- Docs: `docs/decisions/0003-…`, `0007-…`, `docs/decisions/README.md`,
  `docs/design.md` §13, `AGENTS.md`.
- No Valet user-facing behavior changes.
