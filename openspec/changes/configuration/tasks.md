# Tasks

## 1. Setup

- [ ] 1.1 Add `toml` and `schemars` to `valet-core` and `clap` to `valet-cli` with stated reasons; verify `just lint` passes

## 2. Value types

- [ ] 2.1 Move edit-distance suggestions into a shared module; verify item tests still pass
- [ ] 2.2 Implement `Template` parsing and rendering; verify the "Item field in an argument", "Missing field" and "Malformed template" scenario tests
- [ ] 2.3 Implement `KeyChord` and `Duration` parsing; verify the "Valid values" and "Invalid key chord" scenario tests
- [ ] 2.4 Add the built-in catalog; verify a test that names are unique and prefixed correctly

## 3. Loading and validation

- [ ] 3.1 Implement config location and raw file types with schema derives; verify "Default location on macOS", "XDG override" and "First run" tests
- [ ] 3.2 Implement loading of `valet.toml` and `commands/*.toml` with span-to-line conversion; verify "Merged command", "Settings in a command file", "Unknown field" and "PATH as an array" tests
- [ ] 3.3 Implement semantic validation and the resolved `Config`; verify the command, source, action and "Several problems" scenario tests
- [ ] 3.4 Verify the "Schema covers commands" scenario with a test on the generated schema

## 4. CLI

- [ ] 4.1 Add `clap` argument parsing and `valet validate [--json] [--config]`; verify CLI tests for "Valid config", "Invalid config" and "JSON output for an agent"
- [ ] 4.2 Add `valet schema`; verify the "Print schema" CLI test

## 5. Documentation

- [ ] 5.1 Write `docs/reference/configuration.md` with a complete example, link it from `docs/design.md` §5 and `docs/README.md`, and add a test that validates the example; verify `just check` passes

## Workflow follow-up

- Archive the change and commit.
