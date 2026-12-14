# Design

## Context

ADR-0006 chose capturing the login shell environment plus defaults plus config
overrides. The protocol (ADR-0009, tokio) already runs processes in their own
group and kills the group on timeout; `Invocation.env` is a complete
environment that replaces the inherited one.

## Goals / Non-Goals

**Goals:** a pure, well-tested resolution function; a small async capture
function; provenance for `doctor`.

**Non-Goals:** caching the captured environment across launches; watching
shell config files; permission checks (later, in the platform crate).

## Decisions

### D1: Pure resolution, separate capture

`environment::resolve(Inputs) -> Resolved` takes the base environment, its
origin, the home directory, the config directory and `[env]`, and does no I/O.
`environment::capture_login_shell(shell, timeout)` is the only I/O. Tests cover
precedence, expansion and provenance without spawning shells.

### D2: `env -0` after a marker

The command is `printf '%s' <marker>; exec /usr/bin/env -0`. The marker is
alphanumeric, so it is interpolated into the script rather than passed as
`$1`, which fish doesn't have. NUL separation keeps multi-line values intact;
the marker skips banners from `.zshrc`. `-i` makes shells read their
interactive config, where most people set `PATH`. stdin is `/dev/null` so a
prompt can't block.

Alternative considered: parsing `env` with newlines; breaks on multi-line
values.

### D3: Process group and timeout

The shell runs in its own process group; on timeout the group gets SIGKILL,
as in the protocol, so background jobs started by shell config don't linger.

### D4: Provenance model

`Origin` is `Shell | Process | Default | Config`. Variables map to
`(value, Origin)`. `PATH` entries are recomputed after `[env]`: an entry
present before keeps its earlier origin, a new one is `Config`.

### D5: Shell-session variables

`PWD`, `OLDPWD`, `SHLVL` and `_` describe the capture shell, not the user's
intent, and are dropped. Plugins get `cwd` from the invocation.

## Risks / Trade-offs

- Interactive shells can be slow (heavy `.zshrc`) → 3 s timeout and fallback;
  `doctor` explains what happened.
- Some shells (`fish`) don't support every flag combination → `-l -i -c` is
  supported by zsh, bash and fish.
