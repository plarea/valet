---
status: accepted
date: 2026-12-13
decision-makers: Valet maintainers
---

# Package Valet with the Tauri bundler and distribute it through a Homebrew cask

## Context and Problem Statement

Valet must be installable by anyone and hold its own macOS permissions
(Accessibility for paste, Automation for browser tabs). macOS ties those
permissions to a signed app bundle, and Gatekeeper blocks downloaded apps
that are not signed with a Developer ID and notarized. How should Valet be
bundled, signed and distributed, and how does the `valet` CLI reach users?

## Decision Drivers

* Permissions granted to "Valet", kept across updates
* Installs without Gatekeeper warnings
* Pinned, scripted tooling (ADR-0007) that also runs in CI
* One download for the app and the CLI
* Few moving parts for a small project

## Considered Options

* Tauri bundler (`cargo tauri build`), DMG, Homebrew cask in a tap
* Hand-written bundling script (`Info.plist`, `codesign`, `notarytool`)
* `cargo install` / a Homebrew formula building from source

## Decision Outcome

Chosen option: "Tauri bundler, DMG, Homebrew cask in a tap", because the
app is already a Tauri app and its bundler creates the bundle, merges
`Info.plist`, embeds and signs the CLI as an external binary, applies the
hardened runtime and notarizes from environment variables, so the release
script stays short. A cask in `plarea/homebrew-tap` installs the notarized
app and links the bundled CLI; Homebrew handles updates.

`tauri-cli` is pinned in `mise.toml` to the `tauri` crate's version. Local
bundles are signed ad hoc unless `APPLE_SIGNING_IDENTITY` is set; releases
require a Developer ID Application certificate and an App Store Connect API
key, kept out of the repository.

### Consequences

* Good, because permissions show and stay as "Valet" (Developer ID
  signatures keep the same designated requirement across versions).
* Good, because `brew install --cask` gives the app and `valet` on `PATH`.
* Good, because the release runs the same script locally and in CI.
* Bad, because Tauri's bundler is another pinned tool, upgraded with the crate.
* Bad, because ad hoc local bundles lose granted permissions on every
  rebuild; developers should sign with their Apple Development identity.
* Neutral, because releases require the maintainer's Apple Developer account.

### Confirmation

`just bundle` builds and checks a local bundle; `scripts/release.sh`
verifies the signature (`codesign --verify --strict`) and Gatekeeper
(`spctl --assess`) before writing the cask.

## Pros and Cons of the Options

### Tauri bundler, DMG, Homebrew cask in a tap

* Good, because bundling, signing and notarization are one command.
* Good, because casks are how macOS apps are installed with Homebrew.
* Bad, because Homebrew's main cask repository needs a notable project;
  until then users add the tap.

### Hand-written bundling script

* Good, because there is no extra tool.
* Bad, because it duplicates what the bundler does (plist merging, signing
  order of nested binaries, notarization polling, DMG layout).

### `cargo install` / a Homebrew formula building from source

* Good, because no signing is needed for the CLI alone.
* Bad, because a bare binary has no bundle, so permissions are attributed
  to the terminal, which is the problem being solved.
