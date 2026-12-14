# Proposal

## Why

[ADR-0013](../../../docs/decisions/0013-primitives-over-built-in-features.md)
keeps native code only where a plugin cannot do the work. When native code
is needed, its data must also be available to plugins. Apps and clipboard
history stay built in: root search needs apps instantly, and only the
running app can watch the clipboard. But plugins cannot read either one
today. A plugin cannot show only pinned clips, or apps from one folder, or
combine them with its own items, and neither built-in can be reproduced as
a recipe.

## What Changes

- New `valet source <builtin> [--query <text>] [--args <json>]`. It prints
  a built-in source's items as plugin-protocol JSON Lines, exactly as the
  built-in gives them to the engine. This makes the output usable directly
  as an exec source, or through a filter such as `jq`.
- Inside `Valet.app`, the directory holding the bundled `valet` is added to
  the plugin `PATH`, so plugins can call `valet` without Homebrew.
- Cookbook recipes rebuild clipboard history and apps as exec sources on
  `valet source`, using the existing built-in actions. This satisfies the
  ADR's rule that every built-in feature is reproducible as a recipe.

## Capabilities

### Modified Capabilities

- `cli`: the `source` command.
- `environment`: the bundled CLI's directory is in the plugin `PATH`.

## Impact

- `valet-cli`: new subcommand, using the `valet-builtins` source functions
  the app already uses.
- `valet-core`: resolution of the default `PATH`.
- Docs: CLI reference, cookbook, configuration.md.

Out of scope: retiring the `apps` or `clipboard` built-ins, and how fast
`valet source builtin:apps` is as a plugin. Root search keeps the built-in.
