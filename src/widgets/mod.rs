//! The cards: one renderer per widget, plus message cards (placeholder and errors) over the same pictures.
pub mod languages;
pub mod stats;
pub mod streak;

use crate::BoxError;
use crate::canvas::{Image, Rgb};
use crate::card::{Card, Ink, LAST_LINE, LINE};
use crate::encode;
use crate::scene::{Assets, Backdrop, FRAME_MS, Shot};
use crate::stats::UserStats;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Where the words of the stats and the languages card start, and how wide their bars are.
pub const LEFT: i64 = 9;
pub const WIDE: i64 = 128;
/// Room for a title or the line under it; the pictures are calm that far.
const TITLE_ROOM: i64 = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Widget {
    Stats,
    Languages,
    Streak,
}

impl Widget {
    pub fn key(self) -> &'static str {
        match self {
            Widget::Stats => "stats",
            Widget::Languages => "languages",
            Widget::Streak => "streak",
        }
    }

    pub fn from_path(p: &str) -> Option<Widget> {
        [Widget::Stats, Widget::Languages, Widget::Streak].into_iter().find(|w| w.key() == p)
    }
}

/// How a card looks: everything in the URL except the user.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub scene: String,
    pub night: bool,
    /// movement=on: creatures walk, hop and fly; off, they stand and only small things move.
    pub movement: bool,
    /// fire=themed: the scene's own fire colors; else the classic fire.
    pub themed: bool,
    /// langs=3|5: how many languages the languages card lists.
    pub langs: u8,
    /// truncate=false: draw a subtitle whole even when it runs past its room (trimmed by default).
    pub truncate: bool,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub labels: HashMap<String, String>,
    /// Text drawn in place of a value; bars, embers and the fire still follow the real numbers.
    pub values: HashMap<String, String>,
    /// Up to two free lines under everything else.
    pub note: Vec<String>,
    pub title_color: Option<Rgb>,
    pub text_color: Option<Rgb>,
    pub outline_color: Option<Rgb>,
    pub hide: HashSet<String>,
    pub animate: bool,
    /// Output upscale, 1..=5. Only the final image changes, not the drawing.
    pub scale: u8,
    /// pixels=chunky: the picture in pixels twice as big (the words keep their own).
    pub chunky: bool,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            scene: "forest".into(),
            night: false,
            movement: false,
            themed: false,
            langs: 5,
            truncate: true,
            title: None,
            subtitle: None,
            labels: HashMap::new(),
            values: HashMap::new(),
            note: Vec::new(),
            title_color: None,
            text_color: None,
            outline_color: None,
            hide: HashSet::new(),
            animate: true,
            scale: 5,
            chunky: false,
        }
    }
}

impl Look {
    /// The word for `key`: the card's own, unless labels= gives another.
    pub fn word<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.labels.get(key).map_or(default, String::as_str)
    }

    pub fn value(&self, key: &str, real: String) -> String {
        self.values.get(key).cloned().unwrap_or(real)
    }
}

/// The title and the line under it; returns the row where the rest starts.
fn head(c: &mut Card, look: &Look, title: &str) -> i64 {
    let mut y = 7;
    if !look.hide.contains("title") {
        c.title(look.title.as_deref().unwrap_or(title), LEFT, y, TITLE_ROOM);
        y += 22;
    }
    if let Some(sub) = &look.subtitle {
        c.subtitle(sub, LEFT, y - 4, TITLE_ROOM, look.truncate);
        y += 10;
    }
    y
}

/// The widest step from row to row, at most 14 pixels, that leaves room for `rows` and then the note's lines on the
/// card. Less than 11 and icons touch.
fn step(y: i64, rows: i64, notes: i64) -> i64 {
    let (last, steps) = if notes > 0 { (LAST_LINE - (notes - 1) * LINE, rows) } else { (LAST_LINE, rows - 1) };
    ((last - y) / steps.max(1)).min(14)
}
const CLOSEST: i64 = 11;

/// The stats a card shows, with everything else left empty. Cards are cached by this and drawn from it, so a refresh
/// that changes nothing on a card keeps its drawing, and a field missing here shows up as 0 instead of as an old card.
pub fn shown(w: Widget, s: UserStats) -> UserStats {
    match w {
        Widget::Languages => UserStats { languages: s.languages, ..Default::default() },
        Widget::Streak => UserStats {
            contributions: s.contributions,
            current_streak: s.current_streak,
            best_streak: s.best_streak,
            ..Default::default()
        },
        Widget::Stats => UserStats {
            name: if s.name.is_empty() { s.login } else { s.name },
            login: String::new(),
            languages: Vec::new(),
            current_streak: 0,
            best_streak: 0,
            fetched_at: 0,
            ..s
        },
    }
}

