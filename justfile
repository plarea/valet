# Valet task runner. `just` with no arguments lists the recipes.
# See docs/decisions/0007-deterministic-tooling.md.

set shell := ["bash", "-euo", "pipefail", "-c"]

# rustup's proxies, which are not always on PATH (Homebrew's rustup is keg-only).
RUSTUP_PATHS := env("HOME") + "/.cargo/bin:/opt/homebrew/opt/rustup/bin:/usr/local/opt/rustup/bin:"

# Read only this project's mise.toml, never global mise/asdf configs, and put
# the pinned tools first on PATH, so recipes work without activating mise.
export MISE_CEILING_PATHS := parent_directory(justfile_directory())
export PATH := `MISE_CEILING_PATHS="$(dirname "$PWD")" mise bin-paths 2>/dev/null | paste -sd: -` + ":" + RUSTUP_PATHS + env("PATH")

# List recipes
default:
    @just --list --unsorted

# Install the pinned toolchain, dev tools, advisory database and git hooks
setup:
    ./scripts/setup.sh

# Build Valet.app with the CLI inside (`--universal`, `--dmg`; ADR-0012)
bundle *args:
    ./scripts/bundle.sh {{args}}

# Apply every formatter (Rust, TOML, Markdown, shell, frontend)
fmt:
    cargo fmt --all
    biome format --write
    taplo fmt
    rumdl fmt .
    shfmt --write scripts/ docs/cookbook/bin/

# Check formatting without changing files
fmt-check:
    cargo fmt --all --check
    biome format
    taplo fmt --check
    rumdl fmt --diff .
    shfmt --diff scripts/ docs/cookbook/bin/

# Lints, dependency policy and architecture rules
lint:
    cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
    cargo deny --offline check
    cargo machete --skip-target-dir
    ./scripts/check-core-deps.sh
    typos
    rumdl check .
    shellcheck scripts/*.sh scripts/just docs/cookbook/bin/*
    actionlint
    editorconfig-checker
    biome lint --error-on-warnings

# Unit, integration and doc tests
test:
    cargo nextest run --workspace --locked --no-tests=pass
    cargo test --workspace --locked --doc
    node --test crates/valet-app/test/ui.test.mjs

# Rewrite crates/valet-app/fixtures/views.json, the engine views the frontend is developed and tested against
fixtures:
    VALET_UPDATE_FIXTURES=1 cargo test --locked -p valet-core --lib engine::fixtures

# Regenerate docs/llms.txt from the reference (`valet docs all`)
docs-gen:
    cargo run --quiet -p valet-cli -- docs all > docs/llms.txt

# Documentation links and OpenSpec validity
docs:
    lychee --no-progress './**/*.md'
    openspec validate --all --strict

# Everything that must pass before a change is done
check: fmt-check lint test docs

# CI: refresh the advisory database, run `check`, check commit messages since `base`, report coverage
ci base="":
    cargo deny fetch
    just check
    if [[ -n "{{ base }}" ]]; then committed "{{ base }}..HEAD"; fi
    cargo llvm-cov nextest --workspace --locked --no-tests=pass
