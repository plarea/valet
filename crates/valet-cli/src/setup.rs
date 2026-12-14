//! `valet setup`: a step-by-step check of installation and permissions,
//! offering to fix what it can (macos-distribution design D6).

use std::io::{self, BufRead, IsTerminal, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use valet_core::config::{self, Config, KeyChord};
use valet_core::engine::unix_now;
use valet_core::status::{self, AppStatus};

/// The app's bundle identifier.
pub const BUNDLE_ID: &str = "com.plarea.valet";

const ACCESSIBILITY_PANE: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
const LOGIN_ITEMS_PANE: &str = "x-apple.systempreferences:com.apple.LoginItems-Settings.extension";

/// How setup talks to the user.
struct Setup {
    /// Offers are made (on a terminal, or accepted with `--yes`).
    offers: bool,
    /// Offers are accepted without asking.
    yes: bool,
    /// Prompts can be answered.
    terminal: bool,
    config_dir: PathBuf,
    /// Where the app may have written its status.
    status_dirs: Vec<PathBuf>,
}

/// Runs setup; returns whether every checked step passed.
pub fn run(config_dir: &Path, yes: bool) -> bool {
    let terminal = io::stdin().is_terminal() && io::stdout().is_terminal();
    let setup = Setup {
        offers: terminal || yes,
        yes,
        terminal,
        config_dir: config_dir.to_path_buf(),
        status_dirs: config::status_dirs(),
    };
    setup.run()
}

impl Setup {
    fn run(&self) -> bool {
        println!("Valet setup\n");
        let mut ok = true;

        let app = self.app_path();
        if let Some(path) = &app {
            pass(&format!("Valet.app is installed at {}", path.display()));
        } else {
            ok = false;
            fail(
                "Valet.app is not installed",
                &[
                    "Install it with Homebrew: brew install --cask plarea/tap/valet",
                    "or download the DMG from https://github.com/plarea/valet/releases",
                    "and drag Valet to Applications.",
                ],
            );
        }

        let mut running = self.status();
        if running.is_none() {
            fail(
                "Valet is not running",
                &["Start it from Applications, or run: open -b com.plarea.valet"],
            );
            if app.is_some() && self.offer("Start Valet now?") {
                let _ = Command::new("open").args(["-b", BUNDLE_ID]).status();
                running = self.wait_for(Duration::from_secs(15), |_| true);
                if running.is_some() {
                    pass("Valet is running");
                }
            }
        } else {
            pass("Valet is running");
        }
        ok &= running.is_some();

        ok &= self.config_step();
        if let Some(app_config) = running
            .as_ref()
            .and_then(|status| status.config_dir.as_ref())
            && !same_dir(app_config, &self.config_dir)
        {
            ok = false;
            fail(
                &format!("Valet reads its config from {}", app_config.display()),
                &[
                    &format!("but this command uses {}.", self.config_dir.display()),
                    "Valet started from Finder or at login does not see your shell's XDG_CONFIG_HOME;",
                    "use the default ~/.config/valet, or pass --config to match.",
                ],
            );
        }
        let config = config::load(&self.config_dir).ok();

        ok &= self.accessibility_step(&mut running);

        note(
            "Automation (browser tabs)",
            &[
                "macOS asks the first time a plugin such as browser-tabs controls a browser; click OK.",
                "To change it later: System Settings › Privacy & Security › Automation › Valet.",
            ],
        );

        ok &= self.login_step(running.as_ref(), config.as_ref());

        let hotkey = config.as_ref().map_or_else(
            || Config::empty(PathBuf::new()).hotkey,
            |c| c.hotkey.clone(),
        );
        note(
            "Try it",
            &[&format!(
                "Press {} ({hotkey}) to open Valet. Change it with [settings] hotkey in {}.",
                symbols(&hotkey),
                self.config_dir.join("valet.toml").display()
            )],
        );

        println!();
        if ok {
            println!("Valet is ready.");
        } else {
            println!("Some steps need attention; run `valet setup` again when done.");
        }
        ok
    }

    fn config_step(&self) -> bool {
        if self.config_dir.join("valet.toml").exists() {
            pass(&format!("Config at {}", self.config_dir.display()));
            return true;
        }
        fail(
            &format!("No config at {}", self.config_dir.display()),
            &["Create one with: valet init (Valet also creates it on first launch)."],
        );
        if self.offer("Create the config now?") {
            match valet_core::init::init(&self.config_dir, false) {
                Ok(_) => {
                    pass(&format!("Created {}", self.config_dir.display()));
                    return true;
                }
                Err(err) => eprintln!("    couldn’t create it: {err}"),
            }
        }
        false
    }

    fn accessibility_step(&self, running: &mut Option<AppStatus>) -> bool {
        let Some(current) = running.as_ref() else {
            unknown("Accessibility: unknown until Valet is running");
            return false;
        };
        if current.accessibility {
            pass("Accessibility is on (paste into other apps)");
            return true;
        }
        let path = current
            .app_path
            .as_ref()
            .map_or_else(|| "Valet".to_owned(), |path| path.display().to_string());
        fail(
            "Accessibility is off",
            &[
                "Valet needs it to paste clipboard entries into the app you were using.",
                "Open System Settings › Privacy & Security › Accessibility and turn on Valet.",
                &format!("If Valet is not listed, click +, choose {path}, then turn it on."),
            ],
        );
        while self.offer("Open Accessibility settings?") {
            let _ = Command::new("open").arg(ACCESSIBILITY_PANE).status();
            self.pause("Turn on Valet, then press Enter.");
            *running = self.wait_for(Duration::from_secs(5), |status| status.accessibility);
            if running.as_ref().is_some_and(|status| status.accessibility) {
                pass("Accessibility is on");
                return true;
            }
            println!("    Still off.");
            if !self.terminal {
                break;
            }
        }
        false
    }

    fn login_step(&self, running: Option<&AppStatus>, config: Option<&Config>) -> bool {
        let wanted = config.is_none_or(|config| config.launch_at_login);
        let Some(current) = running else {
            unknown("Launch at login: unknown until Valet is running");
            return false;
        };
        match (current.launch_at_login, wanted) {
            (Some(true), _) => {
                pass("Valet starts when you log in");
                true
            }
            (Some(false), false) => {
                note(
                    "Launch at login is off",
                    &["Set [settings] launch_at_login = true in valet.toml to turn it on."],
                );
                true
            }
            (Some(false), true) => {
                fail(
                    "Valet is not a login item",
                    &[
                        "It may be turned off in System Settings › General › Login Items.",
                        "Turn Valet on there, or set [settings] launch_at_login = false.",
                    ],
                );
                if self.offer("Open Login Items settings?") {
                    let _ = Command::new("open").arg(LOGIN_ITEMS_PANE).status();
                }
                false
            }
            (None, _) => {
                note(
                    "Launch at login",
                    &["Valet is not running from Valet.app, so it is not a login item."],
                );
                true
            }
        }
    }

    /// Where Valet.app is: the bundle this CLI is in, the running app's, or
    /// the Applications folders.
    fn app_path(&self) -> Option<PathBuf> {
        let own = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.canonicalize().ok())
            .and_then(|exe| status::app_bundle(&exe));
        let reported = status::read_latest(&self.status_dirs).and_then(|status| status.app_path);
        let home =
            std::env::var_os("HOME").map(|home| Path::new(&home).join("Applications/Valet.app"));
        [
            own,
            reported,
            Some(PathBuf::from("/Applications/Valet.app")),
            home,
        ]
        .into_iter()
        .flatten()
        .find(|path| path.is_dir())
    }

    /// The running app's status, if it is fresh.
    fn status(&self) -> Option<AppStatus> {
        let status = status::read_latest(&self.status_dirs)?;
        status.is_fresh(unix_now()).then_some(status)
    }

    /// Polls the status until `done` holds or `timeout` passes; returns the
    /// last fresh status.
    fn wait_for(&self, timeout: Duration, done: impl Fn(&AppStatus) -> bool) -> Option<AppStatus> {
        let step = Duration::from_millis(500);
        let mut waited = Duration::ZERO;
        loop {
            let status = self.status();
            if status.as_ref().is_some_and(&done) || waited >= timeout {
                return status;
            }
            std::thread::sleep(step);
            waited += step;
        }
    }

    /// Asks a yes/no question (default yes). `--yes` answers yes; without
    /// offers, the answer is no.
    fn offer(&self, question: &str) -> bool {
        if !self.offers {
            return false;
        }
        if self.yes || !self.terminal {
            println!("    {question} yes");
            return true;
        }
        print!("    {question} [Y/n] ");
        let _ = io::stdout().flush();
        let mut answer = String::new();
        if io::stdin().lock().read_line(&mut answer).is_err() {
            return false;
        }
        let answer = answer.trim().to_lowercase();
        answer.is_empty() || answer == "y" || answer == "yes"
    }

    fn pause(&self, message: &str) {
        if !self.terminal {
            return;
        }
        print!("    {message} ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        let _ = io::stdin().lock().read_line(&mut line);
    }
}

/// Whether two paths name the same directory.
pub fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

fn symbols(chord: &KeyChord) -> String {
    chord.symbols().concat()
}

fn pass(message: &str) {
    println!("✓ {message}");
}

fn fail(message: &str, help: &[&str]) {
    println!("✗ {message}");
    for line in help {
        println!("    {line}");
    }
}

fn unknown(message: &str) {
    println!("? {message}");
}

fn note(message: &str, help: &[&str]) {
    println!("· {message}");
    for line in help {
        println!("    {line}");
    }
}
