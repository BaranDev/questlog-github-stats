//! /streak: a fire as big as the current streak, the days as the biggest number on any card, small flames for the way
//! to the next fire, and the best streak and total under it. The words stand where the scene is calm.
use crate::card::{Card, Ink, LAST_LINE, LINE};
use crate::fmt::{compact, grouped};
use crate::stats::UserStats;
use crate::widgets::Look;

/// Rows from the top of the block to its lines, and the block's height.
const GOAL: i64 = 32;
const COUNTS: i64 = 42;
const BLOCK: i64 = 52;
/// From one small flame to the next, and how many there are where the room allows.
const EMBER: i64 = 10;
const EMBERS: i64 = 6;

/// The picture for a streak of `current` days.
pub fn fire(current: u32) -> &'static str {
    match current {
        0 => "streak-none",
        1..=6 => "streak-small",
        7..=29 => "streak-steady",
        _ => "streak-bonfire",
    }
}

/// How many of `n` small flames burn and what the streak is working toward: the next fire, then the person's own best.
fn goal(current: u32, best: u32, n: i64) -> (i64, String) {
    let days = |n: u32| if n == 1 { "1 day".to_string() } else { format!("{n} days") };
    let (target, what) = match current {
        0 => return (0, "Commit today to light it".into()),
        1..=6 => (7, "a steady flame"),
        7..=29 => (30, "a bonfire"),
        _ if current < best => (best, "your best"),
        _ => return (n, "Your longest yet".into()),
    };
    // rounded, but the last flame waits for the day itself
    let lit = (2 * n * i64::from(current) + i64::from(target)) / (2 * i64::from(target));
    (lit.min(n - 1), format!("{} to {what}", days(target - current)))
}

/// The title and the line under it at the top of the card, if there are any, and where the block then stands.
fn above(c: &mut Card, look: &Look, title: Option<&str>) -> (i64, i64, i64) {
    let block = c.scene.streak;
    let (x, w) = (block.x + 5, block.w - 5);
    let mut used = 0;
    if let Some(t) = title.filter(|_| !look.hide.contains("title")) {
        c.title(t, x, 7, w);
        used = 20;
    }
    if let Some(sub) = &look.subtitle {
        c.subtitle(sub, x, 7 + used - if used > 0 { 2 } else { 0 }, w, look.truncate);
        used += 10;
    }
    (x, block.y + 1 + if block.y < 40 { used } else { 0 }, w)
}

/// Where a message stands on this card.
pub fn message_room(c: &mut Card, look: &Look, title: &str) -> (i64, i64, i64) {
    let top = c.scene.streak.y < 40;
    let (x, y, w) = above(c, look, look.title.as_deref().or(top.then_some(title)));
    (x, y + if top { 3 } else { 0 }, w)
}

pub fn render(c: &mut Card, look: &Look, s: &UserStats) {
    let shown = |k: &str| !look.hide.contains(k);
    let (x, y, w) = above(c, look, look.title.as_deref());
    let words = words(look);
    if shown("current") {
        let value = look.value("current", grouped(u64::from(s.current_streak)));
        let huge = c.letters.huge(&value).w as i64;
        let big = c.letters.big(&value).w as i64;
        let least = 3 * EMBER;
        let used = if huge + 6 + least <= w { c.huge(&value, x, y, Ink::Flame) } else if big + 6 + least <= w { c.big(&value, x, y + 7, Ink::Flame) } else { 0 };
        if used > 0 {
            let (x, room) = (x + used + 6, w - used - 6);
            let bold = c.letters.width(&words, true) <= room;
            let words = c.letters.fit(&words, bold, room);
            c.say(&words, x, y + 3, Ink::Text, bold);
            embers(c, s, x, y + 16, (room / EMBER).min(EMBERS));
        } else {
            // too long to be big: "Forever and a day streak", or without the word where both don't fit
            let whole = format!("{value} {words}");
            let whole = if c.letters.width(&whole, true) <= w { whole } else { c.letters.fit(&value, true, w) };
            c.say(&whole, x, y + 3, Ink::Flame, true);
            embers(c, s, x, y + 16, EMBERS);
        }
    }
    // in English, so it stays away when the days have a word in another language
    let toward = shown("current").then(|| goal(s.current_streak, s.best_streak, EMBERS).1).filter(|_| !look.labels.contains_key("days"));
    if let Some(t) = look.values.get("goal").cloned().or(toward).filter(|_| shown("goal")) {
        let t = c.letters.fit(&t, false, w);
        c.say(&t, x, y + GOAL, Ink::Text, false);
    }
    counts(c, look, s, x, y + COUNTS, w);
    let notes = look.note.len() as i64 * LINE;
    let below = y + BLOCK + 5;
    c.lines(&look.note, x, if below + notes - LINE <= LAST_LINE { below } else { y - notes - 3 }, w, Ink::Text);
}

