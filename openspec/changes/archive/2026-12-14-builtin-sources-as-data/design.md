# Design

This applies
[ADR-0013](../../../docs/decisions/0013-primitives-over-built-in-features.md),
rule 2: native data is exposed in the protocol's own format.

## Decisions

### D1: One generic command, not one per built-in

`valet source builtin:<name>` covers every built-in source, current and
future, with no new CLI surface. Its output is the protocol, so anything
that reads a source reads it.

Alternatives considered:

- Separate `valet apps list` and `valet clipboard list` commands, which add
  per-feature CLI surface.
- Reusing `valet run --json`, which prints the engine's ranked view with
  highlights and sections. That is the wrong shape for a source.

The `builtin:` prefix is optional, matching how it is written in config.

### D2: Unranked, unfiltered output, except for query sources

The command prints what the source produces. Ranking belongs to the engine
that consumes it. `--query` is passed only to sources that take a query.
`--args` takes a JSON object, like a command's `args`, for built-ins that
read it. An unknown built-in exits 2 with the same suggestion validation
gives.

### D3: Reading clipboard history from the CLI

History is a SQLite file in the data directory. The CLI opens it the same
way `valet clipboard clear` does. Reads are safe while the app records,
because SQLite handles the locking. Tests use a temporary data directory
and never the user's history.

### D4: Bundled CLI on the plugin PATH

When the app runs from a `.app`, `Contents/MacOS` (which holds `valet`) is
appended to the default `PATH` directories. Homebrew installs already put
`valet` in `/opt/homebrew/bin`. This covers DMG installs, and it makes a
plugin call the same version as the running app.
