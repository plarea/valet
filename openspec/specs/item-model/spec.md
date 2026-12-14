# item-model Specification

## Purpose

Defines the item, the structured value that every Valet source produces and
every action receives, and how a stream of JSON Lines from a source becomes
items, directives and diagnostics.

## Requirements

### Requirement: Item fields

An item SHALL be a JSON object with a required non-empty string `id` and a required non-empty string `title`, and optional `subtitle` (string), `keywords` (array of strings), `icon` (object), `preview` (object) and `data` (any JSON value).

#### Scenario: Minimal item

- **WHEN** a line contains `{"id": "a", "title": "Alpha"}`
- **THEN** it is accepted as an item with id `a`, title `Alpha` and no optional fields

#### Scenario: Full item

- **WHEN** a line contains an item with every field set, e.g. `{"id": "https://github.com/plarea/valet", "title": "valet", "subtitle": "Keyboard launcher", "keywords": ["launcher", "rust"], "icon": {"symbol": "folder"}, "preview": {"markdown": "# valet"}, "data": {"sshUrl": "git@github.com:plarea/valet.git"}}`
- **THEN** it is accepted and every field keeps its value

### Requirement: Missing or invalid required fields

A line whose `id` or `title` is missing, not a string, or empty after trimming whitespace SHALL be rejected as an invalid item, and the error SHALL name the field and say what was expected.

#### Scenario: Missing id

- **WHEN** a line contains `{"title": "Alpha"}`
- **THEN** the line is rejected with an error naming the field `id`, stating that a non-empty string is required, and suggesting a stable identifier such as a URL or path

#### Scenario: Numeric id

- **WHEN** a line contains `{"id": 42, "title": "Alpha"}`
- **THEN** the line is rejected with an error that `id` must be a string, not a number

#### Scenario: Blank title

- **WHEN** a line contains `{"id": "a", "title": "  "}`
- **THEN** the line is rejected with an error that `title` must not be empty

### Requirement: Null optional fields

An optional field whose value is JSON `null` SHALL be treated as absent, so that tools such as `jq` that emit `null` for missing values produce valid items.

#### Scenario: Null subtitle

- **WHEN** a line contains `{"id": "a", "title": "Alpha", "subtitle": null}`
- **THEN** it is accepted as an item with no subtitle and no diagnostic

### Requirement: Optional field types

An optional field that is present and not `null` but has the wrong type SHALL make the line an invalid item, with an error naming the field, the expected type and the type found.

#### Scenario: Keywords not an array

- **WHEN** a line contains `{"id": "a", "title": "Alpha", "keywords": "x"}`
- **THEN** the line is rejected with an error that `keywords` must be an array of strings, not a string

#### Scenario: Non-string keyword

- **WHEN** a line contains `{"id": "a", "title": "Alpha", "keywords": ["x", 1]}`
- **THEN** the line is rejected with an error naming `keywords[1]`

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

### Requirement: Opaque data and preview

The `data` value and the `preview` object SHALL be kept exactly as given and SHALL NOT be interpreted by the item model. The preview pane (`preview-pane` spec) reads `preview` when it shows an item.

#### Scenario: Nested data survives

- **WHEN** an item has `"data": {"url": "u", "tags": [1, {"x": null}]}`
- **THEN** serializing the item produces a `data` value equal to the input

### Requirement: Unknown fields

A top-level field that is not part of the item model SHALL NOT make the item invalid. It SHALL be dropped and reported as a warning that names the field and, when it is close to a known field name, suggests that name.

#### Scenario: Misspelled field

- **WHEN** a line contains `{"id": "a", "title": "Alpha", "subtitel": "x"}`
- **THEN** the item is accepted without a subtitle, and a warning on that line says `subtitel` is unknown and suggests `subtitle`

### Requirement: JSON Lines parsing

Source output SHALL be read as UTF-8 text, one JSON value per line, with lines ending in LF or CRLF. Each line SHALL produce exactly one outcome: an item, a directive, an invalid line or nothing (blank line), and each item SHALL be available as soon as its line is complete.

#### Scenario: Items stream in order

- **WHEN** a source writes three valid item lines, pausing between them
- **THEN** each item is produced as soon as its line ends, in the order written

#### Scenario: Blank lines

- **WHEN** the output contains empty lines or lines with only whitespace
- **THEN** they produce no item and no diagnostic

#### Scenario: CRLF line endings

- **WHEN** a valid item line ends with `\r\n`
- **THEN** it is accepted exactly as if it ended with `\n`

#### Scenario: Last line without newline

- **WHEN** the output ends with a valid item line that has no trailing newline
- **THEN** that item is produced when the output ends

### Requirement: Invalid lines are skipped and reported

A line that is not valid JSON, not a JSON object, not valid UTF-8, longer than 1 MiB, or an invalid item SHALL be skipped and reported with its 1-based line number and an error message. Parsing SHALL continue with the next line.

#### Scenario: Malformed JSON in the middle

- **WHEN** line 2 of three lines is `{"id": "b", "title":`
- **THEN** the items on lines 1 and 3 are produced, and line 2 is reported as invalid JSON with line number 2

#### Scenario: JSON that is not an object

- **WHEN** a line contains `["a", "b"]`
- **THEN** it is reported as invalid with an error that each line must be a JSON object

#### Scenario: Oversized line

- **WHEN** a line is longer than 1 MiB
- **THEN** it is reported as too long with its line number, without being held in memory whole, and the next line is parsed normally

### Requirement: Duplicate ids

Within one run of a source, an item whose `id` was already produced SHALL be skipped and reported as a warning with its line number and the line of the first occurrence.

#### Scenario: Repeated id

- **WHEN** lines 1 and 4 both contain items with id `a`
- **THEN** only the item from line 1 is produced, and line 4 gets a warning that id `a` duplicates line 1

### Requirement: Directive lines

A line that is a JSON object with a `"$valet"` key SHALL be classified as a directive, not an item. A directive whose `"$valet"` value is a non-empty string SHALL be passed on unchanged with its line number; any other `"$valet"` value SHALL make the line invalid.

#### Scenario: Notify directive

- **WHEN** a line contains `{"$valet": "notify", "message": "Copied"}`
- **THEN** it produces a directive named `notify` that keeps the whole object, and no item or diagnostic

#### Scenario: Invalid directive name

- **WHEN** a line contains `{"$valet": 1}`
- **THEN** the line is reported as invalid with an error that `$valet` must be a non-empty string

### Requirement: Item serialization

An item SHALL serialize to a JSON object using the field names above, omitting absent optional fields. Parsing that JSON SHALL give back an equal item. A list of items SHALL serialize to a JSON array of those objects, in order.

#### Scenario: Round trip

- **WHEN** a valid item is serialized and the result is parsed again
- **THEN** the parsed item is equal to the original

#### Scenario: Absent fields are omitted

- **WHEN** an item with only `id` and `title` is serialized
- **THEN** the output has exactly the keys `id` and `title`, with no `null` values

#### Scenario: Action input

- **WHEN** two selected items are serialized as a list
- **THEN** the output is a JSON array with both item objects in selection order
