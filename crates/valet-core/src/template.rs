//! `{{path}}` templates used in config `exec`, `with`, `args` and `item`.
//!
//! A template is text with placeholders such as `{{data.url}}` or
//! `{{items[0].title}}`. It is parsed when the config is loaded and rendered
//! against a JSON value. There are no expressions, filters or escapes.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

/// A parsed template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    source: String,
    segments: Vec<Segment>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Segment {
    Text(String),
    Path { text: String, parts: Vec<Part> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Field(String),
    Index(usize),
}

/// Why a template string could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxError(String);

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SyntaxError {}

/// A placeholder whose path has no value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderError {
    /// The path as written in the template, e.g. `data.sshUrl`.
    pub path: String,
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{{{{{}}}}}` has no value", self.path)
    }
}

impl std::error::Error for RenderError {}

impl Template {
    /// The template as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.source
    }

    /// The placeholder paths, as written, in order.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.segments.iter().filter_map(|segment| match segment {
            Segment::Path { text, .. } => Some(text.as_str()),
            Segment::Text(_) => None,
        })
    }

    /// Renders the template against `context`.
    ///
    /// Strings are inserted as they are, numbers and booleans as JSON text,
    /// arrays and objects as compact JSON.
    ///
    /// # Errors
    ///
    /// Fails with the first placeholder whose path is missing or `null`.
    pub fn render(&self, context: &Value) -> Result<String, RenderError> {
        let mut out = String::new();
        for segment in &self.segments {
            match segment {
                Segment::Text(text) => out.push_str(text),
                Segment::Path { text, parts } => {
                    let value =
                        lookup(context, parts).ok_or_else(|| RenderError { path: text.clone() })?;
                    out.push_str(&stringify(value));
                }
            }
        }
        Ok(out)
    }
}

fn lookup<'a>(mut value: &'a Value, parts: &[Part]) -> Option<&'a Value> {
    for part in parts {
        value = match part {
            Part::Field(name) => value.as_object()?.get(name)?,
            Part::Index(index) => value.as_array()?.get(*index)?,
        };
    }
    (!value.is_null()).then_some(value)
}

fn stringify(value: &Value) -> Cow<'_, str> {
    match value {
        Value::String(text) => Cow::Borrowed(text),
        other => Cow::Owned(other.to_string()),
    }
}

impl FromStr for Template {
    type Err = SyntaxError;

    fn from_str(source: &str) -> Result<Self, Self::Err> {
        let mut segments = Vec::new();
        let mut rest = source;
        while let Some(start) = rest.find("{{") {
            if start > 0 {
                segments.push(Segment::Text(rest[..start].to_owned()));
            }
            let after = &rest[start + 2..];
            let Some(end) = after.find("}}") else {
                return Err(SyntaxError(format!(
                    "unclosed placeholder in `{source}`: `{{{{` has no matching `}}}}`"
                )));
            };
            let text = after[..end].trim();
            segments.push(Segment::Path {
                parts: parse_path(text).map_err(|reason| {
                    SyntaxError(format!(
                        "invalid placeholder `{{{{{text}}}}}` in `{source}`: {reason}"
                    ))
                })?,
                text: text.to_owned(),
            });
            rest = &after[end + 2..];
        }
        if !rest.is_empty() {
            segments.push(Segment::Text(rest.to_owned()));
        }
        Ok(Self {
            source: source.to_owned(),
            segments,
        })
    }
}

fn parse_path(text: &str) -> Result<Vec<Part>, &'static str> {
    const EXPECTED: &str = "expected a field path such as `data.url` or `items[0]`";
    if text.is_empty() {
        return Err("the placeholder is empty");
    }
    let mut parts = Vec::new();
    let mut chars = text.char_indices().peekable();
    let mut expect_field = true;
    while let Some(&(start, c)) = chars.peek() {
        if expect_field {
            if !(c.is_ascii_alphabetic() || c == '_') {
                return Err(EXPECTED);
            }
            let mut end = start;
            while let Some(&(i, c)) = chars.peek() {
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    end = i + c.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }
            parts.push(Part::Field(text[start..end].to_owned()));
            expect_field = false;
            continue;
        }
        chars.next();
        match c {
            '.' => expect_field = true,
            '[' => {
                let mut digits = String::new();
                loop {
                    match chars.next() {
                        Some((_, ']')) if !digits.is_empty() => break,
                        Some((_, d)) if d.is_ascii_digit() => digits.push(d),
                        _ => return Err(EXPECTED),
                    }
                }
                parts.push(Part::Index(digits.parse().map_err(|_| EXPECTED)?));
            }
            _ => return Err(EXPECTED),
        }
    }
    if expect_field {
        return Err(EXPECTED);
    }
    Ok(parts)
}

impl fmt::Display for Template {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.source)
    }
}

impl Serialize for Template {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.source)
    }
}

impl<'de> Deserialize<'de> for Template {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let source = String::deserialize(deserializer)?;
        source.parse().map_err(serde::de::Error::custom)
    }
}

impl JsonSchema for Template {
    fn schema_name() -> Cow<'static, str> {
        "Template".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "Text with `{{path}}` placeholders, e.g. `{{data.url}}`, filled in from the selected item.",
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn template(text: &str) -> Template {
        text.parse().unwrap()
    }

    #[test]
    fn item_field_in_an_argument() {
        let item = json!({"id": "x", "data": {"url": "https://a b"}});
        assert_eq!(
            template("{{data.url}}").render(&item).unwrap(),
            "https://a b"
        );
        assert_eq!(template("open").render(&item).unwrap(), "open");
    }

    #[test]
    fn missing_field() {
        let err = template("{{data.sshUrl}}")
            .render(&json!({"data": {}}))
            .unwrap_err();
        assert_eq!(err.path, "data.sshUrl");
        assert_eq!(err.to_string(), "`{{data.sshUrl}}` has no value");
        let err = template("{{ data.x }}")
            .render(&json!({"data": {"x": null}}))
            .unwrap_err();
        assert_eq!(err.path, "data.x");
    }

    #[test]
    fn malformed_template() {
        let err = "{{data.url".parse::<Template>().unwrap_err();
        assert!(err.to_string().starts_with("unclosed placeholder"), "{err}");
        for bad in [
            "{{}}", "{{a b}}", "{{.a}}", "{{a.}}", "{{a[x]}}", "{{a[]}}", "{{1a}}",
        ] {
            assert!(bad.parse::<Template>().is_err(), "{bad} should be rejected");
        }
    }

    #[test]
    fn mixed_text_indexes_and_types() {
        let context = json!({"number": 48, "title": "fix", "tags": ["a", "b"], "flag": true, "obj": {"k": 1}});
        assert_eq!(
            template("#{{number}} {{ title }} [{{tags[1]}}] {{flag}} {{obj}}")
                .render(&context)
                .unwrap(),
            r#"#48 fix [b] true {"k":1}"#
        );
        let paths: Vec<_> = template("{{a.b}}-{{c[0]}}")
            .paths()
            .map(str::to_owned)
            .collect();
        assert_eq!(paths, ["a.b", "c[0]"]);
    }

    #[test]
    fn deserializes_from_string() {
        let t: Template = serde_json::from_str(r#""x {{y}}""#).unwrap();
        assert_eq!(t.as_str(), "x {{y}}");
        assert!(serde_json::from_str::<Template>(r#""{{""#).is_err());
    }
}
