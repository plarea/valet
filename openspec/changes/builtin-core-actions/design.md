# Design

## Context

The engine calls built-ins through `valet_core::engine::Builtins`.
`valet-builtins` is the crate meant for them (`docs/design.md` §8).

## Goals / Non-Goals

**Goals:** open, copy, reveal on macOS, tested without touching the real
clipboard or browser.

**Non-Goals:** paste, the apps and clipboard sources, Linux.

## Decisions

### D1: System programs, not native APIs

`open` and `open -R` already handle URLs, files, apps and Finder reveal;
`pbcopy` writes the general pasteboard. Running them as argument arrays
needs no `unsafe` and no new dependency. Their paths are fields of the
provider so tests substitute recording scripts.

### D2: One value per run

The engine renders `with` once for the selected item. Without `with`, the
first item's id (title for copy) is used.

## Risks / Trade-offs

- A process per action costs a few milliseconds → negligible next to the
  launcher hiding.
