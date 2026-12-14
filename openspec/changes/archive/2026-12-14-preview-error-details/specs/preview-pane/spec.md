# Delta

## MODIFIED Requirements

### Requirement: Preview programs

A command MAY set `preview = { exec = [...], timeout = "<duration>" }`. Its `exec` templates SHALL be rendered against the selected item, as an action's are. When the pane is shown and the selected item's `preview` has no body and no `url`, the program SHALL run with `[item]` on stdin and the plugin environment, and its stdout SHALL be one JSON object read as the preview. The default timeout SHALL be 10 seconds.

#### Scenario: Program fills the pane

- **WHEN** command `repos` has `preview = { exec = ["readme-preview"] }` and item `valet` without `preview` is selected
- **THEN** `readme-preview` runs with `[{"id": "valet", …}]` on stdin and the pane shows the object it prints

#### Scenario: Inline preview wins

- **WHEN** the selected item has a `preview` object with a body or `url` and its command has a preview program
- **THEN** the program does not run and the pane shows the item's `preview`

#### Scenario: Item details with a program's body

- **WHEN** the selected item has `"preview": {"meta": [{"label": "Repository", "value": "plarea/valet"}]}`, its command has a preview program, and the program prints `{"markdown": "# valet"}`
- **THEN** the program runs and the pane shows the rendered Markdown with the details row `Repository: plarea/valet`

#### Scenario: Pushed frames use their command's program

- **WHEN** an action of command `repos` pushes a list and an item without `preview` is selected there
- **THEN** `repos`'s preview program runs for it

### Requirement: Preview states

The pane SHALL show a loading state naming the program while it runs; the preview when ready; "No preview" with the preview's `message`, or nothing more, when there is no body and no `url`; and on failure a warning with a summary such as `readme-preview exited with status 1`, the last stderr line, Retry (⌘R) and Open log, followed by the item's own `preview.meta` rows. A program's result without `meta` SHALL show the item's `preview.meta` rows.

#### Scenario: Program fails

- **WHEN** the preview program exits with status 1 and stderr `gh: Not Found (HTTP 404)`
- **THEN** the pane shows "Preview failed", `readme-preview exited with status 1`, `gh: Not Found (HTTP 404)`, Retry and Open log

#### Scenario: Details rows under a failure

- **WHEN** the selected item has `"preview": {"meta": [{"label": "Repository", "value": "plarea/eval-harness"}]}` and the preview program fails
- **THEN** the pane shows the failure and, under it, the details row `Repository: plarea/eval-harness`

#### Scenario: Retry a failed preview

- **WHEN** the selected item's preview failed, the list's source did not fail, and ⌘R is pressed
- **THEN** the preview program runs again for that item

#### Scenario: Item without preview in a previewing list

- **WHEN** a list's other items have previews, its command has no preview program, and an item without `preview` is selected
- **THEN** the pane shows "No preview"
