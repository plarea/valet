//! `valet source <builtin>`: a built-in source's items as plugin-protocol
//! JSON Lines, so plugins can use native data (builtin-sources-as-data).

use std::io::{self, Write as _};
use std::process::ExitCode;

use serde_json::{Map, Value};
use valet_core::builtins::{self, Kind, PREFIX};
use valet_core::engine::{Builtins as _, SourceRequest};

/// Prints the items of built-in source `name`. `Err` carries the exit code
/// for usage errors (2); `Ok(false)` means the source failed (1).
pub fn run(name: &str, query: Option<&str>, args: Option<&str>) -> Result<bool, ExitCode> {
    let bare = name.strip_prefix(PREFIX).unwrap_or(name);
    if builtins::find(bare, Kind::Source).is_none() {
        eprintln!("error: unknown built-in source `{PREFIX}{bare}`");
        match builtins::closest(bare, Kind::Source) {
            Some(known) => eprintln!("  did you mean `{PREFIX}{known}`?"),
            None => eprintln!(
                "  built-in sources: {}",
                builtins::names(Kind::Source)
                    .map(|name| format!("{PREFIX}{name}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
        return Err(ExitCode::from(2));
    }
    let args = match args.map(serde_json::from_str::<Value>).transpose() {
        Ok(None) => Map::new(),
        Ok(Some(Value::Object(args))) => args,
        Ok(Some(_)) | Err(_) => {
            eprintln!("error: --args must be a JSON object, such as '{{\"key\": \"value\"}}'");
            return Err(ExitCode::from(2));
        }
    };
    let request = SourceRequest {
        command: format!("{PREFIX}{bare}"),
        query: query.map(str::to_owned),
        args,
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a tokio runtime starts");
    let provider = valet_builtins::Provider::new();
    match runtime.block_on(provider.source(bare, request)) {
        Ok(items) => {
            print(&items);
            Ok(true)
        }
        Err(failure) => {
            eprintln!("error: {}", failure.summary);
            if !failure.stderr.trim().is_empty() {
                eprintln!("{}", failure.stderr.trim_end());
            }
            Ok(false)
        }
    }
}

/// One item per line; a closed stdout (e.g. `| head`) ends quietly.
fn print(items: &[valet_core::item::Item]) {
    let mut out = io::stdout().lock();
    for item in items {
        let line = serde_json::to_string(item).expect("items serialize");
        if writeln!(out, "{line}").is_err() {
            return;
        }
    }
    let _ = out.flush();
}
