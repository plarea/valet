# Tasks

## 1. Ranking

- [x] 1.1 `matcher`: scoring and character positions, with tests
- [x] 1.2 `frecency`: decay, record, atomic save and load, pruning, with tests
- [x] 1.3 `ranking`: order with and without a query, frecency bonus, 10,000-item timing test

## 2. Sources

- [x] 2.1 `run_source_raw` and `Send` run futures
- [x] 2.2 `mapping`: parse raw JSON values and render item mappings
- [x] 2.3 `cache`: keys, read, write, freshness
- [x] 2.4 Data and cache directory locations

## 3. Session

- [x] 3.1 Frames, root list, keyword and Tab shortcuts, selection, Escape
- [x] 3.2 Actions: Enter, key chords, palette, rendering, results
- [x] 3.3 Source events and states, generations, debounce for query sources
- [x] 3.4 View snapshot

## 4. Driver

- [x] 4.1 Execute effects: exec sources (streaming and mapped), actions, cache
- [x] 4.2 `Builtins` trait and `NoBuiltins`
- [x] 4.3 Integration tests with scripts

## 5. CLI

- [x] 5.1 `valet run` (text, `--json`, `--select`/`--action`, `--dry-run`)
- [x] 5.2 `valet list commands|sources|actions [--json]`
- [x] 5.3 CLI tests

## 6. Docs

- [x] 6.1 `docs/reference/cli.md` and links
