//! The item: the structured value every source produces and every action
//! receives.
//!
//! The format, as plugin authors see it, is documented in
//! `docs/reference/items.md`. Ranking and the launcher wrap items in their own
//! types; they never add fields to [`Item`].

mod validate;

use std::fmt;
use std::path::PathBuf;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

pub use validate::{
    FieldError, KNOWN_FIELDS, UnknownField, item_from_object, item_from_value, type_name,
};

/// An item identifier: a non-empty string, stable within one source.
///
/// It keeps the selection stable while results stream in and is the key for
/// deduplication, caching and frecency.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct ItemId(String);

impl ItemId {
    /// Creates an id, or returns `None` if `id` is empty or only whitespace.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Option<Self> {
        let id = id.into();
        if id.trim().is_empty() {
            None
        } else {
            Some(Self(id))
        }
    }

    /// The id as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ItemId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let id = String::deserialize(deserializer)?;
        Self::new(id).ok_or_else(|| D::Error::custom("item id must not be empty"))
    }
}

/// An item's icon. Serialized as an object with exactly one key, e.g.
/// `{"symbol": "folder"}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Icon {
    /// An image file.
    Path(PathBuf),
    /// An application, by bundle identifier or path; shows the app's icon.
    App(String),
    /// The name of one of Valet's icons ([`SYMBOLS`]). Items may name any
    /// symbol; an unknown one is drawn as the row's default icon.
    Symbol(String),
    /// An emoji or other short text.
    Emoji(String),
}

/// The names of Valet's icons, the values `symbol` may take in the
/// configuration. The launcher draws each one (`ui/icons.js`); a test keeps
/// the two lists identical.
pub const SYMBOLS: [&str; 17] = [
    "app",
    "apps",
    "chevron",
    "clipboard",
    "clock",
    "command",
    "eye-off",
    "file",
    "folder",
    "globe",
    "pr",
    "reload",
    "repo",
    "search",
    "spinner",
    "tabs",
    "warning",
];

/// A structured result passed between sources, the launcher and actions.
///
/// Construct items with [`Item::new`] or parse them with [`item_from_value`]
/// (or `serde`), which enforce the validation rules of the `item-model` spec.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Item {
    /// Stable identifier within the source.
    pub id: ItemId,
    /// Displayed and searched. Never empty when parsed.
    pub title: String,
    /// Displayed and searched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Searched but not displayed.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    /// Shown next to the title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// What the details pane shows; kept as given and read by
    /// [`crate::preview::Preview::parse`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<Map<String, Value>>,
    /// Arbitrary JSON passed to actions unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl Item {
    /// Creates an item with only an id and a title.
    #[must_use]
    pub fn new(id: ItemId, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            subtitle: None,
            keywords: Vec::new(),
            icon: None,
            preview: None,
            data: None,
        }
    }
}

impl<'de> Deserialize<'de> for Icon {
    /// Parses the one-key object form, e.g. `{"symbol": "folder"}`.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        validate::icon(Value::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

impl<'de> Deserialize<'de> for Item {
    /// Parses with the same rules as source output; unknown fields are ignored.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        item_from_value(value)
            .map(|(item, _unknown)| item)
            .map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(value: &Value) -> Item {
        item_from_value(value.clone()).expect("valid item").0
    }

    #[test]
    fn absent_fields_are_omitted() {
        let out = serde_json::to_value(Item::new(ItemId::new("a").unwrap(), "Alpha")).unwrap();
        assert_eq!(out, json!({"id": "a", "title": "Alpha"}));
    }

    #[test]
    fn action_input_is_an_array_in_selection_order() {
        let a = item(&json!({"id": "a", "title": "Alpha"}));
        let b = item(&json!({"id": "b", "title": "Beta", "data": {"n": 1}}));
        let out = serde_json::to_value(vec![a, b]).unwrap();
        assert_eq!(
            out,
            json!([{"id": "a", "title": "Alpha"}, {"id": "b", "title": "Beta", "data": {"n": 1}}])
        );
    }

    #[test]
    fn round_trip_full_item() {
        let input = json!({
            "id": "https://github.com/plarea/valet",
            "title": "valet",
            "subtitle": "Keyboard launcher",
            "keywords": ["launcher", "rust"],
            "icon": {"symbol": "folder"},
            "preview": {"markdown": "# valet"},
            "data": {"sshUrl": "git@github.com:plarea/valet.git"}
        });
        let parsed = item(&input);
        let out = serde_json::to_value(&parsed).unwrap();
        assert_eq!(out, input);
        assert_eq!(item(&out), parsed);
    }

    #[test]
    fn deserialize_uses_validation() {
        let err = serde_json::from_str::<Item>(r#"{"id": 42, "title": "x"}"#).unwrap_err();
        assert!(
            err.to_string()
                .contains("`id` must be a string, not a number")
        );
        let items: Vec<Item> =
            serde_json::from_str(r#"[{"id": "a", "title": "A", "extra": 1}]"#).unwrap();
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn item_id_rejects_blank() {
        assert!(ItemId::new(" ").is_none());
        assert!(serde_json::from_str::<ItemId>(r#""""#).is_err());
        assert_eq!(ItemId::new("x").unwrap().to_string(), "x");
    }

    #[test]
    fn icon_serializes_as_one_key_object() {
        let out = serde_json::to_value(Icon::Path("/a.png".into())).unwrap();
        assert_eq!(out, json!({"path": "/a.png"}));
    }
}
