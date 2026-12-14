# Design

## Context

The app is a Tauri 2 binary (`valet-app`) built with `cargo`; bundling was
off (`bundle.active = false`). macOS grants Accessibility and Automation to
the *responsible* app: today that is the terminal. TCC keys a grant to the
app's code signature (designated requirement), so an ad hoc signature loses
its grants on every rebuild, while a Developer ID signature keeps them across
updates. The CLI cannot read another app's grants (TCC's database is
protected), and `AXIsProcessTrusted` answers only for the calling process.

## Goals / Non-Goals

**Goals:** a notarized universal `Valet.app` and DMG; a Homebrew cask; a CLI
that guides setup with exact steps; reproducible local bundles.

**Non-Goals:** auto-update (Homebrew updates the cask), the Mac App Store
(its sandbox would stop Valet from running plugin programs), Linux packages,
creating Apple or GitHub accounts, certificates or repositories.

## Decisions

### D1: Tauri bundler, pinned `tauri-cli` (ADR-0012)

`cargo tauri build --bundles app,dmg` creates the bundle, merges
`Info.plist`, embeds the CLI, signs with the hardened runtime and notarizes
when Apple credentials are in the environment. Hand-written bundling would
duplicate all of that. `tauri-cli` 2.13.1 matches the `tauri` crate.

### D2: The CLI ships inside the app

`bundle.externalBin` copies `valet` (built for the same target, suffixed with
the target triple as Tauri requires) to `Contents/MacOS/valet`, where the
bundler signs it like the app. The cask links it with `binary`; DMG users
are told to link it themselves. One download, one version.

### D3: Info.plist and entitlements

`LSUIElement = true` keeps Valet out of the Dock from the first frame (the
runtime Accessory policy stays for `cargo run`).
`NSAppleEventsUsageDescription` is the text in the Automation prompt and is
required for the prompt to appear. `com.apple.security.automation.apple-events`
lets the hardened-runtime app's `osascript` children send Apple Events.
Minimum macOS 13 (`SMAppService`).

### D4: Status file written by the app

The app writes `<data dir>/status.json`:
`{version, app_path, pid, accessibility, launch_at_login, updated_at}` at
start and every 2 s (only Accessibility can change while running; the write
doubles as a heartbeat). A status younger than 10 s means the app is
running. The CLI reads it; no IPC is needed. The schema lives in
`valet-core::status` so both sides share it.

### D5: Launch at login from config

`[settings] launch_at_login` (default `true`) is applied when the app starts
or reloads its config: register or unregister `SMAppService.mainApp`. It is
applied only when running from an `.app` bundle, so `cargo run` never
registers a login item. Config rather than a UI toggle, like every other
setting.

### D6: `valet setup`

Steps, each printed as `✓`/`✗` with what to do:

1. Valet.app installed (the CLI's own bundle, the status file's path,
   `/Applications`, `~/Applications`).
2. App running (fresh status); otherwise offer `open -b com.plarea.valet`.
3. Config exists; otherwise run `valet init`.
4. Accessibility granted (status); otherwise explain, offer to open
   `x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility`,
   wait for Enter, re-check.
5. Automation: cannot be checked without prompting; explain the per-browser
   prompt and where to change it.
6. Launch at login (status) and the setting that controls it.
7. Try it: the launcher hotkey from the config.

Prompts appear only on a terminal; `--yes` accepts every offer;
non-interactive runs only report. Exit 0 when every checkable step passes.

### D7: Release

`scripts/release.sh` builds both architectures, merges the CLI with `lipo`,
runs `cargo tauri build --target universal-apple-darwin` with the Developer
ID (`APPLE_SIGNING_IDENTITY`) and App Store Connect API key
(`APPLE_API_ISSUER`, `APPLE_API_KEY`, `APPLE_API_KEY_PATH`), verifies with
`codesign --verify --strict` and `spctl`, and renders `dist/valet.rb` from
`packaging/homebrew/valet.rb.in`. The release workflow runs it on `v*` tags
on macOS, with the certificate from `APPLE_CERTIFICATE` (which the bundler
imports into a temporary keychain), and creates a draft GitHub release with
the DMG and cask. Publishing the release and committing the cask to the tap
stay manual.

## Risks / Trade-offs

- Ad hoc local bundles lose permissions on each rebuild → document using the
  Apple Development identity locally (`APPLE_SIGNING_IDENTITY`).
- The status file can be stale after a crash → the 10 s freshness rule.
- The icon is 256 px; a 1024 px source is needed for a sharp bundle icon.
- None of the signing, notarization or cask steps can be run here without
  the maintainer's Developer ID; they are verified only by script checks.
