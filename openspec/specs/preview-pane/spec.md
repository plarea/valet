# preview-pane Specification

## Purpose

The details pane beside the results: what a preview contains, where it comes from (an item's `preview` object or a command's preview program), its loading, empty and error states, the split layout, and the toggle.

## Requirements

### Requirement: Preview content

An item's `preview` object SHALL be read for the optional fields `markdown`, `text` and `image` (body), `url` (a header with the item's icon, title and URL), `meta` (an ordered array of `{label, value}` rows) and `message` (text for an empty preview). One body SHALL be shown, preferring `image`, then `markdown`, then `text`. A field of the wrong type, or a `meta` entry without a string label and value, SHALL be ignored.

#### Scenario: Markdown with details

- **WHEN** the selected item has `"preview": {"markdown": "# valet", "meta": [{"label": "Branch", "value": "main"}]}`
- **THEN** the pane shows the rendered heading and one details row `Branch: main`

#### Scenario: Wrong types are ignored

- **WHEN** the selected item has `"preview": {"markdown": 3, "text": "hello", "meta": [{"label": "x"}]}`
- **THEN** the pane shows `hello` as text and no details rows

#### Scenario: Header only

- **WHEN** the selected item has `"preview": {"url": "https://example.com/a"}`
- **THEN** the pane shows the item's icon and title above `https://example.com/a`

### Requirement: Safe Markdown

Markdown SHALL be rendered to HTML with raw HTML escaped, links reduced to their text and images reduced to their alt text, so the HTML holds only formatting elements.

#### Scenario: Raw HTML is escaped

- **WHEN** a preview's Markdown is `<script>x</script> [docs](https://example.com) ![logo](a.png)`
- **THEN** the HTML contains `&lt;script&gt;`, the text `docs` without an `<a>` element, and `logo` without an `<img>` element

### Requirement: Local preview images

A preview `image` SHALL be an absolute path to a local PNG, JPEG, GIF, WebP or SVG file. The launcher SHALL serve it to the pane only if it is such a file and smaller than 20 MB, and SHALL NOT load remote images.

#### Scenario: Not an image

- **WHEN** a preview's `image` is `/etc/hosts`
- **THEN** the image is not served and the pane shows no image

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

### Requirement: Preview runs follow the selection

A preview run SHALL start 100 ms after the selection settles on an item. Moving to another item SHALL cancel a run that has not finished. Results, including failures, SHALL be kept per frame and item id while the frame is open, so returning to an item does not run the program again.

#### Scenario: Scrolling past items

- **WHEN** the selection moves over three items within 100 ms and stops on the third
- **THEN** the program runs once, for the third item

#### Scenario: Returning to an item

- **WHEN** an item's preview was shown, another item is selected, then the first item again
- **THEN** the cached preview is shown without running the program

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

### Requirement: Split layout

When the pane is shown the panel SHALL be 960 points wide, with the results in a 380-point column whose rows put the title above the subtitle, and the pane filling the rest. A list SHALL show the pane only if its command has a preview program or one of its items has a `preview`, or, while it loads, if the command's items had a `preview` earlier since the launcher started; other lists and root search SHALL keep the 720-point single column.

#### Scenario: List without previews

- **WHEN** a command's source prints items without `preview` and the command has no preview program
- **THEN** the panel stays 720 points wide with no pane and no Preview button

#### Scenario: Opened by hotkey

- **WHEN** a command with a preview program, or whose items showed previews before since the launcher started, is opened by its hotkey
- **THEN** the panel appears at 960 points wide without first showing at 720

#### Scenario: First open of inline previews

- **WHEN** a command without a preview program is opened for the first time since the launcher started and its items have `preview`
- **THEN** the panel widens to 960 points when the first such item arrives

### Requirement: Preview toggle and setting

⌘Y and the footer's Preview button SHALL show and hide the pane in lists that can preview; the button SHALL appear highlighted while the pane is shown. `[settings] preview` (boolean, default `true`) SHALL set whether the pane starts shown; the toggle SHALL last until the configuration is reloaded.

#### Scenario: Hide the pane

- **WHEN** the pane is shown and ⌘Y is pressed
- **THEN** the pane hides, the panel returns to 720 points wide and no preview program runs

#### Scenario: Off by default

- **WHEN** `[settings] preview = false` and a list that can preview opens
- **THEN** the pane is hidden and the Preview button is shown, not highlighted
