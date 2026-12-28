//! /api/year/<login>: what the film at /year is made from, as JSON. The page draws and saves the film in the visitor's
//! own browser, so a film costs the server no more than a card's numbers.
use super::*;
use crate::dates::civil_from_days;
use crate::stats::YEAR;

pub(super) async fn year<F: Fetcher>(State(app): State<Arc<App<F>>>, Path(login): Path<String>, headers: HeaderMap) -> Response {
    let login = login.to_lowercase();
    if !params::valid_login(&login) {
        return answer(StatusCode::BAD_REQUEST, "error", serde_json::json!({}));
    }
    let now = now_secs();
    if app.store.people.is_blocked(&login) {
        return answer(StatusCode::FORBIDDEN, "removed", serde_json::json!({}));
    }
    let wait = |secs: u64| answer(StatusCode::ACCEPTED, "placeholder", serde_json::json!({ "wait": secs }));
    if let Some((s, fresh)) = app.store.get(&login, now) {
        let old = s.year.len() != YEAR as usize; // saved before 2.8, without the days
        if !fresh || old {
            app.queue.refresh(&login);
        }
        if old {
            return wait(10);
        }
        if person_asking(&headers).is_some() {
            app.store.people.card(&login, &format!("/year?u={login}"), false, now);
        }
        let (y, m, d) = civil_from_days(s.year_to - YEAR + 1);
        let year = serde_json::json!({
            "name": if s.name.is_empty() { &s.login } else { &s.name },
            "from": format!("{y}-{m:02}-{d:02}"),
            "days": s.year,
            "languages": s.languages.iter().map(|(l, _)| l).collect::<Vec<_>>(),
        });
        return answer(StatusCode::OK, "year", year);
    }
    if app.store.is_unknown(&login, now) {
        return answer(StatusCode::NOT_FOUND, "unknown", serde_json::json!({}));
    }
    match app.queue.enqueue(&login, client_ip(&headers).as_deref()) {
        Enqueued::Waiting { eta_secs, .. } => wait(eta_secs),
        Enqueued::Full | Enqueued::IpLimited => answer(StatusCode::TOO_MANY_REQUESTS, "busy", serde_json::json!({})),
        Enqueued::Failed => answer(StatusCode::BAD_GATEWAY, "failed", serde_json::json!({})),
    }
}

fn answer(status: StatusCode, kind: &'static str, body: serde_json::Value) -> Response {
    (status, [(header::CACHE_CONTROL, NO_CACHE), (HeaderName::from_static("x-questlog"), kind)], Json(body)).into_response()
}
