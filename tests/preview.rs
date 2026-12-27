//! Contact sheets of every scene's cards (day, night, custom words and colors) into target/preview/, and how long
//! cards take, for a check by eye after a change: cargo test --release --test preview -- --ignored --nocapture
use questlog::canvas::Image;
use questlog::scene::Assets;
use questlog::stats::UserStats;
use questlog::widgets::{self, Look, Widget};
use std::path::Path;
use std::time::Instant;

fn sample() -> UserStats {
    let mut s: UserStats = serde_json::from_str(include_str!("fixtures/sample.json")).unwrap();
    s.recent.iter_mut().for_each(|r| r.days = r.pushed_at); // the sample says how many days ago
    s
}

const ALL: [Widget; 3] = [Widget::Stats, Widget::Languages, Widget::Streak];

#[test]
#[ignore]
fn preview_every_scene() {
    let a = Assets::embedded().unwrap();
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/preview");
    std::fs::create_dir_all(&out).unwrap();
    let mut custom = Look {
        title: Some("Ada Lovelace".into()),
        subtitle: Some("Full stack developer".into()),
        note: vec!["Open to work, say hi on the forum!".into(), "Second line of the note that runs on and on".into()],
        title_color: Some([0xFF, 0x99, 0x33]),
        text_color: Some([0x99, 0xDD, 0xFF]),
        ..Default::default()
    };
    for (k, v) in [("level", "Archmage"), ("current", "Forever"), ("typescript", "Master")] {
        custom.values.insert(k.into(), v.into());
    }
    for scene in a.scene_names() {
        for (suffix, base) in [("", Look::default()), ("-custom", custom.clone())] {
            let mut sheet = Image::new(640, 384);
            for (row, w) in ALL.into_iter().enumerate() {
                for (col, night) in [false, true].into_iter().enumerate() {
                    let look = Look { scene: scene.into(), night, ..base.clone() };
                    let d = widgets::render(&a, w, &look, &sample()).unwrap();
                    for (y, line) in d.first().px.chunks(320).enumerate() {
                        let at = (row * 128 + y) * 640 + col * 320;
                        sheet.px[at..at + 320].copy_from_slice(line);
                    }
                }
            }
            std::fs::write(out.join(format!("{scene}{suffix}.png")), sheet.scaled(2).to_png()).unwrap();
        }
    }
}

/// The cards with a painting of their own: a forest for every month a year can end with, and the quests of one person.
#[test]
#[ignore]
fn preview_own_paintings() {
    let a = Assets::embedded().unwrap();
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/preview");
    std::fs::create_dir_all(&out).unwrap();
    let show = |w: Widget, look: &Look, s: &UserStats| widgets::render(&a, w, look, s).unwrap();
    let mut custom = Look {
        subtitle: Some("Full stack developer".into()),
        note: vec!["Open to work, say hi on the forum!".into(), "Second line of the note that runs on and on".into()],
        text_color: Some([0x99, 0xDD, 0xFF]),
        ..Default::default()
    };
    custom.labels.insert("days".into(), "gün önce".into());
    let mut cards = Vec::new();
    for night in [false, true] {
        for base in [Look::default(), custom.clone(), Look { movement: true, ..Default::default() }, Look { chunky: true, ..Default::default() }] {
            cards.push(show(Widget::Quests, &Look { night, ..base }, &sample()).first());
        }
    }
    for last in 1..=12u32 {
        let counts = [38, 68, 525, 168, 229, 398, 82, 236, 611, 531, 0, 473];
        let months = (0..12).map(|i| ((last + i) % 12 + 1, counts[(i as usize * 5 + last as usize) % 12])).collect();
        let month_runs = (0..12).map(|i| (i * 7 + last * 3) % 32).collect();
        let s = UserStats { months, month_runs, ..sample() };
        let base = if last % 4 == 0 { custom.clone() } else { Look::default() };
        cards.push(show(Widget::Forest, &Look { night: last % 2 == 0, ..base }, &s).first());
    }
    for (name, part) in [("own-quests", &cards[..8]), ("own-forest", &cards[8..])] {
        let mut sheet = Image::new(640, 128 * part.len().div_ceil(2));
        for (i, card) in part.iter().enumerate() {
            for (y, line) in card.px.chunks(320).enumerate() {
                let at = (i / 2 * 128 + y) * 640 + i % 2 * 320;
                sheet.px[at..at + 320].copy_from_slice(line);
            }
        }
        std::fs::write(out.join(format!("{name}.png")), sheet.scaled(2).to_png()).unwrap();
    }
    for (name, movement) in [("standing", false), ("moving", true)] {
        for w in [Widget::Quests, Widget::Forest] {
            for round in ["first ask", "after that"] {
                let t = Instant::now();
                let file = show(w, &Look { movement, ..Default::default() }, &sample()).webp().unwrap();
                println!("{:7} {name:9} {round:10} {:6.1} ms, {:4} KB", w.key(), t.elapsed().as_secs_f64() * 1e3, file.len() / 1024);
                std::fs::write(out.join(format!("own-{}-{name}.webp", w.key())), file).unwrap();
            }
        }
    }
}

