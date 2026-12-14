//! Serves app icons to the frontend at `valeticon://localhost/<app>`, where
//! `<app>` is a percent-encoded path or bundle identifier (app-icons D1).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use tauri::UriSchemeResponder;
use tauri::http::{Request, Response, StatusCode, header};

/// The URI scheme.
pub const SCHEME: &str = "valeticon";

/// Rendered size in pixels (28-point rows at 2x, rounded up).
const SIZE: u16 = 64;

type Cache = Mutex<HashMap<String, Option<Arc<Vec<u8>>>>>;

fn cache() -> &'static Cache {
    static CACHE: OnceLock<Cache> = OnceLock::new();
    CACHE.get_or_init(Cache::default)
}

/// Answers an icon request on a worker thread.
pub fn respond(request: &Request<Vec<u8>>, responder: UriSchemeResponder) {
    let app = decode(request.uri().path().trim_start_matches('/'));
    std::thread::spawn(move || {
        let png = icon(&app);
        let response = match png {
            Some(png) => Response::builder()
                .header(header::CONTENT_TYPE, "image/png")
                .header(header::CACHE_CONTROL, "max-age=3600")
                .body(png.as_ref().clone()),
            None => Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Vec::new()),
        };
        if let Ok(response) = response {
            responder.respond(response);
        }
    });
}

fn icon(app: &str) -> Option<Arc<Vec<u8>>> {
    if let Some(cached) = cache().lock().ok()?.get(app) {
        return cached.clone();
    }
    let rendered = render(app).map(Arc::new);
    if let Ok(mut cache) = cache().lock() {
        cache.insert(app.to_owned(), rendered.clone());
    }
    rendered
}

#[cfg(target_os = "macos")]
fn render(app: &str) -> Option<Vec<u8>> {
    valet_platform::icon::png(app, SIZE)
}

#[cfg(not(target_os = "macos"))]
fn render(_app: &str) -> Option<Vec<u8>> {
    let _ = SIZE;
    None
}

/// Decodes `%XX` escapes (the frontend uses `encodeURIComponent`).
pub fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && let Some(hex) = text.get(index + 1..index + 3)
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            out.push(byte);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::decode;

    #[test]
    fn decodes_paths() {
        assert_eq!(
            decode("%2FApplications%2FVisual%20Studio%20Code.app"),
            "/Applications/Visual Studio Code.app"
        );
        assert_eq!(decode("com.apple.finder"), "com.apple.finder");
        assert_eq!(decode("%E2%9C%93%zz"), "✓%zz");
    }
}
