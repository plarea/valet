# Proposal

## Why

Under [ADR-0013](../../../docs/decisions/0013-primitives-over-built-in-features.md),
features are plugins built on native primitives. Browser tabs need no native
primitive: the cookbook's `browser-tabs` script already lists, switches to
and closes tabs using only the plugin protocol, and the user's own config
already uses it. The built-in is now a second implementation of the same
thing, and it is one users cannot change.

**Depends on** `reload-directive`. Without it, ⌘W in the plugin closes the
launcher, which the built-in does not.

**Gate before applying:** the user confirms that ⌘⇧' lists, switches to and
closes Brave tabs through the script in the running app.

## What Changes

- **BREAKING** Remove the built-in source `builtin:browser-tabs` and the
  built-in actions `tab.focus` and `tab.close`.
- `browser-tabs` becomes a first-party plugin: the script from the cookbook.
  `valet init` (and first launch) writes it to the config's `bin/` when it
  is absent and never overwrites it.
- The starter `valet.toml` gets a tabs command that uses the plugin.
- A config still using the removed built-ins fails validation, with a message
  that points to the plugin and the recipe instead of "unknown built-in".
- The plugin reports a refused Automation permission the way the built-in
  did: it names the browser and where to allow it.

## Capabilities

### New Capabilities

- `tabs-plugin`: the first-party `browser-tabs` plugin and what it does.

### Modified Capabilities

- `builtin-browser-tabs`: retired, so all of its requirements are removed.
- `agent-docs`: `valet init` also writes `bin/browser-tabs`.
- `configuration`: retired built-ins get a migration message.

## Impact

- Code removed: `valet-builtins` (`tabs.rs`, `jxa/`, the tabs code in
  `lib.rs` and `tests.rs`), and in `valet-core` the catalog entries,
  `TAB_DEFAULTS` and the name in `suggest.rs`.
- Code changed: `valet-core` init (the starter config, `AGENTS.md` and the
  plugin file), config validation, the frontend (`icons.js`, `dev.js`), and
  the wording of the Automation step in `valet setup`.
- Kept: the `Info.plist` Automation usage text and the apple-events
  entitlement. `osascript` runs as Valet's child, so macOS still attributes
  the prompt to Valet. Only the wording changes.
- Docs: configuration.md built-ins, the cookbook, design.md, llms.txt.
