//! Regression test for capturing an interactive shell from a terminal.
//!
//! `script(1)` gives the helper a controlling terminal. Without zsh's `+m`
//! flag, the capture shell is a background process group on that terminal
//! and stops on job control instead of printing its environment.

#![cfg(target_os = "macos")]

use std::env;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use valet_core::environment::capture_login_shell;

const HELPER: &str = "VALET_TEST_TERMINAL_CAPTURE_HELPER";

#[test]
fn zsh_capture_does_not_stop_on_a_controlling_terminal() {
    let helper_id = env::current_exe().unwrap().to_string_lossy().into_owned();
    if env::var(HELPER).ok().as_deref() == Some(helper_id.as_str()) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let captured = runtime
            .block_on(capture_login_shell(
                Path::new("/bin/zsh"),
                Duration::from_secs(5),
            ))
            .expect("zsh was stopped by terminal job control");
        assert!(captured.contains_key("PATH"));
        return;
    }

    let output = Command::new("/usr/bin/script")
        .args(["-q", "/dev/null"])
        .arg(env::current_exe().unwrap())
        .env(HELPER, &helper_id)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "terminal capture helper failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
