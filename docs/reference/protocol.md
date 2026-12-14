# Plugin protocol

A Valet **source** or **action** is any executable. Valet talks to it only
through its arguments, environment variables, stdin, stdout, stderr and exit
status. This page is the reference for protocol version 1; the exact rules
are in [`openspec/specs/plugin-protocol`](../../openspec/specs/plugin-protocol/spec.md).
Items themselves are described in [Items](items.md).

## Finding the program

The first element of `exec` is the program:

- A name such as `plarea-repos` is looked up in the `PATH` of Valet's
  resolved environment, which includes `~/.config/valet/bin`.
- Anything containing `/` is a path; `~/` is expanded to your home directory.

Arguments are passed as they are. There is no shell: `$HOME`, `*`, `|` and
`;` reach the program literally. To use shell features, run a script.

## Environment

The plugin sees Valet's resolved environment (`valet doctor` shows it) plus:

| Variable | Meaning |
| --- | --- |
| `VALET_PROTOCOL` | `1` |
| `VALET_COMMAND` | The id of the command being run |
| `VALET_ARGS` | The command's arguments as a JSON object, `{}` if none |
| `VALET_QUERY` | The current query, when there is one |
| `VALET_CACHE_DIR` | A directory the plugin may use for its own cache |

## Sources

A source prints items to stdout, one JSON object per line. Each line is
shown as soon as it is printed, so print items as you find them. Exit with
status 0 when done.

```sh
#!/bin/sh
gh repo list plarea --json name,url,sshUrl,description \
  | jq -c '.[] | {id: .url, title: .name, subtitle: .description, data: .}'
```

## Actions

An action receives the selected items as a JSON array on stdin (one item for
a single selection). What it prints decides what happens next:

| Output | Result |
| --- | --- |
| Nothing | The launcher closes |
| One or more items | They are shown as a new list (drill-down); Esc goes back |
| `{"$valet": "reload"}` and no items | The launcher stays open and runs the list's source again, with the same query (for example after deleting the selected item) |
| `{"$valet": "stay"}` and no items | The launcher stays open |

Items win over `reload`, which is then ignored with a warning. On a list
that has no source, such as one an action pushed, `reload` only keeps the
launcher open.

```sh
#!/bin/sh
jq -r '.[0].data.sshUrl' | pbcopy
echo '{"$valet": "notify", "message": "Copied clone URL"}'
```

An action does not have to read stdin.

## Directives

Lines with a `"$valet"` key are instructions to Valet rather than items:

| Directive | Fields | Allowed in |
| --- | --- | --- |
| `notify` | `message`: non-empty string | sources and actions |
| `set-query` | `query`: string | actions |
| `stay` | none | actions |
| `reload` | none | actions |

A malformed directive is reported as an error and ignored. An unknown one, or
one not allowed in that kind of plugin, is reported as a warning and ignored.

## Errors, timeouts and cancellation

- **Exit status:** anything other than 0 is an error. Valet shows the end of
  stderr (the last 16 KiB are kept). Items printed before the failure are
  still shown.
- **stderr** is never parsed; use it for diagnostics.
- **Timeouts:** 10 seconds for sources and 30 seconds for actions by default.
- **Cancellation:** when a run times out or is no longer needed (for example
  the query changed), Valet kills the plugin's whole process group with
  `SIGKILL`, including any processes it started. Do not rely on cleanup code
  running. A process that starts a new session (`setsid`) escapes this.
- **First run on macOS:** macOS may scan a newly created executable before
  it first runs, which can take a moment.
