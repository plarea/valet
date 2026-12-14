//! Finding a plugin's program: by path, or through the run's `PATH`.

use std::fs;
use std::path::{Path, PathBuf};

use super::{Env, RunError};

/// Resolves `program` for a run with environment `env`.
///
/// A program containing `/` is a path (a leading `~/` is expanded with the
/// run's `HOME`). Otherwise each absolute directory of the run's `PATH` is
/// tried in order. Valet's own `PATH` is never used.
///
/// # Errors
///
/// [`RunError::EmptyCommand`] for an empty program, and
/// [`RunError::NotFound`] when no executable file matches.
pub fn resolve_program(program: &str, env: &Env) -> Result<PathBuf, RunError> {
    if program.is_empty() {
        return Err(RunError::EmptyCommand);
    }
    if program.contains('/') {
        let path = expand_home(program, env.get("HOME").map(String::as_str));
        return if is_executable(&path) {
            Ok(path)
        } else {
            Err(RunError::NotFound {
                program: program.to_owned(),
                searched: Vec::new(),
            })
        };
    }
    let searched: Vec<PathBuf> = env.get("PATH").map_or_else(Vec::new, |path| {
        std::env::split_paths(path)
            .filter(|dir| dir.is_absolute())
            .collect()
    });
    searched
        .iter()
        .map(|dir| dir.join(program))
        .find(|candidate| is_executable(candidate))
        .ok_or_else(|| RunError::NotFound {
            program: program.to_owned(),
            searched,
        })
}

fn expand_home(program: &str, home: Option<&str>) -> PathBuf {
    match (program.strip_prefix("~/"), home) {
        (Some(rest), Some(home)) => Path::new(home).join(rest),
        _ => PathBuf::from(program),
    }
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|meta| meta.is_file())
}