/// A drawn card or banner: one person's words and the picture they go over.
pub struct Drawn {
    pub layer: Image,
    pub(crate) backdrop: Arc<Backdrop>,
    pub(crate) animate: bool,
    pub(crate) scale: u8,
}

impl Drawn {
    pub fn first(&self) -> Image {
        over(&self.backdrop.first, &self.layer)
    }

    /// The finished card. Words that keep to calm ground need only the first frame made, the rest is shared by every
    /// card with this picture; words over something that moves have to be drawn into all of it.
    pub fn webp(&self) -> Result<Vec<u8>, BoxError> {
        if !self.animate {
            return encode::card(&self.first(), None, self.scale);
        }
        if self.on_calm_ground() {
            return encode::card(&self.first(), Some(&*self.backdrop.tail(self.scale)?), self.scale);
        }
        let frames = self.frames()?;
        encode::card(&frames[0], Some(&encode::tail(&frames, self.scale, FRAME_MS)?), self.scale)
    }

    /// Every frame with its words.
    pub fn frames(&self) -> Result<Vec<Image>, BoxError> {
        Ok(self.backdrop.frames()?.iter().map(|f| over(f, &self.layer)).collect())
    }

    pub fn on_calm_ground(&self) -> bool {
        !self.layer.px.iter().zip(&self.backdrop.moves).any(|(p, &moves)| moves && p[3] != 0)
    }
}

/// Words over a picture. They have no see-through edges, so a pixel is one or the other.
fn over(picture: &Image, words: &Image) -> Image {
    let px = picture.px.iter().zip(&words.px).map(|(&p, &w)| if w[3] != 0 { w } else { p }).collect();
    Image { w: picture.w, h: picture.h, px }
}

/// `words` drawn over `picture` of the look's scene; None for an unknown scene.
fn draw(assets: &Assets, picture: &'static str, look: &Look, words: impl FnOnce(&mut Card)) -> Option<Drawn> {
    let mut c = Card::new(&assets.letters, assets.scene(&look.scene)?);
    (c.title_color, c.text_color, c.outline_color) = (look.title_color, look.text_color, look.outline_color);
    words(&mut c);
    let layer = c.layer;
    let shot = Shot {
        scene: look.scene.clone(),
        picture,
        night: look.night,
        movement: look.movement && look.animate,
        themed: look.themed,
        chunky: look.chunky,
    };
    Some(Drawn { layer, backdrop: assets.backdrop(&shot)?, animate: look.animate, scale: look.scale })
}

pub fn render(assets: &Assets, w: Widget, look: &Look, s: &UserStats) -> Option<Drawn> {
    match w {
        Widget::Stats => draw(assets, "stats", look, |c| stats::render(c, look, s)),
        Widget::Languages => draw(assets, "languages", look, |c| languages::render(c, look, s)),
        Widget::Streak => draw(assets, streak::fire(s.current_streak), look, |c| streak::render(c, look, s)),
    }
}

/// A sentence in place of the numbers.
pub fn message(assets: &Assets, w: Widget, look: &Look, msg: &str) -> Option<Drawn> {
    let (picture, title) = match w {
        Widget::Stats => ("stats", "GitHub stats"),
        Widget::Languages => ("languages", "Languages"),
        Widget::Streak => ("streak-none", "Streak"),
    };
    let look = &Look { subtitle: None, ..look.clone() };
    draw(assets, picture, look, |c| {
        let (x, y, w) = if w == Widget::Streak { streak::message_room(c, look, title) } else { (LEFT, head(c, look, title), WIDE) };
        let lines = c.letters.wrap(msg, w, ((LAST_LINE - y) / LINE + 1) as usize);
        c.lines(&lines, x, y, w, Ink::Text);
    })
}

#[cfg(test)]
pub fn sample() -> UserStats {
    UserStats {
        login: "barandev".into(),
        name: "BaranDev".into(),
        level: 12,
        xp: 0.14,
        commits: 106,
        prs: 219,
        repos: 25,
        stars: 33,
        issues: 12,
        reviews: 40,
        followers: 18,
        contributions: 3384,
        languages: vec![
            ("TypeScript".into(), 0.5746),
            ("Python".into(), 0.24),
            ("CSS".into(), 0.0591),
            ("JavaScript".into(), 0.044),
            ("HTML".into(), 0.0358),
        ],
        current_streak: 4,
        best_streak: 13,
        fetched_at: 0,
    }
}

