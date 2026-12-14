# Proposal

## Why

Some things the user does from the launcher are a single action, not a
list: "Clear clipboard: last 5 minutes", reloading the environment, locking
the screen. Today every command needs a source, so these live in a palette
or fake a one-item source (the cookbook's reload recipe echoes an item).
The user wants to find clipboard clearing from root search.

## What Changes

- A `[[command]]` may have `action = { run | exec, with, args, … }` instead
  of `source` and `actions`: Enter (or its hotkey) runs that action at once
  from root search. Exactly one of `source` and `action` is required.
- An action command cannot have `keyword`, `actions`, or a `push` action
  (those need a list).
- The action runs with no selected item; it records frecency, and its
  notifications show in the launcher, which stays open unless the action
  closes it.
- `valet list commands` shows `action <name>`; the cookbook's reload recipe
  becomes an action command, and a clipboard-clearing recipe is added.

## Capabilities

### Modified Capabilities

- `configuration`: `action` on commands.
- `engine`: running an action command.

## Impact

`valet-core` config (raw, resolve, schema), session and view; `valet-cli`
list; frontend icon map; docs and cookbook.
