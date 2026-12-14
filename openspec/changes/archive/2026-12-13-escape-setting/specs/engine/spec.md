## MODIFIED Requirements

### Requirement: Frames and navigation

Opening a command or running a push action SHALL push a frame with its own
query, selection and source state. With `[settings] escape = "back"`,
Escape SHALL clear a non-empty query, else pop the top frame, else close the
launcher; with `"close"`, Escape SHALL close the launcher. An open action
palette SHALL close first in both modes. Breadcrumbs SHALL list the command
name, then for each push the selected item's title and the pushed source's
name.

#### Scenario: Drill down and back

- **WHEN** in `Plarea repos` the item `valet` is selected and the `Pull
  requests` push action runs
- **THEN** the breadcrumbs are `Plarea repos`, `valet`, `Pull requests`
- **AND** Escape with an empty query returns to `Plarea repos` with its
  query and selection unchanged

#### Scenario: Escape closes

- **WHEN** `escape = "close"` and a command is open with a query typed
- **THEN** Escape closes the launcher
