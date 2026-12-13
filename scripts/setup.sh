#!/usr/bin/env bash
# One-command setup: pinned Rust toolchain, pinned dev tools, advisory database
# and git hooks. Safe to re-run. Runs without `just`, which it installs.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"

# Read only this project's mise.toml, never global mise/asdf configs.
MISE_CEILING_PATHS="$(dirname "${root}")"
export MISE_CEILING_PATHS

# rustup's cargo/rustc proxies are not always on PATH (Homebrew's rustup is
# keg-only), so add the standard locations that exist.
for dir in "${HOME}/.cargo/bin" /opt/homebrew/opt/rustup/bin /usr/local/opt/rustup/bin; do
  if [[ -d "${dir}" ]]; then PATH="${dir}:${PATH}"; fi
done
export PATH

need() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "error: '$1' not found on PATH. $2" >&2
    exit 1
  fi
}

need rustup "Install rustup (https://rustup.rs) or 'brew install rustup'."
need mise "Install mise (https://mise.jdx.dev), e.g. 'brew install mise'."

echo "==> Rust toolchain (rust-toolchain.toml)"
rustup toolchain install
need cargo "rustup installed the toolchain, but its 'cargo' proxy is not on PATH."

echo "==> Development tools (mise.toml)"
mise trust --quiet "${root}/mise.toml"
mise install

PATH="$(mise bin-paths | paste -sd: -):${PATH}"
export PATH

echo "==> Crate sources (Cargo.lock), so 'just check' runs offline"
cargo fetch --locked

echo "==> RustSec advisory database (used offline by 'just check')"
cargo deny fetch

echo "==> Git hooks (lefthook.yml)"
lefthook install

echo "Setup complete. Run 'just check' to verify."
