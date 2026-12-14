# Tasks

## 1. Ranking

- [ ] 1.1 `matcher`: scoring and character positions, with tests
- [ ] 1.2 `frecency`: decay, record, atomic save and load, pruning, with tests
- [ ] 1.3 `ranking`: order with and without a query, frecency bonus, 10,000-item timing test

## 2. Sources

- [ ] 2.1 `run_source_raw` and `Send` run futures
- [ ] 2.2 `mapping`: parse raw JSON values and render item mappings
- [ ] 2.3 `cache`: keys, read, write, freshness
- [ ] 2.4 Data and cache directory locations

## 3. Session

- [ ] 3.1 Frames, root list, keyword and Tab shortcuts, selection, Escape
- [ ] 3.2 Actions: Enter, key chords, palette, rendering, results
- [ ] 3.3 Source events and states, generations, debounce for query sources
- [ ] 3.4 View snapshot

## 4. Driver

- [ ] 4.1 Execute effects: exec sources (streaming and mapped), actions, cache
- [ ] 4.2 `Builtins` trait and `NoBuiltins`
- [ ] 4.3 Integration tests with scripts

## 5. CLI

- [ ] 5.1 `valet run` (text, `--json`, `--select`/`--action`, `--dry-run`)
- [ ] 5.2 `valet list commands|sources|actions [--json]`
- [ ] 5.3 CLI tests

## 6. Docs

- [ ] 6.1 `docs/reference/cli.md` and links
