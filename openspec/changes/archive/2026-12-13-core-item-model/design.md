# Design

## Context

`valet-core` is an empty library crate. It must stay platform-independent
(`scripts/check-core-deps.sh`) and has no dependencies yet. The behavior is
in `specs/item-model/spec.md`. This change adds the first real code and the
first runtime dependencies, so it also sets patterns that later core changes
will follow (error types, test fixtures, docs).

Related ADRs: [ADR-0003](../../../docs/decisions/0003-rust-with-platform-abstraction.md)
(platform-independent core), [ADR-0004](../../../docs/decisions/0004-json-lines-plugin-protocol.md)
(JSON Lines protocol).

## Goals / Non-Goals

**Goals:**

- One item type that every later crate uses unchanged.
- A line parser that works identically for a sync reader (tests, `valet run`)
  and for async process output (`plugin-protocol`).
- Diagnostics precise enough for `valet run` and `valet doctor` to print
  "line 12: `id` must be a string, not a number" without extra work.

**Non-Goals:**

- Running processes, timeouts, cancellation: `plugin-protocol`.
- The meaning of directives: `plugin-protocol`.
- Match ranges, scores, sections: `engine-and-ranking` wraps items in its own
  types and never adds fields to `Item`.
- A JSON Schema for items: produced by `configuration` together with the
  config schema, from the same source of truth.
- Loading or rendering icons: the launcher and `valet-platform`.

## Decisions

### D1. Dependencies: `serde` + `serde_json`

JSON is the protocol, so a JSON library is unavoidable; `serde_json` is the
standard choice and also gives `Value` for `data`, `preview` and directives.
Features: `serde` with `derive`; `serde_json` default features only. Both are
declared in `[workspace.dependencies]` so later crates use the same versions.

Alternatives: `simd-json` (faster, but source output is small and not the
bottleneck), `miniserde` (no `Value` with arbitrary nesting in the same form).

### D2. Validate from `serde_json::Value`, not `#[derive(Deserialize)]` on `Item`

Each line is parsed to a `Value`, then a hand-written validator builds the
`Item`. A derive cannot express the spec's rules without custom code anyway:
`null` treated as absent, blank strings rejected, unknown fields as warnings
with suggestions, field paths like `keywords[1]`, one-of icon objects, and
directive detection before item validation. The validator collects one error
per line (the first one found, in field order `id`, `title`, then the rest),
plus any warnings.

`Item` still derives `Serialize` (with `skip_serializing_if` for absent
fields) because output has no such rules. Round-trip equality is tested.

Alternative: derive `Deserialize` with `deny_unknown_fields` and map serde's
error strings. Rejected: serde errors do not name nested paths reliably and
turn typos into hard errors.

### D3. Types

- `Item { id: ItemId, title: String, subtitle: Option<String>, keywords: Vec<String>, icon: Option<Icon>, preview: Option<Map<String, Value>>, data: Option<Value> }`.
  An empty `keywords` vec serializes as absent; `Some(Value::Null)` cannot
  occur because `null` means absent.
- `ItemId(String)`: a newtype with a non-empty invariant, so later code
  (dedup, frecency keys) cannot hold an unchecked id.
- `Icon` enum: `Path(PathBuf)`, `App(String)`, `Symbol(String)`, `Emoji(String)`,
  serialized as the one-key object from the spec.
- `Directive { name: String, body: Map<String, Value> }`: the whole object is
  kept so `plugin-protocol` can parse it later.

### D4. A line parser with no I/O, and a reader on top

`LineParser` holds the per-run state (line counter, ids seen with their first
line) and exposes `parse_line(&[u8]) -> LineOutcome`, where `LineOutcome` is
`Item(Item, Vec<Warning>)`, `Directive(Directive)`, `Invalid(LineError)`,
`Skipped(Warning)` (duplicate id) or `Blank`. Every outcome carries its line
number.

A sync adapter, `JsonLines<R: BufRead>`, is an iterator of outcomes over any
reader. It reads with a byte limit so an oversized line is consumed and
discarded in pieces, never buffered whole (spec: oversized line). The async
adapter for process output is written in `plugin-protocol` on top of the same
`LineParser`, so the rules live in exactly one place.

Bytes, not `&str`, go into `parse_line` so invalid UTF-8 is a per-line error
rather than a reader failure. A trailing `\r` is stripped before parsing.

### D5. Errors and warnings

`LineError { line, kind, field: Option<String>, message, hint: Option<String> }`
and `Warning` with the same shape. `kind` is an enum (`InvalidJson`, `NotAnObject`,
`InvalidUtf8`, `TooLong`, `InvalidField`, `InvalidDirective`, …) so callers
can branch; `message` and `hint` are the human/agent text from §10 of
`docs/design.md` ("say what was expected, suggest a fix"). Implementing
`std::error::Error` by hand; no `thiserror` dependency for one type.

Unknown-field suggestions use a simple edit distance (≤ 2) against the seven
field names, written in-crate rather than adding `strsim`.

### D6. Tests and docs

- Unit tests next to the validator, one per spec scenario, named after it.
- Fixture tests: `crates/valet-core/tests/fixtures/items/*.jsonl`, each with an
  expected-outcome file, run through `JsonLines`. Fixtures double as examples
  for plugin authors.
- `docs/reference/items.md`: the item format, icon forms, `null` handling,
  what is an error vs a warning, and a `jq` example matching `docs/design.md`
  §4.1. `docs/design.md` §3.1 links to it.

## Risks / Trade-offs

- [Hand-written validation can drift from serialization] → round-trip tests
  over every fixture, and both live in the same module.
- [1 MiB line limit could reject a legitimate large `data` payload] → the
  limit is a named constant; builtins (clipboard) do not go through JSON
  Lines, and `plugin-protocol` can revisit it with real sources.
- [Unknown fields are dropped, so a typo silently loses data in the launcher]
  → the warning is shown by `valet run` and `valet doctor`, which is where
  plugin authors and agents test sources.
- [Dedup keeps the first item, which may be stale if a source prints updates]
  → sources that update items are not part of protocol v1; revisit in
  `plugin-protocol` if needed.
