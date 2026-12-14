# Tasks

## 1. Bundle

- [x] 1.1 ADR-0012; pin `tauri-cli` and the Intel target; version 0.1.0
- [x] 1.2 `tauri.conf.json` bundle settings, `Info.plist`, `Entitlements.plist`, CLI as external binary; `scripts/bundle.sh` and `just bundle`
- [x] 1.3 Build the bundle locally and check identifier, plist keys, signature and the embedded CLI

## 2. App status

- [x] 2.1 `valet-core::status` (schema, read, write, freshness) with tests; `launch_at_login` setting
- [x] 2.2 `valet-platform::login_item` (`SMAppService.mainApp`); app writes status every 2 s and applies the login item setting
- [x] 2.3 Welcome notice on first launch

## 3. CLI

- [x] 3.1 `valet setup` with tests for the non-interactive report
- [x] 3.2 App status in `valet doctor`

## 4. Release

- [x] 4.1 `scripts/release.sh`, cask template, release workflow
- [x] 4.2 `docs/install.md`, CLI and configuration reference, starter config, `llms.txt`
