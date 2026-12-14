## MODIFIED Requirements

### Requirement: Keyboard

Typing SHALL set the query. ↑ and ↓, and ⌃P and ⌃N, SHALL move the
selection up and down, Enter SHALL run the Enter action, Tab SHALL open the
selected command with the query, Escape SHALL go back as the engine
defines, ⌘K SHALL toggle the palette, ⌘R SHALL retry the source, and any
other chord with ⌘, ⌃ or ⌥ SHALL run the action bound to it. In the
palette, typing SHALL filter actions and Enter SHALL run the selected one.

#### Scenario: Action key chord

- **WHEN** a repository is selected and ⌘C is pressed
- **THEN** the action bound to `cmd+c` runs

#### Scenario: Control-N and Control-P

- **WHEN** the first of three rows is selected and ⌃N is pressed twice, then ⌃P once
- **THEN** the second row is selected
