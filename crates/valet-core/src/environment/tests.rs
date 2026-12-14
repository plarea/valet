//! Scenario tests for the `environment` spec.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tempfile::TempDir;

use super::*;

fn env(pairs: &[(&str, &str)]) -> Env {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

fn dirs(resolved: &Resolved) -> Vec<(&str, Origin)> {
    resolved
        .path
        .iter()
        .map(|entry| (entry.dir.as_str(), entry.origin))
        .collect()
}

fn resolve_with(base: Env, origin: Origin, config_env: &[(&str, &str)]) -> Resolved {
    let config_env: BTreeMap<String, String> = env(config_env).into_iter().collect();
    resolve(&Inputs {
        base,
        base_origin: origin,
        config_dir: Some(Path::new("/Users/ada/.config/valet")),
        config_env: &config_env,
        bundle_bin: None,
    })
}

#[test]
fn bundled_cli_is_a_default_after_the_config_bin() {
    let exe = Path::new("/Applications/Valet.app/Contents/MacOS/valet-app");
    let bin = bundle_bin(exe).unwrap();
    assert_eq!(bin, Path::new("/Applications/Valet.app/Contents/MacOS"));
    assert_eq!(bundle_bin(Path::new("/opt/homebrew/bin/valet")), None);
    assert_eq!(bundle_bin(Path::new("/x/target/debug/valet")), None);

    let config_env = BTreeMap::new();
    let resolved = resolve(&Inputs {
        base: env(&[("HOME", "/Users/ada"), ("PATH", "/usr/bin")]),
        base_origin: Origin::Shell,
        config_dir: Some(Path::new("/Users/ada/.config/valet")),
        config_env: &config_env,
        bundle_bin: Some(&bin),
    });
    let last = resolved.path.last().unwrap();
    assert_eq!(last.dir, "/Applications/Valet.app/Contents/MacOS");
    assert_eq!(last.origin, Origin::Default);
    let config_bin = resolved
        .path
        .iter()
        .position(|entry| entry.dir == "/Users/ada/.config/valet/bin")
        .unwrap();
    assert_eq!(config_bin, resolved.path.len() - 2);
}

const DEFAULTS: [(&str, Origin); 5] = [
    ("/opt/homebrew/bin", Origin::Default),
    ("/usr/local/bin", Origin::Default),
    ("/Users/ada/.local/bin", Origin::Default),
    ("/Users/ada/.cargo/bin", Origin::Default),
    ("/Users/ada/.config/valet/bin", Origin::Default),
];

#[test]
fn config_overrides_the_shell() {
    let resolved = resolve_with(
        env(&[("HOME", "/Users/ada"), ("GH_HOST", "github.com")]),
        Origin::Shell,
        &[("GH_HOST", "ghe.example.com")],
    );
    assert_eq!(
        resolved.vars["GH_HOST"],
        Var {
            value: "ghe.example.com".into(),
            origin: Origin::Config
        }
    );
    assert_eq!(resolved.env()["GH_HOST"], "ghe.example.com");
    assert_eq!(resolved.vars["HOME"].origin, Origin::Shell);
}

#[test]
fn minimal_launchd_path() {
    let resolved = resolve_with(
        env(&[("HOME", "/Users/ada"), ("PATH", "/usr/bin:/bin")]),
        Origin::Process,
        &[],
    );
    let mut expected = vec![("/usr/bin", Origin::Process), ("/bin", Origin::Process)];
    expected.extend(DEFAULTS);
    assert_eq!(dirs(&resolved), expected);
    assert_eq!(
        resolved.vars["PATH"].value,
        "/usr/bin:/bin:/opt/homebrew/bin:/usr/local/bin:/Users/ada/.local/bin:/Users/ada/.cargo/bin:/Users/ada/.config/valet/bin"
    );
}

#[test]
fn no_duplicates() {
    let resolved = resolve_with(
        env(&[
            ("HOME", "/Users/ada"),
            ("PATH", "/opt/homebrew/bin:/usr/bin"),
        ]),
        Origin::Shell,
        &[],
    );
    let found: Vec<_> = dirs(&resolved)
        .into_iter()
        .filter(|(dir, _)| *dir == "/opt/homebrew/bin")
        .collect();
    assert_eq!(found, [("/opt/homebrew/bin", Origin::Shell)]);
    assert_eq!(resolved.path[0].dir, "/opt/homebrew/bin");
}

#[test]
fn prepending_to_path() {
    let resolved = resolve_with(
        env(&[("HOME", "/Users/ada"), ("PATH", "/usr/bin")]),
        Origin::Shell,
        &[("PATH", "~/.local/share/mise/shims:$PATH")],
    );
    let mut expected = vec![
        ("/Users/ada/.local/share/mise/shims", Origin::Config),
        ("/usr/bin", Origin::Shell),
    ];
    expected.extend(DEFAULTS);
    assert_eq!(dirs(&resolved), expected);
    assert_eq!(resolved.vars["PATH"].origin, Origin::Config);
    assert!(
        resolved.vars["PATH"]
            .value
            .starts_with("/Users/ada/.local/share/mise/shims:/usr/bin:")
    );
}

#[test]
fn shell_session_variables_are_dropped() {
    let resolved = resolve_with(
        env(&[
            ("PWD", "/"),
            ("OLDPWD", "/"),
            ("SHLVL", "2"),
            ("_", "/usr/bin/env"),
            ("A", "1"),
        ]),
        Origin::Shell,
        &[],
    );
    let names: Vec<_> = resolved.vars.keys().map(String::as_str).collect();
    assert_eq!(names, ["A", "PATH"]);
}

#[test]
fn no_home_skips_tilde_defaults() {
    let resolved = resolve_with(env(&[]), Origin::Process, &[]);
    let found: Vec<_> = dirs(&resolved).into_iter().map(|(dir, _)| dir).collect();
    assert_eq!(
        found,
        [
            "/opt/homebrew/bin",
            "/usr/local/bin",
            "/Users/ada/.config/valet/bin"
        ]
    );
    assert_eq!(resolved.vars["PATH"].origin, Origin::Default);
}

#[test]
fn zsh_capture_disables_terminal_job_control() {
    assert_eq!(
        capture::shell_args(Path::new("/bin/zsh"), "env"),
        ["-l", "-i", "+m", "-c", "env"]
    );
}

#[test]
fn other_shells_keep_portable_capture_flags() {
    assert_eq!(
        capture::shell_args(Path::new("/usr/local/bin/fish"), "env"),
        ["-l", "-i", "-c", "env"]
    );
}

#[test]
fn banner_before_the_marker() {
    let out = b"Welcome!\nMARKA=1\0B=two\nlines\0junk\0=x\0";
    let env = parse_capture(out, "MARK").unwrap();
    assert_eq!(env.len(), 2);
    assert_eq!(env["A"], "1");
    assert_eq!(env["B"], "two\nlines");
    assert_eq!(parse_capture(b"no marker here", "MARK"), None);
}

/// A fake shell: a script that runs `body` and then the `-c` script Valet
/// passes, so tests don't depend on the user's real shell config.
fn fake_shell(dir: &TempDir, body: &str) -> PathBuf {
    let path = dir.path().join("fake-shell");
    fs::write(
        &path,
        format!("#!/bin/sh\n{body}\nexec /bin/sh -c \"$4\"\n"),
    )
    .unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

// macOS can take over a second to first-exec a new script, so successful
// captures get a generous timeout.
const GENEROUS: Duration = Duration::from_secs(20);

#[tokio::test]
async fn capture_reads_the_environment_after_a_banner() {
    let dir = TempDir::new().unwrap();
    let shell = fake_shell(
        &dir,
        "echo 'Welcome!'\nexport MULTI='a\nb'\nexport FROM_RC=yes",
    );
    let env = capture_login_shell(&shell, GENEROUS).await.unwrap();
    assert_eq!(env["FROM_RC"], "yes");
    assert_eq!(env["MULTI"], "a\nb");
}

#[tokio::test]
async fn capture_non_zero_exit() {
    let dir = TempDir::new().unwrap();
    let shell = fake_shell(&dir, "echo 'zshrc: boom' >&2\nexit 3");
    let err = capture_login_shell(&shell, GENEROUS).await.unwrap_err();
    assert!(
        matches!(&err, CaptureError::Failed { code: Some(3), stderr } if stderr.contains("boom")),
        "{err:?}"
    );
    assert_eq!(err.to_string(), "the shell exited with code 3: zshrc: boom");
}

#[tokio::test]
async fn capture_missing_marker() {
    let dir = TempDir::new().unwrap();
    let shell = fake_shell(&dir, "echo nothing useful\nexit 0");
    let err = capture_login_shell(&shell, GENEROUS).await.unwrap_err();
    assert!(matches!(err, CaptureError::NoMarker), "{err:?}");
}

#[tokio::test]
async fn capture_missing_shell() {
    let err = capture_login_shell(Path::new("/nonexistent/shell"), GENEROUS)
        .await
        .unwrap_err();
    assert!(matches!(err, CaptureError::Spawn(_)), "{err:?}");
}

#[tokio::test]
async fn slow_shell() {
    let dir = TempDir::new().unwrap();
    let pid_file = dir.path().join("pid");
    let shell = fake_shell(
        &dir,
        &format!("sleep 30 &\necho $! > '{}'\nwait", pid_file.display()),
    );
    let err = capture_login_shell(&shell, Duration::from_millis(1500))
        .await
        .unwrap_err();
    assert!(matches!(err, CaptureError::Timeout(_)), "{err:?}");
    // The background `sleep` was in the shell's process group and is gone.
    if let Ok(pid) = fs::read_to_string(&pid_file) {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let alive = std::process::Command::new("kill")
            .args(["-0", pid.trim()])
            .status()
            .unwrap()
            .success();
        assert!(!alive, "sleep {pid} is still running");
    }
}

#[tokio::test]
async fn base_falls_back_to_the_process_environment() {
    let process = env(&[("SHELL", "/nonexistent/shell"), ("PATH", "/usr/bin")]);
    let base = base(process.clone()).await;
    assert_eq!(base.origin, Origin::Process);
    assert_eq!(base.env, process);
    assert_eq!(base.shell, "/nonexistent/shell");
    assert!(base.error.is_some());
}
