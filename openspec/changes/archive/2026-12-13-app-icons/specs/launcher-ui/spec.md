## ADDED Requirements

### Requirement: App icons

A row whose item has an `app` icon (a path or bundle identifier) SHALL show that application's icon as macOS renders it, loaded only for rows that are displayed. When the application cannot be found, the row SHALL show the generic application glyph.

#### Scenario: Root search for an app

- **WHEN** the user types `calc` and Calculator is listed under Applications
- **THEN** its row shows Calculator's icon

#### Scenario: Missing app

- **WHEN** an item's icon is `{ app = "com.example.missing" }`
- **THEN** its row shows the generic application glyph