#[test]
#[ignore]
fn how_long_cards_take() {
    let a = Assets::embedded().unwrap();
    let wide = Look { title: Some("W".repeat(39)), subtitle: Some("m".repeat(60)), truncate: false, ..Default::default() };
    for (what, base) in [
        ("standing", Look::default()),
        ("moving", Look { movement: true, ..Default::default() }),
        ("still", Look { animate: false, ..Default::default() }),
        ("standing, words over motion", wide.clone()),
        ("moving, words over motion", Look { movement: true, ..wide }),
    ] {
        for round in ["first ask", "after that"] {
            let (mut worst, mut total, mut bytes, mut n) = (0.0f64, 0.0, 0, 0);
            for scene in ["castle-storm", "castle-aurora"] {
                for w in ALL {
                    let look = Look { scene: scene.into(), ..base.clone() };
                    let t = Instant::now();
                    bytes += widgets::render(&a, w, &look, &sample()).unwrap().webp().unwrap().len();
                    let ms = t.elapsed().as_secs_f64() * 1e3;
                    (worst, total, n) = (worst.max(ms), total + ms, n + 1);
                }
            }
            println!("{what:28} {round:10} {:7.1} ms, worst {worst:7.1} ms, {:4} KB", total / n as f64, bytes / n / 1024);
        }
    }
}

/// Every picture of every scene, still and moving, comes back from the finished file pixel for pixel. Takes about a
/// minute, so it runs by hand after a change to the encoder.
#[test]
#[ignore]
fn every_picture_survives_the_encoder() {
    let a = Assets::embedded().unwrap();
    let names = a.scene_names();
    let checked = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for part in names.chunks(names.len().div_ceil(4)) {
            s.spawn(|| {
                for (i, scene) in part.iter().enumerate() {
                    for picture in questlog::scene::PICTURES {
                        for (night, movement) in [(false, false), (true, false), (false, true), (true, true)] {
                            let shot = questlog::scene::Shot { scene: scene.to_string(), picture, night, movement, themed: night, chunky: i % 2 == 1, mark: Some((270, 117)) };
                            let b = a.backdrop(&shot).unwrap();
                            for scale in if movement { vec![2] } else { vec![1, 3, 5] } {
                                let file = questlog::encode::card(&b.first, Some(&*b.tail(scale).unwrap()), scale).unwrap();
                                let want = b.frames().unwrap();
                                let mut at = 0;
                                for (got, ms) in questlog::encode::decode(&file).unwrap() {
                                    assert!(got == want[at].scaled(scale as usize), "{shot:?} at {scale}, frame {at}");
                                    at += ms as usize / 110;
                                }
                                assert_eq!(at, want.len(), "{shot:?}");
                                checked.fetch_add(at, std::sync::atomic::Ordering::Relaxed);
                            }
                        }
                    }
                }
            });
        }
    });
    println!("{checked:?} frames came back exactly");
}
