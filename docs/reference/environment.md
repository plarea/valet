# Plugin environment

Plugins run with the environment you have in your terminal, even though
Valet itself is started by macOS without your shell config. The rules are in
[`openspec/specs/environment`](../../openspec/specs/environment/spec.md) and
the reasoning in
[ADR-0006](../decisions/0006-resolve-login-shell-environment.md).

## How it is built

Later layers win:

1. **Your login shell.** Valet runs `$SHELL -l -i -c '…'` (default
   `/bin/zsh`; zsh gets `+m` so terminal job control cannot suspend the
   capture) and reads the environment it prints after a unique marker, so
   banners from `.zshrc` don't matter. If the shell fails, prints nothing or
   takes more than 3 seconds, Valet uses its own process environment instead
   and `valet doctor` says why. `PWD`, `OLDPWD`, `SHLVL` and `_` are dropped.
2. **Defaults** appended to `PATH` if missing: `/opt/homebrew/bin`,
   `/usr/local/bin`, `~/.local/bin`, `~/.cargo/bin`,
   `~/.config/valet/bin` and, when Valet runs from `Valet.app`, the app's
   `Contents/MacOS` (so plugins can run `valet` without Homebrew).
3. **`[env]`** in `valet.toml`. Values may use `$NAME`, `${NAME}`, `$$` (a
   literal `$`) and `~` at the start or after a `:`. Variables refer to the
   environment from steps 1–2, not to other `[env]` entries.

```toml
[env]
PATH = ["~/.local/share/mise/shims", "$PATH"]   # joined with ":"
GH_HOST = "github.com"
```

Programs are found only through this `PATH` or by an explicit path
(`~/bin/tool`, `/usr/local/bin/tool`); Valet never searches other
directories.

## Checking it

```sh
valet doctor          # shell status, PATH with origins, config problems, missing programs
valet doctor --json   # the same as one JSON object
```

A program is reported missing when it is the first element of an `exec` array,
has no `{{…}}` placeholders, and is not found on the resolved `PATH`.
