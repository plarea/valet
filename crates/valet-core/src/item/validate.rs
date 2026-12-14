//! Building an [`Item`] from JSON with the rules of the `item-model` spec:
//! `null` means absent, blank required strings are rejected, unknown fields
//! are reported rather than rejected, and errors name the offending field.

use std::fmt;
use std::path::PathBuf;

use serde_json::{Map, Value};

use super::{Icon, Item, ItemId};

/// The top-level fields of an item, in validation order.
pub const KNOWN_FIELDS: [&str; 7] = [
    "id", "title", "subtitle", "keywords", "icon", "preview", "data",
];

const ICON_KINDS: [&str; 4] = ["path", "app", "symbol", "emoji"];
const ID_HINT: &str = "give each item a stable identifier, such as its URL or file path";
const TITLE_HINT: &str = "the title is the text the launcher shows and searches";
const ICON_HINT: &str = r#"for example {"symbol": "folder"} or {"path": "/path/to/icon.png"}"#;

/// Why a JSON value is not a valid item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldError {
    /// The offending field, e.g. `id` or `keywords[1]`; `None` when the value
    /// as a whole is wrong (not an object).
    pub field: Option<String>,
    /// What is wrong and what was expected.
    pub message: String,
    /// How to fix it, when there is a useful suggestion.
    pub hint: Option<String>,
}

impl FieldError {
    fn new(field: impl Into<String>, message: String, hint: Option<String>) -> Self {
        Self {
            field: Some(field.into()),
            message,
            hint,
        }
    }
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)?;
        if let Some(hint) = &self.hint {
            write!(f, "; {hint}")?;
        }
        Ok(())
    }
}

impl std::error::Error for FieldError {}

/// A top-level field that is not part of the item model. It is dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownField {
    /// The field name as written.
    pub name: String,
    /// A known field the name is close to, if any.
    pub suggestion: Option<&'static str>,
}

/// Describes a JSON value's type for error messages ("a number").
#[must_use]
pub fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

/// Builds an item from any JSON value.
///
/// # Errors
///
/// Returns the first problem found if `value` is not an object or is not a
/// valid item; see [`item_from_object`].
pub fn item_from_value(value: Value) -> Result<(Item, Vec<UnknownField>), FieldError> {
    match value {
        Value::Object(map) => item_from_object(map),
        other => Err(FieldError {
            field: None,
            message: format!("an item must be a JSON object, not {}", type_name(&other)),
            hint: Some("print one item per line, e.g. with `jq -c '.[]'`".to_owned()),
        }),
    }
}

/// Builds an item from a JSON object, returning it with the unknown fields
/// that were dropped.
///
/// # Errors
///
/// Returns the first problem found, checking fields in the order of
/// [`KNOWN_FIELDS`]: a missing, blank or non-string `id` or `title`, or an
/// optional field of the wrong type.
pub fn item_from_object(
    mut map: Map<String, Value>,
) -> Result<(Item, Vec<UnknownField>), FieldError> {
    let id = ItemId(required_string(&mut map, "id", ID_HINT)?);
    let title = required_string(&mut map, "title", TITLE_HINT)?;
    let subtitle = optional(&mut map, "subtitle")
        .map(|value| string(value, "subtitle"))
        .transpose()?;
    let keywords = optional(&mut map, "keywords")
        .map(keywords)
        .transpose()?
        .unwrap_or_default();
    let icon = optional(&mut map, "icon").map(icon).transpose()?;
    let preview = optional(&mut map, "preview")
        .map(|value| match value {
            Value::Object(object) => Ok(object),
            other => Err(type_error("preview", "an object", &other)),
        })
        .transpose()?;
    let data = optional(&mut map, "data");

    let unknown = map
        .into_iter()
        .map(|(name, _)| UnknownField {
            suggestion: suggest(&name),
            name,
        })
        .collect();

    let item = Item {
        id,
        title,
        subtitle,
        keywords,
        icon,
        preview,
        data,
    };
    Ok((item, unknown))
}

/// Removes `key`, treating `null` as absent.
fn optional(map: &mut Map<String, Value>, key: &str) -> Option<Value> {
    map.remove(key).filter(|value| !value.is_null())
}

