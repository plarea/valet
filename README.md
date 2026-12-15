# Valet

[![CI](https://github.com/plarea/valet/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/plarea/valet/actions/workflows/ci.yml)

A keyboard launcher for macOS, configured in plain text. Commands pair a
source of items (installed apps, clipboard history, browser tabs, or any
program that prints JSON lines) with actions; quicklinks turn `npm react`
into a search. Everything lives in `~/.config/valet/valet.toml`.

```sh
brew install --cask plarea/tap/valet
valet setup
```

- [Installing and permissions](docs/install.md)
- [Configuration](docs/reference/configuration.md) and the
  [cookbook](docs/cookbook.md)
- [All documentation](docs/README.md); [working on Valet](AGENTS.md)

MIT licensed.
