//! The site's pages and files, and the scene paintings the pages show.
use super::*;
use crate::scene::Shot;

mod embedded_static {
    include!(concat!(env!("OUT_DIR"), "/static_files.rs"));
}

pub(super) fn content_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, e)| e).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "xml" => "application/xml; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "png" => "image/png",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

/// An embedded page as text, for one that says something about somebody.
pub(super) fn static_text(path: &str) -> Option<&'static str> {
    embedded_static::STATIC_FILES.iter().find(|(n, _)| *n == path).and_then(|(_, b)| std::str::from_utf8(b).ok())
}

/// A file from the embedded static/ table, matched exactly, so no path can reach anything else.
pub(super) fn static_file(path: &str, cache: &'static str) -> Response {
    match embedded_static::STATIC_FILES.iter().find(|(n, _)| *n == path) {
        Some((_, bytes)) => {
            ([(header::CONTENT_TYPE, content_type(path)), (header::CACHE_CONTROL, cache)], *bytes).into_response()
        }
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

/// A scene without words, for the pages: `<scene>/<picture>[-night].webp`, standing still, one of the scene's PICTURES.
/// A picture of the fire also comes as `<picture>[-night]-move.webp`, its 48 moments under one another, for the film at
/// /year.
pub(super) async fn art<F: Fetcher>(State(app): State<Arc<App<F>>>, Path((scene, file)): Path<(String, String)>) -> Response {
    let name = file.strip_suffix(".webp").unwrap_or("");
    if name.starts_with("streak-") && name.ends_with("-move") {
        return match crate::scene::file(&format!("{scene}/{file}")) {
            Some(bytes) => ([(header::CONTENT_TYPE, "image/webp"), (header::CACHE_CONTROL, ASSET)], bytes).into_response(),
            None => (StatusCode::NOT_FOUND, "not found").into_response(),
        };
    }
    let day = name.strip_suffix("-night").unwrap_or(name);
    let picture = crate::scene::PICTURES.into_iter().find(|&p| p == day);
    let shot = picture.map(|picture| Shot { scene, picture, night: name != day, movement: false, themed: false, chunky: false, mark: None });
    match shot.and_then(|s| app.assets.backdrop(&s)).and_then(|b| crate::encode::still(&b.first).ok()) {
        Some(bytes) => ([(header::CONTENT_TYPE, "image/webp"), (header::CACHE_CONTROL, ASSET)], bytes).into_response(),
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}