fn required_string(
    map: &mut Map<String, Value>,
    field: &str,
    hint: &str,
) -> Result<String, FieldError> {
    match map.remove(field) {
        None => Err(FieldError::new(
            field,
            format!("missing required field `{field}`; expected a non-empty string"),
            Some(hint.to_owned()),
        )),
        Some(Value::String(text)) if text.trim().is_empty() => Err(FieldError::new(
            field,
            format!("`{field}` must not be empty"),
            Some(hint.to_owned()),
        )),
        Some(Value::String(text)) => Ok(text),
        Some(other) => {
            let hint = match &other {
                Value::Number(number) => format!(r#"write it as a string, e.g. "{number}""#),
                _ => hint.to_owned(),
            };
            Err(FieldError {
                hint: Some(hint),
                ..type_error(field, "a string", &other)
            })
        }
    }
}

fn string(value: Value, field: &str) -> Result<String, FieldError> {
    match value {
        Value::String(text) => Ok(text),
        other => Err(type_error(field, "a string", &other)),
    }
}

fn keywords(value: Value) -> Result<Vec<String>, FieldError> {
    let Value::Array(values) = value else {
        return Err(type_error("keywords", "an array of strings", &value));
    };
    values
        .into_iter()
        .enumerate()
        .map(|(index, value)| string(value, &format!("keywords[{index}]")))
        .collect()
}

fn icon(value: Value) -> Result<Icon, FieldError> {
    let Value::Object(object) = value else {
        return Err(FieldError {
            hint: Some(ICON_HINT.to_owned()),
            ..type_error("icon", "an object", &value)
        });
    };
    let mut entries = object.into_iter();
    let (kind, value) = match (entries.next(), entries.next()) {
        (Some((kind, value)), None) if ICON_KINDS.contains(&kind.as_str()) => (kind, value),
        _ => {
            return Err(FieldError::new(
                "icon",
                "an icon must have exactly one of `path`, `app`, `symbol` or `emoji`".to_owned(),
                Some(ICON_HINT.to_owned()),
            ));
        }
    };
    let field = format!("icon.{kind}");
    let text = match value {
        Value::String(text) if !text.trim().is_empty() => text,
        other => {
            let found = if other.is_string() {
                "an empty string"
            } else {
                type_name(&other)
            };
            return Err(FieldError::new(
                &field,
                format!("`{field}` must be a non-empty string, not {found}"),
                None,
            ));
        }
    };
    Ok(match kind.as_str() {
        "path" => Icon::Path(PathBuf::from(text)),
        "app" => Icon::App(text),
        "symbol" => Icon::Symbol(text),
        _ => Icon::Emoji(text),
    })
}

fn type_error(field: &str, expected: &str, found: &Value) -> FieldError {
    FieldError::new(
        field,
        format!("`{field}` must be {expected}, not {}", type_name(found)),
        None,
    )
}

/// The known field closest to `name`, if it is within two edits.
fn suggest(name: &str) -> Option<&'static str> {
    let lower = name.to_lowercase();
    KNOWN_FIELDS
        .iter()
        .map(|known| (edit_distance(&lower, known), *known))
        .filter(|(distance, _)| *distance <= 2)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, known)| known)
}

