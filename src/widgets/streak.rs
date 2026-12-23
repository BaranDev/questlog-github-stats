//! /streak, the Campfire: a fire sized by the current streak (smoking ashes at 0), the streak as a big number with
//! embers for the way to the next fire, and the best streak and total under it. The flames flicker, and a scene may
//! light its painting around them (glow).
use crate::canvas::Image;
use crate::card::{Card, EMBER, LINE};
use crate::fmt::{fit, grouped, line, number};
use crate::scene::OH;
use crate::stats::UserStats;
use crate::widgets::{FRAMES, Look};

/// The big number with its words and embers.
const HEAD: i64 = 24;
/// The numbers and the goal under them.
const BLOCK: i64 = HEAD + 2 * LINE;
const EMBERS: u64 = 7;

pub fn tier(current: u32) -> &'static str {
    match current {
        0 => "ashes",
        1..=6 => "flame-small",
        7..=29 => "flame-steady",
        _ => "flame-bonfire",
    }
}

/// How many of the embers glow and what the streak is working toward: the next fire, then the person's own best.
fn goal(current: u32, best: u32) -> (u64, String) {
    let days = |n: u32| if n == 1 { "1 day".to_string() } else { format!("{n} days") };
    let (target, what) = match current {
        0 => (1, "a small flame"),
        1..=6 => (7, "a steady flame"),
        7..=29 => (30, "a bonfire"),
        _ if current < best => (best, "your best"),
        _ => return (EMBERS, "Your best run yet".into()),
    };
    // rounded, but the last ember waits for the day itself
    let lit = (2 * EMBERS * current as u64 + target as u64) / (2 * target as u64);
    (lit.min(EMBERS - 1), format!("{} to {what}", days(target - current)))
}