/// The words beside the number: the card's own, unless some were given: "8 day streak", "8 gün". Words in place of the
/// number (values=current:...) are not days, so they leave the word for days out.
fn words(look: &Look) -> String {
    let days = look.labels.get("days").filter(|_| !look.values.contains_key("current"));
    match (look.labels.get("current"), days) {
        (Some(l), Some(d)) => format!("{d} {l}"),
        (Some(l), None) => l.clone(),
        (None, Some(d)) => d.clone(),
        (None, None) if look.values.contains_key("current") => "streak".to_string(),
        (None, None) => "day streak".to_string(),
    }
}

fn embers(c: &mut Card, s: &UserStats, x: i64, y: i64, n: i64) {
    let lit = goal(s.current_streak, s.best_streak, n).0;
    for i in 0..n {
        c.icon(if i < lit { "flame" } else { "ember" }, x + i * EMBER, y);
    }
}

/// The best streak and the total side by side, giving up first the word "total", then "best", then the long number.
fn counts(c: &mut Card, look: &Look, s: &UserStats, x: i64, y: i64, w: i64) {
    let all = [("best", "best", u64::from(s.best_streak)), ("total", "total", s.contributions)];
    let all: Vec<_> = all.into_iter().filter(|(k, _, _)| !look.hide.contains(*k)).collect();
    let row = |worded: usize, short: bool| -> Vec<(&str, String, String)> {
        let number = |n| if short { compact(n) } else { grouped(n) };
        all.iter()
            .enumerate()
            .map(|(i, &(k, word, n))| (k, look.value(k, number(n)), if i < worded { look.word(k, word).to_string() } else { String::new() }))
            .collect()
    };
    let wide = |r: &[(&str, String, String)]| -> i64 {
        r.iter().map(|(_, n, l)| 12 + c.letters.width(n, true) + if l.is_empty() { 0 } else { 4 + c.letters.width(l, false) }).sum::<i64>() + 10 * (r.len() as i64 - 1)
    };
    let tries = [row(2, false), row(2, true), row(1, true), row(0, true)];
    let best = tries.iter().find(|r| wide(r) <= w).unwrap_or(&tries[3]).clone();
    let (mut at, each) = (x, (w - 10) / best.len().max(1) as i64);
    for (k, number, label) in best {
        c.icon(k, at, y);
        let number = c.letters.fit(&number, true, each - 12);
        at += 12 + c.say(&number, at + 12, y, Ink::Number, true);
        if !label.is_empty() {
            at += 4 + c.say(&label, at + 4, y, Ink::Soft, false);
        }
        at += 10;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Assets, OW};
    use crate::widgets::{Widget, render as draw, sample};

    #[test]
    fn fires_grow_with_the_streak() {
        assert_eq!(fire(0), "streak-none");
        assert_eq!((fire(1), fire(6)), ("streak-small", "streak-small"));
        assert_eq!((fire(7), fire(29)), ("streak-steady", "streak-steady"));
        assert_eq!(fire(30), "streak-bonfire");
    }

    #[test]
    fn the_goal_is_the_next_fire_then_the_best_run() {
        let of = |current, best| goal(current, best, 6);
        assert_eq!(of(0, 13), (0, "Commit today to light it".into()));
        assert_eq!(of(1, 13), (1, "6 days to a steady flame".into()));
        assert_eq!(of(6, 13), (5, "1 day to a steady flame".into()), "the last flame waits for the day itself");
        assert_eq!(of(14, 14), (3, "16 days to a bonfire".into()));
        assert_eq!(of(30, 60), (3, "30 days to your best".into()));
        assert_eq!(of(60, 60), (6, "Your longest yet".into()));
    }

    #[test]
    fn words_stay_in_the_block_at_any_length() {
        let a = Assets::embedded().unwrap();
        for scene in a.scene_names() {
            let b = a.scene(scene).unwrap().streak;
            for (current, best, total) in [(4, 13, 3384), (365, 365, 123_456), (9999, 9999, 99_999_999)] {
                let s = UserStats { current_streak: current, best_streak: best, contributions: total, ..sample() };
                let img = draw(&a, Widget::Streak, &Look { scene: scene.into(), ..Default::default() }, &s).unwrap().layer;
                let out = (0..img.px.len()).filter(|&i| img.px[i][3] > 0).map(|i| ((i % OW) as i64, (i / OW) as i64));
                let out: Vec<_> = out.filter(|&(x, y)| x < b.x || x > b.x + b.w + 1 || y < b.y || y > b.y + BLOCK + 2).collect();
                assert!(out.is_empty(), "{scene} {current}: {:?}", out.first());
            }
        }
    }
}
