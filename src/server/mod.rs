//! HTTP: the card routes, the preview page and /health. Every card response is a 200 image, because a non-200
//! shows as a broken image on GitHub. The X-Questlog header says which kind it is.
mod admin;
mod cards;
mod newsletter;
mod pages;
mod year;

pub use admin::Access;
use admin::{Outcome, admin_allow, admin_health, admin_people, admin_remove, admin_status};

use cards::*;
use pages::*;
use crate::cache::{self, IpBudget, RenderCache};
use crate::canvas::Image;
use crate::dates::now_secs;
use crate::newsletter::Newsletter;
use crate::params::{self, Request};
use crate::queue::{Enqueued, Fetcher, Queue};
use crate::scene::Assets;
use crate::stats::UserStats;
use crate::store::Store;
use crate::widgets::{self, Look, Widget};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderName, StatusCode, Uri, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::{Json, Router};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::Semaphore;

/// A stale card whose refresh is seconds away: the next view after a minute gets the new numbers.
pub const STALE_SOON: &str = "public, max-age=60";
/// A stale card while many refreshes wait: cached for hours, or every README view would come back here in vain.
/// stale-while-revalidate: past max-age an edge serves the old card at once and fetches the new one behind it.
pub const STALE: &str = "public, max-age=21600, stale-while-revalidate=86400";
/// Fewer waiting refreshes than this are done within a few minutes.
const REFRESH_SOON: usize = 100;
/// A busy card answered when the renderer is overloaded or the client used its render budget.
pub const SHED: &str = "public, max-age=60";
/// How long a request may wait for a render slot. GitHub's image proxy gives up after about 4 s (observed, not
/// documented), and a card it gives up on is a broken image; a busy card is not.
const SHED_AFTER: Duration = Duration::from_secs(2);
/// Fresh renders one IP may ask for per minute (GitHub's image proxy and local requests are not limited). The wiki
/// alone shows about 120 cards, so a visitor right after a deploy must fit.
const RENDERS_PER_IP_MINUTE: usize = 240;
/// Finished cards kept in memory (the container has 1 GB).
pub const CACHE_BYTES: usize = 256 << 20;
pub const DISK_BYTES: u64 = 2 << 30;

/// GitHub's image proxy is reported to keep images sent with a bare no-cache; this spelling it does not keep.
pub const NO_CACHE: &str = "max-age=0, no-cache, no-store, must-revalidate";
/// no-transform: Cloudflare otherwise rewrites the email address in the pages, which breaks React's hydration (it
/// then draws the whole page again) and leaves crawlers a dead /cdn-cgi/ link.
pub const PAGE: &str = "public, max-age=300, no-transform";
const MISSING: &str = "no-store, no-transform";
pub const DEMO: &str = "public, max-age=86400";
const DEMO_USER: &str = "demo-adventurer";
const DEMO_STATS: &str = include_str!("../../tests/fixtures/sample.json");
pub const ASSET: &str = "public, max-age=604800";
const UNKNOWN: &str = "No GitHub user with that name. Organizations have no card";
const BUSY: &str = "Too busy right now, try again later";
const FAILED: &str = "GitHub is not answering, try again later";
const REMOVED: &str = "This person asked not to be shown";

pub struct App<F: Fetcher> {
    pub assets: Arc<Assets>,
    pub store: Arc<Store>,
    pub queue: Queue<F>,
    pub renders: Arc<Semaphore>,
    pub cache: RenderCache,
    pub ip_renders: IpBudget,
    pub started_at: u64,
    /// The admin login check; None lets only local runs open the admin pages.
    pub access: Option<Access>,
    pub newsletter: Arc<Newsletter>,
    shed: HashMap<Widget, Vec<u8>>,
}

/// Cards drawn at the same time; the rest wait up to SHED_AFTER.
const RENDER_SLOTS: usize = 2;

impl<F: Fetcher> App<F> {
    /// Two render slots; the busy cards for overload are drawn once here, so shedding costs no render.
    pub fn new(assets: Arc<Assets>, store: Arc<Store>, queue: Queue<F>, newsletter: Arc<Newsletter>) -> App<F> {
        Self::with_cache(assets, store, queue, newsletter, RenderCache::new(CACHE_BYTES))
    }

    pub fn with_cache(
        assets: Arc<Assets>,
        store: Arc<Store>,
        queue: Queue<F>,
        newsletter: Arc<Newsletter>,
        cache: RenderCache,
    ) -> App<F> {
        let shed = Widget::ALL
            .into_iter()
            .filter_map(|w| {
                Some((w, widgets::message(&assets, w, &Look::default(), BUSY)?.webp().ok()?))
            })
            .collect();
        App {
            assets,
            store,
            queue,
            renders: Arc::new(Semaphore::new(RENDER_SLOTS)),
            cache,
            ip_renders: IpBudget::new(RENDERS_PER_IP_MINUTE),
            started_at: now_secs(),
            access: None,
            newsletter,
            shed,
        }
    }

    pub fn with_access(mut self, access: Option<Access>) -> App<F> {
        self.access = access;
        self
    }
}

/// The site's pages: /wiki is static/wiki.html, and /wiki/ redirects to it.
const PAGES: [&str; 15] = [
    "wiki", "builder", "year", "status", "cards", "privacy", "newsletter", "newsletter/unsubscribe",
    "blog", "blog/github-stats-card", "blog/github-streak-card", "blog/github-languages-card", "blog/readme-banners",
    "blog/github-profile-readme", "blog/github-readme-stats-not-working",
];

/// Posts that had an address of their own before the blog. Links to them are out in the world, so they redirect for good.
const MOVED: [&str; 6] = [
    "github-stats-card", "github-streak-card", "github-languages-card", "readme-banners", "github-profile-readme",
    "github-readme-stats-not-working",
];

