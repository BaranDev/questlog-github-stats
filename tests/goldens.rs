//! Pixel goldens: the first frame of every widget × scene × time, every banner, plus edge cases, from fixed stats, against
//! tests/goldens/<name>.webp (lossless). Regenerate after an art or layout change:
//! UPDATE_GOLDENS=1 cargo test --test goldens
use questlog::decorations;
use questlog::scene::Assets;
use questlog::stats::{RawUser, UserStats, derive};
use questlog::widgets::{self, Drawn, Look, Widget};
use std::path::Path;

#[test]
fn goldens() {
    let a = Assets::embedded().unwrap();
    let mut sample: UserStats = serde_json::from_str(include_str!("fixtures/sample.json")).unwrap();
    for r in &mut sample.recent {
        r.days = r.pushed_at; // the sample says how many days ago
    }
    let empty = derive(&RawUser { login: "newbie".into(), ..Default::default() }, 0);
    let mut cases: Vec<(String, Drawn)> = Vec::new();
    for scene in a.scene_names() {
        for w in [Widget::Stats, Widget::Languages, Widget::Streak] {
            for night in [false, true] {
                let look = Look { scene: scene.into(), night, ..Default::default() };
                let name = format!("{scene}-{}-{}", w.key(), if night { "night" } else { "day" });
                cases.push((name, widgets::render(&a, w, &look, &sample).unwrap()));
            }
        }
    }
    let mut custom = Look { title: Some("My Journey".into()), subtitle: Some("Full Stack Developer".into()), ..Default::default() };
    custom.labels.insert("commits".into(), "Saves".into());
    custom.hide.insert("stars".into());
    custom.note = vec!["Open to work, say hi!".into()];
    for (w, scene) in [(Widget::Stats, "forest"), (Widget::Languages, "castle-sky"), (Widget::Streak, "cloud-kingdom"), (Widget::Streak, "war-room")] {
        let look = Look { scene: scene.into(), ..custom.clone() };
        cases.push((format!("{scene}-{}-custom", w.key()), widgets::render(&a, w, &look, &sample).unwrap()));
    }
    // the cards with a painting of their own, and a year that ends in summer
    let summer = UserStats { months: [7, 8, 9, 10, 11, 12, 1, 2, 3, 4, 5, 6].into_iter().zip([12, 0, 340, 1240, 96, 410, 702, 655, 0, 1893, 480, 35]).collect(), ..sample.clone() };
    for w in [Widget::Quests, Widget::Forest] {
        for (name, look, s) in [
            ("day", Look::default(), &sample),
            ("night", Look { night: true, ..Default::default() }, &sample),
            ("custom", custom.clone(), &sample),
            ("chunky", Look { chunky: true, ..Default::default() }, &sample),
            ("movement", Look { movement: true, ..Default::default() }, &sample),
            ("empty", Look::default(), &empty),
            ("summer", Look::default(), &summer),
        ] {
            if w == Widget::Quests && name == "summer" {
                continue; // the board has no seasons
            }
            cases.push((format!("own-{}-{name}", w.key()), widgets::render(&a, w, &look, s).unwrap()));
        }
        cases.push((format!("own-{}-placeholder", w.key()), widgets::message(&a, w, &Look::default(), "Getting your numbers, ready in about 10 s").unwrap()));
    }
    for (name, scene, look, visits) in [
        ("day", "forest", Look::default(), 1248),
        ("night", "castle-aurora", Look { night: true, ..Default::default() }, 1),
        ("custom", "witch-cottage", custom.clone(), 1_234_567),
        ("empty", "observatory", Look::default(), 0),
    ] {
        let s = UserStats { visits, visits_since: if visits > 0 { sample.visits_since } else { 0 }, ..sample.clone() };
        cases.push((format!("visitors-{name}"), widgets::render(&a, Widget::Visitors, &Look { scene: scene.into(), ..look }, &s).unwrap()));
    }
    for (name, look) in [
        ("themed", Look { themed: true, ..Default::default() }),
        ("chunky", Look { chunky: true, ..Default::default() }),
        ("movement", Look { movement: true, ..Default::default() }),
    ] {
        let s = UserStats { current_streak: 45, best_streak: 60, ..sample.clone() };
        cases.push((format!("forest-streak-{name}"), widgets::render(&a, Widget::Streak, &look, &s).unwrap()));
    }
    for w in [Widget::Stats, Widget::Languages, Widget::Streak] {
        cases.push((format!("forest-{}-empty", w.key()), widgets::render(&a, w, &Look::default(), &empty).unwrap()));
        let wait = widgets::message(&a, w, &Look::default(), "Getting your numbers, ready in about 10 s");
        cases.push((format!("forest-{}-placeholder", w.key()), wait.unwrap()));
    }
    for (name, text) in [
        ("forest-stats-unknown", "No GitHub user with that name. Organizations have no card"),
        ("forest-stats-busy", "Too busy right now, try again later"),
        ("forest-stats-quota", "GitHub asked us to slow down. Your card will be ready in about 24 min"),
        ("forest-stats-bad-scene", "Unknown scene 'castel'"),
    ] {
        cases.push((name.into(), widgets::message(&a, Widget::Stats, &Look::default(), text).unwrap()));
    }

    for name in a.decorations.keys() {
        for night in [false, true] {
            let o = decorations::Options { title: "About Me".into(), night, ..Default::default() };
            cases.push((format!("banner-{name}-{}", if night { "night" } else { "day" }), decorations::render(&a, name, &o).unwrap()));
        }
    }

    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/goldens");
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/golden-actual");
    let update = std::env::var("UPDATE_GOLDENS").as_deref() == Ok("1");
    std::fs::create_dir_all(&dir).unwrap();
    let mut failed = Vec::new();
    for (name, drawn) in cases {
        let bytes = drawn.webp().unwrap().len();
        let budget = if name.ends_with("movement") { 250_000 } else { 60_000 };
        assert!(bytes < budget, "{name}: {bytes} bytes is over the {budget} byte budget");
        let got = drawn.first();
        let path = dir.join(format!("{name}.webp"));
        if update {
            std::fs::write(&path, questlog::encode::still(&got).unwrap()).unwrap();
            continue;
        }
        let want = std::fs::read(&path).ok().and_then(|b| questlog::encode::decode(&b).ok()).map(|mut f| f.remove(0).0);
        if want.as_ref() != Some(&got) {
            std::fs::create_dir_all(&out).unwrap();
            std::fs::write(out.join(format!("{name}.png")), got.to_png()).unwrap();
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "goldens differ (actual images in target/golden-actual): {failed:?}");
}
