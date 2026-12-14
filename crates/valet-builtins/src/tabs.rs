//! `builtin:browser-tabs`: tabs of a Chromium-based browser, read and
//! controlled with JavaScript for Automation (builtin-browser-tabs design).

use serde_json::{Value, json};
use valet_core::engine::Failure;
use valet_core::item::{Item, ItemId};

/// The browser used when the command sets no `args.browser`.
pub const DEFAULT_BROWSER: &str = "Brave Browser";

/// Lists tabs as JSON without launching the browser. Properties are read as
/// whole arrays: four Apple events however many tabs are open.
const LIST: &str = include_str!("jxa/list-tabs.js");

/// Selects the tab with id `argv[1]`, raises its window and activates the
/// browser.
const FOCUS: &str = include_str!("jxa/focus-tab.js");

/// Closes the tabs whose ids are `argv[1..]`.
const CLOSE: &str = include_str!("jxa/close-tabs.js");

fn script(source: &str, browser: &str, rest: impl IntoIterator<Item = String>) -> Vec<String> {
    ["-l", "JavaScript", "-e", source, browser]
        .into_iter()
        .map(str::to_owned)
        .chain(rest)
        .collect()
}

/// `osascript` arguments that list `browser`'s tabs.
#[must_use]
pub fn list_args(browser: &str) -> Vec<String> {
    script(LIST, browser, [])
}

/// `osascript` arguments that focus tab `tab`.
#[must_use]
pub fn focus_args(browser: &str, tab: &str) -> Vec<String> {
    script(FOCUS, browser, [tab.to_owned()])
}

/// `osascript` arguments that close `tabs`.
#[must_use]
pub fn close_args(browser: &str, tabs: Vec<String>) -> Vec<String> {
    script(CLOSE, browser, tabs)
}

/// The browser named by the command's `args.browser`.
#[must_use]
pub fn browser(args: &serde_json::Map<String, Value>) -> String {
    args.get("browser")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_BROWSER)
        .to_owned()
}

/// A tab's browser and id, from its item data.
///
/// # Errors
///
/// When the item is not a tab.
pub fn target(item: &Item) -> Result<(String, String), Failure> {
    let data = item.data.as_ref();
    let field = |name: &str| data.and_then(|data| data.get(name)).map(scalar);
    match (field("browser"), field("tab")) {
        (Some(browser), Some(tab)) => Ok((browser, tab)),
        _ => Err(Failure::new(format!(
            "`{}` is not a browser tab",
            item.id.as_str()
        ))),
    }
}

fn scalar(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

/// Parses the list script's output.
///
/// # Errors
///
/// When the output is not the expected JSON.
pub fn parse(output: &str, browser: &str) -> Result<Vec<Item>, Failure> {
    let tabs: Vec<Value> = serde_json::from_str(output.trim()).map_err(|err| Failure {
        summary: format!("cannot read the tabs of {browser}: {err}"),
        stderr: output.to_owned(),
    })?;
    Ok(tabs
        .iter()
        .filter_map(|tab| {
            let id = scalar(tab.get("tab")?);
            let url = tab.get("url").and_then(Value::as_str).unwrap_or_default();
            let title = tab.get("title").and_then(Value::as_str).unwrap_or_default();
            let title = if title.trim().is_empty() { url } else { title };
            let mut item = Item::new(ItemId::new(id.clone())?, title);
            item.subtitle = Some(url.to_owned());
            item.data = Some(json!({
                "browser": browser,
                "window": tab.get("window").cloned().unwrap_or(Value::Null),
                "tab": id,
                "url": url,
            }));
            Some(item)
        })
        .collect())
}

/// Turns macOS's Automation refusal (-1743) into advice.
#[must_use]
pub fn explain(failure: Failure, browser: &str) -> Failure {
    if failure.stderr.contains("-1743") || failure.stderr.contains("Not authorized") {
        return Failure {
            summary: format!(
                "Valet may not control {browser}: allow it in System Settings → Privacy & Security → Automation"
            ),
            stderr: failure.stderr,
        };
    }
    failure
}
