# Proposal

## Why

macOS apps started from Finder, the Dock or a login item get a minimal `PATH`
(`/usr/bin:/bin:/usr/sbin:/sbin`), so `gh`, Homebrew tools and mise shims are
invisible to plugins (ADR-0006, `docs/design.md` §6). Every plugin run needs
the environment the user has in their terminal, and when something is missing
the user (or an agent) needs to see why.

## What Changes

- Capture the environment of the user's `$SHELL` run as a login, interactive
  shell, read after a unique marker, with a 3 s timeout and a fallback to the
  process environment.
- Append default directories to `PATH`: `/opt/homebrew/bin`,
  `/usr/local/bin`, `~/.local/bin`, `~/.cargo/bin` and the config's `bin/`.
- Apply `[env]` from the config last, expanding `$VAR`, `${VAR}` and a leading
  `~`.
- Record where each variable and each `PATH` entry came from.
- `valet doctor [--json]`: the resolved `PATH` with origins, whether the shell
  capture worked, config problems, and executables referenced in the config
  that cannot be found.

## Capabilities

### New Capabilities

- `environment`: how the environment for plugin runs is resolved, and its
  provenance.

### Modified Capabilities

- `cli`: adds `valet doctor`.

## Impact

- New `valet_core::environment` module; capture uses tokio's process support
  already used by the protocol.
- `valet-cli` gains `doctor` and a small tokio runtime.
- Permission status (Accessibility) in `doctor` is out of scope until the
  platform crate exists (`builtin-clipboard`).
