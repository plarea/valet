#!/usr/bin/env bash
# Builds a universal, Developer ID signed and notarized Valet release and
# renders the Homebrew cask (ADR-0012, docs/install.md#releasing).
#
# Requires:
#   APPLE_SIGNING_IDENTITY  "Developer ID Application: <name> (<team id>)"
#   APPLE_API_ISSUER        App Store Connect API issuer id
#   APPLE_API_KEY           App Store Connect API key id
#   APPLE_API_KEY_PATH      path to AuthKey_<key id>.p8
# Optional (CI): APPLE_CERTIFICATE, APPLE_CERTIFICATE_PASSWORD, which the
# Tauri bundler imports into a temporary keychain.
#
# Writes dist/Valet_<version>_universal.dmg and dist/valet.rb.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${root}"

missing=()
for var in APPLE_SIGNING_IDENTITY APPLE_API_ISSUER APPLE_API_KEY APPLE_API_KEY_PATH; do
  if [[ -z "${!var:-}" ]]; then missing+=("${var}"); fi
done
if ((${#missing[@]} > 0)); then
  echo "error: set ${missing[*]} (see docs/install.md#releasing)" >&2
  exit 1
fi
if [[ "${APPLE_SIGNING_IDENTITY}" != "Developer ID Application:"* ]]; then
  echo "error: APPLE_SIGNING_IDENTITY must be a \"Developer ID Application\" identity;" >&2
  echo "       Apple notarizes only apps signed with one." >&2
  exit 1
fi
if [[ ! -f "${APPLE_API_KEY_PATH}" ]]; then
  echo "error: APPLE_API_KEY_PATH: ${APPLE_API_KEY_PATH} does not exist" >&2
  exit 1
fi

version="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"
if [[ -n "${GITHUB_REF_NAME:-}" && "${GITHUB_REF_NAME}" != "v${version}" ]]; then
  echo "error: tag ${GITHUB_REF_NAME} does not match version ${version} in Cargo.toml" >&2
  exit 1
fi

./scripts/bundle.sh --universal --dmg

out="target/universal-apple-darwin/release/bundle"
app="${out}/macos/Valet.app"
dmg="${out}/dmg/Valet_${version}_universal.dmg"

echo "==> Notarizing the DMG"
xcrun notarytool submit "${dmg}" \
  --key "${APPLE_API_KEY_PATH}" --key-id "${APPLE_API_KEY}" --issuer "${APPLE_API_ISSUER}" \
  --wait
xcrun stapler staple "${dmg}"

echo "==> Verifying"
codesign --verify --deep --strict --verbose=2 "${app}"
spctl --assess --type execute --verbose "${app}"
spctl --assess --type open --context context:primary-signature --verbose "${dmg}"
lipo -archs "${app}/Contents/MacOS/valet"

echo "==> dist/"
rm -rf dist
mkdir -p dist
cp "${dmg}" dist/
sha256="$(shasum -a 256 "${dmg}" | cut -d ' ' -f 1)"
sed -e "s/@VERSION@/${version}/" -e "s/@SHA256@/${sha256}/" \
  packaging/homebrew/valet.rb.in >dist/valet.rb
ls -l dist
echo "Next: publish the v${version} release with the DMG, then commit dist/valet.rb"
echo "to plarea/homebrew-tap as Casks/valet.rb."
