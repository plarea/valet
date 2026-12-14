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

/// What happened to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Written {
    /// It was written.
    Created(PathBuf),
    /// It existed and was kept.
    Kept(PathBuf),
}

/// Creates `dir` and its starter files. `valet.toml` is written only when
/// absent; `AGENTS.md` and `schema.json` when absent or with `force`.
///
/// # Errors
///
/// When the directory or a file cannot be written.
pub fn init(dir: &Path, force: bool) -> io::Result<Vec<Written>> {
    fs::create_dir_all(dir.join("bin"))?;
    let schema = serde_json::to_string_pretty(&config::schema()).map_err(io::Error::other)? + "\n";
    let files = [
        (MAIN_FILE, STARTER_CONFIG.to_owned(), false),
        ("AGENTS.md", AGENTS.to_owned(), force),
        ("schema.json", schema, force),
    ];
    files
        .into_iter()
        .map(|(name, contents, overwrite)| {
            let path = dir.join(name);
            if path.exists() && !overwrite {
                return Ok(Written::Kept(path));
            }
            fs::write(&path, contents)?;
            Ok(Written::Created(path))
        })
        .collect()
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
