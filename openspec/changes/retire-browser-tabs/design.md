# Design

This applies
[ADR-0013](../../../docs/decisions/0013-primitives-over-built-in-features.md).

## Decisions

### D1: The plugin is written into the user's config, not bundled in the app

`valet init` writes `bin/browser-tabs` next to `valet.toml`. The config's
`bin/` is already on the plugin `PATH`. This matches the rest of Valet:
what the user runs is plain text they own and can edit. The cost is that
fixes in new releases do not reach an existing copy. That is acceptable
for a short script, and the cookbook always has the current version.

Alternative considered: a plugins directory inside `Valet.app`, appended to
`PATH`. Updates would arrive with the app, but users could not edit the
script in place and would have to shadow it in `bin/`. It also needs a
second lookup for CLI-only and development runs. This can be revisited if
first-party plugins multiply.

### D2: One source file

The script lives at `docs/cookbook/bin/browser-tabs`, which the cookbook
links to. `valet-core` includes that file at compile time for `init`, so the
recipe and the installed plugin cannot drift apart. A test checks that the
file is executable, starts with a shebang and passes `bash -n`.

### D3: A migration message for removed built-ins

Validation keeps a small table of retired built-in names, each with a
replacement hint. `builtin:browser-tabs` (as a source) and `tab.focus` and
`tab.close` (as actions) report "was replaced by the `browser-tabs` plugin",
with the recipe to paste. This is an error, because the command cannot work.
It replaces the generic "unknown built-in" message and its spelling
suggestion.

### D4: The plugin explains Automation refusals

JXA raises error -1743 when Automation is refused. The script catches it and
exits 1 with a stderr message that names the browser and the System Settings
path. Valet already shows the end of a failing plugin's stderr in the
banner, so no engine change is needed.

## Risks / Trade-offs

- **A config written before this change breaks.** Valet 0.1.0 has not been
  released and the only real config already uses the script. The migration
  message covers anyone else.
- **Is the Automation prompt still attributed to Valet?** That is expected,
  because `osascript` is Valet's child process. It is checked in the gate
  before applying, since the user's grant already works through the script.
