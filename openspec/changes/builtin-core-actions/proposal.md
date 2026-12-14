# Proposal

## Why

Every action in the example workflows uses a built-in (`builtin:open`,
`builtin:copy`), and all of them fail with "not available yet", so the
launcher can show results but not act on them. This change implements the
core actions that need no special permissions.

## What Changes

- `valet-builtins` provides the built-ins to the engine (`Builtins` trait),
  used by the launcher and `valet run`.
- `builtin:open` opens a URL, file or app; `builtin:copy` puts text on the
  clipboard; `builtin:reveal` shows a file in Finder. Each takes `with`, or
  defaults to the item id (title for `copy`), and closes the launcher.
- Built-ins without an implementation keep failing with "not available yet".
- `builtin:paste` is not part of this change: it needs synthetic keystrokes
  and the Accessibility permission (a later change).

## Capabilities

### New Capabilities

- `builtin-actions`: open, copy and reveal.

### Modified Capabilities

None.

## Impact

- `valet-builtins` gains `valet-core` and `tokio` (process) dependencies.
- macOS only for now (`/usr/bin/open`, `/usr/bin/pbcopy`); elsewhere these
  fail with "not available on this platform".
