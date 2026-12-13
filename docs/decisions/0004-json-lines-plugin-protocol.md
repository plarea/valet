---
status: accepted
date: 2026-12-13
decision-makers: Valet maintainers
---

# Plugins are executables speaking JSON Lines over stdin/stdout

## Context and Problem Statement

Users must be able to add their own sources and actions (e.g. "list repos in
my GitHub org", "copy the SSH clone URL"). How should Valet communicate with
user-provided extensions?

## Decision Drivers

* Any language can be used to write a plugin
* Existing CLIs (`gh`, `jq`, shell scripts) should be usable with no glue code
* Results can stream in incrementally
* Plugins can be tested from a terminal, without Valet
* Valet stays small: no embedded language runtime required

## Considered Options

* Executables speaking JSON Lines over stdin/stdout
* Embedded scripting runtime (JavaScript or Lua) as the only extension mechanism
* Dynamic libraries (Rust/C ABI)
* Local HTTP/RPC servers

## Decision Outcome

Chosen option: "Executables speaking JSON Lines over stdin/stdout", because it
is language-agnostic, streams naturally, works with existing CLIs, and needs no
runtime inside Valet.

* A **source** prints one JSON item per line to stdout.
* An **action** receives the selected items as a JSON array on stdin; if it
  prints items, they are pushed as a new list (drill-down).
* Context is passed via `VALET_*` environment variables; errors via exit code
  and stderr.

The exact rules are specified in the `plugin-protocol` OpenSpec capability.

### Consequences

* Good, because a plugin can be a two-line shell script.
* Good, because plugins can be run and debugged directly in a terminal.
* Good, because SDKs (TypeScript, Lua) can be added later as thin helpers.
* Bad, because process spawn cost (a few ms) applies to every run; mitigated by
  caching and native built-ins.
* Bad, because the protocol becomes a public contract that must be versioned.

### Confirmation

* `VALET_PROTOCOL` carries the protocol version.
* Snapshot tests cover protocol parsing and error reporting.
* Cookbook examples are executed in CI against the protocol.

## Pros and Cons of the Options

### Executables speaking JSON Lines

* Good, because it works in every language, including plain shell.
* Good, because it composes with `jq`, `gh --json` and similar tools.
* Neutral, because long-lived plugins are not supported in v1.

### Embedded scripting runtime only

* Good, because calls are in-process and fast.
* Bad, because it forces one language and adds a large runtime to Valet.

### Dynamic libraries

* Good, because it is the fastest option.
* Bad, because ABI stability is hard, plugins can crash Valet, and authoring is difficult.

### Local HTTP/RPC servers

* Good, because it supports long-lived plugins.
* Bad, because each plugin must manage a server lifecycle; too heavy for simple cases.

## More Information

* Prior art: Alfred Script Filters, SwiftBar/xbar, rofi/dmenu.
* Related: [ADR-0005](0005-layered-configuration.md), [ADR-0006](0006-resolve-login-shell-environment.md).