#[cfg(test)]
pub fn empty() -> UserStats {
    crate::stats::derive(&crate::stats::RawUser { login: "newbie".into(), ..Default::default() }, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{OH, OW};

    const ALL: [Widget; 3] = [Widget::Stats, Widget::Languages, Widget::Streak];

    /// Every label and value key a card reads.
    fn keys(w: Widget) -> (&'static [&'static str], &'static [&'static str]) {
        const STATS: &[&str] = &["level", "commits", "prs", "repos", "stars", "issues", "reviews", "followers", "contributions"];
        const STATS_VALUES: &[&str] =
            &["level", "goal", "commits", "prs", "repos", "stars", "issues", "reviews", "followers", "contributions"];
        const LANGS: &[&str] = &["typescript", "python", "css", "javascript", "html"];
        match w {
            Widget::Stats => (STATS, STATS_VALUES),
            Widget::Languages => (&["typescript", "python", "css", "javascript", "html", "percent"], LANGS),
            Widget::Streak => (&["current", "best", "total", "days"], &["current", "best", "total", "goal"]),
        }
    }

    fn words(w: Widget, look: &Look, s: &UserStats) -> Image {
        thread_local!(static ASSETS: Assets = Assets::embedded().unwrap());
        ASSETS.with(|a| render(a, w, look, s).unwrap().layer)
    }

    fn drawn(img: &Image) -> HashSet<(usize, usize)> {
        (0..img.px.len()).filter(|&i| img.px[i][3] > 0).map(|i| (i % img.w, i / img.w)).collect()
    }

    #[test]
    fn every_label_and_value_key_changes_the_card() {
        for w in ALL {
            let base = words(w, &Look::default(), &sample());
            let (labels, values) = keys(w);
            for k in labels {
                let look = Look { labels: [(k.to_string(), "Zz".to_string())].into(), ..Default::default() };
                assert_ne!(words(w, &look, &sample()), base, "{w:?} labels {k}");
            }
            for k in values {
                let look = Look { values: [(k.to_string(), "Zz".to_string())].into(), ..Default::default() };
                assert_ne!(words(w, &look, &sample()), base, "{w:?} values {k}");
            }
            for t in [Look { title: Some("Zz".into()), ..Default::default() }, Look { subtitle: Some("Zz".into()), ..Default::default() }] {
                assert_ne!(words(w, &t, &sample()), base, "{w:?} {t:?}");
            }
        }
    }

    #[test]
    fn hide_takes_every_part_off() {
        for (w, all) in [
            (Widget::Stats, &["title", "level", "commits", "prs", "repos", "stars", "issues", "reviews", "followers", "contributions"][..]),
            (Widget::Streak, &["title", "current", "best", "total", "goal"][..]),
        ] {
            let look = Look { hide: all.iter().map(|k| k.to_string()).collect(), ..Default::default() };
            assert!(drawn(&words(w, &look, &sample())).is_empty(), "{w:?}: nothing but the picture");
        }
    }

    #[test]
    fn a_card_needs_only_the_stats_it_shows() {
        for w in ALL {
            let s = UserStats { fetched_at: 7, ..sample() };
            assert_eq!(words(w, &Look::default(), &shown(w, s.clone())), words(w, &Look::default(), &s), "{w:?}");
            assert_eq!(shown(w, s), shown(w, UserStats { fetched_at: 8, ..sample() }), "{w:?}: a refresh with the same numbers");
        }
        let old = UserStats { name: String::new(), ..sample() };
        assert_eq!(shown(Widget::Stats, old).name, "barandev", "saved before names were kept");
    }

    #[test]
    fn hostile_text_stays_on_the_card() {
        for w in ALL {
            let mut look = Look { title: Some("W".repeat(60)), subtitle: Some("漢".repeat(60)), note: vec!["W".repeat(60); 2], ..Default::default() };
            look.truncate = false;
            for k in keys(w).1 {
                look.values.insert(k.to_string(), "W".repeat(60));
            }
            for k in keys(w).0 {
                look.labels.insert(k.to_string(), "g".repeat(60));
            }
            for scene in ["forest", "witch-cottage", "castle-storm"] {
                let px = drawn(&words(w, &Look { scene: scene.into(), ..look.clone() }, &sample()));
                assert!(px.iter().all(|&(x, y)| x > 0 && y > 0 && x < OW - 1 && y < OH), "{scene} {w:?}");
            }
        }
    }

    #[test]
    fn a_note_finds_room_and_covers_nothing() {
        let note = vec!["Open to work, say hi".to_string(), "Second line of the note".into()];
        for scene in Assets::embedded().unwrap().scene_names() {
            for w in ALL {
                for subtitle in [None, Some("Full stack developer".to_string())] {
                    // two blank lines make the same room as the note
                    let look = Look { scene: scene.into(), subtitle, note: vec![" ".into(); 2], ..Default::default() };
                    let base = drawn(&words(w, &look, &sample()));
                    let with = drawn(&words(w, &Look { note: note.clone(), ..look.clone() }, &sample()));
                    let text: HashSet<_> = with.difference(&base).collect();
                    let rows = text.iter().map(|p| p.1).min().zip(text.iter().map(|p| p.1).max());
                    assert!(rows.is_some_and(|(a, b)| b - a > 12), "{scene} {w:?}: both lines are there, {rows:?}");
                    assert!(base.is_subset(&with), "{scene} {w:?}");
                    assert!(text.len() > 500, "{scene} {w:?}: the note stands clear of the rest, {}", text.len());
                }
            }
        }
    }

    #[test]
    fn custom_colors_are_used_as_given() {
        let (title, text, outline) = ([1, 2, 3], [4, 5, 6], [7, 8, 9]);
        let look = Look { title_color: Some(title), text_color: Some(text), outline_color: Some(outline), ..Default::default() };
        let a = Assets::embedded().unwrap();
        for w in ALL {
            let has = |img: &Image, c: Rgb| img.px.iter().any(|p| p[..3] == c && p[3] > 0);
            let card = words(w, &look, &sample());
            assert!([title, text, outline].iter().all(|&c| has(&card, c)), "{w:?}");
            let msg = message(&a, w, &look, "Busy").unwrap().layer;
            assert!([title, text, outline].iter().all(|&c| has(&msg, c)), "{w:?} message");
            assert!(msg.px.iter().all(|p| p[3] == 0 || [title, text, outline].contains(&[p[0], p[1], p[2]])), "{w:?}: flat colors");
        }
    }

    #[test]
    fn widget_paths() {
        assert_eq!(Widget::from_path("stats"), Some(Widget::Stats));
        assert_eq!(Widget::from_path("languages").map(Widget::key), Some("languages"));
        assert_eq!(Widget::from_path("trophies"), None);
    }

    /// The usual cards only ever cost one frame: their words stay off everything that moves.
    #[test]
    fn everyday_cards_stand_on_calm_ground() {
        let a = Assets::embedded().unwrap();
        let big = UserStats { name: "a-login-of-20-letters".into(), commits: 123_456, contributions: 1_234_567, level: 222, ..sample() };
        let mut wrong = Vec::new();
        for scene in a.scene_names() {
            for w in ALL {
                for (night, movement) in [(false, false), (true, true)] {
                    let look = Look { scene: scene.into(), night, movement, ..Default::default() };
                    let wait = message(&a, w, &look, "Getting your numbers, ready in about 10 s").unwrap();
                    for (what, d) in [("sample", render(&a, w, &look, &sample()).unwrap()), ("big", render(&a, w, &look, &big).unwrap()), ("waiting", wait)] {
                        let hit = drawn(&d.layer).into_iter().filter(|&(x, y)| d.backdrop.moves[y * OW + x]);
                        wrong.extend(hit.min().map(|at| format!("{scene} {w:?} {what} night={night} movement={movement}: {at:?}")));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "words over something that moves: {wrong:#?}");
        assert!(render(&a, Widget::Stats, &Look { scene: "nowhere".into(), ..Default::default() }, &sample()).is_none());
        assert!(message(&a, Widget::Stats, &Look { scene: "nowhere".into(), ..Default::default() }, "x").is_none());
    }

    /// Both ways of making a card show the same thing: words over what moves, and words beside it.
    #[test]
    fn every_frame_has_the_words() {
        let a = Assets::embedded().unwrap();
        let wide = Look { scale: 1, title: Some("W".repeat(39)), subtitle: Some("m".repeat(60)), truncate: false, ..Default::default() };
        let mut slow = 0;
        for scene in ["forest", "castle-storm", "castle-aurora"] {
            for look in [Look { scale: 1, ..Default::default() }, wide.clone()] {
                let d = render(&a, Widget::Stats, &Look { scene: scene.into(), ..look }, &sample()).unwrap();
                slow += usize::from(!d.on_calm_ground());
                let frames = encode::decode(&d.webp().unwrap()).unwrap();
                assert!(frames.len() > 4, "{scene}: {} frames", frames.len());
                let mut at = 0;
                let pictures = d.backdrop.frames().unwrap();
                for (f, ms) in &frames {
                    assert_eq!(f, &over(&pictures[at], &d.layer), "{scene} frame {at}");
                    at += (*ms / i32::from(FRAME_MS)) as usize;
                }
                assert_eq!(at, pictures.len());
            }
        }
        assert!(slow > 0, "a title across the whole card covers something that moves");
    }
}
