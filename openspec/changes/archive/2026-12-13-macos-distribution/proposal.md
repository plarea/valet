# Proposal

## Why

Valet runs only from a source checkout (`cargo run`), so macOS attributes its
permissions to the terminal that started it, and nobody else can install it.
To ship it, Valet needs a signed and notarized `Valet.app` that permissions
are granted to, a Homebrew cask, installation instructions, and a guided way
to grant the permissions it needs (Accessibility for paste, Automation for
browser tabs) and to start at login.

## What Changes

- `just bundle` builds `Valet.app` and a DMG with the Tauri bundler, with
  bundle id `com.plarea.valet`, `LSUIElement` (no Dock icon), an Apple Events
  usage description and entitlement, and the `valet` CLI inside the app.
  It signs ad hoc, or with `APPLE_SIGNING_IDENTITY` when set.
- `scripts/release.sh` builds a universal (Apple silicon and Intel) release,
  signs it with a Developer ID, notarizes and staples it, and renders the
  Homebrew cask with the DMG's checksum. A tag-triggered GitHub workflow runs
  it with repository secrets.
- A cask for `plarea/homebrew-tap`: `brew install --cask plarea/tap/valet`
  installs the app and links `valet` onto `PATH`.
- The app reports its state (version, path, Accessibility, launch at login)
  in `status.json` in the data directory, refreshed while it runs, because
  only the app can see its own permissions.
- `[settings] launch_at_login` (default `true`) registers the bundled app as
  a login item.
- `valet setup` walks through installation and permissions step by step,
  opening the right System Settings pane and re-checking; `valet doctor`
  shows the same app status.
- On first launch the app shows the launcher with a welcome notice pointing
  to `valet setup`.
- Version 0.1.0; `docs/install.md` with install, permissions, update and
  uninstall instructions.

## Capabilities

### New Capabilities

- `distribution`: the app bundle, signing, notarization, release and cask.
- `app-status`: what the running app reports, launch at login, first launch.

### Modified Capabilities

- `cli`: `valet setup`; app status in `valet doctor`.
- `configuration`: `[settings] launch_at_login`.

## Impact

- New: `crates/valet-app/{Info.plist,Entitlements.plist}`, `scripts/bundle.sh`,
  `scripts/release.sh`, `packaging/homebrew/valet.rb.in`,
  `.github/workflows/release.yml`, `docs/install.md`, ADR-0012,
  `valet-platform` login item module (dependency
  `objc2-service-management`), `valet-core` status module,
  `valet-cli` setup module.
- Tooling: `tauri-cli` pinned in `mise.toml`; the Intel target added to
  `rust-toolchain.toml` for universal builds.
- Creating the Developer ID certificate, the notarization API key, the GitHub
  release and the tap repository are manual steps for the maintainer.
