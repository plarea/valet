# Design

## Decisions

### D1: Docs are the repository's Markdown, embedded

`valet docs <topic>` prints `docs/reference/<topic>.md` as embedded at build
time, so the binary's docs match its version and work offline. The
`builtins` topic is generated from `valet_core::builtins::CATALOG` and
`default_actions`, so it cannot drift from the code.

### D2: llms.txt is generated and checked

`valet docs all` concatenates every topic under a short header. The committed
`docs/llms.txt` is compared with it in a test; `just docs-gen` rewrites it.
This keeps one source (the Markdown) and one check.

### D3: Init never overwrites the user's config

`valet.toml` is written only when absent. `AGENTS.md` and `schema.json` are
Valet's files and are written when absent or with `--force`. The starter
config starts with `#:schema ./schema.json` so TOML editors validate it.
A test loads the starter config and requires no problems.

### D4: First launch

`AppState::start` calls `init` when the config directory is missing, before
loading the config, and logs what it wrote.
