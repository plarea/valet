# Delta

## MODIFIED Requirements

### Requirement: Icon forms

An icon SHALL be an object with exactly one of: `path` (a file path), `app` (an application bundle identifier or path), `symbol` (the name of one of Valet's icons, listed in the items reference) or `emoji` (a string). Any other icon object SHALL make the line an invalid item. A `symbol` that names no Valet icon SHALL still be accepted.

#### Scenario: Symbol icon

- **WHEN** an item has `"icon": {"symbol": "folder"}`
- **THEN** it is accepted with a symbol icon named `folder`

#### Scenario: Unknown symbol in an item

- **WHEN** an item has `"icon": {"symbol": "doc.on.clipboard"}`
- **THEN** it is accepted with a symbol icon named `doc.on.clipboard`

#### Scenario: Ambiguous icon

- **WHEN** an item has `"icon": {"path": "/a.png", "emoji": "x"}`
- **THEN** the line is rejected with an error that an icon must have exactly one of `path`, `app`, `symbol` or `emoji`
