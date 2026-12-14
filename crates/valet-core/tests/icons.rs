//! The icon names the configuration accepts (`item::SYMBOLS`) are exactly the
//! icons the launcher draws (`valet-app/ui/icons.js`).

use std::collections::BTreeSet;
use std::path::Path;

use valet_core::item::SYMBOLS;

fn icons_js() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../valet-app/ui/icons.js");
    std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()))
}

/// The lines of the object literal that starts with `start`, up to its `};`.
fn object<'a>(source: &'a str, start: &str) -> Vec<&'a str> {
    source
        .lines()
        .skip_while(|line| !line.starts_with(start))
        .skip(1)
        .take_while(|line| *line != "};")
        .collect()
}

/// A top-level key of an object literal: `  name: …` or `  "name": …`.
fn key(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("  ")?;
    if rest.starts_with(' ') {
        return None;
    }
    let (key, _) = rest.split_once(':')?;
    let key = key.trim_matches('"');
    key.chars()
        .all(|c| c.is_ascii_lowercase() || c == '-')
        .then_some(key)
}

#[test]
fn symbols_match_the_launchers_icons() {
    let source = icons_js();
    let drawn: BTreeSet<&str> = object(&source, "export const ICONS = {")
        .into_iter()
        .filter_map(key)
        .collect();
    let accepted: BTreeSet<&str> = SYMBOLS.into_iter().collect();
    assert_eq!(drawn, accepted);
}

#[test]
fn launcher_default_icons_exist() {
    let source = icons_js();
    let defaults: Vec<&str> = object(&source, "const BUILTIN_ICONS = {")
        .into_iter()
        .filter_map(|line| line.trim().trim_end_matches(',').rsplit_once(": "))
        .map(|(_, value)| value.trim_matches('"'))
        .collect();
    assert_ne!(defaults, Vec::<&str>::new());
    for name in defaults {
        assert!(SYMBOLS.contains(&name), "{name}");
    }
}
