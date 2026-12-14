# Delta

## MODIFIED Requirements

### Requirement: Frontend checks

`just check` SHALL lint and check the formatting of the launcher frontend
with Biome, pinned in `mise.toml`, and `just fmt` SHALL format it. The
frontend SHALL have no package manager manifest. `just test` SHALL run the
frontend tests with Node's built-in test runner against the engine view
fixtures. The frontend's decisions SHALL live in modules that do not use the
DOM, so these tests need no browser.

#### Scenario: Unformatted CSS

- **WHEN** a frontend file is not formatted
- **THEN** `just fmt-check` fails and `just fmt` fixes it

#### Scenario: Unhandled preview kind

- **WHEN** the engine sends a preview kind that `ui/model.js` does not list
- **THEN** `just test` fails

#### Scenario: Missing test file

- **WHEN** the frontend test file is renamed without updating `just test`
- **THEN** `just test` fails instead of running no tests
