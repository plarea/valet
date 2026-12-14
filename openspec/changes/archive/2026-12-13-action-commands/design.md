# Design

## Decisions

### D1: `source` becomes optional; the action is the command's only action

`Command.source` is `Option<Source>`; an action command has `source: None`
and `actions` holding its one action (bound to Enter). Code that lists or
checks actions keeps working; code that starts sources checks for `None`.

### D2: Runs with an empty context

There is no item, so templates see `{}`: `{{data.x}}` fails as any missing
value does, and the failure shows as a notice. Plain values (`with = "5m"`)
and `{{env}}`-free argv work. `push` is rejected at validation because a
pushed list has no item to title its breadcrumb.

### D3: The launcher stays on the root list

The action's frame is the root; `reload` has nothing to rerun there, so a
`clipboard.clear` notice ("Cleared 3 entries from the last 5 minutes") stays
visible until the next keystroke. Actions that return `close` close.
