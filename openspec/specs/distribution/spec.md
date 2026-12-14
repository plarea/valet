# distribution Specification

## Purpose

Defines how Valet is packaged and shipped on macOS: the `Valet.app` bundle with the CLI inside, signed and notarized universal releases, and the Homebrew cask.

## Requirements

### Requirement: App bundle

`just bundle` SHALL build `Valet.app` and a DMG for the host architecture with bundle identifier `com.plarea.valet`, `LSUIElement` set, an `NSAppleEventsUsageDescription`, the Apple Events entitlement, the hardened runtime, minimum macOS 13, and the `valet` CLI at `Contents/MacOS/valet`. It SHALL sign with `APPLE_SIGNING_IDENTITY` when set and ad hoc otherwise.

#### Scenario: Local bundle

- **WHEN** `just bundle` runs without signing variables
- **THEN** `Valet.app/Contents/Info.plist` has identifier `com.plarea.valet` and `LSUIElement` true, and `Valet.app/Contents/MacOS/valet --version` prints the workspace version

### Requirement: Release build

`scripts/release.sh` SHALL build a universal (arm64 and x86_64) app and DMG, require a Developer ID signing identity and notarization credentials, verify the signature and Gatekeeper assessment, and write the Homebrew cask with the DMG's version and SHA-256 to `dist/valet.rb`. It SHALL stop with a message naming each missing variable before building.

#### Scenario: Missing credentials

- **WHEN** `scripts/release.sh` runs without `APPLE_SIGNING_IDENTITY`
- **THEN** it exits non-zero naming `APPLE_SIGNING_IDENTITY` and builds nothing

### Requirement: Homebrew cask

The cask SHALL install `Valet.app`, link `valet` onto `PATH`, require macOS 13 or later, quit the app on uninstall (its login item goes with the app), and list the config, data and cache directories for `zap`.

#### Scenario: Rendered cask

- **WHEN** the release script renders the cask for version 0.1.0
- **THEN** `dist/valet.rb` names version `0.1.0`, the DMG's SHA-256, and the download URL of the `v0.1.0` release of `plarea/valet`
