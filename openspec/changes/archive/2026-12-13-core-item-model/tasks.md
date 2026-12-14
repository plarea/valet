# Tasks

## 1. Dependencies

- [x] 1.1 Add `serde` (with `derive`) and `serde_json` to `[workspace.dependencies]` and to `valet-core`, with a comment stating why; verify `just lint` passes (`cargo deny`, `cargo machete`, `check-core-deps.sh`)

## 2. Item types and serialization

- [x] 2.1 Add `ItemId`, `Icon`, `Item` and `Directive` in a `valet-core` `item` module with rustdoc on every public item; verify `cargo doc -p valet-core` builds without warnings
- [x] 2.2 Implement `Serialize` for `Item` and lists of items, omitting absent fields; verify unit tests for the "Absent fields are omitted" and "Action input" scenarios pass

## 3. Validation

- [x] 3.1 Implement the error and warning types (`LineError`, `Warning`, kind enums) with `Display` and `std::error::Error`; verify a unit test that renders a message with line, field and hint
- [x] 3.2 Implement validation from `serde_json::Value` for required fields, `null` handling, optional field types and icon forms; verify one unit test per scenario of the "Item fields", "Missing or invalid required fields", "Null optional fields", "Optional field types" and "Icon forms" requirements
- [x] 3.3 Implement unknown-field warnings with edit-distance suggestions and opaque `data`/`preview`; verify the "Misspelled field" and "Nested data survives" scenario tests
- [x] 3.4 Verify round trip: a test that serializes and re-parses every valid fixture item and checks equality ("Round trip" scenario)

## 4. JSON Lines parsing

- [x] 4.1 Implement `LineParser` (line numbers, blank lines, CRLF, UTF-8 errors, non-object lines, directive detection, duplicate ids); verify the "Blank lines", "CRLF line endings", "JSON that is not an object", "Repeated id", "Notify directive" and "Invalid directive name" scenario tests
- [x] 4.2 Implement the `JsonLines<R: BufRead>` iterator with the 1 MiB line limit read in pieces; verify the "Items stream in order", "Last line without newline", "Malformed JSON in the middle" and "Oversized line" scenario tests (streaming tested with a reader that yields one line per read)
- [x] 4.3 Add fixture files under `crates/valet-core/tests/fixtures/items/` with expected outcomes and an integration test that runs them; verify `just test` passes

## 5. Documentation

- [x] 5.1 Write `docs/reference/items.md` (fields, icon forms, `null` handling, errors vs warnings, directive lines, `jq` example) and link it from `docs/design.md` §3.1 and `docs/README.md`; verify `just docs` passes
- [x] 5.2 Run `just check` and verify it passes

## Workflow follow-up

- Archive the change after review; the `item-model` spec is then created in `openspec/specs/`.
- Next change: `plugin-protocol`, which builds the async adapter on `LineParser` and defines directives.
