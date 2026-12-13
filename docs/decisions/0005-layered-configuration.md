---
status: accepted
date: 2026-12-13
decision-makers: Valet maintainers
---

# Layered configuration: protocol, declarative TOML, optional SDKs

## Context and Problem Statement

All configuration must be plain text. Simple wiring (hotkeys, keywords, which
source feeds which action) should need no code, while advanced users need
real logic. Should configuration be declarative, code, or both?

## Decision Drivers

* Plain text, versionable, diffable
* Simple things need no programming
* Complex things are possible
* Easy for AI agents to edit and validate
* No mandatory embedded language runtime

## Considered Options

* Layered: protocol + declarative TOML + optional SDKs
* Configuration entirely in TypeScript (or Lua) code
* Declarative only (YAML or TOML), no escape hatch

## Decision Outcome

Chosen option: "Layered", because it covers simple cases declaratively, keeps
any-language extensibility through the protocol ([ADR-0004](0004-json-lines-plugin-protocol.md)),
and defers any embedded runtime until it is needed.

1. **Protocol**: anything that speaks JSON Lines is a plugin.
2. **TOML** (`~/.config/valet/valet.toml`, plus `commands/*.toml`): settings,
   environment, commands, actions, reusable sources. Validated by a published
   JSON Schema.
3. **Optional SDKs** (later): libraries that make writing protocol plugins
   convenient. Never required.

### Consequences

* Good, because most workflows are a few lines of TOML.
* Good, because the JSON Schema gives editors and agents validation and docs.
* Bad, because complex logic lives in separate scripts rather than inline.
* Bad, because TOML gets awkward for deeply nested structures; mitigated by
  keeping the model flat (commands, sources, actions).

### Confirmation

* `valet validate` and `valet schema` exist, and the schema is snapshot-tested.
* Every cookbook recipe is validated in CI.

## Pros and Cons of the Options

### Layered

* Good, because it is simple by default and powerful when needed.
* Neutral, because there are two places to look (TOML and scripts).

### Configuration entirely in code

* Good, because conditionals, reuse and API calls are built in.
* Bad, because it requires embedding a runtime and ties plugins to one language.
* Bad, because it lands very close to existing tools such as Script Kit.

### Declarative only

* Good, because it is the simplest to validate.
* Bad, because there is no escape hatch for real logic.
