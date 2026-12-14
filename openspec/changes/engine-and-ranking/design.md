# Design

## Context

Core already has items, the protocol, configuration and environment
resolution. The UI (Tauri, ADR-0008) will render whatever the engine exposes
and forward input; matching, ranking and navigation must live in `valet-core`
(design §7). ADR-0010 chose an in-house matcher.

## Goals / Non-Goals

**Goals:** a deterministic, unit-testable session; a view that maps one-to-one
onto the canvas; the same behavior in `valet run` and the launcher.

**Non-Goals:** built-in providers (later changes), multi-select UI, previews,
mixing other sources into the root list (needs `builtin-apps`; the view
already supports several sections).

## Decisions

### D1: Sans-I/O session plus a driver

`engine::Session` is a synchronous state machine. Input methods
(`set_query`, `move_selection`, `enter`, `key`, `palette`, `escape`, `tab`)
and source events (`Event`) mutate state and return `Effect`s: run a source
(with an optional debounce delay), cancel a frame's run, run an action, call a
built-in, record a use, close, reload the environment. `engine::Driver`
(async, tokio) executes effects and feeds events back. Each frame has a
generation number so events from cancelled runs are ignored. Debounce,
cancellation and every state transition are tested without processes.

Alternative: an async engine with internal tasks and locks; harder to test and
to reason about ordering.

### D2: Time is an input

`now` is passed into ranking, frecency and the view, so tests pin it.

### D3: Raw JSON for mapped sources

Mapped sources run with a buffered stdout reader (`run_source_raw`, capped at
16 MiB) and are parsed with `serde_json`'s stream deserializer, so both JSON
Lines and a pretty-printed array work. Unmapped sources keep streaming.

### D4: Cache files

`<cache dir>/sources/<command>/<key>.json` holds `{fetched_at, items}`. The key
is a hex FNV-1a 64 hash of the rendered argv and arguments; it is ours, so it
stays stable across toolchains, unlike `DefaultHasher`. Writes go to a
temporary file and are renamed.

### D5: Frecency formula

Each entry keeps a decayed score and its last-use time; recording a use
decays the score to now and adds 1. Ranking adds `8 × ln(1 + frecency)` to
the match score: a frequently used item wins ties and near-ties, but a much
better match still wins.

### D6: Built-in provider trait

`engine::Builtins` has `source(name, context)` and `action(name, with,
items)`, returning boxed `Send` futures. `NoBuiltins` fails everything with
"not available yet". `reload-environment` is handled by the session as an
effect, not by providers.

### D7: View size

At most 100 rows (more if the selection is lower) are serialized, plus the
matched and total counts. This keeps IPC per keystroke small for 10,000-item
sources.

## Risks / Trade-offs

- Matcher quality versus established libraries → scoring is covered by
  tests and isolated behind one function (ADR-0010).
- Holding the whole list in memory → fine for the expected sizes (10⁴).
