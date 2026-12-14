# Proposal

## Why

Every part of Valet passes **items** between stages: sources print them, the
engine ranks them, the launcher shows them, actions receive them. Nothing
else in Milestone 1 (plugin protocol, configuration, engine) can be built or
tested until the item format and its parsing rules are fixed. The user chose
to build the engine before implementing the launcher design, so this is the
first change after `bootstrap-workspace`.

The launcher design (the "Native — core flow" screens of the Valet launcher
design canvas, see [ADR-0008](../../../docs/decisions/0008-launcher-ui-toolkit.md))
shows what a row needs from an item: an icon, a title, a subtitle, and match
highlighting that the engine adds later. Keyword pills, hotkeys and section
headers on that canvas belong to commands and configuration, not to items.

## What Changes

- Add the item model to `valet-core` (`docs/design.md` §3.1): required `id`
  and `title`; optional `subtitle`, `keywords`, `icon`, `preview` (reserved,
  carried but not interpreted) and `data` (arbitrary JSON for actions).
- Define validation: which values are accepted, which make an item invalid,
  and which only produce warnings, each with an actionable message.
- Parse JSON Lines source output one line at a time, so results can stream:
  valid items are produced as their lines complete, invalid lines are
  reported with their line number and skipped, blank lines are ignored.
- Recognize reserved directive lines (objects with a `"$valet"` key) and pass
  them on unparsed; their meaning is specified later in `plugin-protocol`.
- Serialize items, and lists of items (the stdin of an action), back to JSON
  without losing anything, including `data` and `preview`.
- Document the item format for plugin authors and agents in
  `docs/reference/items.md`.

No UI, process execution, ranking or configuration is part of this change.

## Capabilities

### New Capabilities

- `item-model`: the structure of an item, its validation rules, its JSON
  form, and how a stream of JSON Lines is turned into items, directives and
  diagnostics.

### Modified Capabilities

None.

## Impact

- **Code:** new modules in `crates/valet-core`; no other crate changes.
- **Dependencies:** `serde` and `serde_json` in `valet-core` (JSON is the
  plugin protocol, ADR-0004). Both are MIT/Apache-2.0 and platform-independent,
  so `cargo deny` and `scripts/check-core-deps.sh` keep passing.
- **Docs:** new `docs/reference/items.md`; `docs/design.md` §3.1 links to it.
- **Later changes:** `plugin-protocol` consumes the line parser and defines
  directives; `engine-and-ranking` wraps items with match ranges and scores
  without changing them; `launcher-ui` renders them.
