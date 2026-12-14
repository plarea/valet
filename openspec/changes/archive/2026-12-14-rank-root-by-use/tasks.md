# Tasks

## 1. Config

- [x] 1.1 `RootOrder { Use, Kind }` setting (`root_order`, default `use`), resolution, schema and a validation test

## 2. Ranking and learning

- [x] 2.1 `Frecency::learned(query, now)`: learned scores by entry id for a query (D2), with tests for exact, prefix and unrelated queries
- [x] 2.2 Record learned queries when an entry is chosen in root search with a query (Enter, Tab, keyed app actions), but not while typing a quicklink's term
- [x] 2.3 Merged root ranking with the D3 score; keep the `kind` ranking behind the setting

## 3. View

- [x] 3.1 Empty query: the `Frequently used` section (D4), then the remaining commands; with a query, one `Results` section; `kind` keeps the sections
- [x] 3.2 Engine tests: a learned prefix wins, a better match wins, frequently used ordering, a fresh install, and the `kind` setting

## 4. Docs

- [x] 4.1 configuration.md settings table, launcher.md (how root search orders results), and llms.txt; `just check`
