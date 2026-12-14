#!/usr/bin/env bash
# Builds Valet.app (and optionally a DMG) with the Tauri bundler, with the
# `valet` CLI inside it (ADR-0012).
#
#   scripts/bundle.sh [--universal] [--dmg]
#
# Signs with $APPLE_SIGNING_IDENTITY when set, ad hoc otherwise. Ad hoc
# bundles lose granted permissions on every rebuild; sign with your
# "Apple Development" identity to keep them while developing.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"

universal=false
bundles="app"
for arg in "$@"; do
  case "${arg}" in
  --universal) universal=true ;;
  --dmg) bundles="app,dmg" ;;
  *)
    echo "usage: scripts/bundle.sh [--universal] [--dmg]" >&2
    exit 2
    ;;
  esac
done

host="$(rustc -vV | sed -n 's/^host: //p')"
binaries="crates/valet-app/binaries"
mkdir -p "${binaries}"

echo "==> valet CLI"
if [[ "${universal}" == true ]]; then
  target="universal-apple-darwin"
  # tauri-build looks for each architecture's binary while compiling the
  # app per architecture, and the bundler for the universal one.
  for arch in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --release --locked -p valet-cli --target "${arch}"
    cp "target/${arch}/release/valet" "${binaries}/valet-${arch}"
  done
  lipo -create -output "${binaries}/valet-${target}" \
    target/aarch64-apple-darwin/release/valet \
    target/x86_64-apple-darwin/release/valet
else
  target="${host}"
  cargo build --release --locked -p valet-cli --target "${target}"
  cp "target/${target}/release/valet" "${binaries}/valet-${target}"
fi

echo "==> Valet.app (${target})"
export APPLE_SIGNING_IDENTITY="${APPLE_SIGNING_IDENTITY:--}"
# The CLI is added only here (tauri.bundle.json): tauri-build requires
# external binaries to exist, which would break plain `cargo build`.
(cd crates/valet-app && cargo-tauri build --ci --config tauri.bundle.json \
  --bundles "${bundles}" --target "${target}")

out="target/${target}/release/bundle"
app="${out}/macos/Valet.app"

echo "==> Checks"
plist="${app}/Contents/Info.plist"
identifier="$(plutil -extract CFBundleIdentifier raw "${plist}")"
ui_element="$(plutil -extract LSUIElement raw "${plist}")"
if [[ "${identifier}" != "com.plarea.valet" || "${ui_element}" != "true" ]]; then
  echo "error: unexpected Info.plist (${identifier}, LSUIElement=${ui_element})" >&2
  exit 1
fi
plutil -extract NSAppleEventsUsageDescription raw "${plist}" >/dev/null
codesign --verify --deep --strict "${app}"
"${app}/Contents/MacOS/valet" --version

echo "Built ${app}"
if [[ "${bundles}" == "app,dmg" ]]; then
  ls "${out}"/dmg/*.dmg
fi
