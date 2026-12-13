#!/usr/bin/env bash
# Fails if valet-core depends, directly or transitively, on a platform crate.
# See docs/decisions/0003-rust-with-platform-abstraction.md.
set -euo pipefail

# Crate names (regular expressions, whole-name match) that valet-core must never depend on.
forbidden='valet-platform|valet-builtins|valet-app|valet-cli|objc2.*|cocoa.*|core-foundation.*|core-graphics.*|windows.*|x11.*|wayland.*'

deps="$(cargo tree --package valet-core --edges normal,build --prefix none --format '{p}' |
  awk '{print $1}' | sort -u)"

violations="$(grep -Ex "${forbidden}" <<<"${deps}" || true)"

if [[ -n "${violations}" ]]; then
  echo "error: valet-core must not depend on platform crates, but depends on:" >&2
  while IFS= read -r crate; do
    echo "  - ${crate}" >&2
  done <<<"${violations}"
  exit 1
fi

echo "valet-core has no platform dependencies"
