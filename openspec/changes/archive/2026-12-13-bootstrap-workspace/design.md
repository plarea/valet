# Design

## Context

The repository currently holds only docs (`docs/design.md`, ADRs 0001–0008),
`AGENTS.md` and the OpenSpec setup. There is no git history and no remote yet.
On the maintainer's machine, `rustup` is installed with no toolchain, and
`asdf` is the maintainer's version manager; `mise` will be installed for this
project. The tool list comes from
[ADR-0007](../../../docs/decisions/0007-deterministic-tooling.md) (proposed)
and the crate layout from
[ADR-0003](../../../docs/decisions/0003-rust-with-platform-abstraction.md)
(proposed). Requirements are in `specs/development-workflow/spec.md`.

## Goals / Non-Goals

**Goals:**

- `just check` is the only thing anyone needs to run to know a change is done.
- Every tool version is pinned; results don't depend on what happens to be
  installed on a machine.
- Adding a crate or a check later is a small, obvious edit.

**Non-Goals:**

- Any Valet runtime behavior. Crates are empty apart from what the tooling
  needs to compile and test.
- Release builds, signing, notarization, packaging.
- A coverage threshold (coverage is reported in CI only, per `docs/design.md` §15).
- Choosing the UI toolkit (ADR-0008, `spike-launcher-window`).

## Decisions

### D1. rustup owns Rust; mise owns every other tool

| Tools | Owner | Pin file |
| --- | --- | --- |
| Rust, `rustfmt`, `clippy`, `llvm-tools-preview` | rustup | `rust-toolchain.toml` |
| All other dev CLIs (`just`, `lefthook`, `cargo-nextest`, `cargo-deny`, `cargo-machete`, `cargo-llvm-cov`, `taplo`, `typos`, `rumdl`, `lychee`, `shellcheck`, `shfmt`, `actionlint`, `editorconfig-checker`, `committed`) | mise | `mise.toml` |

- `rust-toolchain.toml` pins an exact stable version (latest stable at
  implementation time), edition 2024. It is what cargo, rust-analyzer and CI
  already honor, so rustup keeps owning Rust.
- `mise.toml` pins exact versions. All tools except `cargo-machete` and
  `cargo-llvm-cov` have prebuilt `aqua:`/`github:` backends in the mise
  registry (checked); those two use the `github:` backend if their releases
  ship binaries, otherwise `cargo:`. The backend is written explicitly per tool.
- mise coexists with the maintainer's asdf: asdf keeps managing its own tools
  (Java, Node, pnpm), and mise manages only what `mise.toml` lists here.
- The OpenSpec CLI is pinned too (`npm:@fission-ai/openspec`), since `just check`
  runs it. It is an npm package, so `node` is pinned in `mise.toml` for it alone.
- Setup, recipes and hooks set `MISE_CEILING_PATHS` to the repository's parent
  directory, so mise reads only this project's `mise.toml` and never global
  mise/asdf configs (a global `~/.tool-versions` otherwise makes `mise install`
  and `mise exec` try to install unrelated tools). `scripts/setup.sh`
  bootstraps a fresh clone before `just` exists, and `scripts/just` runs the
  pinned `just` for shells where mise is not activated; the git hooks use it.

*Alternatives:* asdf `.tool-versions` plus a separate cargo-installed pin file
(rejected: 8 of the tools have no asdf plugin, so it needs two pin files, a
custom install script and several minutes of compiling on first setup);
global `cargo install` (rejected: unpinned and pollutes the global environment).

### D2. `just` is the only entry point

Recipes: `setup`, `fmt`, `lint`, `test`, `check`, `ci`. `check` = format
checks + `lint` + `test` + docs checks + `openspec validate --all --strict`.
`ci` = `check` with `--locked` and `CI=true` behavior (e.g. clippy warnings
already deny via workspace lints, so no difference there), plus the
commit-message check over the PR's commit range and coverage reporting.
CI calls only `just ci`, never tools directly.

*Alternative:* `cargo xtask`. Rejected for now: more code to maintain for what
are sequences of commands. Can be revisited if recipes grow logic.

