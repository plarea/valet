---
status: accepted
date: 2026-12-13
decision-makers: Valet maintainers
---

# Implement fuzzy matching in valet-core

## Context and Problem Statement

The launcher filters every list as the user types and highlights the matched
characters of each title (`docs/design.md` §3.6, the canvas's typing and
results screens). It must filter 10,000 items without visible lag
(ADR-0008). Which fuzzy matcher should rank and highlight items?

## Decision Drivers

* Character (not byte) match positions for highlighting non-ASCII titles
* Deterministic scores that tests can pin down
* Licenses allowed by `cargo deny` (MIT/Apache-2.0 family)
* Maintenance and dependency weight

## Considered Options

* Our own matcher: a small Smith–Waterman-style scorer in `valet-core`
* `fuzzy-matcher` (skim's algorithm, MIT)
* `nucleo-matcher` (helix's matcher, MPL-2.0)

## Decision Outcome

Chosen option: "Our own matcher", because the requirements are small and
specific (short titles, case-insensitive subsequence matching, bonuses for word
starts and runs, character positions), it adds no dependency, and its scoring
can be tuned and tested together with frecency.

### Consequences

* Good, because scores and highlights are fully under test and stable across
  dependency updates.
* Good, because no new dependency or license exception.
* Bad, because we maintain about 200 lines of matching code; if quality or
  speed falls short, `fuzzy-matcher` can replace it behind the same function.

### Confirmation

* Unit tests cover word-start, consecutive and prefix bonuses, case folding
  and non-ASCII positions.
* A test ranks 10,000 items within the launcher's frame budget.

## Pros and Cons of the Options

### Our own matcher

* Good, because no dependency; exact control over positions and scores.
* Bad, because it is code to maintain.

### `fuzzy-matcher`

* Good, because proven in skim.
* Bad, because the last release was in 2020 and it pulls in `thread_local`.

### `nucleo-matcher`

* Good, because it is the fastest and best-ranked option.
* Bad, because MPL-2.0 needs a `cargo deny` exception, and its API is built
  around its own UTF-32 string types.
