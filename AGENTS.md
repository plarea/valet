# Working on Valet

Valet is a free, plain-text-configured launcher for macOS (Linux later),
written in Rust. Start with [`docs/design.md`](docs/design.md).

## Workflow

- **Spec-driven development with OpenSpec.** Every feature or behavior change
  starts as an OpenSpec change in `openspec/changes/<name>/` and is reviewed
  before code is written. `openspec/specs/` describes current behavior.
- **Decisions are ADRs** in `docs/decisions/` (MADR 4). Read the relevant ADRs
  before changing an area; write a new ADR when choosing between technical
  options. See [`docs/decisions/README.md`](docs/decisions/README.md).
- **Docs** go in `docs/`. Don't create empty subdirectories in advance.
- **Commits** use Conventional Commits (`feat(core): add item model`), enforced
  by a git hook and in CI.

## Setup

Prerequisites: [rustup](https://rustup.rs) and [mise](https://mise.jdx.dev).
Everything else is pinned and installed by the setup script.

```sh
./scripts/setup.sh
```

It installs the Rust toolchain from `rust-toolchain.toml`, the dev tools from
`mise.toml`, the RustSec advisory database (so checks run offline) and the git
hooks. It is safe to re-run.

Homebrew's rustup does not put `cargo` on `PATH`; the scripts and `just`
recipes add rustup's standard locations themselves. For running `cargo`
directly, add `"$(brew --prefix rustup)/bin"` to your `PATH`.

## Commands

`just` is the single entry point. If mise is not activated in your shell, run
the same recipes through the wrapper, e.g. `./scripts/just check`.

| Command | Does |
| --- | --- |
| `just` | List recipes |
| `just setup` | Same as `./scripts/setup.sh` |
| `just fmt` | Apply every formatter (Rust, TOML, Markdown, shell) |
| `just fmt-check` | Check formatting without changing files |
| `just lint` | Clippy, dependency policy, unused deps, platform-independence of `valet-core`, spelling, Markdown, shell, CI workflow and `.editorconfig` checks |
| `just test` | Rust tests, doc tests and the frontend tests (Node's test runner) |
| `just docs` | Documentation links and `openspec validate --all --strict` |
| `just check` | All of the above; **must pass before a change is done** |
| `just ci` | What CI runs: `check`, commit messages, coverage |

Git hooks run `fmt-check` and spelling on commit, the commit message check on
commit, and `just check` on push.

## Rules

- `valet-core` must not depend on platform crates (`scripts/check-core-deps.sh`).
- `unsafe` code is allowed only in `valet-platform`.
- Plugin commands are argument arrays, never shell strings.
- Add dependencies only with a stated reason; `cargo deny` must pass.
- Tool versions change only by editing `rust-toolchain.toml` or `mise.toml`.
