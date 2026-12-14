//! `valet doctor`.

use std::path::Path;

use serde_json::json;
use valet_core::config::{self, Config};
use valet_core::engine::unix_now;
use valet_core::environment::{self, Inputs, Origin};
use valet_core::protocol::{Env, resolve_program};
use valet_core::status::{self, AppStatus};

use crate::plural;
use crate::validate::{print_problems, summary};

/// Reports the resolved environment; returns whether everything is fine.
pub fn run(dir: &Path, as_json: bool) -> bool {
    let loaded = config::load(dir);
    let empty = Config::empty(dir.to_path_buf());
    let (config, problems) = match &loaded {
        Ok(config) => (config, Vec::new()),
        Err(problems) => (&empty, problems.clone()),
    };

    let process_env: Env = std::env::vars().collect();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a current-thread runtime starts");
    let base = runtime.block_on(environment::base(process_env));
    let bundle_bin = environment::current_bundle_bin();
    let resolved = environment::resolve(&Inputs {
        base: base.env.clone(),
        base_origin: base.origin,
        config_dir: Some(dir),
        config_env: &config.env,
        bundle_bin: bundle_bin.as_deref(),
    });
    let env = resolved.env();
    let missing: Vec<(String, String)> = config
        .programs()
        .into_iter()
        .filter(|(program, _)| resolve_program(program, &env).is_err())
        .collect();
    let ok = problems.is_empty() && missing.is_empty();
    // The app's own report; it does not affect `ok` (macos-distribution).
    let app =
        status::read_latest(&config::status_dirs()).filter(|status| status.is_fresh(unix_now()));

    if as_json {
        let out = json!({
            "ok": ok,
            "config_dir": dir,
            "shell": {
                "ok": base.error.is_none(),
                "program": base.shell,
                "error": base.error.as_ref().map(ToString::to_string),
            },
            "path": resolved.path,
            "problems": problems,
            "app": app_json(app.as_ref()),
            "missing": missing
                .iter()
                .map(|(program, used_by)| json!({"program": program, "used_by": used_by}))
                .collect::<Vec<_>>(),
        });
        println!("{out}");
        return ok;
    }

    match &base.error {
        None => println!("shell: {} (login, interactive): ok", base.shell),
        Some(error) => println!(
            "shell: {}: {error}\n  using Valet's own environment instead",
            base.shell
        ),
    }
    println!("PATH:");
    for entry in &resolved.path {
        println!("  {}  ({})", entry.dir, origin_name(entry.origin));
    }
    print_app(app.as_ref(), dir);
    match &loaded {
        Ok(config) => println!("config: {}", summary(dir, config)),
        Err(problems) => {
            println!("config:");
            print_problems(problems);
        }
    }
    if !missing.is_empty() {
        println!("missing programs:");
        for (program, used_by) in &missing {
            println!("  {program}: not found on PATH (used by {used_by})");
        }
    }
    let count = problems.len() + missing.len();
    if count == 0 {
        println!("everything looks fine");
    } else {
        println!("{}", plural(count, "problem"));
    }
    ok
}

fn app_json(app: Option<&AppStatus>) -> serde_json::Value {
    app.map_or_else(
        || json!({"running": false}),
        |app| {
            json!({
                "running": true,
                "version": app.version,
                "app_path": app.app_path,
                "accessibility": app.accessibility,
                "launch_at_login": app.launch_at_login,
                "config_dir": app.config_dir,
            })
        },
    )
}

fn print_app(app: Option<&AppStatus>, config_dir: &Path) {
    let Some(app) = app else {
        println!("app: not running (run `valet setup`)");
        return;
    };
    let on = |value: bool| if value { "on" } else { "off" };
    let path = app.app_path.as_ref().map_or_else(
        || "not a bundle".to_owned(),
        |path| path.display().to_string(),
    );
    println!("app: {} running ({path})", app.version);
    println!("  accessibility: {}", on(app.accessibility));
    match app.launch_at_login {
        Some(value) => println!("  launch at login: {}", on(value)),
        None => println!("  launch at login: n/a outside Valet.app"),
    }
    if let Some(app_config) = &app.config_dir
        && !crate::setup::same_dir(app_config, config_dir)
    {
        println!(
            "  config: {} (this command uses {}; see `valet setup`)",
            app_config.display(),
            config_dir.display()
        );
    }
}

fn origin_name(origin: Origin) -> &'static str {
    match origin {
        Origin::Shell => "shell",
        Origin::Process => "valet process",
        Origin::Default => "default",
        Origin::Config => "config",
    }
}
