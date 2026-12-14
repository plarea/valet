# Design

## Context

`valet-core` has items and the plugin protocol. Configuration is the first
user-facing file format, and `valet-cli` gets its first commands. Errors
must carry file, line and column (`docs/design.md` §10), so the loader works
with source spans throughout.

## Goals / Non-Goals

**Goals:**

- One set of Rust types is the source of truth for parsing, validation and
  the JSON Schema.
- Report all semantic problems in one pass.

**Non-Goals:**

- Expanding `$VAR` and `~` in `[env]`: `environment-resolution`.
- Executing commands, `item` mappings and caching: `engine-and-ranking`.
- Hot reload and showing errors in the launcher: `launcher-ui`.

## Decisions

### D1. Two layers: raw file types and a resolved `Config`

`config::raw` holds `serde` + `schemars` types that mirror the TOML exactly
(`deny_unknown_fields`), with `toml::Spanned` on fields that later checks
refer to (ids, references, built-in names). `config::load` deserializes each
file, then a validation pass resolves references and produces
`config::Config` (commands with resolved sources and typed actions), or the
list of problems. Consumers never see raw types.

Alternative: one set of types with post-validation `Option`s. Rejected:
every consumer would re-check invariants.

### D2. `toml` 1.x for spans; one structural error per file

`toml::from_str` stops at the first error in a file (serde is fail-fast) but
gives its span. Semantic checks then run across all files that parsed and
collect every problem. Value types with their own syntax (`Template`,
`KeyChord`, `Duration`) implement `Deserialize` through `FromStr`, so their
errors get the span of the offending string automatically.

### D3. Problems

`config::Problem { file, line, column, message, hint }`; byte spans are
turned into 1-based line and column with the file's text. "Did you mean"
uses the edit distance already in `item::validate` (moved to a shared
`suggest` module).

### D4. Templates are a small parsed type

`Template` parses `{{ path }}` placeholders at load time into literal and
path segments (`field`, `.field`, `[index]`), so malformed templates are
config errors, not runtime errors. `render(&Value) -> Result<String,
TemplateError>`; no expressions, filters or escaping in v1.

### D5. Built-in catalog in `valet-core`

`builtins::CATALOG` lists every built-in source and action with a kind and a
one-line description. Validation checks names against it; `valet list` and
the docs will use it too; `valet-builtins` implements exactly these names
(its tests will assert that). v1 names: sources `apps`, `clipboard`,
`browser-tabs`; actions `open`, `copy`, `paste`, `reveal`, `clipboard.set`,
`clipboard.paste`, `clipboard.delete`, `app.open`, `app.reveal`, `app.quit`,
`tab.focus`, `tab.close`, `reload-environment`.

### D6. JSON Schema with `schemars`

`schemars` derives the schema from the raw types; doc comments become
descriptions. Fields that are `Spanned<T>` or custom-parsed are annotated with
`#[schemars(with = …)]` and a pattern where useful. `valet schema` prints
`schema_for!(raw::ConfigFile)`.

### D7. CLI with `clap`

`valet-cli` uses `clap` (derive). `--config` overrides the directory;
otherwise it is computed from `XDG_CONFIG_HOME`/`HOME`. `--json` output is
built with `serde_json` from `Problem`s.

## Risks / Trade-offs

- [Only the first structural error per file is shown] → acceptable: the user
  fixes it and reruns; semantic errors are all shown.
- [Catalog names fixed before built-ins exist] → names may change in the
  built-in changes; the catalog is the one place to edit.
