//! `valet init`: the starter configuration, `AGENTS.md` and `schema.json`
//! (agent-docs change).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::config::{self, MAIN_FILE};

/// The starter `valet.toml`.
pub const STARTER_CONFIG: &str = include_str!("init/valet.toml");

/// The `AGENTS.md` written next to the config.
pub const AGENTS: &str = include_str!("init/AGENTS.md");

/// The first-party `browser-tabs` plugin, written to `bin/` (the cookbook's
/// copy is the only source, so the two cannot drift).
pub const BROWSER_TABS: &str = include_str!("../../../docs/cookbook/bin/browser-tabs");

/// What happened to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Written {
    /// It was written.
    Created(PathBuf),
    /// It existed and was kept.
    Kept(PathBuf),
}

/// Creates `dir` and its starter files. `valet.toml` and `bin/browser-tabs`
/// are written only when absent (they are the user's to edit); `AGENTS.md`
/// and `schema.json` when absent or with `force`.
///
/// # Errors
///
/// When the directory or a file cannot be written.
pub fn init(dir: &Path, force: bool) -> io::Result<Vec<Written>> {
    fs::create_dir_all(dir.join("bin"))?;
    let schema = serde_json::to_string_pretty(&config::schema()).map_err(io::Error::other)? + "\n";
    let files = [
        (MAIN_FILE, STARTER_CONFIG.to_owned(), false, false),
        ("AGENTS.md", AGENTS.to_owned(), force, false),
        ("schema.json", schema, force, false),
        ("bin/browser-tabs", BROWSER_TABS.to_owned(), false, true),
    ];
    files
        .into_iter()
        .map(|(name, contents, overwrite, executable)| {
            let path = dir.join(name);
            if path.exists() && !overwrite {
                return Ok(Written::Kept(path));
            }
            fs::write(&path, contents)?;
            if executable {
                make_executable(&path)?;
            }
            Ok(Written::Created(path))
        })
        .collect()
}

#[cfg(unix)]
fn make_executable(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    #[test]
    fn starter_config_loads_cleanly() {
        let dir = TempDir::new().unwrap();
        let written = init(&dir.path().join("valet"), false).unwrap();
        assert!(
            written
                .iter()
                .all(|file| matches!(file, Written::Created(_)))
        );
        let config = config::load(&dir.path().join("valet")).unwrap();
        let ids: Vec<&str> = config
            .commands
            .iter()
            .map(|command| command.id.as_str())
            .collect();
        assert_eq!(ids, ["apps", "clipboard", "tabs"]);
        assert!(dir.path().join("valet/bin").is_dir());
        let plugin = dir.path().join("valet/bin/browser-tabs");
        assert_eq!(fs::read_to_string(&plugin).unwrap(), BROWSER_TABS);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = fs::metadata(&plugin).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o755);
        }
    }

    #[test]
    fn browser_tabs_plugin_is_a_valid_script() {
        assert!(BROWSER_TABS.starts_with("#!/bin/bash\n"));
        let status = std::process::Command::new("bash")
            .args(["-n", "-c", BROWSER_TABS])
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[test]
    fn keeps_an_edited_plugin() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("bin")).unwrap();
        fs::write(dir.path().join("bin/browser-tabs"), "# mine\n").unwrap();
        init(dir.path(), true).unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join("bin/browser-tabs")).unwrap(),
            "# mine\n"
        );
    }

    #[test]
    fn keeps_the_users_config() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join(MAIN_FILE), "# mine\n").unwrap();
        fs::write(dir.path().join("AGENTS.md"), "old").unwrap();
        let written = init(dir.path(), false).unwrap();
        assert!(matches!(&written[0], Written::Kept(_)));
        assert!(matches!(&written[1], Written::Kept(_)));
        assert!(matches!(&written[2], Written::Created(_)));
        init(dir.path(), true).unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join(MAIN_FILE)).unwrap(),
            "# mine\n"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("AGENTS.md")).unwrap(),
            AGENTS
        );
    }
}
