# Design

This follows
[ADR-0013](../../../docs/decisions/0013-primitives-over-built-in-features.md):
it closes a protocol gap rather than adding a built-in.

## Decisions

### D1: A directive, not a new exit code or setting

Results from actions are already expressed as directives (`stay`,
`set-query`, `notify`), and directives already degrade safely: older
versions warn and ignore unknown ones. An action-level setting in TOML
would be fixed per action. A directive lets one script decide at run time,
for example reloading only when the close actually succeeded.

### D2: Reuse the engine's reload path

The engine already reloads the top frame when a built-in action's outcome
has `reload` set (`clipboard.clear` uses this). The exec action report gets
the same flag, and the engine treats both the same way. A reload re-runs the
source with the current query and keeps the selection index clamped to the
new list.

### D3: Precedence and frames without a source

If an action prints items, they are pushed and `reload` is ignored with a
warning: two lists cannot both be shown. Otherwise `reload` implies staying
open. If the current frame is not a source list, such as items an action
pushed earlier, there is nothing to re-run, so the launcher stays open
unchanged. `set-query` and `notify` apply as before. `set-query` takes
effect before the reload, so a query source re-runs with the new query.

## Risks / Trade-offs

- A script may print `reload` before it has finished its side effect. The
  reload starts only after the action process exits, so this cannot happen.
