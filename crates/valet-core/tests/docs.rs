//! Examples in the reference docs must stay valid.

use std::fs;
use std::path::Path;

use valet_core::builtins::{self, Kind, PREFIX};
use valet_core::config;

fn doc(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/reference")
        .join(name);
    fs::read_to_string(path).unwrap()
}

/// The first fenced block with the given language.
fn first_block(text: &str, language: &str) -> String {
    let fence = format!("```{language}\n");
    let start = text.find(&fence).expect("block not found") + fence.len();
    let end = start + text[start..].find("```").unwrap();
    text[start..end].to_owned()
}

#[test]
fn configuration_example_is_valid() {
    let example = first_block(&doc("configuration.md"), "toml");
    let dir = tempfile::TempDir::new().unwrap();
    fs::write(dir.path().join("valet.toml"), example).unwrap();
    let config = config::load(dir.path()).unwrap_or_else(|problems| panic!("{problems:#?}"));
    assert_eq!(config.commands.len(), 2);
    assert_eq!(config.sources.len(), 1);
}

#[test]
fn configuration_doc_lists_every_builtin() {
    let text = doc("configuration.md");
    for kind in [Kind::Source, Kind::Action] {
        for name in builtins::names(kind) {
            assert!(
                text.contains(&format!("`{PREFIX}{name}`")),
                "{name} is not documented"
            );
        }
    }
}