pub fn render(c: &mut Card, look: &Look, s: &UserStats) -> Vec<Image> {
    let (assets, scene, painting) = (c.assets, c.scene, c.painting);
    let title_width = c.title(&look.title_or(scene, "streak"));
    if let Some(sub) = &look.subtitle {
        c.subtitle_after(sub, title_width);
    }
    let b = &painting.anchors.boxes;
    let (fire, text) = (b["fire"], b["text"]);
    let shown = |k: &str| !look.hide.contains(k);
    let (font, days) = (&assets.text_font, look.label(scene, "days"));
    let (x, mut y) = (text.x, text.y);
    let current = shown("current").then(|| goal(s.current_streak, s.best_streak));
    if let Some((lit, _)) = &current {
        let value = look.value("current", grouped(s.current_streak as u64));
        // the card's own words, unless some were given: "8 day streak", "8 gün". Words in place of the number
        // (values=current:...) are not days, so they leave the word for days out.
        let days = look.labels.get("days").filter(|_| !look.values.contains_key("current"));
        let words = match (look.labels.get("current"), days) {
            (Some(l), Some(d)) => format!("{d} {l}"),
            (Some(l), None) => l.clone(),
            (None, Some(d)) => d.clone(),
            (None, None) if look.values.contains_key("current") => "streak".to_string(),
            (None, None) => "day streak".to_string(),
        };
        let embers = EMBERS as i64 * EMBER;
        let room = text.w - embers - 2;
        if assets.title_font.length(&value) + 3 <= room {
            let x = x + c.big(&value, x - 1, y - 1, false) + 1;
            c.say(&fit(font, &words, text.x + text.w - x), x, y + 1);
            c.embers(x, y + 11, EMBERS as i64, *lit as i64);
        } else {
            // too long to be big: "Forever and a day streak", or without the label where both don't fit
            let whole = format!("{value} {words}");
            let whole = if font.length(&whole) <= text.w { whole } else { fit(font, &value, text.w) };
            c.say(&whole, x, y + 1);
            c.embers(x, y + 11, EMBERS as i64, *lit as i64);
        }
        y += HEAD;
    }
    let best = shown("best").then(|| {
        let n = number(font, s.best_streak as u64, text.w / 2);
        (look.label(scene, "best"), look.value("best", format!("{n} {days}")))
    });
    let total = shown("total").then(|| (look.label(scene, "total"), look.value("total", number(font, s.contributions, text.w / 2))));
    let both: Vec<(String, String)> = [best, total].into_iter().flatten().collect();
    if !both.is_empty() {
        // side by side, each trimmed to its half when the two are too long together
        let whole: Vec<String> = both.iter().map(|(l, v)| line(font, l, v, text.w)).collect();
        let fits = whole.iter().map(|t| font.length(t)).sum::<i64>() + 8 * (whole.len() as i64 - 1) <= text.w;
        let mut at = x;
        for ((l, v), t) in both.iter().zip(whole) {
            let t = if fits { t } else { line(font, l, v, (text.w - 8) / 2) };
            c.say(&t, at, y);
            at += font.length(&t) + 8;
        }
        y += LINE;
    }
    // in English, so it stays away when the days have a word in another language
    let given = look.values.get("goal").cloned();
    let toward = current.map(|(_, t)| t).filter(|_| !look.labels.contains_key("days"));
    if let Some(t) = given.or(toward).filter(|_| shown("goal")) {
        c.say(&fit(font, &t, text.w), x, y);
        y += LINE;
    }
    // A note goes where most of it fits, preferring: the place of hidden lines, under the block, then above it and
    // below the titles.
    let tb = painting.anchors.title;
    let top = (tb.y + tb.lines as i64 * tb.line_h).max(painting.anchors.subtitle.y + LINE);
    let above = (text.y - look.note.len() as i64 * LINE).max(top);
    c.note(&look.note, &[
        (x, y, text.w, text.y + BLOCK),
        (x, text.y + BLOCK, text.w, OH as i64 - 2),
        (x, above, text.w, text.y),
    ]);
    let prefix = tier(s.current_streak);
    let (night, themed) = (c.night, look.themed);
    let frames =
        |p: &str| -> Vec<&Image> { (0..).map_while(|i| scene.sprite(&format!("{p}-{i}"), night, themed)).collect() };
    let sprites = frames(prefix);
    // the light a burning fire throws on the painting around it: full-card overlays at painting scale, under the text
    let glows = prefix.strip_prefix("flame-").map(|t| frames(&format!("glow-{t}"))).unwrap_or_default();
    let (base, cx, ground) = (c.layer.clone(), fire.x + fire.w / 2, fire.y + fire.h);
    (0..FRAMES)
        .map(|f| {
            c.layer = match glows.get(f % glows.len().max(1)) {
                Some(glow) => {
                    // drawn as painted, not night-toned: a glow is light, and a night glow is made for the night
                    let mut layer = Image::new(base.w, base.h);
                    layer.alpha_composite(glow, 0, 0);
                    layer.alpha_composite(&base, 0, 0);
                    layer
                }
                None => base.clone(),
            };
            if let Some(sprite) = sprites.get(f % sprites.len().max(1)) {
                c.sprite(sprite, cx, ground);
            }
            c.frame()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Assets;
    use crate::widgets::{FRAMES, Widget, assert_scene_colors, render as draw, sample};

    #[test]
    fn tiers() {
        assert_eq!(tier(0), "ashes");
        assert_eq!((tier(1), tier(6)), ("flame-small", "flame-small"));
        assert_eq!((tier(7), tier(29)), ("flame-steady", "flame-steady"));
        assert_eq!(tier(30), "flame-bonfire");
    }

    #[test]
    fn the_goal_is_the_next_fire_then_the_best_run() {
        let of = |current, best| goal(current, best);
        assert_eq!(of(0, 13), (0, "1 day to a small flame".into()));
        assert_eq!(of(1, 13), (1, "6 days to a steady flame".into()));
        assert_eq!(of(6, 13), (6, "1 day to a steady flame".into()));
        assert_eq!(of(7, 13), (2, "23 days to a bonfire".into()));
        assert_eq!(of(29, 40), (6, "1 day to a bonfire".into()), "the last ember waits for the day itself");
        assert_eq!(of(30, 60), (4, "30 days to your best".into()));
        assert_eq!(of(60, 60), (7, "Your best run yet".into()));
    }

    #[test]
    fn fire_flickers_within_the_palette() {
        let a = Assets::embedded().unwrap();
        for night in [false, true] {
            for current in [0, 4, 12, 45] {
                let look = Look { night, ..Default::default() };
                let s = UserStats { current_streak: current, ..sample() };
                let drawn = draw(&a, Widget::Streak, &look, &s).unwrap();
                let frames = &drawn.frames;
                assert_eq!(frames.len(), FRAMES);
                assert_ne!(frames[0], frames[1], "streak {current} animates");
                assert_scene_colors(&a, &look, &drawn);
            }
        }
    }

    #[test]
    fn themed_fire_is_the_scenes_own_where_it_has_one() {
        let a = Assets::embedded().unwrap();
        let s = UserStats { current_streak: 45, ..sample() };
        let draw_as = |scene: &str, themed: bool, night: bool| {
            let look = Look { scene: scene.into(), themed, night, ..Default::default() };
            draw(&a, Widget::Streak, &look, &s).unwrap()
        };
        for night in [false, true] {
            let (own, classic) = (draw_as("observatory", true, night), draw_as("observatory", false, night));
            assert_ne!(own, classic, "a scene with its own fire");
            // every scene has its own fire; scene.rs tests the fallback to classic for one without
            let look = Look { scene: "observatory".into(), themed: true, night, ..Default::default() };
            assert_scene_colors(&a, &look, &draw_as("observatory", true, night));
        }
        let default = Look { scene: "observatory".into(), ..Default::default() };
        let by_default = draw(&a, Widget::Streak, &default, &s).unwrap();
        assert_eq!(draw_as("observatory", false, false), by_default, "classic by default");
    }

    #[test]
    fn long_labels_give_way_to_values() {
        let a = Assets::embedded().unwrap();
        let mut look = Look::default();
        look.labels.insert("current".into(), "W".repeat(60));
        look.labels.insert("best".into(), "W".repeat(60));
        let frames = draw(&a, Widget::Streak, &look, &sample()).unwrap();
        assert_scene_colors(&a, &look, &frames);
        let scene = a.scene("forest").unwrap();
        let w = Card::new(&a, scene, "streak", false).unwrap().painting.anchors.boxes["text"].w;
        let l = line(&a.text_font, &look.label(scene, "best"), "4 days", w);
        assert!(l.ends_with(" 4 days"), "{l}");
        assert!(a.text_font.length(&l) <= w, "{l}");
        assert_eq!(line(&a.text_font, "", "4 days", w), "4 days");
    }

    #[test]
    fn hide_removes_lines() {
        let a = Assets::embedded().unwrap();
        let mut look = Look::default();
        look.hide.insert("total".into());
        assert_ne!(draw(&a, Widget::Streak, &look, &sample()), draw(&a, Widget::Streak, &Look::default(), &sample()));
    }
}
