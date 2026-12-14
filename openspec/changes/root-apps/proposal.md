# Proposal

## Why

The design canvas's typing screen shows installed apps under an
"Applications" section right in root search, so an app opens with the
launcher hotkey, a few letters and Enter, without a separate Apps command.

## What Changes

- The launcher loads `builtin:apps` into the root list when a session starts.
- With a non-empty root query, matching apps appear after the matching
  commands in a section named `Applications`.
- A selected app row has the apps' default actions (Open on Enter, Reveal in
  Finder, Quit), including in the action palette; using one records frecency
  in the root list.
- `[settings] apps_in_root = false` turns this off.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `engine`: root list apps.
- `configuration`: `apps_in_root` setting.

## Impact

- `Session::start` returns the effects that load root sources; the app calls
  it, `valet run` does not.
