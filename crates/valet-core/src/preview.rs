//! What the details pane shows for an item (`preview-pane` spec, design D1,
//! D5, D6): the item's `preview` object read leniently, Markdown rendered to
//! safe HTML, and URLs for local preview images.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};
use serde::Serialize;
use serde_json::{Map, Value};

/// The URI scheme the app serves preview images on.
pub const IMAGE_SCHEME: &str = "valetpreview";

/// File extensions served as preview images.
pub const IMAGE_EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "svg"];

/// The largest preview image served, in bytes.
pub const IMAGE_LIMIT: u64 = 20 * 1024 * 1024;

/// A preview object, read leniently: wrong types are ignored.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Preview {
    /// The one body shown.
    pub body: Option<Body>,
    /// A URL shown under the item's title.
    pub url: Option<String>,
    /// Details rows, in order.
    pub meta: Vec<Meta>,
    /// The line under "No preview".
    pub message: Option<String>,
}

/// A preview body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// An absolute path to a local image.
    Image(String),
    /// Markdown source.
    Markdown(String),
    /// Plain text, shown in monospace.
    Text(String),
}

/// One details row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Meta {
    /// E.g. `Branch`.
    pub label: String,
    /// E.g. `main`.
    pub value: String,
}

fn string(object: &Map<String, Value>, field: &str) -> Option<String> {
    object.get(field).and_then(Value::as_str).map(str::to_owned)
}

impl Preview {
    /// Reads a `preview` object. Fields of the wrong type, and `meta` entries
    /// without a string label and value, are ignored.
    #[must_use]
    pub fn parse(object: &Map<String, Value>) -> Self {
        let body = string(object, "image")
            .filter(|path| path.starts_with('/'))
            .map(Body::Image)
            .or_else(|| string(object, "markdown").map(Body::Markdown))
            .or_else(|| string(object, "text").map(Body::Text));
        let meta = object
            .get("meta")
            .and_then(Value::as_array)
            .map_or_default(|entries| {
                entries
                    .iter()
                    .filter_map(|entry| {
                        let entry = entry.as_object()?;
                        Some(Meta {
                            label: string(entry, "label")?,
                            value: string(entry, "value")?,
                        })
                    })
                    .collect()
            });
        Self {
            body,
            url: string(object, "url"),
            meta,
            message: string(object, "message"),
        }
    }

    /// Whether there is nothing to show but "No preview".
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.body.is_none() && self.url.is_none()
    }
}

/// Renders Markdown to HTML holding only formatting elements: raw HTML is
/// escaped, links keep only their text and images only their alt text.
#[must_use]
pub fn markdown_html(markdown: &str) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let events = Parser::new_ext(markdown, options).filter_map(|event| match event {
        Event::Html(raw) | Event::InlineHtml(raw) => Some(Event::Text(raw)),
        Event::Start(Tag::Link { .. } | Tag::Image { .. })
        | Event::End(TagEnd::Link | TagEnd::Image) => None,
        other => Some(other),
    });
    let mut out = String::with_capacity(markdown.len() * 3 / 2);
    html::push_html(&mut out, events);
    out
}

/// The URL the launcher loads a local preview image from, or `None` if `path`
/// is not an absolute path with an image extension.
#[must_use]
pub fn image_url(path: &str) -> Option<String> {
    if !path.starts_with('/') || !has_image_extension(path) {
        return None;
    }
    Some(format!("{IMAGE_SCHEME}://localhost/{}", encode(path)))
}

/// Whether `path` ends in one of [`IMAGE_EXTENSIONS`] (any case).
#[must_use]
pub fn has_image_extension(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            IMAGE_EXTENSIONS
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
        })
}

/// Percent-encodes every byte but RFC 3986 unreserved characters.
fn encode(text: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn parse(value: &Value) -> Preview {
        Preview::parse(value.as_object().expect("object"))
    }

    #[test]
    fn markdown_with_details() {
        let preview = parse(&json!({
            "markdown": "# valet",
            "meta": [{"label": "Branch", "value": "main"}],
        }));
        assert_eq!(preview.body, Some(Body::Markdown("# valet".to_owned())));
        assert_eq!(
            preview.meta,
            [Meta {
                label: "Branch".to_owned(),
                value: "main".to_owned()
            }]
        );
        assert!(!preview.is_empty());
    }

    #[test]
    fn wrong_types_are_ignored() {
        let preview = parse(&json!({
            "markdown": 3,
            "text": "hello",
            "meta": [{"label": "x"}, "y", {"label": "a", "value": 1}],
            "url": false,
        }));
        assert_eq!(preview.body, Some(Body::Text("hello".to_owned())));
        assert_eq!(preview.meta, Vec::<Meta>::new());
        assert_eq!(preview.url, None);
    }

    #[test]
    fn body_order() {
        let preview = parse(&json!({"text": "t", "markdown": "m", "image": "/a.png"}));
        assert_eq!(preview.body, Some(Body::Image("/a.png".to_owned())));
        let relative = parse(&json!({"image": "a.png", "text": "t"}));
        assert_eq!(relative.body, Some(Body::Text("t".to_owned())));
    }

    #[test]
    fn header_only_and_empty() {
        let header = parse(&json!({"url": "https://example.com/a"}));
        assert!(!header.is_empty());
        let empty = parse(&json!({"message": "No README", "meta": []}));
        assert!(empty.is_empty());
        assert_eq!(empty.message.as_deref(), Some("No README"));
    }

    #[test]
    fn markdown_is_safe() {
        let html = markdown_html("<script>x</script> [docs](https://example.com) ![logo](a.png)\n");
        assert!(html.contains("&lt;script&gt;"), "{html}");
        assert!(html.contains("docs") && !html.contains("<a"), "{html}");
        assert!(html.contains("logo") && !html.contains("<img"), "{html}");
        let block = markdown_html("<div onclick=\"x()\">hi</div>\n");
        assert!(!block.contains("<div"), "{block}");
    }

    #[test]
    fn markdown_formatting() {
        let html = markdown_html("# valet\n\nA **bold** `code`\n\n```\nvalet init\n```\n");
        assert!(html.contains("<h1>valet</h1>"), "{html}");
        assert!(html.contains("<strong>bold</strong>"), "{html}");
        assert!(
            html.contains("<pre><code>valet init\n</code></pre>"),
            "{html}"
        );
    }

    #[test]
    fn image_urls() {
        assert_eq!(
            image_url("/Users/me/Shot 1.PNG").as_deref(),
            Some("valetpreview://localhost/%2FUsers%2Fme%2FShot%201.PNG")
        );
        assert_eq!(image_url("/etc/hosts"), None);
        assert_eq!(image_url("shot.png"), None);
    }
}
