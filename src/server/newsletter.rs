//! The addresses that end in a mail: signing up for the newsletter and leaving it (/api/newsletter), suggestions to the
//! owner (/api/suggest), the pictures of the letters, and the admin page's part, where letters are written and sent.
use super::admin::{admin_email, change_allowed, private};
use super::*;
use crate::letter::Letter;
use crate::newsletter::{Refused, Steer};
use axum::body::Bytes;
use serde::Deserialize;
use serde_json::{Value, json};

/// A sign-up is an address and a word or two; a suggestion has 2000 letters, some of them several bytes long.
const SMALL: usize = 4096;
const LONG: usize = 16_384;

fn answer(status: StatusCode, body: Value) -> Response {
    let mut r = (status, Json(body)).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-store"));
    r
}

fn wrong(status: StatusCode, field: Option<&str>, error: &str) -> Response {
    answer(status, json!({"error": error, "field": field}))
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct SignUp {
    email: String,
    /// The page the form was on.
    place: String,
    /// A field people don't see and robots fill in.
    website: String,
}

pub(super) async fn subscribe<F: Fetcher>(State(app): State<Arc<App<F>>>, headers: HeaderMap, body: Bytes) -> Response {
    let Some(s) = (body.len() <= SMALL).then(|| serde_json::from_slice::<SignUp>(&body).ok()).flatten() else {
        return wrong(StatusCode::BAD_REQUEST, None, "This form could not be read. Reload the page and try again.");
    };
    let ok = || answer(StatusCode::ACCEPTED, json!({"ok": true}));
    if !s.website.is_empty() {
        return ok();
    }
    match app.newsletter.subscribe(&s.email, &s.place, client_ip(&headers).as_deref(), now_secs()) {
        Ok(()) => ok(),
        Err(Refused::Closed) => wrong(StatusCode::SERVICE_UNAVAILABLE, None, "The newsletter is not open yet. Try again in a few days."),
        Err(Refused::BadAddress) => {
            wrong(StatusCode::BAD_REQUEST, Some("email"), "That does not look like an email address. Check it for typos, like name@example.com.")
        }
        Err(Refused::TooMany) => wrong(StatusCode::TOO_MANY_REQUESTS, None, "Too many sign-ups right now. Try again in an hour."),
        Err(Refused::Empty | Refused::Failed) => wrong(StatusCode::BAD_GATEWAY, None, "That did not work. Try again in a minute."),
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Suggestion {
    text: String,
    /// Where an answer can go; may be empty.
    email: String,
    place: String,
    website: String,
}

pub(super) async fn suggest<F: Fetcher>(State(app): State<Arc<App<F>>>, headers: HeaderMap, body: Bytes) -> Response {
    let Some(s) = (body.len() <= LONG).then(|| serde_json::from_slice::<Suggestion>(&body).ok()).flatten() else {
        return wrong(StatusCode::BAD_REQUEST, None, "This form could not be read. Reload the page and try again.");
    };
    let ok = || answer(StatusCode::ACCEPTED, json!({"ok": true}));
    if !s.website.is_empty() {
        return ok();
    }
    let owner = std::env::var("ADMIN_EMAILS").ok().and_then(|v| Some(v.split(',').next()?.trim().to_string())).filter(|v| !v.is_empty());
    match app.newsletter.suggest(owner.as_deref(), &s.text, &s.email, &s.place, client_ip(&headers).as_deref()).await {
        Ok(()) => ok(),
        Err(Refused::Empty) => wrong(StatusCode::BAD_REQUEST, Some("text"), "Write your suggestion first."),
        Err(Refused::BadAddress) => {
            wrong(StatusCode::BAD_REQUEST, Some("email"), "That does not look like an email address. Check it for typos, or leave it empty.")
        }
        Err(Refused::TooMany) => wrong(StatusCode::TOO_MANY_REQUESTS, None, "Too many suggestions right now. Try again in an hour."),
        Err(Refused::Closed | Refused::Failed) => wrong(StatusCode::BAD_GATEWAY, None, "It could not be sent. Your text is still here, try again in a minute."),
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Key {
    key: String,
}

fn key_of(body: &Bytes) -> String {
    serde_json::from_slice::<Key>(body).unwrap_or_default().key
}

/// Always the same answer, so a guessed key learns nothing.
pub(super) async fn unsubscribe<F: Fetcher>(State(app): State<Arc<App<F>>>, body: Bytes) -> Response {
    app.newsletter.unsubscribe(&key_of(&body));
    answer(StatusCode::OK, json!({"ok": true}))
}

#[derive(Deserialize)]
pub(super) struct OneClick {
    #[serde(default)]
    t: String,
}

/// The mail program's own unsubscribe button (RFC 8058): a POST with the key in the address. Opening the address does
/// nothing, so a scanner that follows every link in a mail unsubscribes nobody.
pub(super) async fn one_click<F: Fetcher>(State(app): State<Arc<App<F>>>, Query(q): Query<OneClick>) -> Response {
    app.newsletter.unsubscribe(&q.t);
    answer(StatusCode::OK, json!({"ok": true}))
}

#[derive(Deserialize)]
pub(super) struct Title {
    #[serde(default)]
    title: String,
}

/// /letters/<picture>.gif?title=...: the picture at the top of a letter.
pub(super) async fn letter_picture<F: Fetcher>(
    State(app): State<Arc<App<F>>>,
    Path(file): Path<String>,
    Query(q): Query<Title>,
    headers: HeaderMap,
) -> Response {
    let not_found = || (StatusCode::NOT_FOUND, "not found").into_response();
    let Some(picture) = file.strip_suffix(".gif").map(str::to_string) else { return not_found() };
    if client_ip(&headers).is_some_and(|ip| !app.ip_renders.take(&ip)) {
        return (StatusCode::TOO_MANY_REQUESTS, "too many").into_response();
    }
    let _slot = app.renders.clone().acquire_owned().await;
    let (assets, title) = (app.assets.clone(), params::text(&q.title));
    match tokio::task::spawn_blocking(move || crate::decorations::letter(&assets, &picture, &title)).await {
        Ok(Some(gif)) => ([(header::CONTENT_TYPE, "image/gif"), (header::CACHE_CONTROL, "public, max-age=2592000")], gif).into_response(),
        _ => not_found(),
    }
}

/// The numbers, the letters sent, and the letters to start from.
pub(super) async fn admin_newsletter<F: Fetcher>(State(app): State<Arc<App<F>>>, req: axum::extract::Request) -> Response {
    if admin_email(&app, req).await.is_none() {
        return private((StatusCode::NOT_FOUND, "not found").into_response());
    }
    let mut pictures = vec!["post"];
    pictures.extend(app.assets.scene_names());
    private(
        Json(json!({
            "list": app.newsletter.overview(),
            "pictures": pictures,
            "letters": {
                "version": Letter::version(),
                "news": Letter::news(),
                "welcome": Letter::welcome(),
            },
        }))
        .into_response(),
    )
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Order {
    letter: Letter,
    email: String,
}

/// /admin/newsletter/<what>, with a letter or an address in the body.
pub(super) async fn admin_newsletter_do<F: Fetcher>(
    State(app): State<Arc<App<F>>>,
    Path(what): Path<String>,
    req: axum::extract::Request,
) -> Response {
    let (head, body) = req.into_parts();
    let bare = || axum::extract::Request::from_parts(head.clone(), axum::body::Body::empty());
    let not_found = || private((StatusCode::NOT_FOUND, "not found").into_response());
    if !change_allowed(&app, bare()).await {
        return not_found();
    }
    let Ok(body) = axum::body::to_bytes(body, 200_000).await else { return not_found() };
    let Ok(order) = serde_json::from_slice::<Order>(&body) else { return not_found() };
    let (news, now) = (&app.newsletter, now_secs());
    let steer = |to| {
        news.steer(to, now);
        Ok(json!({"ok": true}))
    };
    let done: Result<Value, String> = match what.as_str() {
        "preview" => Ok(json!({"html": news.preview(&order.letter), "problem": order.letter.problem()})),
        "test" => {
            let me = admin_email(&app, bare()).await.filter(|e| !e.is_empty());
            news.test(&order.letter, me.as_deref()).await.map(|to| json!({"to": to}))
        }
        "send" => news.send(order.letter, now).map(|n| json!({"readers": n})).map_err(String::from),
        "stop" => steer(Steer::Stop),
        "continue" => steer(Steer::GoOn),
        "end" => steer(Steer::End),
        "remove" => Ok(json!({"removed": news.remove(&order.email)})),
        _ => return not_found(),
    };
    private(match done {
        Ok(v) => Json(v).into_response(),
        Err(why) => (StatusCode::CONFLICT, Json(json!({"error": why}))).into_response(),
    })
}
