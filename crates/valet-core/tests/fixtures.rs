//! Runs every `tests/fixtures/items/*.jsonl` file through the JSON Lines
//! parser and compares a summary of the outcomes with the `.expected` file
//! next to it. The fixtures double as examples for plugin authors.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use valet_core::item::{Item, item_from_value};
use valet_core::jsonl::{JsonLines, Outcome};

fn fixtures() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/items");
    let mut paths: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "jsonl"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no fixtures found");
    paths
}

fn items(path: &Path) -> Vec<Item> {
    JsonLines::new(fs::read(path).unwrap().as_slice())
        .filter_map(|line| match line.unwrap().outcome {
            Outcome::Item { item, .. } => Some(item),
            _ => None,
        })
        .collect()
}

fn summarize(path: &Path) -> String {
    let mut out = String::new();
    for line in JsonLines::new(fs::read(path).unwrap().as_slice()) {
        let line = line.unwrap();
        let n = line.number;
        match line.outcome {
            Outcome::Item { item, warnings } => {
                writeln!(out, "{n} item {:?}", item.id.as_str()).unwrap();
                for warning in warnings {
                    let field = warning.field.unwrap_or_default();
                    writeln!(out, "{n} warning {:?} {field:?}", warning.kind).unwrap();
                }
            }
            Outcome::Directive(directive) => {
                writeln!(out, "{n} directive {:?}", directive.name).unwrap();
            }
            Outcome::Invalid(err) => {
                write!(out, "{n} invalid {:?}", err.kind).unwrap();
                if let Some(field) = err.field {
                    write!(out, " {field:?}").unwrap();
                }
                out.push('\n');
            }
            Outcome::Skipped(warning) => writeln!(out, "{n} skipped {:?}", warning.kind).unwrap(),
            Outcome::Blank => writeln!(out, "{n} blank").unwrap(),
        }
    }
    out
}

#[test]
fn fixtures_match_expected_outcomes() {
    for path in fixtures() {
        let expected = fs::read_to_string(path.with_extension("expected"))
            .unwrap_or_else(|err| panic!("{}: missing .expected file: {err}", path.display()));
        assert_eq!(summarize(&path), expected, "{}", path.display());
    }
}

#[test]
fn every_fixture_item_round_trips() {
    for path in fixtures() {
        for item in items(&path) {
            let json = serde_json::to_value(&item).unwrap();
            let (parsed, unknown) = item_from_value(json).unwrap();
            assert_eq!(parsed, item, "{}", path.display());
            assert_eq!(unknown, []);
        }
    }
}