pub fn router<F: Fetcher>(app: Arc<App<F>>) -> Router {
    let mut r = Router::new();
    for p in PAGES {
        if p != "year" {
            r = r.route(&format!("/{p}"), get(move || async move { static_file(&format!("{p}.html"), PAGE) }));
        }
        r = r.route(&format!("/{p}/"), get(move || async move { Redirect::permanent(&format!("/{p}")) }));
    }
    for p in MOVED {
        for old in [format!("/{p}"), format!("/{p}/")] {
            r = r.route(&old, get(move || async move { Redirect::permanent(&format!("/blog/{p}")) }));
        }
    }
    for f in ["favicon.ico", "robots.txt", "sitemap.xml", "llms.txt", "llms-full.txt", "blog/feed.xml"] {
        r = r.route(&format!("/{f}"), get(move || async move { static_file(f, PAGE) }));
    }
    r
        .route("/", get(|| async { static_file("index.html", PAGE) }))
        .route("/admin/status", get(admin_status::<F>))
        .route("/admin/health", get(admin_health::<F>))
        .route("/admin/people", get(admin_people::<F>))
        .route("/admin/people/{login}/remove", axum::routing::post(admin_remove::<F>))
        .route("/admin/people/{login}/allow", axum::routing::post(admin_allow::<F>))
        .route("/admin/newsletter", get(newsletter::admin_newsletter::<F>))
        .route("/admin/newsletter/{what}", axum::routing::post(newsletter::admin_newsletter_do::<F>))
        .route("/year", get(year::page::<F>))
        .route("/api/year/{login}", get(year::year::<F>))
        .route("/api/year/{login}/picture.png", get(year::picture::<F>))
        .route("/api/suggest", axum::routing::post(newsletter::suggest::<F>))
        .route("/api/newsletter/subscribe", axum::routing::post(newsletter::subscribe::<F>))
        .route("/api/newsletter/unsubscribe", axum::routing::post(newsletter::unsubscribe::<F>))
        .route("/api/newsletter/unsubscribe/one-click", axum::routing::post(newsletter::one_click::<F>))
        .route("/letters/{file}", get(newsletter::letter_picture::<F>))
        // the admin page's shell is only served through its guarded address
        .route(
            "/static/{*path}",
            get(|Path(p): Path<String>| async move {
                if p.starts_with("admin/") { (StatusCode::NOT_FOUND, "not found").into_response() } else { static_file(&p, ASSET) }
            }),
        )
        .route("/art/{scene}/{file}", get(art::<F>))
        .route("/demo/message", get(demo_message::<F>))
        .route("/decorations/{name}", get(decoration::<F>))
        .route("/demo/{widget}", get(demo_card::<F>))
        .route("/health", get(health::<F>))
        .route("/{widget}", get(card::<F>))
        // the short form: /octocat/stats, /octocat/stats/forest-misty, /octocat/stats/forest-misty/night
        .route("/{user}/{widget}", get(card_at::<F>))
        .route("/{user}/{widget}/", get(card_at::<F>))
        .route("/{user}/{widget}/{scene}", get(card_at::<F>))
        .route("/{user}/{widget}/{scene}/{time}", get(card_at::<F>))
        .with_state(app.clone())
        .layer(axum::middleware::from_fn(page_for_404))
        .layer(axum::middleware::from_fn(plain_ampersands))
        .layer(axum::middleware::from_fn_with_state(app, log_request::<F>))
}

/// A browser or crawler that opens a wrong address gets the site's "no such page" with links, still as a 404. Images
/// and scripts (which do not ask for text/html) keep the plain answer.
async fn page_for_404(req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let wants_html = req.headers().get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("text/html"));
    let res = next.run(req).await;
    if !wants_html || res.status() != StatusCode::NOT_FOUND {
        return res;
    }
    (StatusCode::NOT_FOUND, static_file("404.html", MISSING)).into_response()
}

/// A README writes the & of an address as &amp; in HTML. GitHub and browsers turn it back; some other readers take the
/// address as it is written, so it is turned back here.
async fn plain_ampersands(mut req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    if let Some(q) = req.uri().query().filter(|q| q.contains("&amp")) {
        let q = q.replace("&amp;", "&");
        let fixed = format!("{}?{}", req.uri().path(), q.strip_suffix("&amp").unwrap_or(&q));
        if let Ok(uri) = fixed.parse() {
            *req.uri_mut() = uri;
        }
    }
    next.run(req).await
}

/// One log line per request. Busy and failed answers are WARN, server errors ERROR. A request with the owner's login
/// says whose it is and when they signed in, so an admin page opened by anybody else stands out.
async fn log_request<F: Fetcher>(State(app): State<Arc<App<F>>>, req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let start = std::time::Instant::now();
    // a newsletter address can carry a reader's key, which is nobody's business in a log
    let uri = if req.uri().path().starts_with("/api/newsletter") { req.uri().path().to_string() } else { req.uri().to_string() };
    let method = req.method().clone();
    let h = req.headers();
    let hv = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let (country, ray, client) = (hv("cf-ipcountry"), hv("cf-ray"), client_kind(&hv("user-agent")));
    let me = match &app.access {
        Some(a) => a.signed_in(h).await.map(|me| (a.is_new(&me), me)),
        None => None,
    };
    let res = next.run(req).await;
    let ms = start.elapsed().as_millis();
    let status = res.status();
    let kind = res.headers().get("x-questlog").and_then(|v| v.to_str().ok()).unwrap_or("");
    let answer = match (kind, res.extensions().get::<Served>()) {
        ("", _) if status == StatusCode::NOT_FOUND => " no such address".to_string(),
        ("", _) if uri.starts_with("/health") || uri.starts_with("/admin/health") => " health report".to_string(),
        ("", _) if status.is_success() => " page or file built into the server".to_string(),
        ("", _) => String::new(),
        (k, Some(Served(how))) => format!(" {}, {how}", describe(k)),
        (k, None) => format!(" {}", describe(k)),
    };
    let bytes = axum::body::HttpBody::size_hint(res.body()).exact().map(|b| format!(" | {}", crate::log::size(b)));
    let mut who = vec![client];
    if !country.is_empty() {
        who.push(country);
    }
    if let Some((new, (email, since))) = me {
        let login = format!("signed in as {email} since {} UTC", crate::log::stamp(since));
        if new {
            crate::warn!("admin", "a new login: {login} | {}", who.join(" | "));
        }
        who.push(login);
    }
    if !ray.is_empty() {
        who.push(format!("ray {ray}"));
    }
    let uri: String = uri.chars().take(300).collect();
    let line = format!("{method} {uri} -> {}{answer} | {ms} ms{} | {}", status.as_u16(), bytes.unwrap_or_default(), who.join(" | "));
    admin::count(if status.is_server_error() || answer.contains("drawing failed") || kind == "failed" {
        Outcome::Error
    } else if kind == "busy" {
        Outcome::Busy
    } else if answer.contains("drawn in") {
        Outcome::Drawn
    } else if answer.contains(" cache") {
        Outcome::Cache
    } else {
        Outcome::Other
    });
    if status.is_server_error() || answer.contains("drawing failed") {
        crate::error!("http", "{line}");
    } else if matches!(kind, "busy" | "failed") {
        crate::warn!("http", "{line}");
    } else {
        crate::info!("http", "{line}");
    }
    res
}

fn describe(kind: &str) -> &str {
    match kind {
        "card" => "card",
        "placeholder" => "placeholder (user waits for the first GitHub fetch)",
        "unknown" => "\"no GitHub user with that name\"",
        "busy" => "busy card",
        "failed" => "\"GitHub is not answering\" (fetches for this user keep failing)",
        "error" => "error card (bad options in the address)",
        "year" => "a year of contributions for the film",
        "removed" => "\"not shown\" (removed at the person's request)",
        k => k,
    }
}

fn client_kind(ua: &str) -> String {
    let low = ua.to_ascii_lowercase();
    if ua.is_empty() {
        "no user agent".into()
    } else if ua.starts_with("github-camo") {
        "GitHub image proxy".into()
    } else if let Some(bot) = ua.split([' ', ';', '(', ')']).find(|w| { let w = w.to_ascii_lowercase(); w.contains("bot") || w.contains("spider") || w.contains("crawl") }) {
        bot.trim_end_matches(',').chars().take(40).collect()
    } else if low.starts_with("curl") || low.starts_with("wget") || low.starts_with("python") || low.starts_with("go-http") {
        ua.split(' ').next().unwrap_or(ua).chars().take(40).collect()
    } else if low.contains("mozilla") {
        let os = ["Android", "iPhone", "iPad", "Windows", "Mac OS", "Linux"].into_iter().find(|o| ua.contains(o));
        format!("browser{}", os.map(|o| format!(" on {o}")).unwrap_or_default())
    } else {
        ua.chars().take(40).collect()
    }
}

