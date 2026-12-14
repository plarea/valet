# Proposal

## Why

Commands, sources and actions are wired together in declarative TOML
(ADR-0005, `docs/design.md` §5). The engine, the CLI and the launcher all
need the same parsed, validated configuration, and agents need to check a
config without the GUI (`valet validate`, §10). This change defines the
configuration format and its validation.

## What Changes

- Load `valet.toml` and `commands/*.toml` from `$XDG_CONFIG_HOME/valet`
  (default `~/.config/valet`) and merge them.
- Define `[settings]`, `[env]`, `[[command]]` and `[[source]]`, including
  inline and reusable exec sources, `item` mappings for raw JSON output, and
  actions that run a built-in (`run`), an executable (`exec`) or push a
  source (`push`).
- `{{path}}` templates in argv, `with`, `args` and `item`, rendered per
  argument only (never through a shell).
- Durations (`"1h30m"`) and key chords (`"cmd+shift+v"`).
- Validation that reports every problem with file, line, column and a
  suggested fix, including "did you mean" for misspelled references.
- A catalog of built-in source and action names in `valet-core`, the single
  source of truth for validation and introspection.
- A JSON Schema for the config, generated from the same types.
- `valet validate [--json]` and `valet schema` in the CLI.

## Capabilities

### New Capabilities

- `configuration`: config location, file layout and merging, the format of
  settings, environment, commands, sources and actions, templates, and
  validation rules.
- `cli`: the `valet` command-line interface; this change adds `validate` and
  `schema`.

### Modified Capabilities

None.

## Impact

- **Code:** `config`, `template` and `builtins` modules in `valet-core`;
  `valet-cli` gets argument parsing and its first two subcommands.
- **Dependencies:** `toml` (parsing with spans), `schemars` (JSON Schema
  from the config types) in `valet-core`; `clap` in `valet-cli`.
- **Docs:** `docs/reference/configuration.md`; `docs/design.md` §5 links to it.
- **Not included:** resolving `[env]` (`environment-resolution`), running
  commands and `item` mappings (`engine-and-ranking`), hot reload
  (`launcher-ui`), `valet init`.
