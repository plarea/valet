# Delta

## ADDED Requirements

### Requirement: Symbol and path icons

A row whose icon is a `symbol` naming one of Valet's icons SHALL show that icon. A row whose `symbol` names no Valet icon, or that has no icon, SHALL show its default icon: the built-in's icon for built-in commands, otherwise the command icon. A row with a `path` icon SHALL show the file icon.

#### Scenario: Known symbol

- **WHEN** a command has `icon = { symbol = "repo" }`
- **THEN** its row shows the repo icon

#### Scenario: Unknown symbol from a plugin

- **WHEN** a plugin item has `"icon": {"symbol": "doc.on.clipboard"}`
- **THEN** its row shows the command icon
