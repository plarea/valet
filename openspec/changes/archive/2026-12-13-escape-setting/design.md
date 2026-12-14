# Design

## Decisions

### D1: The palette still closes first

The palette is an overlay on the list; Escape dismissing it is expected in
both modes and losing the launcher to a stray Escape there would surprise.

### D2: Close resets as hiding does

Closing already resets the session to the root list (the app resets when
the panel hides), so close mode only emits `Close`; the next open starts at
root with an empty query.