### D3. Lints configured once in `[workspace.lints]`

`Cargo.toml` defines `[workspace.lints.rust]` and `[workspace.lints.clippy]`
(clippy `all` and `pedantic` as warnings, plus `unsafe_code = "deny"` in
`valet-core`), each crate opts in with `lints.workspace = true`, and
`just lint` runs clippy with `-D warnings` for all targets and features.
`unsafe_code` is allowed in `valet-platform` only, since native bindings
need it.

### D4. Markdown linter: rumdl

*Alternatives:* markdownlint-cli2. Rejected: needs a Node runtime, which would
be the project's only Node dependency. rumdl is a single native binary and
offers both lint and format, which fits `just fmt`. If it proves too immature,
switching is a contained change to `mise.toml` and one recipe.

### D5. Commit messages: `committed`

`committed` (from the same maintainers as `typos`) checks Conventional
Commits as a commit-msg hook and over a commit range in CI.
*Alternative:* cocogitto. Rejected for now: its strength is changelogs and
releases, which are out of scope; it can be added later for releases.

### D6. Platform-independence check: a script over `cargo tree`

`scripts/check-core-deps.sh` runs `cargo tree -p valet-core -e normal,build
--prefix none` and fails if any line matches a denylist: `valet-platform`,
`valet-builtins`, `valet-app`, and OS binding crates (`objc2*`, `cocoa*`,
`core-foundation*`, `core-graphics*`, `windows*`, `x11*`, `wayland*`).
The Linux CI job building `valet-core` is a second, independent guard.

*Alternative:* cargo-deny `bans` with `wrappers`. Rejected: harder to read
and only covers external crates, not workspace crates.

### D6b. Advisory database fetched by setup, used offline by `check`

`cargo deny --offline check` in `just lint`; `scripts/setup.sh` and `just ci`
run `cargo deny fetch` first.

### D7. Link checking runs offline in `check`

`lychee --offline` checks relative links in `docs/`, `AGENTS.md` and
`README.md` so `check` needs no network (spec: Deterministic, offline checks).
External URLs are not checked in v1.

### D8. Hooks via lefthook

- `pre-commit`: formatting checks and `typos` on staged files (fast).
- `commit-msg`: `committed`.
- `pre-push`: `just check`.

### D9. CI on GitHub Actions

One workflow, two jobs:

- `macos`: install the rustup toolchain and mise tools (both cached), run `just ci`.
  On pull requests it checks out the PR head (not GitHub's synthetic merge
  commit) with full history and passes `origin/<base>` so `committed` checks
  exactly the PR's commits. Commit messages are not checked on pushes to
  `main`, which may contain merge commits created by GitHub.
- `linux`: build and test `valet-core` and `valet-cli` only.

`actionlint` checks the workflow in `just check`. Since there is no remote yet,
CI only runs once the repo is pushed to GitHub; locally the workflow is
validated by actionlint.

### D10. Tests with zero tests

Crates are empty, so `cargo nextest run` uses `--no-tests=pass` until the
first real tests land in `core-item-model`. Doc tests run separately with
`cargo test --doc`, since nextest doesn't run them.

### D11. Docs updates

ADR-0007 and ADR-0003 move to `accepted` with the final choices (rumdl,
committed, check script); `docs/design.md` §13 and §15 and the ADR index are
updated; `AGENTS.md` gets the real setup instructions.

## Risks / Trade-offs

- [Many tools to keep current] → All pinned in two files; updates are
  deliberate, one PR at a time.
- [rumdl is younger than markdownlint] → Contained choice; switching touches
  one recipe and `mise.toml`.
- [A tool without a prebuilt binary compiles from source on first setup] →
  Only `cargo-machete`/`cargo-llvm-cov` may need it; CI caches mise installs.
- [Strict clippy `pedantic` may be noisy] → Allow specific lints in
  `[workspace.lints]` with a comment explaining each.
- [`committed` over a CI range needs the base commit] → Use full checkout depth
  in CI for that step.

## Open Questions

- Exact pinned versions: chosen as "latest stable" at implementation time.
