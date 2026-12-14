# Items

Everything Valet passes between a source, the launcher and an action is an
**item**: a JSON object. A source prints one item per line (JSON Lines); an
action receives the selected items as a JSON array on stdin. This page is the
reference for that format. The exact rules are specified in
[`openspec/specs/item-model`](../../openspec/specs/item-model/spec.md).

## Fields

| Field | Type | Required | Meaning |
| --- | --- | --- | --- |
| `id` | non-empty string | yes | Stable identifier within the source, e.g. a URL or path. Keeps the selection stable, deduplicates results, and keys frecency. |
| `title` | non-empty string | yes | Shown and searched. |
| `subtitle` | string | no | Shown next to the title and searched. |
| `keywords` | array of strings | no | Searched but not shown. |
| `icon` | object | no | See [Icons](#icons). |
| `preview` | object | no | What the details pane shows for the item; see [Previews](#previews). |
| `data` | any JSON | no | Passed to actions unchanged, e.g. `{"url": "…", "sshUrl": "…"}`. |

A minimal item:

```json
{"id": "https://github.com/plarea/valet", "title": "valet"}
```

### `null` means absent

An optional field set to `null` is treated as if it were missing. This keeps
`jq` output valid when an input value is missing:

```sh
gh repo list plarea --json name,url,sshUrl,description \
  | jq -c '.[] | {id: .url, title: .name, subtitle: .description, data: .}'
```

`id` and `title` cannot be `null`.

## Icons

An icon is an object with exactly one of these keys, whose value is a
non-empty string:

| Key | Example | Shows |
| --- | --- | --- |
| `path` | `{"path": "/path/to/icon.png"}` | A file. The launcher shows a generic file icon for now, not the image |
| `app` | `{"app": "com.apple.Safari"}` | An app's icon, by bundle identifier or path |
| `symbol` | `{"symbol": "folder"}` | One of Valet's icons, listed below |
| `emoji` | `{"emoji": "🎉"}` | An emoji or short text |

Valet's icons are `app`, `apps`, `chevron`, `clipboard`, `clock`, `command`,
`eye-off`, `file`, `folder`, `globe`, `pr`, `reload`, `repo`, `search`,
`spinner`, `tabs` and `warning`. In the configuration, any other `symbol` is
a validation error. In a plugin's items it is accepted, and the row shows its
default icon.

## Previews

When a list has previews, the launcher widens and shows the selected item's
`preview` beside the results. Every field is optional:

| Field | Type | Shows |
| --- | --- | --- |
| `markdown` | string | Rendered Markdown. Raw HTML is shown as text, links as their text, images as their alt text |
| `text` | string | Plain text in a monospace font |
| `image` | string | A local image: an absolute path to a PNG, JPEG, GIF, WebP or SVG file under 20 MB |
| `url` | string | A header with the item's icon, title and this URL |
| `meta` | array of `{"label": …, "value": …}` | Details rows, in order, under the preview |
| `message` | string | The line under "No preview" when there is nothing else to show |

One body is shown, preferring `image`, then `markdown`, then `text`. A field
of the wrong type is ignored, so one bad field never hides the rest. Remote
images are not loaded.

```json
{"id": "https://github.com/plarea/valet", "title": "valet", "preview": {"markdown": "# valet\n\nA launcher.", "meta": [{"label": "Branch", "value": "main"}]}}
```

A preview that is slow to compute can come from a command's preview program
instead; see the [plugin protocol](protocol.md#preview-programs).

## Errors and warnings

Valet never stops reading because of one bad line. Each line is handled on
its own:

| Line | Result |
| --- | --- |
| Empty or only whitespace | Ignored |
| Valid item | Shown |
| Item with an unknown field | Shown without that field; **warning** (with a suggestion for typos such as `subtitel`) |
| Item whose `id` appeared earlier in the same run | Skipped; **warning** naming the first line |
| Not UTF-8, not JSON, not an object, or longer than 1 MiB | Skipped; **error** |
| Missing or empty `id`/`title`, or a field of the wrong type | Skipped; **error** naming the field, e.g. `` `keywords[1]` must be a string, not a number `` |

Errors and warnings carry the line number. The launcher skips bad lines
silently; `valet run` and `valet doctor` print them, so test sources there.

## Directive lines

A line whose object has a `"$valet"` key is a **directive** for Valet, not an
item, e.g. `{"$valet": "notify", "message": "Copied"}`. The value of
`"$valet"` must be a non-empty string. The available directives are defined
by the plugin protocol.

## Line format

- UTF-8, one JSON object per line, lines ending in `\n` or `\r\n`.
- Print compact JSON (`jq -c`); a pretty-printed object spans several lines
  and is rejected.
- Results appear as each line is printed, so print items as soon as they are
  known.

## Examples

The parser's test fixtures are runnable examples:
[`crates/valet-core/tests/fixtures/items/`](../../crates/valet-core/tests/fixtures/items/).
