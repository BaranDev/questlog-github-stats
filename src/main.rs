//! questlog: reads its settings from the environment, starts the fetch workers and the hourly cache sweep, and
//! serves until SIGTERM or Ctrl-C.
use questlog::dates::now_secs;
use questlog::github::{AppKey, GitHub, Http};
use questlog::newsletter::{Newsletter, Settings};
use questlog::queue::{Queue, QueueConfig};
use questlog::scene::Assets;
use questlog::server::{App, router};
use questlog::store::Store;
use std::sync::Arc;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), questlog::BoxError> {
    let set = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
    let token = set("GITHUB_TOKEN");
    // an unreadable key leaves the token in charge, so a slip in .env does not take the cards down
    let app = set("GITHUB_APP_ID").zip(set("GITHUB_APP_KEY")).and_then(|(id, pem)| {
        AppKey::new(id, &pem).inspect_err(|e| questlog::error!("github", "GITHUB_APP_KEY cannot be read: {e}")).ok()
    });
    let data = std::env::var("DATA_DIR").unwrap_or_else(|_| "/data".into());
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080);

    let store = Arc::new(Store::open(&data)?);
    let github = GitHub::new(Http::new(app, token)?).with_past_years(std::path::Path::new(&data).join("years"));
    // NEW_LOGINS_PER_HOUR raises the cap on first-time logins for a busy day; GitHub's quota still pauses fetching
    let mut cfg = QueueConfig::default();
    if let Some(n) = std::env::var("NEW_LOGINS_PER_HOUR").ok().and_then(|v| v.parse().ok()) {
        cfg.new_per_hour = n;
    }
    let new_per_hour = cfg.new_per_hour;
    let queue = Queue::new(github, store.clone(), cfg);
    queue.start();
    // a mistake in the mail settings closes the newsletter, not the cards
    let settings = Settings::from_env().unwrap_or_else(|e| {
        questlog::error!("news", "the newsletter is closed: {e}");
        None
    });
    let mail = if settings.is_some() { "newsletter open" } else { "newsletter closed (no MAIL_* settings)" };
    let site = std::env::var("SITE_URL").unwrap_or_else(|_| "https://questlog.cc".into());
    let newsletter = Arc::new(Newsletter::open(std::path::Path::new(&data), &site, settings)?);
    tokio::spawn(newsletter.clone().run());

    let sweeper = store.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(3600));
        loop {
            tick.tick().await;
            match sweeper.sweep(now_secs()) {
                Ok(0) => {}
                Ok(n) => questlog::info!("cache", "hourly sweep removed {n} users nobody asked for in a long time"),
                Err(e) => questlog::error!("cache", "hourly sweep of saved users failed: {e}"),
            }
            let n = sweeper.people.sweep(now_secs());
            if n > 0 {
                questlog::info!("people", "hourly sweep forgot {n} people not seen for 12 months");
            }
            sweeper.visits.sweep(now_secs());
            if let Err(e) = sweeper.visits.save() {
                questlog::error!("visits", "could not save the visitor counts: {e}");
            }
            if let Err(e) = sweeper.people.save() {
                questlog::error!("people", "could not save the people list: {e}");
            }
        }
    });

    let cache = questlog::cache::RenderCache::new(questlog::server::CACHE_BYTES)
        .with_disk(std::path::Path::new(&data).join("renders"), env!("RENDER_VERSION"));
    let access = questlog::server::Access::from_env();
    let admin = if access.is_some() { "admin pages open to ADMIN_EMAILS through Cloudflare Access" } else { "admin pages local only" };
    let people = store.clone();
    let app = Arc::new(App::with_cache(Arc::new(Assets::embedded()?), store, queue, newsletter, cache).with_access(access));
    let login = app.clone();
    tokio::spawn(async move {
        if let Some(a) = &login.access {
            a.warm().await;
        }
    });
    let trim = app.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(3600));
        loop {
            tick.tick().await;
            let t = trim.clone();
            let n = tokio::task::spawn_blocking(move || t.cache.trim_disk(questlog::server::DISK_BYTES)).await.unwrap_or(0);
            if n > 0 {
                questlog::info!("cache", "disk over its budget: removed the {n} least recently used saved cards");
            }
        }
    });
    let status = app.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(900));
        tick.tick().await; // the first tick is immediate; the start line already says the state
        loop {
            tick.tick().await;
            questlog::server::log_status(&status);
        }
    });
    // HOST=127.0.0.1 keeps a local run off the network; the container needs the default.
    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let listener = tokio::net::TcpListener::bind((host.as_str(), port)).await?;
    questlog::info!(
        "start",
        "questlog {} (render version {}) listening on {host}:{port} | data in {data} | up to {new_per_hour} new users an hour | {admin} | {mail}",
        env!("CARGO_PKG_VERSION"),
        env!("RENDER_VERSION")
    );
    let service = router(app).into_make_service_with_connect_info::<std::net::SocketAddr>();
    axum::serve(listener, service).with_graceful_shutdown(shutdown()).await?;
    if let Err(e) = people.visits.save() {
        questlog::error!("visits", "could not save the visitor counts at shutdown: {e}");
    }
    if let Err(e) = people.people.save() {
        questlog::error!("people", "could not save the people list at shutdown: {e}");
    }
    Ok(())
}

async fn shutdown() {
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("SIGTERM handler");
        tokio::select! {
            _ = term.recv() => {}
            _ = tokio::signal::ctrl_c() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}