/// Levenshtein distance between two strings, by characters.
fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0; b.len() + 1];
    for (i, ca) in a.chars().enumerate() {
        current[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let substitution = previous[j] + usize::from(ca != *cb);
            current[j + 1] = substitution.min(previous[j + 1] + 1).min(current[j] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn parse(value: &Value) -> Result<(Item, Vec<UnknownField>), FieldError> {
        item_from_value(value.clone())
    }

    fn error(value: &Value) -> FieldError {
        parse(value).expect_err("invalid item")
    }

    #[test]
    fn minimal_item() {
        let (item, unknown) = parse(&json!({"id": "a", "title": "Alpha"})).unwrap();
        assert_eq!(item, Item::new(ItemId::new("a").unwrap(), "Alpha"));
        assert_eq!(unknown, []);
    }

    #[test]
    fn full_item() {
        let (item, unknown) = parse(&json!({
            "id": "https://github.com/plarea/valet",
            "title": "valet",
            "subtitle": "Keyboard launcher",
            "keywords": ["launcher", "rust"],
            "icon": {"symbol": "folder"},
            "preview": {"markdown": "# valet"},
            "data": {"sshUrl": "git@github.com:plarea/valet.git"}
        }))
        .unwrap();
        assert_eq!(unknown, []);
        assert_eq!(item.subtitle.as_deref(), Some("Keyboard launcher"));
        assert_eq!(item.keywords, ["launcher", "rust"]);
        assert_eq!(item.icon, Some(Icon::Symbol("folder".into())));
        assert_eq!(
            item.preview.unwrap().get("markdown"),
            Some(&json!("# valet"))
        );
        assert_eq!(
            item.data,
            Some(json!({"sshUrl": "git@github.com:plarea/valet.git"}))
        );
    }

    #[test]
    fn missing_id() {
        let err = error(&json!({"title": "Alpha"}));
        assert_eq!(err.field.as_deref(), Some("id"));
        assert!(err.message.contains("non-empty string"), "{err}");
        assert!(err.hint.unwrap().contains("URL or file path"));
    }

    #[test]
    fn numeric_id() {
        let err = error(&json!({"id": 42, "title": "Alpha"}));
        assert_eq!(err.message, "`id` must be a string, not a number");
        assert_eq!(
            err.hint.as_deref(),
            Some(r#"write it as a string, e.g. "42""#)
        );
    }

    #[test]
    fn blank_title() {
        let err = error(&json!({"id": "a", "title": "  "}));
        assert_eq!(err.field.as_deref(), Some("title"));
        assert_eq!(err.message, "`title` must not be empty");
    }

    #[test]
    fn null_required_field_is_a_type_error() {
        let err = error(&json!({"id": null, "title": "Alpha"}));
        assert_eq!(err.message, "`id` must be a string, not null");
    }

    #[test]
    fn null_subtitle() {
        let (item, unknown) =
            parse(&json!({"id": "a", "title": "Alpha", "subtitle": null, "data": null})).unwrap();
        assert_eq!(item.subtitle, None);
        assert_eq!(item.data, None);
        assert_eq!(unknown, []);
    }

    #[test]
    fn keywords_not_an_array() {
        let err = error(&json!({"id": "a", "title": "Alpha", "keywords": "x"}));
        assert_eq!(
            err.message,
            "`keywords` must be an array of strings, not a string"
        );
    }

    #[test]
    fn non_string_keyword() {
        let err = error(&json!({"id": "a", "title": "Alpha", "keywords": ["x", 1]}));
        assert_eq!(err.field.as_deref(), Some("keywords[1]"));
        assert_eq!(err.message, "`keywords[1]` must be a string, not a number");
    }

    #[test]
    fn subtitle_wrong_type() {
        let err = error(&json!({"id": "a", "title": "Alpha", "subtitle": true}));
        assert_eq!(err.message, "`subtitle` must be a string, not a boolean");
    }

    #[test]
    fn preview_must_be_object() {
        let err = error(&json!({"id": "a", "title": "Alpha", "preview": "text"}));
        assert_eq!(err.message, "`preview` must be an object, not a string");
    }

    #[test]
    fn symbol_icon() {
        let (item, _) =
            parse(&json!({"id": "a", "title": "A", "icon": {"symbol": "doc.on.clipboard"}}))
                .unwrap();
        assert_eq!(item.icon, Some(Icon::Symbol("doc.on.clipboard".into())));
    }

    #[test]
    fn every_icon_kind() {
        for (kind, expected) in [
            ("path", Icon::Path("/a.png".into())),
            ("app", Icon::App("/a.png".into())),
            ("emoji", Icon::Emoji("/a.png".into())),
        ] {
            let (item, _) =
                parse(&json!({"id": "a", "title": "A", "icon": {kind: "/a.png"}})).unwrap();
            assert_eq!(item.icon, Some(expected));
        }
    }

    #[test]
    fn ambiguous_icon() {
        let err =
            error(&json!({"id": "a", "title": "A", "icon": {"path": "/a.png", "emoji": "x"}}));
        assert_eq!(
            err.message,
            "an icon must have exactly one of `path`, `app`, `symbol` or `emoji`"
        );
    }

    #[test]
    fn icon_with_unknown_kind_or_bad_value() {
        let err = error(&json!({"id": "a", "title": "A", "icon": {"url": "x"}}));
        assert_eq!(err.field.as_deref(), Some("icon"));
        let err = error(&json!({"id": "a", "title": "A", "icon": {"symbol": ""}}));
        assert_eq!(
            err.message,
            "`icon.symbol` must be a non-empty string, not an empty string"
        );
        let err = error(&json!({"id": "a", "title": "A", "icon": "folder"}));
        assert_eq!(err.message, "`icon` must be an object, not a string");
    }

    #[test]
    fn nested_data_survives() {
        let data = json!({"url": "u", "tags": [1, {"x": null}]});
        let (item, _) = parse(&json!({"id": "a", "title": "A", "data": data})).unwrap();
        assert_eq!(serde_json::to_value(&item).unwrap()["data"], data);
    }

    #[test]
    fn misspelled_field() {
        let (item, unknown) =
            parse(&json!({"id": "a", "title": "Alpha", "subtitel": "x"})).unwrap();
        assert_eq!(item.subtitle, None);
        assert_eq!(
            unknown,
            [UnknownField {
                name: "subtitel".into(),
                suggestion: Some("subtitle")
            }]
        );
    }

    #[test]
    fn unrelated_unknown_field_has_no_suggestion() {
        let (_, unknown) =
            parse(&json!({"id": "a", "title": "A", "Title2": 1, "url": "x"})).unwrap();
        let suggestions: Vec<_> = unknown.iter().map(|u| u.suggestion).collect();
        assert_eq!(suggestions, [Some("title"), None]);
    }

    #[test]
    fn not_an_object() {
        let err = error(&json!(["a"]));
        assert_eq!(err.field, None);
        assert_eq!(err.message, "an item must be a JSON object, not an array");
    }

    #[test]
    fn edit_distances() {
        assert_eq!(edit_distance("subtitel", "subtitle"), 2);
        assert_eq!(edit_distance("", "id"), 2);
        assert_eq!(edit_distance("title", "title"), 0);
    }
}
