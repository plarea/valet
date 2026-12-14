# Design

## Context

`valet-core` has the item model and a synchronous JSON Lines reader
(`jsonl::JsonLines`) built on a `LineParser` that does no I/O. This change
adds process execution. It must stay free of `unsafe` code (only
`valet-platform` may use it) and keep Linux possible.

## Goals / Non-Goals

**Goals:**

- One place for the rules: the async reader reuses `LineParser` and the same
  line-length handling as `JsonLines`.
- Cancellation by dropping a future, so callers use `tokio::select!` or
  `tokio::time::timeout` naturally.

**Non-Goals:**

- Building the environment (login shell, defaults, `[env]`):
  `environment-resolution`. Here the caller passes a complete environment.
- Templating config values into argv: `configuration`.
- Caching and deciding what the launcher shows on failure:
  `engine-and-ranking`.

## Decisions

### D1. Tokio, minimal features ([ADR-0009](../../../docs/decisions/0009-tokio-async-runtime.md))

`valet-core` depends on `tokio` with `process`, `io-util`, `time`, `rt` and
`sync`. Tests add `macros` and `rt-multi-thread` as dev features.

### D2. API: two async functions and an invocation struct

```rust
pub struct Invocation { argv, env: BTreeMap<String, String>, cwd, timeout, context: Context }
pub struct Context { command: String, query: Option<String>, args: Map<String, Value>, cache_dir: Option<PathBuf> }

pub async fn run_source(&Invocation, on_line: impl FnMut(Line)) -> Result<SourceReport, RunError>;
pub async fn run_action(&Invocation, items: &[Item]) -> Result<ActionReport, RunError>;
```

A callback, rather than returning a `Stream`, keeps the API free of extra
crates (`futures`); the engine forwards lines into its own channel.
`SourceReport` holds counts and stderr. `ActionReport` holds the `ActionResult`
(`Push(Vec<Item>)`, `Stay`, `Close`), notifications, an optional new query and
line diagnostics. `RunError` variants: `NotFound`, `Spawn`, `Timeout`,
`Failed` (exit status or signal), `Io`; each carries stderr where relevant.

### D3. Process groups and termination

Each child is spawned with `process_group(0)` (its own group, id = pid) and
`kill_on_drop(true)`. A guard owned by the run future sends `SIGKILL` to the
whole group with `nix::sys::signal::killpg` when the run ends early: timeout,
cancellation (the future is dropped) or an I/O error. After a normal exit the
guard is disarmed, so a background process the plugin deliberately detached
into its own session is left alone. `nix` (feature `signal`) is Unix-only and
gives a safe wrapper; Windows is not a target (ADR-0003).

`SIGKILL` rather than `SIGTERM` plus a grace period: plugins are short-lived
data producers, and cancellation must be immediate when the query changes.

### D4. Shared line accumulator

`jsonl` gains `LineAccumulator`, which consumes byte chunks, keeps at most
`MAX_LINE_BYTES + 2` bytes, and reports complete lines. `JsonLines` (sync)
and the async reader in `protocol` both drive it, so oversize handling is
identical.

### D5. Stderr and stdin

Stderr is drained concurrently into a ring buffer of 16 KiB so a chatty
plugin never blocks on a full pipe. Stdin for actions is written on a
separate task; `BrokenPipe` is ignored because a plugin may exit without
reading it. Sources get stdin from `/dev/null`.

### D6. Program resolution

`resolve_program(program, env)` implements the spec: a `/` means a path
(`~/` expanded with the run's `HOME`); otherwise each `PATH` entry is tried in
order, accepting a regular file with any execute bit set. The run's `PATH`,
not Valet's own, is used, which is what makes environment resolution work.

### D7. Directive interpretation

`protocol::Directive` parsing turns a `jsonl::Directive` into
`Notify { message }`, `SetQuery { query }` or `Stay`, or a `LineError` /
`Warning` with the line number. Sources deliver directives to the caller
unchanged (via `on_line`); `parse_directive` is public so the engine applies
the same rules.

## Risks / Trade-offs

- [`SIGKILL` gives scripts no chance to clean up temp files] → document that
  plugins must not rely on cleanup at cancellation; revisit with a grace
  period if real plugins need it.
- [A plugin that `setsid`s escapes the group] → accepted; documented.
- [Tests depend on `/bin/sh`, `sleep` and `printf`] → available on macOS and
  Linux CI images; tests write scripts into temporary directories.
