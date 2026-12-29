//! /api/year/<login>: what the film at /year is made from, as JSON. The page draws and saves the film in the visitor's
//! own browser, so a film costs the server no more than a card's numbers. A link to somebody's year, /year?u=<login>,
//! is the same page with their name, numbers and picture in what chats and sites show of it.
use super::*;
use crate::card::{EDGE, Ink};
use crate::dates::civil_from_days;
use crate::fmt::grouped;
use crate::letters::stamp;
use crate::scene::Shot;
use crate::stats::YEAR;
use axum::extract::RawQuery;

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

/// Somebody whose year is saved and has something in it: their numbers, their name, contributions and days with any.
fn known<F: Fetcher>(app: &App<F>, login: &str) -> Option<(UserStats, String, u64, usize)> {
    let login = login.to_lowercase();
    if !params::valid_login(&login) || app.store.people.is_blocked(&login) {
        return None;
    }
    let s = app.store.get(&login, now_secs())?.0;
    let (all, days) = (s.year.iter().map(|&n| n as u64).sum(), s.year.iter().filter(|&&n| n > 0).count());
    let name = if s.name.is_empty() { s.login.clone() } else { s.name.clone() };
    (s.year.len() == YEAR as usize && days > 0).then_some((s, name, all, days))
}

fn numbers(all: u64, days: usize) -> (String, String) {
    let s = |one: bool| if one { "" } else { "s" };
    (format!("contribution{}", s(all == 1)), format!("on {days} day{}", s(days == 1)))
}

pub(super) async fn page<F: Fetcher>(State(app): State<Arc<App<F>>>, RawQuery(q): RawQuery) -> Response {
    let login = q.as_deref().unwrap_or("").split('&').find_map(|p| p.strip_prefix("u=")).unwrap_or("");
    let (Some((s, name, all, days)), Some(html)) = (known(&app, login), static_text("year.html")) else {
        return static_file("year.html", PAGE);
    };
    let (what, on) = numbers(all, days);
    // each tag stands in the page twice: as itself, and quoted in the script that takes the page over
    let mut html = html.replace(
        "https://questlog.cc/static/og/year.png?v=2",
        &format!("https://questlog.cc/api/year/{}/picture.png?v={}", s.login.to_lowercase(), s.year_to),
    );
    for (tag, from, to) in [
        ("og:title", "Your GitHub year,", format!("{name}'s GitHub year,")),
        ("twitter:title", "Your GitHub year,", format!("{name}'s GitHub year,")),
        ("og:description", "Every day you contributed plays", format!("{} {what} {on}. Every one of those days plays", grouped(all))),
        ("twitter:description", "Every day you contributed plays", format!("{} {what} {on}. Every one of those days plays", grouped(all))),
        ("og:url", "https://questlog.cc/year", format!("https://questlog.cc/year?u={name}")),
    ] {
        for between in ["\" content=\"", "\\\",\\\"content\\\":\\\""] {
            html = html.replace(&format!("{tag}{between}{from}"), &format!("{tag}{between}{to}"));
        }
    }
    ([(header::CONTENT_TYPE, content_type(".html")), (header::CACHE_CONTROL, PAGE)], html).into_response()
}

/// The picture beside that link, 1200x630.
pub(super) async fn picture<F: Fetcher>(State(app): State<Arc<App<F>>>, Path(login): Path<String>, headers: HeaderMap) -> Response {
    let Some((_, name, all, days)) = known(&app, &login) else {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    };
    let png = |bytes: Vec<u8>| ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, DEMO)], bytes).into_response();
    let key = cache::key(&["year", &name, &all.to_string(), &days.to_string()]);
    if let Some(kept) = app.cache.get(key) {
        return png((*kept).clone());
    }
    let busy = || (StatusCode::SERVICE_UNAVAILABLE, [(header::CACHE_CONTROL, NO_CACHE)], BUSY).into_response();
    if client_ip(&headers).is_some_and(|ip| !app.ip_renders.take(&ip)) {
        return busy();
    }
    let Ok(Ok(permit)) = tokio::time::timeout(SHED_AFTER, app.renders.clone().acquire_owned()).await else { return busy() };
    let keep = app.clone();
    let drawn = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let bytes = Arc::new(draw(&keep.assets, &name, all, days)?.scaled(5).to_png());
        keep.cache.put(key, bytes.clone());
        Some(bytes)
    });
    match drawn.await.ok().flatten() {
        Some(bytes) => png((*bytes).clone()),
        None => busy(),
    }
}

