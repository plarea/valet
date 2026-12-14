# Proposal

## Why

The docs said `symbol` icons are SF Symbols (`doc.on.clipboard`), but the
launcher draws only its own line icons. Any other name silently falls back
to a default. A config with `icon = { symbol = "github" }` validated and then
showed the wrong icon. The icon names lived only in the frontend, so the core
could not check them.

## What Changes

- `symbol` means one of Valet's icon names. The list lives in `valet-core`
  (`item::SYMBOLS`), and a test keeps it identical to the frontend's icons.
- `valet validate` rejects an unknown icon name on a command or quicklink,
  with a did-you-mean hint.
- Plugin items stay lenient: an unknown name is accepted and drawn as the
  default icon, since rejecting the line would hide the whole row for a
  cosmetic typo.
- Docs: the items reference lists the icon names and says that `path` icons
  currently show a file icon. The configuration example uses `clipboard`.

## Capabilities

### Modified Capabilities

- `item-model`: what `symbol` names.
- `configuration`: icon names are checked.
- `launcher-ui`: how symbol and path icons are drawn (current behavior,
  now specified).

## Impact

- `valet-core`: `item.rs`, `config/raw.rs`, `config/resolve.rs`, tests.
- Docs: `reference/items.md`, `reference/configuration.md`.
- Breaking for configs with unknown icon names, which were drawn wrongly
  before.
