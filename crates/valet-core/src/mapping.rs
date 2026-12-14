//! Items from raw JSON through a source's `item` mapping (`engine` spec).

use std::collections::HashSet;

use serde_json::Value;

use crate::config::ItemMapping;
use crate::item::{Item, ItemId};

/// The result of mapping a source's output.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mapped {
    /// Items in output order.
    pub items: Vec<Item>,
    /// Why objects were skipped, in order.
    pub skipped: Vec<String>,
}

/// Parses `bytes` as JSON values separated by whitespace (one document, or
/// JSON Lines). Arrays at the top level are flattened.
///
/// # Errors
///
/// The first JSON syntax error, with its line and column.
pub fn parse_values(bytes: &[u8]) -> Result<Vec<Value>, String> {
    let mut values = Vec::new();
    for value in serde_json::Deserializer::from_slice(bytes).into_iter::<Value>() {
        match value.map_err(|err| format!("invalid JSON output: {err}"))? {
            Value::Array(elements) => values.extend(elements),
            other => values.push(other),
        }
    }
    Ok(values)
}

/// Maps each value to an item. The object becomes the item's `data`.
/// Values that are not objects, whose `id` or `title` cannot be rendered, or
/// whose id repeats are skipped. A `subtitle` or keyword that cannot be
/// rendered is left out.
#[must_use]
pub fn map_items(values: Vec<Value>, mapping: &ItemMapping) -> Mapped {
    let mut mapped = Mapped::default();
    let mut seen = HashSet::new();
    for (index, value) in values.into_iter().enumerate() {
        let number = index + 1;
        match map_one(value, mapping) {
            Ok(item) => {
                if seen.insert(item.id.clone()) {
                    mapped.items.push(item);
                } else {
                    mapped
                        .skipped
                        .push(format!("value {number}: duplicate id `{}`", item.id));
                }
            }
            Err(reason) => mapped.skipped.push(format!("value {number}: {reason}")),
        }
    }
    mapped
}

fn map_one(value: Value, mapping: &ItemMapping) -> Result<Item, String> {
    if !value.is_object() {
        return Err(format!(
            "expected a JSON object, got {}",
            crate::item::type_name(&value)
        ));
    }
    let id = mapping
        .id
        .render(&value)
        .map_err(|err| format!("id: {err}"))?;
    let id = ItemId::new(id).ok_or_else(|| "id: the rendered id is empty".to_owned())?;
    let title = mapping
        .title
        .render(&value)
        .map_err(|err| format!("title: {err}"))?;
    let mut item = Item::new(id, title);
    item.subtitle = mapping
        .subtitle
        .as_ref()
        .and_then(|template| template.render(&value).ok())
        .filter(|subtitle| !subtitle.is_empty());
    item.keywords = mapping
        .keywords
        .iter()
        .filter_map(|template| template.render(&value).ok())
        .collect();
    item.data = Some(value);
    Ok(item)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn mapping(id: &str, title: &str, subtitle: Option<&str>) -> ItemMapping {
        ItemMapping {
            id: id.parse().unwrap(),
            title: title.parse().unwrap(),
            subtitle: subtitle.map(|s| s.parse().unwrap()),
            keywords: vec!["{{author.login}}".parse().unwrap()],
        }
    }

    #[test]
    fn pretty_printed_array() {
        let out = br#"[
    {"number": 48, "title": "feat(core): stream", "url": "https://x/48", "author": {"login": "ada"}},
    {"number": 47, "title": "fix(macos): focus", "url": "https://x/47"}
]
"#;
        let values = parse_values(out).unwrap();
        let mapped = map_items(
            values,
            &mapping("{{url}}", "#{{number}} {{title}}", Some("{{body}}")),
        );
        assert_eq!(mapped.skipped, Vec::<String>::new());
        let titles: Vec<_> = mapped.items.iter().map(|i| i.title.as_str()).collect();
        assert_eq!(titles, ["#48 feat(core): stream", "#47 fix(macos): focus"]);
        assert_eq!(mapped.items[0].id.as_str(), "https://x/48");
        assert_eq!(mapped.items[0].keywords, ["ada"]);
        assert_eq!(mapped.items[1].keywords, Vec::<String>::new());
        assert_eq!(mapped.items[0].subtitle, None);
        assert_eq!(mapped.items[0].data.as_ref().unwrap()["number"], json!(48));
    }

    #[test]
    fn json_lines_and_skips() {
        let out = b"{\"n\":\"a\"}\n{\"n\":\"a\"}\n42\n{\"x\":1}\n";
        let values = parse_values(out).unwrap();
        let mapped = map_items(values, &mapping("{{n}}", "{{n}}", None));
        assert_eq!(mapped.items.len(), 1);
        assert_eq!(
            mapped.skipped,
            [
                "value 2: duplicate id `a`",
                "value 3: expected a JSON object, got a number",
                "value 4: id: `{{n}}` has no value",
            ]
        );
    }

    #[test]
    fn invalid_json() {
        let err = parse_values(b"{\"a\": 1}\n{oops").unwrap_err();
        assert!(err.starts_with("invalid JSON output: "), "{err}");
        assert!(err.contains("line 2"), "{err}");
    }
}
