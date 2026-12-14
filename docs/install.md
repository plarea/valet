# Installing Valet

Valet runs on macOS 13 (Ventura) or later, on Apple silicon and Intel Macs.

## Install

With [Homebrew](https://brew.sh):

```sh
brew install --cask plarea/tap/valet
```

This installs `Valet.app` in `/Applications` and the `valet` command.

Without Homebrew, download `Valet_<version>_universal.dmg` from the
[releases page](https://github.com/plarea/valet/releases), open it and drag
Valet to Applications. To get the `valet` command, link it onto your `PATH`:

```sh
sudo ln -sf /Applications/Valet.app/Contents/MacOS/valet /usr/local/bin/valet
```

## Set up

1. Open Valet from Applications. It has no Dock icon; the first time, it shows
   the launcher with a welcome message and creates your config in
   `~/.config/valet`.

2. In a terminal, run:

   ```sh
   valet setup
   ```

   It checks each step below, says exactly what to do for any that are not
   done, and offers to open the right System Settings page. Run it again
   any time; `valet doctor` shows the same status.

3. Press ⌥Space (Option-Space) to open Valet. Change the hotkey with
   `[settings] hotkey` in `~/.config/valet/valet.toml`.

## Permissions

macOS asks for each permission the first time a feature needs it, and lists
it under **Valet** in System Settings › Privacy & Security.

| Permission | Needed for | How to grant |
| --- | --- | --- |
| Accessibility | Pasting clipboard entries and snippets into the app you were using | System Settings › Privacy & Security › Accessibility: turn on Valet (or `valet setup` opens it) |
| Automation | Browser tab commands (listing, switching to and closing tabs) | Click OK when macOS asks the first time a tab command runs; change it later under Privacy & Security › Automation › Valet |
| Login Items | Starting Valet when you log in | On by default (`[settings] launch_at_login`); macOS notes it under General › Login Items |

Everything else (search, apps, clipboard history, quicklinks, your own
commands) needs no permission. Without Accessibility, paste still puts the
text on the clipboard, so ⌘V by hand works.

If Valet is missing from a permission list, click **+** and choose
`/Applications/Valet.app`. If a permission seems on but does not work
(after reinstalling, for example), remove Valet from the list with **−** and
add it again.

If you set `XDG_CONFIG_HOME` or `XDG_DATA_HOME` in your shell, Valet started
from Finder or at login does not see them and uses `~/.config/valet` and
`~/.local/share/valet`; `valet setup` warns when Valet and the `valet`
command read different config folders.

## Update

```sh
brew upgrade --cask valet
```

Permissions carry over between versions. With the DMG, download the new one
and replace the app.

## Uninstall

```sh
brew uninstall --cask valet          # keeps your config and history
brew uninstall --zap --cask valet    # also deletes them
```

Without Homebrew, quit Valet, delete `/Applications/Valet.app` and the
`valet` link, and optionally `~/.config/valet` (config),
`~/.local/share/valet` (clipboard history, frecency) and `~/.cache/valet`.
Turn Valet off under General › Login Items and remove it from the
Privacy & Security lists.

## Build from source

With the [development setup](../AGENTS.md#setup):

```sh
just bundle
open target/aarch64-apple-darwin/release/bundle/macos/Valet.app
```

`just bundle` signs ad hoc, so macOS forgets granted permissions on every
rebuild. To keep them, sign with your Apple Development certificate:
`APPLE_SIGNING_IDENTITY="Apple Development: …" just bundle` (the name is in
`security find-identity -v -p codesigning`).

## Releasing

For maintainers. Releases are universal, signed with a Developer ID and
notarized, so Gatekeeper opens them without warnings ([ADR-0012](decisions/0012-macos-packaging-and-distribution.md)).

One-time setup:

1. **Developer ID certificate.** In Xcode › Settings › Accounts, select the
   team, click Manage Certificates, then **+ › Developer ID Application**
   (or create it at developer.apple.com › Certificates). Its name, shown by
   `security find-identity -v -p codesigning`, is the signing identity:
   `Developer ID Application: <name> (<team id>)`.

2. **Notarization key.** In App Store Connect › Users and Access ›
   Integrations › App Store Connect API, create a key with Developer access.
   Note the issuer id and key id and download `AuthKey_<key id>.p8` (only
   possible once).

3. **Homebrew tap.** Create the public repository `plarea/homebrew-tap`.

4. **CI secrets** (repository settings › Secrets and variables › Actions):

   | Secret | Value |
   | --- | --- |
   | `APPLE_CERTIFICATE` | The Developer ID certificate exported from Keychain Access as `.p12`, base64: `base64 -i cert.p12 \| pbcopy` |
   | `APPLE_CERTIFICATE_PASSWORD` | The `.p12` export password |
   | `APPLE_SIGNING_IDENTITY` | `Developer ID Application: <name> (<team id>)` |
   | `APPLE_API_ISSUER` | The API key's issuer id |
   | `APPLE_API_KEY` | The API key id |
   | `APPLE_API_KEY_P8` | The contents of `AuthKey_<key id>.p8` |

Each release:

1. Set `version` in the root `Cargo.toml`, commit, then tag and push:
   `git tag v0.1.0 && git push origin v0.1.0`.
2. The Release workflow runs `scripts/release.sh` and drafts a GitHub release
   with the DMG and `valet.rb`. Check it and publish it.
3. Commit `valet.rb` to `plarea/homebrew-tap` as `Casks/valet.rb`.

To release from your Mac instead, export `APPLE_SIGNING_IDENTITY`,
`APPLE_API_ISSUER`, `APPLE_API_KEY` and `APPLE_API_KEY_PATH` and run
`scripts/release.sh`; it writes `dist/`.
