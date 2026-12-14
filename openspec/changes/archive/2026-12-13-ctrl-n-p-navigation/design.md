# Design

## Decisions

### D1: Handled in the frontend like the arrows

`main.js` already maps `up` and `down` to a `move` input before looking for
a bound action; `ctrl+n` and `ctrl+p` join those cases. The engine needs no
change, and the palette moves the same way because it uses the same input.
Not configurable: a fixed navigation key is predictable and matches other
launchers; an action bound to ⌃N or ⌃P is shadowed, as one bound to ↓ is.
