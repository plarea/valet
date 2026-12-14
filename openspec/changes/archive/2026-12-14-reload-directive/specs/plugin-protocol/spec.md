# Delta

## MODIFIED Requirements

### Requirement: Action result

A successful action's stdout SHALL be parsed with the same rules as a source's. If it produced at least one item, the result SHALL be to push those items as a new list. Otherwise, if it produced a `reload` directive, the result SHALL be to reload (see Reload directive). Otherwise, if it produced a `stay` directive, the result SHALL be to stay open. Otherwise the result SHALL be to close the launcher.

#### Scenario: Silent action closes

- **WHEN** an action prints nothing and exits 0
- **THEN** the result is to close

#### Scenario: Action pushes a list

- **WHEN** an action prints two item lines and exits 0
- **THEN** the result is to push a list of those two items

#### Scenario: Action stays open

- **WHEN** an action prints `{"$valet": "stay"}` and exits 0
- **THEN** the result is to stay open

### Requirement: Directives

Protocol version 1 SHALL define four directives: `notify` with a non-empty string `message` (sources and actions), `set-query` with a string `query` (actions only), `stay` (actions only) and `reload` (actions only). A directive with missing or invalid fields SHALL be reported as an error and ignored. An unknown directive, or one not allowed in that kind of run, SHALL be reported as a warning and ignored.

#### Scenario: Notification from an action

- **WHEN** an action prints `{"$valet": "notify", "message": "Copied"}`
- **THEN** the result carries the notification `Copied` and closes

#### Scenario: Unknown directive

- **WHEN** a source prints `{"$valet": "confetti"}`
- **THEN** a warning names the unknown directive `confetti` and the run continues

#### Scenario: Notify without a message

- **WHEN** an action prints `{"$valet": "notify"}`
- **THEN** an error on that line says `message` must be a non-empty string, and no notification is shown

#### Scenario: Reload from a source

- **WHEN** a source prints `{"$valet": "reload"}`
- **THEN** a warning says `reload` is allowed only in actions, and the line is ignored

## ADDED Requirements

### Requirement: Reload directive

When an action's result is to reload, the launcher SHALL stay open and re-run the current list's source with the current query, after applying any `set-query`. When the current list has no source, such as items pushed by an action, it SHALL only stay open. When the action also printed items, `reload` SHALL be ignored with a warning.

#### Scenario: Action reloads the list

- **WHEN** the query is `rust` in a list from source `tabs`, and an action prints `{"$valet": "reload"}` and exits 0
- **THEN** the launcher stays open and `tabs` runs again with the query `rust`

#### Scenario: Items win over reload

- **WHEN** an action prints one item line and `{"$valet": "reload"}`
- **THEN** the item is pushed as a new list, and a warning says `reload` was ignored

#### Scenario: Reload on a pushed list

- **WHEN** an action run from a list of pushed items prints `{"$valet": "reload"}`
- **THEN** the launcher stays open showing the same items