/// The page's own share picture with somebody's name and numbers on it, a fifth of its size.
fn draw(assets: &Assets, name: &str, all: u64, days: usize) -> Option<Image> {
    const W: usize = 240;
    const LEFT: usize = 33;
    let shot = Shot { scene: "castle-aurora".into(), picture: "streak-bonfire", night: true, movement: false, themed: false, chunky: false, mark: None };
    let place = assets.backdrop(&shot)?;
    let mut im = Image::new(W, 126);
    for (i, p) in im.px.iter_mut().enumerate() {
        let (x, y) = (i % W, i / W);
        // darker towards the words, in dithered steps, so it stays pixel art
        const BAYER: [[f32; 4]; 4] = [[0.5, 8.5, 2.5, 10.5], [12.5, 4.5, 14.5, 6.5], [3.5, 11.5, 1.5, 9.5], [15.5, 7.5, 13.5, 5.5]];
        let steps = (1.0 - x as f32 / 140.0).max(0.0).powf(0.7) * 14.0 + BAYER[y % 4][x % 4] / 16.0;
        let light = 1.0 - 0.55 * (steps.floor() / 14.0).min(1.0);
        *p = place.first.px[y * place.first.w + LEFT + x].map(|c| (c as f32 * light) as u8);
        p[3] = 255;
    }
    for (x, y) in [(157, 40), (169, 26), (184, 31), (198, 12)] {
        note(&mut im, x, y);
    }
    let l = &assets.letters;
    const ROOM: i64 = 220;
    let title = match l.big(name) {
        m if m.w as i64 <= ROOM => m,
        _ => l.line(&l.fit(name, true, ROOM), true),
    };
    let mut say = |m, y, ink: Ink, drop| stamp(&mut im, &m, 10, y, ink.tones(), EDGE, drop);
    let (what, on) = numbers(all, days);
    say(title, 9, Ink::Title, 2);
    say(l.line("A GitHub year,", true), 33, Ink::Text, 0);
    say(l.line("played as a song", true), 43, Ink::Text, 0);
    say(l.big(&grouped(all)), 59, Ink::Flame, 1);
    say(l.line(&what, false), 78, Ink::Soft, 0);
    say(l.line(&on, false), 88, Ink::Soft, 0);
    button(&mut im, &l.line("questlog.cc/year", true), 10, 104);
    Some(im)
}

fn note(im: &mut Image, x: i64, y: i64) {
    let on = ["..##.", "..###", "..#.#", "..#..", ".##..", "###..", "###.."].into_iter().enumerate();
    let on: Vec<(i64, i64)> = on.flat_map(|(r, row)| row.bytes().enumerate().filter(|&(_, b)| b == b'#').map(move |(c, _)| (c as i64, r as i64))).collect();
    on.iter().for_each(|(c, r)| im.fill_rect(x + c - 1, y + r - 1, x + c + 1, y + r + 1, EDGE));
    on.iter().for_each(|(c, r)| im.set(x + c, y + r, if *r < 3 { [0xFF, 0xFB, 0xE0] } else { [0xFF, 0xCF, 0x5C] }));
}

/// The site's button, 14 pixels tall.
fn button(im: &mut Image, m: &crate::letters::Mask, x: i64, y: i64) {
    let right = x + m.w as i64 + 11;
    im.fill_rect(x - 1, y - 1, right + 1, y + 15, EDGE);
    im.fill_rect(x, y, right, y + 13, [0xF5, 0xDE, 0xA0]);
    im.fill_rect(x, y, right, y, [0xFF, 0xF6, 0xDC]);
    im.fill_rect(x, y + 13, right, y + 13, [0xC1, 0x75, 0x30]);
    for (i, _) in m.on.iter().enumerate().filter(|&(_, on)| *on) {
        im.set(x + 6 + (i % m.w) as i64, y + 3 + (i / m.w) as i64 - m.top as i64, [0x1C, 0x12, 0x0A]);
    }
}
