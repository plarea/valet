//! Serves local preview images at `valetpreview://localhost/<path>`, where
//! `<path>` is a percent-encoded absolute path (`preview-pane` spec, design
//! D6). Only regular image files under the size limit are served.

use std::fs;
use std::path::Path;

use tauri::UriSchemeResponder;
use tauri::http::{Request, Response, StatusCode, header};
use valet_core::preview::{IMAGE_LIMIT, has_image_extension};

pub use valet_core::preview::IMAGE_SCHEME as SCHEME;

/// Answers an image request on a worker thread.
pub fn respond(request: &Request<Vec<u8>>, responder: UriSchemeResponder) {
    let path = crate::icons::decode(request.uri().path().trim_start_matches('/'));
    std::thread::spawn(move || {
        let response = match read(&path) {
            Some((bytes, mime)) => Response::builder()
                .header(header::CONTENT_TYPE, mime)
                .header(header::CACHE_CONTROL, "no-cache")
                .body(bytes),
            None => Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Vec::new()),
        };
        if let Ok(response) = response {
            responder.respond(response);
        }
    });
}

/// The file's bytes and media type, if it may be served.
fn read(path: &str) -> Option<(Vec<u8>, &'static str)> {
    let mime = media_type(path)?;
    let metadata = fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > IMAGE_LIMIT {
        return None;
    }
    Some((fs::read(path).ok()?, mime))
}

/// The media type of an absolute image path; `None` for anything else.
fn media_type(path: &str) -> Option<&'static str> {
    if !path.starts_with('/') || !has_image_extension(path) {
        return None;
    }
    let ext = Path::new(path).extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{media_type, read};

    #[test]
    fn only_absolute_image_paths() {
        assert_eq!(media_type("/a/Shot.PNG"), Some("image/png"));
        assert_eq!(media_type("/a/b.jpeg"), Some("image/jpeg"));
        assert_eq!(media_type("/etc/hosts"), None);
        assert_eq!(media_type("a.png"), None);
    }

    #[test]
    fn serves_files_not_directories() {
        let dir = tempfile::TempDir::new().unwrap();
        let file = dir.path().join("a.png");
        std::fs::write(&file, b"png").unwrap();
        assert_eq!(
            read(file.to_str().unwrap()),
            Some((b"png".to_vec(), "image/png"))
        );
        let folder = dir.path().join("b.png");
        std::fs::create_dir(&folder).unwrap();
        assert_eq!(read(folder.to_str().unwrap()), None);
    }
}
