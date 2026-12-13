---
status: accepted
date: 2026-12-13
decision-makers: Valet maintainers
---

# Use OpenSpec for spec-driven development

## Context and Problem Statement

Valet's behavior (plugin protocol, configuration semantics, CLI output) must be
precise enough for users, plugin authors and AI agents to rely on. Much of the
code will be written with AI agents. How do we agree on what to build before
building it, and keep that agreement true as the code changes?

## Decision Drivers

* Behavior is agreed and reviewed before code is written
* Specs stay current as the system changes, instead of drifting
* Works well with AI coding agents
* The maintainer's company is adopting OpenSpec

## Considered Options

* OpenSpec
* Free-form design docs plus issues
* No upfront specification

## Decision Outcome

Chosen option: "OpenSpec", because it makes every change an explicit,
reviewable update to living specs, and it is designed for agent workflows.

### Consequences

* Good, because `openspec/specs/` is always the current description of behavior.
* Good, because each change has a proposal, spec deltas, design and tasks that
  can be reviewed before implementation.
* Bad, because small changes carry some process overhead.

### Confirmation

* Every feature or behavior change has an `openspec/changes/<name>/` entry.
* `openspec validate --all` runs in `just check` and CI.
* Changes are archived after implementation so specs reflect reality.

## Pros and Cons of the Options

### OpenSpec

* Good, because specs and changes have a fixed, validated structure.
* Good, because agents have skills for each step (explore, propose, apply, archive).
* Neutral, because it is new to the maintainer; part of the goal is learning it.

### Free-form design docs plus issues

* Good, because it is flexible.
* Bad, because docs drift from the code with no mechanism to keep them current.

### No upfront specification

* Good, because it is fastest at first.
* Bad, because protocol and config behavior would be defined by accident.

## More Information

* Division of responsibilities: OpenSpec records **what** the system does;
  MADR ADRs ([ADR-0001](0001-use-madr-for-architecture-decisions.md)) record
  **why** a technical option was chosen. A change's `design.md` links to any
  ADR it creates or relies on.
* OpenSpec: <https://github.com/Fission-AI/OpenSpec>