/// Whether a person asked, for the admin page's people: Some(true) for GitHub's image proxy (the card is in a
/// README), Some(false) for a browser, None for bots and scripts, and for the admin page's own previews.
fn person_asking(h: &HeaderMap) -> Option<bool> {
    let hv = |k: header::HeaderName| h.get(k).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    if hv(header::REFERER).contains("/admin") {
        return None;
    }
    let client = client_kind(&hv(header::USER_AGENT));
    if client == "GitHub image proxy" { Some(true) } else { client.starts_with("browser").then_some(false) }
}

/// A status line every 15 minutes, so the log shows the service's state without opening /health.
pub fn log_status<F: Fetcher>(app: &App<F>) {
    let (entries, bytes, hits, misses) = app.cache.stats();
    let rate = if hits + misses > 0 { hits * 100 / (hits + misses) } else { 0 };
    let quota = app.queue.quota().map_or("not known yet (no fetch since start)".into(), |q| format!("{q} points left this hour"));
    crate::info!(
        "status",
        "{} new users waiting, {} refreshes waiting | cache {entries} cards, {}, {rate}% of asks found ({hits} found, {misses} drawn) | GitHub quota {quota}",
        app.queue.len(),
        app.queue.refresh_len(),
        crate::log::size(bytes as u64)
    );
}

/// The public health. No capacities or counts, so it tells nobody how much load it takes to fill the service.
async fn health<F: Fetcher>(State(app): State<Arc<App<F>>>) -> Json<serde_json::Value> {
    let q = app.queue.health();
    let paused = q["github"]["paused_secs"].as_u64().unwrap_or(0);
    let (n, w) = (&q["new_users"], &q["waiting"]);
    let capped = n["this_hour"].as_u64() >= n["per_hour"].as_u64();
    let open = !capped && w["new"].as_u64() < w["new_capacity"].as_u64();
    // whole minutes: enough for people, and no second-exact timing for anyone flooding new logins
    let minutes = |s: Option<u64>| s.map(|s| s.div_ceil(60) * 60);
    Json(serde_json::json!({
        "ok": true,
        "now": now_secs(),
        "started_at": app.started_at,
        "fetching": {"paused": paused > 0, "back_in_secs": minutes((paused > 0).then_some(paused))},
        "new_users": {"open": open, "next_opening_secs": if capped { minutes(n["oldest_frees_in_secs"].as_u64()) } else { None }},
        "scenes": app.assets.scene_names(),
    }))
}

/// The client IP for the per-IP limit, or None where it must not apply: local requests (no Cloudflare header)
/// and GitHub's image proxy, which fetches every README image from a handful of IPs.
fn client_ip(h: &HeaderMap) -> Option<String> {
    let ua = h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    if ua.starts_with("github-camo") {
        return None;
    }
    network(h)
}

/// The visitor's address as Cloudflare saw it, whatever program they say they are. For the forms, which the proxy never
/// sends.
fn network(h: &HeaderMap) -> Option<String> {
    h.get("cf-connecting-ip").and_then(|v| v.to_str().ok()).map(str::to_string)
}

