# Proposal

## Why

An AI agent must be able to configure, test and debug Valet for its human
without the GUI (docs/design.md §10). The CLI loop (validate, run, doctor,
list) exists; what is missing is documentation an agent finds where it works:
next to the config files and from the `valet` binary itself.

## What Changes

- `valet init [--config dir]` creates the config directory with a starter
  `valet.toml` (apps, clipboard, browser tabs, and a commented script example),
  an `AGENTS.md` that explains how to configure Valet, and `schema.json` for
  editor validation. Existing files are kept; `--force` rewrites `AGENTS.md`
  and `schema.json` (never `valet.toml`).
- The launcher app runs the same initialisation on first launch, when the
  config directory does not exist.
- `valet docs` lists topics; `valet docs <topic>` prints one: the reference
  pages (configuration, items, protocol, environment, cli, launcher), the
  cookbook, and `builtins`, generated from the built-in catalog. `valet docs
  all` prints everything as one page.
- `docs/llms.txt` is that single page, committed; a test fails when it is out
  of date (`just docs-gen` regenerates it).

## Capabilities

### New Capabilities

- `agent-docs`: init, the AGENTS.md template, `valet docs`, `llms.txt`.

### Modified Capabilities

None.

## Impact

- `valet-core::init` (templates and file writing, no platform code), used by
  the CLI and the app.
- The reference Markdown is embedded in `valet-cli` with `include_str!`.
