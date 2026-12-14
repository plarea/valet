# Design

## Decisions

### D1: One merged list with a query

Commands, quicklinks and apps become candidates of a single ranking. The
indices stay as they are (commands, then quicklinks, then apps), so
`root_entry` and the actions are unchanged. Only the sort is shared. The
quicklink whose keyword is being typed (`npm react`) still goes first.

The view uses one section, `Results`. With `root_order = "kind"`, the
previous per-kind ranking and sections are kept.

### D2: Learned queries stored as frecency entries

Choosing an entry in root search with a non-empty query (Enter, Tab, or a
keyed action on an app) records a use of that entry's frecency id under the
namespace `root?<q>`. Here `<q>` is the query, trimmed and lowercased.
Nothing is recorded while a quicklink's search term is being typed.

Reusing `Frecency` gives decay, pruning and atomic saving for free. Lookup
scans the entries, which takes well under a millisecond for at most 5,000.

For the current query `q`, an entry's learned score is the sum, over
recorded queries `r`, of:
- the full value when `r == q`;
- half the value when `r` starts with `q`, as when typing `s` after having
  chosen with `saf`.

A shorter recorded query does not count: typing more makes the query more
specific. Without this rule, one choice of `Clipboard history` after typing
`c` kept it above Clock for `clo`, although `clo` spells Clock (match scores
76 and 63).

### D3: Score

Root score = match score + 8 · ln(1 + frecency) + 20 · ln(1 + learned).

Match scores are 16 per character plus word-start and run bonuses: one
letter at a word start scores about 28, and `saf` about 76. With these
weights, one exact learned choice (+14) breaks ties between similar matches,
and three (+28) beat a single-letter match on a never-used item. A much
better match still wins over a weak learned one. Non-matching items are
never shown.

### D4: Empty query

A "Frequently used" section lists entries of any kind with root frecency
above 0.1, highest first, up to 8. The threshold keeps one use from months
ago off the list. A "Commands" section follows with the remaining commands
in config order, so commands are still always reachable. Apps that are not
frequently used are not shown, as before. The count in the status bar is
the number of commands.

## Risks / Trade-offs

- Rows move as usage changes, so muscle memory based on position can break.
  The `kind` setting restores the fixed order.
- Learned queries make `frecency.json` larger. It stays bounded by the
  existing 5,000-entry cap.