/// Who asks for a new login: an address, the proxy as one visitor of its own, or None for a local request.
fn asker(h: &HeaderMap) -> Option<String> {
    client_ip(h).or_else(|| network(h).map(|_| crate::queue::PROXY.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queue::{FetchError, Fetched, QueueConfig};
    use crate::stats::{RawUser, derive};
    use crate::store::temp_dir;
    use std::future::Future;

    struct Fixed;
    impl Fetcher for Fixed {
        fn fetch(&self, login: &str) -> impl Future<Output = Result<Fetched, FetchError>> + Send {
            let r = if login == "ghost" {
                Err(FetchError::NotFound)
            } else {
                let raw = RawUser { login: login.into(), ..Default::default() };
                Ok(Fetched { stats: derive(&raw, now_secs()), quota: None })
            };
            async move { r }
        }
    }

    async fn serve(cfg: QueueConfig) -> (String, Arc<App<Fixed>>) {
        let store = Arc::new(Store::open(temp_dir("srv")).unwrap());
        let queue = Queue::new(Fixed, store.clone(), cfg);
        queue.start();
        let newsletter = Arc::new(Newsletter::open(&temp_dir("news"), "https://questlog.cc", None).unwrap());
        let app = Arc::new(App::new(Arc::new(Assets::embedded().unwrap()), store, queue, newsletter));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let r = router(app.clone()).into_make_service_with_connect_info::<std::net::SocketAddr>();
        tokio::spawn(async move { axum::serve(listener, r).await.unwrap() });
        (base, app)
    }

    async fn get(url: &str, headers: &[(&str, &str)]) -> (String, String, Vec<u8>) {
        let mut req = reqwest::Client::new().get(url);
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        let res = req.send().await.unwrap();
        assert_eq!(res.status(), 200, "{url}");
        let h = |n: &str| res.headers().get(n).map(|v| v.to_str().unwrap().to_string()).unwrap_or_default();
        let (kind, cache) = (h("x-questlog"), h("cache-control"));
        assert_eq!(h("content-type"), crate::encode::CONTENT_TYPE);
        assert_eq!(h("x-robots-tag"), "noindex", "{url}");
        (kind, cache, res.bytes().await.unwrap().to_vec())
    }

    /// Polls until the response is no longer a placeholder.
    async fn settled(url: &str) -> (String, String, Vec<u8>) {
        for _ in 0..50 {
            let r = get(url, &[]).await;
            if r.0 != "placeholder" {
                return r;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        panic!("still a placeholder: {url}");
    }

    #[tokio::test]
    async fn first_request_waits_then_card() {
        let (base, _) = serve(QueueConfig::default()).await;
        let (kind, cache, body) = get(&format!("{base}/stats?user=OctoCat"), &[]).await;
        assert_eq!((kind.as_str(), cache.as_str()), ("placeholder", NO_CACHE));
        assert!(is_webp(&body));
        let (kind, cache, _) = settled(&format!("{base}/stats?user=octocat&time=night")).await;
        assert_eq!(kind, "card");
        assert!(cache.starts_with("public, max-age=43"), "just fetched, so kept close to 12 hours: {cache}");
        let (kind, _, _) = get(&format!("{base}/streak?user=octocat&animate=false"), &[]).await;
        assert_eq!(kind, "card", "one fetch serves every widget");
    }

    fn is_webp(b: &[u8]) -> bool {
        b.len() > 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP"
    }

    /// Width and height of a card (WebP) or a painting (PNG).
    fn dims(bytes: &[u8]) -> (u32, u32) {
        if is_webp(bytes) {
            let f = webp::BitstreamFeatures::new(bytes).unwrap();
            return (f.width(), f.height());
        }
        let r = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
        (r.info().width, r.info().height)
    }

    #[tokio::test]
    async fn scale_sizes_the_card_and_bad_scale_is_an_error_card() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        app.store.put(derive(&RawUser { login: "sized".into(), ..Default::default() }, now_secs())).unwrap();
        let (kind, _, body) = get(&format!("{base}/stats?user=sized&scale=2&animate=false"), &[]).await;
        assert_eq!((kind.as_str(), dims(&body)), ("card", (640, 256)));
        let (_, _, body) = get(&format!("{base}/stats?user=sized&animate=false"), &[]).await;
        assert_eq!(dims(&body), (1600, 640), "default scale is 5");
        let (kind, cache, body) = get(&format!("{base}/stats?user=sized&scale=9"), &[]).await;
        assert_eq!((kind.as_str(), cache.as_str(), dims(&body)), ("error", DEMO, (1600, 640)), "a bad option never changes");
    }

    #[test]
    fn placeholder_text_by_pause() {
        assert_eq!(placeholder_text(10, false), "Getting your numbers, ready in about 10 s");
        assert_eq!(placeholder_text(1381, true), "GitHub asked questlog to slow down. Your card will be ready in about 24 min");
        assert_eq!(placeholder_text(5, true), "GitHub asked questlog to slow down. Your card will be ready in about 1 min");
    }

    #[tokio::test]
    async fn placeholder_answers_during_a_pause() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        app.queue.pause_for(std::time::Duration::from_secs(600));
        let (kind, cache, body) = get(&format!("{base}/stats?user=paused"), &[]).await;
        assert_eq!((kind.as_str(), cache.as_str()), ("placeholder", NO_CACHE));
        assert!(is_webp(&body));
    }

    #[tokio::test]
    async fn the_newsletter_answers_forms_and_a_link_opened_by_a_scanner_changes_nothing() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        let http = reqwest::Client::new();
        let post = async |path: &str, body: &str| {
            let r = http.post(format!("{base}{path}")).header("x-questlog-admin", "1").body(body.to_string()).send().await.unwrap();
            (r.status().as_u16(), r.text().await.unwrap())
        };
        // no mail settings in this test: closed, except for robots, who are told all is well
        assert_eq!(post("/api/newsletter/subscribe", r#"{"email":"ana@example.com"}"#).await.0, 503);
        assert_eq!(post("/api/newsletter/subscribe", r#"{"email":"ana@example.com","website":"x"}"#).await, (202, r#"{"ok":true}"#.into()));
        assert_eq!(post("/api/newsletter/subscribe", "nonsense").await.0, 400);
        assert_eq!(post("/api/newsletter/subscribe", &format!(r#"{{"email":"{}"}}"#, "a".repeat(9000))).await.0, 400);
        assert_eq!(post("/api/suggest", r#"{"text":"A desert"}"#).await.0, 502);
        assert_eq!(post("/api/suggest", r#"{"text":"Buy","website":"x"}"#).await.0, 202, "a robot is told all is well");
        assert_eq!(post("/api/suggest", &format!(r#"{{"text":"{}"}}"#, "a".repeat(20_000))).await.0, 400);
        assert_eq!(post("/api/newsletter/unsubscribe", r#"{"key":"nope"}"#).await.0, 200);
        assert_eq!(post("/api/newsletter/unsubscribe/one-click?t=SECRETKEY", "List-Unsubscribe=One-Click").await.0, 200);
        assert_eq!(http.get(format!("{base}/api/newsletter/unsubscribe/one-click?t=x")).send().await.unwrap().status(), 405);
        assert!(!crate::log::recent().iter().any(|l| l.contains("SECRETKEY")), "a reader's key stays out of the log");

        // the admin part, from this machine
        let (code, shown) = post("/admin/newsletter/preview", r#"{"letter":{"subject":"Hi","text":"Hello <b>"}}"#).await;
        assert!(code == 200 && shown.contains("Hello &lt;b&gt;") && shown.contains(">Click to unsubscribe</a>"), "{shown}");
        assert_eq!(post("/admin/newsletter/send", r#"{"letter":{"subject":"Hi","text":"Hello"}}"#).await.0, 409);
        assert_eq!(post("/admin/newsletter/dance", "{}").await.0, 404);
        let elsewhere = http.post(format!("{base}/admin/newsletter/preview")).body("{}").send().await.unwrap();
        assert_eq!(elsewhere.status(), 404, "without the admin page's header");
        let through_cloudflare = http.get(format!("{base}/admin/newsletter")).header("cf-ray", "1").send().await.unwrap();
        assert_eq!(through_cloudflare.status(), 404, "without a login");
        let state: serde_json::Value = http.get(format!("{base}/admin/newsletter")).send().await.unwrap().json().await.unwrap();
        assert_eq!((&state["list"]["open"], &state["pictures"][0]), (&serde_json::json!(false), &serde_json::json!("post")));

        let picture = http.get(format!("{base}/letters/post.gif?title=Hello")).send().await.unwrap();
        assert_eq!((picture.status().as_u16(), &picture.bytes().await.unwrap()[..6]), (200, &b"GIF89a"[..]));
        assert_eq!(http.get(format!("{base}/letters/nope.gif")).send().await.unwrap().status(), 404);
        // the letters' own painting is no banner, and a GitHub login called newsletter still has cards
        assert_eq!(get(&format!("{base}/decorations/post"), &[]).await.0, "error");
        app.store.put(derive(&RawUser { login: "newsletter".into(), ..Default::default() }, now_secs())).unwrap();
        assert_eq!(get(&format!("{base}/newsletter/stats"), &[]).await.0, "card");
    }

    #[tokio::test]
    async fn errors_are_images() {
        let (base, _) = serve(QueueConfig::default()).await;
        for (url, want) in [("/stats", "error"), ("/stats?user=a_b", "error"), ("/languages?user=a&scene=castel", "error")] {
            let (kind, cache, _) = get(&format!("{base}{url}"), &[]).await;
            assert_eq!((kind.as_str(), cache.as_str()), (want, DEMO), "{url}: a bad URL never changes, cached a day");
        }
        assert_eq!(reqwest::get(format!("{base}/trophies?user=a")).await.unwrap().status(), 404);
        let (kind, _, _) = settled(&format!("{base}/stats?user=ghost")).await;
        assert_eq!(kind, "unknown");
    }

    #[tokio::test]
    async fn stale_data_still_draws_and_refreshes() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        app.store.put(derive(&RawUser { login: "old".into(), ..Default::default() }, 1)).unwrap();
        let (kind, cache, _) = get(&format!("{base}/stats?user=old"), &[]).await;
        assert_eq!((kind.as_str(), cache.as_str()), ("card", STALE_SOON));
        assert_eq!(app.queue.refresh_len(), 1, "refresh queued in its own lane");
        (0..REFRESH_SOON).for_each(|i| app.queue.refresh(&format!("waiting{i}")));
        let (kind, cache, _) = get(&format!("{base}/stats?user=old"), &[]).await;
        assert_eq!((kind.as_str(), cache.as_str()), ("card", STALE), "a long lane keeps caches from asking again and again");
    }

    #[tokio::test]
    async fn cards_with_their_own_painting_wait_for_stats_saved_before_them() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        let new = derive(&RawUser { login: "early".into(), ..Default::default() }, now_secs());
        app.store.put(UserStats { months: vec![], ..new.clone() }).unwrap();
        for w in ["forest", "quests"] {
            let (kind, cache, _) = get(&format!("{base}/early/{w}"), &[]).await;
            assert_eq!((kind.as_str(), cache.as_str()), ("placeholder", NO_CACHE), "{w}");
        }
        assert_eq!(app.queue.refresh_len(), 1, "asked for once, though the stats are fresh");
        assert_eq!(get(&format!("{base}/early/stats"), &[]).await.0, "card", "the other cards have all they need");
        app.store.put(new).unwrap();
        for path in ["forest", "forest/night", "quests", "quests/night", "quests?animate=false", "forest?movement=on"] {
            assert_eq!(get(&format!("{base}/early/{path}"), &[]).await.0, "card", "{path}");
        }
    }

    /// Status, X-Questlog and the JSON of a year.
    async fn year_of(base: &str, login: &str) -> (u16, String, serde_json::Value) {
        let res = reqwest::get(format!("{base}/api/year/{login}")).await.unwrap();
        let kind = res.headers()["x-questlog"].to_str().unwrap().to_string();
        assert_eq!(res.headers()["cache-control"], NO_CACHE);
        (res.status().as_u16(), kind, res.json().await.unwrap())
    }

    #[tokio::test]
    async fn a_year_for_the_film() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        let to = crate::dates::day_of(now_secs());
        let user = RawUser {
            login: "OctoCat".into(),
            repos: vec![crate::stats::RawRepo { stars: 0, languages: vec![("Rust".into(), 10)] }],
            years: vec![crate::stats::RawYear { days: vec![(to - 364, 2), (to, 5)], ..Default::default() }],
            ..Default::default()
        };
        let new = derive(&user, now_secs());
        app.store.put(UserStats { year: vec![], ..new.clone() }).unwrap();
        let (st, kind, j) = year_of(&base, "octocat").await;
        assert_eq!((st, kind.as_str(), j["wait"].is_u64()), (202, "placeholder", true), "saved before there were years");
        assert_eq!(app.queue.refresh_len(), 1);
        app.store.put(new).unwrap();
        let (st, kind, j) = year_of(&base, "OCTOCAT").await;
        assert_eq!((st, kind.as_str()), (200, "year"));
        assert_eq!((j["name"].as_str(), j["languages"][0].as_str(), j["days"].as_array().map(Vec::len)), (Some("OctoCat"), Some("Rust"), Some(365)));
        let (y, m, d) = crate::dates::civil_from_days(to - 364);
        assert_eq!((j["from"].as_str(), &j["days"][0], &j["days"][364]), (Some(format!("{y}-{m:02}-{d:02}").as_str()), &2.into(), &5.into()));
        assert_eq!(year_of(&base, "somebody-new").await.0, 202, "queued like a first card");
        assert_eq!(app.queue.len(), 1);
        for bad in ["-x", "a_b", "%C3%A9"] {
            assert_eq!(year_of(&base, bad).await.0, 400, "{bad}");
        }

        // a link to the year shows it in a chat: their name, their numbers and a picture of both
        let page = async |q: &str| String::from_utf8(raw(&format!("{base}/year{q}")).await.3).unwrap();
        let (plain, theirs) = (page("").await, page("?x=1&u=OctoCat").await);
        assert!(plain.contains("og:title\" content=\"Your GitHub year"), "the page's own words, which the next checks look for");
        for (what, times) in [("OctoCat's GitHub year, played as a song", 4), ("7 contributions on 2 days", 4), ("/year?u=OctoCat\"", 1), ("/api/year/octocat/picture.png?v=", 4), ("/static/og/year.png", 0)] {
            assert_eq!((theirs.matches(what).count(), plain.contains(what)), (times, times == 0), "{what}");
        }
        for q in ["?u=nobody-here", "?u=a_b", "?u=%22%3E", "?u="] {
            assert_eq!(page(q).await, plain, "{q}");
        }
        let (st, ct, cc, png) = raw(&format!("{base}/api/year/OctoCat/picture.png?v=1")).await;
        assert_eq!((st, ct.as_str(), cc.as_str()), (200, "image/png", DEMO));
        let png = Image::decode(&png).unwrap();
        assert_eq!((png.w, png.h), (1200, 630));
        assert_eq!(raw(&format!("{base}/api/year/nobody-here/picture.png")).await.0, 404);

        app.store.people.block("octocat");
        app.store.forget("octocat");
        assert_eq!((page("?u=octocat").await == plain, raw(&format!("{base}/api/year/octocat/picture.png")).await.0), (true, 404));
        assert_eq!((year_of(&base, "octocat").await.0, year_of(&base, "octocat").await.1.as_str()), (403, "removed"));
    }

    #[test]
    fn a_fresh_card_is_cached_until_its_refresh() {
        assert_eq!(ready(1000, 1000), "public, max-age=43200, stale-while-revalidate=86400");
        assert_eq!(ready(1000, 1000 + 40_000), "public, max-age=3200, stale-while-revalidate=86400");
        assert_eq!(ready(1000, 1000 + 43_200), "public, max-age=600, stale-while-revalidate=86400");
    }

    #[tokio::test]
    async fn per_ip_limit_spares_githubs_image_proxy() {
        let (base, _) = serve(QueueConfig { workers: 0, per_ip_per_hour: 1, ..Default::default() }).await;
        let ip = ("cf-connecting-ip", "9.9.9.9");
        assert_eq!(get(&format!("{base}/stats?user=a1"), &[ip]).await.0, "placeholder");
        assert_eq!(get(&format!("{base}/stats?user=a2"), &[ip]).await.0, "busy");
        let camo = [ip, ("user-agent", "github-camo (876543)")];
        assert_eq!(get(&format!("{base}/stats?user=a3"), &camo).await.0, "placeholder");
        assert_eq!(get(&format!("{base}/stats?user=a4"), &camo).await.0, "placeholder");
    }

    #[tokio::test]
    async fn render_failure_is_a_fallback_image() {
        let res = failed();
        assert_eq!(res.status(), 200);
        let h = |n: &str| res.headers().get(n).unwrap().to_str().unwrap().to_string();
        assert_eq!(h("content-type"), crate::encode::CONTENT_TYPE);
        assert_eq!(h("cache-control"), NO_CACHE);
        assert_eq!(h("x-questlog"), "error");
        let body = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
        assert!(is_webp(&body));
    }

    async fn raw(url: &str) -> (u16, String, String, Vec<u8>) {
        let res = reqwest::get(url).await.unwrap();
        let h = |n: &str| res.headers().get(n).map(|v| v.to_str().unwrap().to_string()).unwrap_or_default();
        let (ct, cc) = (h("content-type"), h("cache-control"));
        (res.status().as_u16(), ct, cc, res.bytes().await.unwrap().to_vec())
    }

    #[tokio::test]
    async fn pages_and_static_files() {
        let (base, _) = serve(QueueConfig::default()).await;
        assert_eq!(content_type("cards/demo_stats.scale=2.webp"), "image/webp", "the site's own card copies");
        let pages = PAGES.iter().map(|p| format!("/{p}")).chain(["/".into(), "/static/index.html".into()]);
        for path in pages {
            let (st, ct, cc, body) = raw(&format!("{base}{path}")).await;
            assert_eq!((st, ct.as_str()), (200, "text/html; charset=utf-8"), "{path}");
            assert_eq!(cc, if path == "/static/index.html" { ASSET } else { PAGE }, "{path}");
            let body = String::from_utf8(body).unwrap();
            assert!(body.contains("<h1"), "{path} has its heading without JavaScript");
            assert_eq!(body.matches("rel=\"canonical\"").count(), 1, "{path}");
        }
        let sitemap = String::from_utf8(raw(&format!("{base}/sitemap.xml")).await.3).unwrap();
        for p in PAGES {
            // the page under /newsletter is for the link in the emails, not for a search engine
            let listed = sitemap.contains(&format!("<loc>https://questlog.cc/{p}</loc>"));
            assert_eq!(listed, p != "newsletter/unsubscribe", "{p} in the sitemap");
        }
        for (path, ct, has) in [("/robots.txt", "text/plain; charset=utf-8", "Sitemap: https://questlog.cc/sitemap.xml"),
            ("/sitemap.xml", "application/xml; charset=utf-8", "<loc>https://questlog.cc/wiki</loc>"),
            ("/blog/feed.xml", "application/xml; charset=utf-8", "<link>https://questlog.cc/blog/readme-banners</link>"),
            ("/llms.txt", "text/plain; charset=utf-8", "https://questlog.cc/llms-full.txt"),
            ("/llms-full.txt", "text/plain; charset=utf-8", "`title_color`")] {
            let (st, got, _, body) = raw(&format!("{base}{path}")).await;
            assert_eq!((st, got.as_str()), (200, ct), "{path}");
            assert!(String::from_utf8_lossy(&body).contains(has), "{path}");
        }
        for bad in ["/static/missing.css", "/static/", "/static/%2e%2e/Cargo.toml", "/static/..%2fCargo.toml", "/static/../Cargo.toml"] {
            assert_eq!(raw(&format!("{base}{bad}")).await.0, 404, "{bad}");
        }
        assert_eq!(content_type("a/b.woff2"), "font/woff2");
        assert_eq!(content_type("x.js"), "text/javascript; charset=utf-8");
        assert_eq!(content_type("x.svg"), "image/svg+xml");
    }

    #[tokio::test]
    async fn wrong_addresses_get_a_page_in_a_browser_and_a_slash_is_forgiven() {
        let (base, _) = serve(QueueConfig::default()).await;
        let http = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
        for path in ["/nope", "/a/b", "/a/b/c/d/e", "/static/missing.css"] {
            let res = http.get(format!("{base}{path}")).header("accept", "text/html,*/*;q=0.8").send().await.unwrap();
            assert_eq!(res.status().as_u16(), 404, "{path}");
            assert_eq!(res.headers()["content-type"], "text/html; charset=utf-8", "{path}");
            assert!(res.text().await.unwrap().contains("href=\"/builder\""), "{path} links onward");
            let res = http.get(format!("{base}{path}")).header("accept", "image/webp,*/*").send().await.unwrap();
            assert_eq!(res.status().as_u16(), 404, "{path}");
            assert!(!res.text().await.unwrap().contains("<html"), "{path}: an image gets the plain answer");
        }
        let res = http.get(format!("{base}/wiki/")).send().await.unwrap();
        assert_eq!((res.status().as_u16(), res.headers()["location"].to_str().unwrap()), (308, "/wiki"));
        for p in MOVED {
            for old in [format!("/{p}"), format!("/{p}/")] {
                let res = http.get(format!("{base}{old}")).send().await.unwrap();
                assert_eq!((res.status().as_u16(), res.headers()["location"].to_str().unwrap()), (308, format!("/blog/{p}").as_str()), "{old}");
            }
            assert!(PAGES.contains(&format!("blog/{p}").as_str()), "{p} leads to a page");
        }
        let res = http.get(format!("{base}/wiki/stats")).send().await.unwrap();
        assert_eq!(res.headers()["content-type"], "image/webp", "a login named like a page still has its cards");
        let res = http.get(format!("{base}/blog/stats")).send().await.unwrap();
        assert_eq!(res.headers()["content-type"], "image/webp", "also the login blog");
    }

    #[tokio::test]
    async fn art_serves_scene_paintings_only() {
        let (base, _) = serve(QueueConfig::default()).await;
        for f in ["stats.webp", "languages-night.webp", "streak-steady.webp", "streak-none-night.webp"] {
            let (st, ct, cc, body) = raw(&format!("{base}/art/castle-aurora/{f}")).await;
            assert_eq!((st, ct.as_str(), cc.as_str()), (200, "image/webp", ASSET), "{f}");
            assert_eq!(dims(&body), (320, 128), "{f}");
        }
        for f in ["streak-none-move.webp", "streak-bonfire-night-move.webp"] {
            let (st, ct, cc, body) = raw(&format!("{base}/art/war-room/{f}")).await;
            assert_eq!((st, ct.as_str(), cc.as_str(), dims(&body)), (200, "image/webp", ASSET, (320, 48 * 128)), "{f}");
        }
        for bad in ["/art/decorations/stats.webp", "/art/castle/stats.png", "/art/castle/scene.json", "/art/castle/stats-move.webp", "/art/castle/streak-huge-move.webp",
            "/art/castle/nope.webp", "/art/nowhere/stats.webp", "/art/castle"] {
            assert_eq!(raw(&format!("{base}{bad}")).await.0, 404, "{bad}");
        }
    }

    #[tokio::test]
    async fn demo_cards_use_the_sample_and_skip_the_store() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        for w in ["stats", "languages", "streak", "forest", "quests"] {
            let (kind, cache, body) = get(&format!("{base}/demo/{w}?scale=2&animate=false&scene=castle&time=night"), &[]).await;
            assert_eq!((kind.as_str(), cache.as_str(), dims(&body)), ("card", DEMO, (640, 256)), "{w}");
        }
        let (kind, cache, body) = get(&format!("{base}/demo/streak?streak=45"), &[]).await;
        assert_eq!((kind.as_str(), cache.as_str(), dims(&body)), ("card", DEMO, (1600, 640)));
        let a = get(&format!("{base}/demo/streak?animate=false"), &[]).await.2;
        let b = get(&format!("{base}/demo/streak?animate=false&streak=45"), &[]).await.2;
        assert_ne!(a, b, "streak=N changes the card");
        let (kind, cache, _) = get(&format!("{base}/demo/streak?streak=10000"), &[]).await;
        assert_eq!((kind.as_str(), cache.as_str()), ("error", DEMO));
        let (kind, _, _) = get(&format!("{base}/demo/stats?scale=9"), &[]).await;
        assert_eq!(kind, "error");
        assert_eq!(reqwest::get(format!("{base}/demo/trophies")).await.unwrap().status(), 404);
        assert_eq!(app.queue.len(), 0, "never queued");
        assert!(app.store.get(DEMO_USER, now_secs()).is_none() && app.store.get("barandev", now_secs()).is_none(), "never stored");
    }

    #[tokio::test]
    async fn demo_messages() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        for (k, want) in [("placeholder", "placeholder"), ("quota", "placeholder"), ("unknown", "unknown"), ("busy", "busy"),
            ("failed", "failed"), ("error", "error")] {
            let (kind, cache, body) = get(&format!("{base}/demo/message?kind={k}&scale=1"), &[]).await;
            assert_eq!((kind.as_str(), cache.as_str(), dims(&body)), (want, DEMO, (320, 128)), "{k}");
        }
        let (kind, _, body) = get(&format!("{base}/demo/message?kind=busy&widget=streak&scene=castle&time=night"), &[]).await;
        assert_eq!((kind.as_str(), dims(&body)), ("busy", (1600, 640)));
        for bad in ["kind=nope", "", "kind=busy&widget=x"] {
            assert_eq!(reqwest::get(format!("{base}/demo/message?{bad}")).await.unwrap().status(), 404, "{bad}");
        }
        assert_eq!(app.queue.len(), 0);
    }

    #[tokio::test]
    async fn health_reports() {
        let (base, _) = serve(QueueConfig::default()).await;
        let v: serde_json::Value = reqwest::get(format!("{base}/health")).await.unwrap().json().await.unwrap();
        assert_eq!(v["ok"], true);
        assert_eq!(v["new_users"]["open"], true);
        assert!(v.get("github").is_none() && v.get("quota").is_none(), "no capacities in public: {v}");
        let full: serde_json::Value = reqwest::get(format!("{base}/admin/health")).await.unwrap().json().await.unwrap();
        assert_eq!(full["new_users"]["per_hour"], 1500);
        assert!(full["traffic"].as_array().is_some_and(|t| t.len() == 60) && full["recent"].is_array(), "{full}");
        let client = reqwest::Client::new();
        for path in ["/admin/health", "/admin/people", "/admin/status", "/static/admin/status.html"] {
            let r = client.get(format!("{base}{path}")).header("cf-ray", "x").send().await.unwrap();
            assert_eq!(r.status(), 404, "{path} through Cloudflare without a login");
        }
        let scenes = v["scenes"].as_array().unwrap();
        assert!(scenes.contains(&serde_json::json!("forest")), "{scenes:?}");
        assert!(!scenes.contains(&serde_json::json!("_shared")), "shared art is not a scene");
    }

    #[tokio::test]
    async fn every_look_at_the_visitors_card_counts_once() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        app.store.put(derive(&RawUser { login: "ana".into(), ..Default::default() }, now_secs())).unwrap();
        let (camo, browser) = (("user-agent", "github-camo (abc)"), ("user-agent", "Mozilla/5.0 (Windows NT 10.0) Chrome/140.0"));
        let mut cards = Vec::new();
        for headers in [&[camo][..], &[camo], &[browser]] {
            let (kind, cache, body) = get(&format!("{base}/ana/visitors/castle/night"), headers).await;
            assert_eq!((kind.as_str(), cache.as_str()), ("card", NO_CACHE), "nobody on the way may keep it");
            cards.push(body);
        }
        assert_eq!(app.store.visits.get("ana").n, 3);
        assert!(cards[0] != cards[1] && cards[1] != cards[2], "each one shows its own count");
        let (entries, ..) = app.cache.stats();
        assert_eq!(entries, 0, "cards nobody will ask for again are not kept");
        // a bot, and the builder's preview on questlog's own page
        for headers in [&[("user-agent", "Mozilla/5.0 (compatible; Googlebot/2.1)")][..], &[browser, ("sec-fetch-site", "same-origin")]] {
            assert_eq!(get(&format!("{base}/visitors?user=ana"), headers).await.0, "card");
        }
        get(&format!("{base}/nobody-yet/visitors"), &[camo]).await;
        get(&format!("{base}/ana/stats"), &[camo]).await;
        assert_eq!((app.store.visits.get("ana").n, app.store.visits.get("nobody-yet").n), (3, 0));
        assert_eq!(get(&format!("{base}/demo/visitors"), &[camo]).await.0, "card");
    }

    #[tokio::test]
    async fn admin_health_lists_the_people_who_used_it() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        app.store.put(derive(&RawUser { login: "ana".into(), followers: 7, ..Default::default() }, now_secs())).unwrap();
        let browser = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/140.0";
        let asks: [(&str, &[(&str, &str)]); 7] = [
            ("/ana/stats/forest", &[("user-agent", browser)]),
            ("/streak?user=ana", &[("user-agent", "github-camo (abc)")]),
            ("/ana/languages", &[("user-agent", "Mozilla/5.0 (compatible; Googlebot/2.1)")]), // a bot
            ("/ana/streak", &[("user-agent", browser), ("referer", "https://questlog.cc/admin/status")]), // the admin page
            ("/decorations/reading-nook?title=Hi", &[("user-agent", browser), ("referer", "https://questlog.cc/builder")]),
            ("/decorations/reading-nook", &[("user-agent", browser), ("referer", "https://questlog.cc/wiki")]), // the site's own page
            ("/decorations/workbench", &[("user-agent", "github-camo (abc)")]),
        ];
        for (path, headers) in asks {
            get(&format!("{base}{path}"), headers).await;
        }
        let v: serde_json::Value = reqwest::get(format!("{base}/admin/health")).await.unwrap().json().await.unwrap();
        let p = &v["people"];
        assert_eq!((p["tried"].as_u64(), p["in_readme"].as_u64()), (Some(1), Some(1)), "{p}");
        assert_eq!(p["no_login"], serde_json::json!({"decorations": 2, "in_readme": 1}));
        let page: serde_json::Value = reqwest::get(format!("{base}/admin/people?q=AN&page=9")).await.unwrap().json().await.unwrap();
        assert_eq!((page["page"].as_u64(), page["pages"].as_u64(), page["total"].as_u64()), (Some(1), Some(1), Some(1)), "{page}");
        let none: serde_json::Value = reqwest::get(format!("{base}/admin/people?q=zz")).await.unwrap().json().await.unwrap();
        assert_eq!((none["total"].as_u64(), none["list"].as_array().map(Vec::len)), (Some(0), Some(0)));
        let ana = &page["list"][0];
        assert_eq!((ana["login"].as_str(), ana["stats"]["followers"].as_u64()), (Some("ana"), Some(7)));
        let cards: Vec<(&str, bool)> = ana["cards"].as_array().unwrap().iter().map(|c| (c["address"].as_str().unwrap(), c["readme"] == true)).collect();
        assert_eq!(cards.len(), 2, "{cards:?}");
        assert!(cards.contains(&("/ana/stats/forest", false)) && cards.contains(&("/streak?user=ana", true)), "{cards:?}");

        // removing at the person's request: only from the admin page, then the data is gone and the cards say so
        let client = reqwest::Client::new();
        let post = |path: &str, headers: &[(&str, &str)]| {
            let mut r = client.post(format!("{base}{path}"));
            for (k, v) in headers {
                r = r.header(*k, *v);
            }
            r.send()
        };
        for (why, headers) in [("no admin header", &[][..]), ("through Cloudflare without a login", &[("x-questlog-admin", "1"), ("cf-ray", "x")][..])] {
            assert_eq!(post("/admin/people/ana/remove", headers).await.unwrap().status(), 404, "{why}");
        }
        assert!(app.store.saved("ana").is_some());
        app.cache.put(1, Arc::new(vec![1]));
        assert_eq!(post("/admin/people/ana/remove", &[("x-questlog-admin", "1")]).await.unwrap().status(), 200);
        assert!(app.store.saved("ana").is_none() && app.store.get("ana", now_secs()).is_none(), "saved stats deleted");
        assert!(app.cache.get(1).is_none(), "finished cards deleted");
        let (kind, ..) = get(&format!("{base}/ana/stats"), &[("user-agent", browser)]).await;
        assert_eq!(kind, "removed");
        assert_eq!(app.queue.len(), 0, "a removed login is never fetched again");
        let v: serde_json::Value = reqwest::get(format!("{base}/admin/health")).await.unwrap().json().await.unwrap();
        assert_eq!((v["people"]["tried"].as_u64(), &v["people"]["removed"]), (Some(0), &serde_json::json!(["ana"])));
        assert_eq!(post("/admin/people/ana/allow", &[("x-questlog-admin", "1")]).await.unwrap().status(), 200);
        assert!(!app.store.people.is_blocked("ana"));
    }

    #[tokio::test]
    async fn hostile_text_renders_fast() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        app.store.put(derive(&RawUser { login: "kanji".into(), ..Default::default() }, now_secs())).unwrap();
        let han = "漢".repeat(60);
        let labels: Vec<String> = ["level", "commits", "prs", "repos", "stars", "issues", "reviews", "followers", "contributions"]
            .iter()
            .map(|k| format!("{k}:{han}"))
            .collect();
        let note = format!("{han}|{han}|{han}");
        let url = format!(
            "{base}/stats?user=kanji&title={han}&subtitle={han}&labels={0}&values={0}&note={note}&title_color=fff&text_color=%23123456",
            labels.join(",")
        );
        let start = std::time::Instant::now();
        let (kind, _, _) = get(&url, &[]).await;
        assert_eq!(kind, "card");
        assert!(start.elapsed() < std::time::Duration::from_secs(1), "took {:?}", start.elapsed());
    }

    #[tokio::test]
    async fn decorations_take_only_their_own_options() {
        let (base, _) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        let (kind, cache, body) = get(&format!("{base}/decorations/workbench?title=Technical%20Skills"), &[]).await;
        assert_eq!((kind.as_str(), cache.as_str()), ("card", DEMO));
        assert!(body.len() > 1000);
        assert_eq!(get(&format!("{base}/decorations/forest-divider"), &[]).await.0, "card", "no title needed");
        assert_eq!(get(&format!("{base}/decorations/workbench?user=octo"), &[]).await.0, "error", "a card option");
        assert_eq!(get(&format!("{base}/decorations/nope"), &[]).await.0, "error", "an unknown decoration");
    }

    #[tokio::test]
    async fn an_address_copied_out_of_html_works() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        app.store.put(derive(&RawUser { login: "octo".into(), ..Default::default() }, now_secs())).unwrap();
        for (written, plain) in [
            ("/decorations/workbench?title=Hi&amp;code=npm%20i&amp;time=night", "/decorations/workbench?title=Hi&code=npm%20i&time=night"),
            ("/decorations/workbench?title=Hi&amp", "/decorations/workbench?title=Hi"),
            ("/stats?scene=castle&amp;user=octo", "/stats?scene=castle&user=octo"),
            ("/decorations/workbench?title=Q%26amp;A", "/decorations/workbench?title=Q%26amp%3BA"), // part of the words
        ] {
            let (a, b) = (get(&format!("{base}{written}"), &[]).await, get(&format!("{base}{plain}"), &[]).await);
            assert_eq!((a.0.as_str(), &a.2), ("card", &b.2), "{written}");
        }
    }

    #[tokio::test]
    async fn the_short_path_draws_the_same_card() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        app.store.put(derive(&RawUser { login: "octo".into(), ..Default::default() }, now_secs())).unwrap();
        for (short, long) in [
            ("/octo/stats", "/stats?user=octo"),
            ("/octo/streak/castle", "/streak?user=octo&scene=castle"),
            ("/octo/stats/night", "/stats?user=octo&time=night"),
            ("/octo/stats/", "/stats?user=octo"),
            ("/octo/Stats", "/stats?user=octo"),
            ("/octo/languages/forest-misty/night?langs=3", "/languages?user=octo&scene=forest-misty&time=night&langs=3"),
        ] {
            let (a, b) = (get(&format!("{base}{short}"), &[]).await, get(&format!("{base}{long}"), &[]).await);
            assert_eq!((a.0.as_str(), &a.2), ("card", &b.2), "{short}");
        }
        assert_eq!(get(&format!("{base}/octo/stats/castel"), &[]).await.0, "error", "a bad scene is the error card");
        assert_eq!(reqwest::get(format!("{base}/octo/trophies")).await.unwrap().status(), 404);
        assert_eq!(get(&format!("{base}/demo/stats"), &[]).await.0, "card", "/demo stays the demo");
    }

    #[tokio::test]
    async fn a_card_asked_again_is_not_rendered_again() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        get(&format!("{base}/demo/stats?scene=castle"), &[]).await;
        get(&format!("{base}/demo/stats?scene=castle&v=2&junk=1"), &[]).await; // junk parameters: the same card
        let (entries, _, hits, misses) = app.cache.stats();
        assert_eq!((entries, hits, misses), (1, 1, 1));
    }

    #[tokio::test]
    async fn one_ip_cant_keep_the_renderer_busy() {
        let (base, _) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        let ip = [("cf-connecting-ip", "6.6.6.6")];
        for i in 0..RENDERS_PER_IP_MINUTE {
            assert_eq!(get(&format!("{base}/demo/stats?title=t{i}"), &ip).await.0, "card");
        }
        let (kind, cache, _) = get(&format!("{base}/demo/stats?title=over"), &ip).await;
        assert_eq!((kind.as_str(), cache.as_str()), ("busy", NO_CACHE), "one client's limit is never cached at the edge");
        let (kind, _, _) = get(&format!("{base}/demo/stats?title=t0"), &ip).await;
        assert_eq!(kind, "card", "a card already drawn costs nothing");
        let camo = [("cf-connecting-ip", "6.6.6.6"), ("user-agent", "github-camo (1)")];
        assert_eq!(get(&format!("{base}/demo/stats?title=proxy"), &camo).await.0, "card", "GitHub's proxy is not limited");
    }

    #[tokio::test]
    async fn an_overloaded_renderer_answers_busy_instead_of_timing_out() {
        let (base, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        let _all = app.renders.clone().acquire_many_owned(2).await.unwrap();
        let start = std::time::Instant::now();
        let (kind, cache, _) = get(&format!("{base}/demo/stats?scene=forest-misty"), &[]).await;
        assert_eq!((kind.as_str(), cache.as_str()), ("busy", SHED));
        assert!(start.elapsed() < SHED_AFTER + Duration::from_secs(2), "took {:?}", start.elapsed());
    }

    #[tokio::test]
    async fn permit_is_held_until_the_render_ends() {
        let (_, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        let held = app.renders.clone().acquire_owned().await.unwrap();
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let a = app.clone();
        let handle = tokio::spawn(async move {
            render_image(&a, 1, Widget::Stats, None, STALE, "card", move || {
                rx.recv().ok();
                Some(vec![7])
            })
            .await
        });
        drop(held);
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        assert_eq!(app.renders.available_permits(), 1, "render holds one permit");
        handle.abort(); // the client disconnects
        let _ = handle.await;
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        assert_eq!(app.renders.available_permits(), 1, "permit outlives the dropped handler");
        tx.send(()).unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        assert_eq!(app.renders.available_permits(), 2, "released when the render ends");
        assert_eq!(app.cache.drawn(1).as_deref(), Some(&vec![7]), "and the card is kept for the next ask");
    }

    #[tokio::test]
    async fn two_asks_for_one_new_card_draw_it_once() {
        let (_, app) = serve(QueueConfig { workers: 0, ..Default::default() }).await;
        let all = app.renders.clone().acquire_many_owned(2).await.unwrap();
        let (a, asked) = (app.clone(), Arc::new(std::sync::atomic::AtomicUsize::new(0)));
        let drawn = asked.clone();
        let late = tokio::spawn(async move {
            render_image(&a, 9, Widget::Stats, None, STALE, "card", move || {
                asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Some(vec![7])
            })
            .await
        });
        tokio::time::sleep(std::time::Duration::from_millis(100)).await; // it found no card and waits for a slot
        app.cache.put(9, Arc::new(vec![7])); // meanwhile another ask drew it
        drop(all);
        late.await.unwrap();
        assert_eq!(drawn.load(std::sync::atomic::Ordering::SeqCst), 0);
    }
}
