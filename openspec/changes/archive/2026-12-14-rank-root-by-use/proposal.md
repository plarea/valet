# Proposal

## Why

Root search already records every launch in `frecency.json`, but that record
barely affects the order. Results are in fixed sections (Commands, then
Quick links, then Applications), so an app used many times a day sits below
every matching command. Frecency is only a small tie-breaker, and Valet does
not learn what you pick for a given query. The user wants root search
ordered by use by default, as in Alfred and Raycast.

## What Changes

- With a query, root search shows **one list** of commands, quicklinks and
  apps, ranked together by match, frecency and learned choices. There are
  no per-kind sections; each row's subtitle still says what it is.
- **Learned queries:** choosing an item in root search with a query records
  that query for the item. Typing the same query, or the start of it, ranks
  that item strongly. For example, choosing Safari after typing `saf` makes
  `s` and `sa` favour Safari.
- With an **empty query**, a "Frequently used" section lists the most-used
  items of any kind (up to 8), followed by the remaining commands in config
  order.
- New setting `[settings] root_order`: `"use"` (the default) or `"kind"`,
  the previous sectioned order.

## Capabilities

### Modified Capabilities

- `engine`: root search rows, sections, and recording learned queries.
- `ranking`: learned queries and the root search score.
- `configuration`: the `root_order` setting.

## Impact

- `valet-core`: `ranking.rs`, `frecency.rs` (lookup of learned queries),
  `engine/session.rs` (`rank_root`, recording on choice) and
  `engine/view.rs` (root sections); config raw, resolve and schema.
- Docs: configuration and launcher references.
- `frecency.json` gains entries under `root?<query>`. The file format is
  unchanged, and older versions ignore the extra entries.
