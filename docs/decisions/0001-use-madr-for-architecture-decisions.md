---
status: accepted
date: 2026-12-13
decision-makers: Valet maintainers
---

# Use MADR for architecture decision records

## Context and Problem Statement

Valet will accumulate technical decisions (language, protocol, configuration
format, UI toolkit, tooling) that future contributors — human and AI — need to
understand without re-deriving them. How should we record these decisions?

## Decision Drivers

* Plain text, versioned with the code
* A consistent structure that agents can read and write reliably
* Captures alternatives and trade-offs, not just the outcome
* Complements OpenSpec, which describes behavior rather than rationale

## Considered Options

* MADR 4 (Markdown Architectural Decision Records)
* Nygard-style ADRs
* No formal records; rationale in PR descriptions and OpenSpec designs only

## Decision Outcome

Chosen option: "MADR 4", because its structure (drivers, options, pros and
cons, confirmation) records trade-offs explicitly, and it is plain Markdown.

### Consequences

* Good, because decisions and their alternatives are discoverable in one place.
* Good, because the fixed structure is easy for agents to follow.
* Bad, because writing an ADR adds some overhead to each significant decision.

### Confirmation

* ADRs live in `docs/decisions/` and are named `NNNN-title-with-dashes.md`.
* New ADRs start from [`adr-template.md`](adr-template.md).
* [`README.md`](README.md) in this directory indexes every ADR and its status.
* Markdown lint and link checks in `just check` cover this directory.

## Pros and Cons of the Options

### MADR 4

* Good, because it records drivers, options and consequences explicitly.
* Good, because the YAML front matter makes status machine-readable.
* Neutral, because most sections are optional, so ADRs can stay short.

### Nygard-style ADRs

* Good, because they are very short.
* Bad, because considered options and their trade-offs are not structured.

### No formal records

* Good, because there is no overhead.
* Bad, because rationale gets scattered across PRs and lost over time.

## More Information

* MADR: <https://adr.github.io/madr/>
* How ADRs relate to OpenSpec: [ADR-0002](0002-use-openspec-for-spec-driven-development.md)
