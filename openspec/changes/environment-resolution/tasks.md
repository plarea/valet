# Tasks

## 1. Resolution

- [ ] 1.1 `environment` module: `Origin`, `Resolved`, `Inputs`, `resolve`
- [ ] 1.2 `[env]` expansion of `$NAME`, `${NAME}`, `$$` and `~`
- [ ] 1.3 Default `PATH` directories and `PATH` provenance
- [ ] 1.4 Tests for precedence, expansion, defaults and provenance

## 2. Capture

- [ ] 2.1 `capture_login_shell` with marker, `env -0`, timeout and process group kill
- [ ] 2.2 Marker parsing tests (banner, multi-line values, no marker)
- [ ] 2.3 Capture tests with a fake shell script (success, timeout, non-zero exit)

## 3. CLI

- [ ] 3.1 `valet doctor` text output and exit codes
- [ ] 3.2 `valet doctor --json`
- [ ] 3.3 CLI tests using a fake `SHELL`

## 4. Docs

- [ ] 4.1 `docs/reference/environment.md` and links from `docs/README.md` and design §6
