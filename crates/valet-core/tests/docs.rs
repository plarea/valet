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

/// Every fenced block with the given language.
fn blocks(text: &str, language: &str) -> Vec<String> {
    let fence = format!("```{language}\n");
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(&fence) {
        let body = &rest[start + fence.len()..];
        let end = body.find("```").unwrap();
        found.push(body[..end].to_owned());
        rest = &body[end + 3..];
    }
    found
}

#[test]
fn cookbook_recipes_are_valid() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/cookbook.md");
    let recipes = blocks(&fs::read_to_string(path).unwrap(), "toml");
    assert!(recipes.len() >= 8, "found {} recipes", recipes.len());
    for (index, recipe) in recipes.iter().enumerate() {
        let dir = tempfile::TempDir::new().unwrap();
        fs::write(dir.path().join("valet.toml"), recipe).unwrap();
        let config = config::load(dir.path())
            .unwrap_or_else(|problems| panic!("cookbook block {}: {problems:#?}", index + 1));
        assert!(
            !config.commands.is_empty() || !config.quicklinks.is_empty(),
            "cookbook block {}",
            index + 1
        );
    }
}

#[test]
fn items_doc_lists_every_icon() {
    let text = doc("items.md");
    let start = text.find("Valet's icons are ").expect("icon list") + "Valet's icons are ".len();
    let end = start + text[start..].find('.').unwrap();
    let mut listed: Vec<String> = text[start..end]
        .split(['`'])
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect();
    listed.sort();
    let mut known: Vec<String> = valet_core::item::SYMBOLS
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    known.sort();
    assert_eq!(listed, known);
}
