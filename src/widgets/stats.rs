//! /stats: whose card it is, the level with its XP bar, then eight counts, each with an icon.
use crate::card::{Card, Ink, XP};
use crate::fmt::{compact, grouped};
use crate::stats::{UserStats, to_next_level};
use crate::widgets::{CLOSEST, LEFT, Look, TITLE_ROOM, WIDE, head, step};

/// From the left column to the right one.
const COLUMN: i64 = 69;
/// A count with more digits than this is written short, 12.3k, so its label keeps its room.
const WHOLE: u64 = 9_999;

pub fn render(c: &mut Card, look: &Look, s: &UserStats) {
    let mut y = head(c, look, &s.name, TITLE_ROOM);
    let shown = |k: &str| !look.hide.contains(k);
    if shown("level") {
        level(c, look, s, y);
        y += 24;
    }
    let columns = [
        [("commits", "Commits", s.commits), ("prs", "PRs", s.prs), ("reviews", "Reviews", s.reviews), ("issues", "Issues", s.issues)],
        [("stars", "Stars", s.stars), ("repos", "Repos", s.repos), ("followers", "Followers", s.followers), ("contributions", "Total", s.contributions)],
    ];
    let right = c.scene.stats_right;
    let columns = columns.map(|rows| rows.into_iter().filter(|(k, _, _)| shown(k)).collect::<Vec<_>>());
    let most = columns.iter().map(Vec::len).max().unwrap_or(0) as i64;
    let row = step(y, most, look.note.len() as i64).max(CLOSEST);
    for (i, rows) in columns.iter().enumerate() {
        let x = LEFT + i as i64 * COLUMN;
        let end = if i == 0 { x + COLUMN - 3 } else { right };
        for (j, &(key, word, n)) in rows.iter().enumerate() {
            let at = y + j as i64 * row;
            c.icon(key, x, at - 1);
            let value = look.value(key, if n > WHOLE { compact(n) } else { grouped(n) });
            let value = c.letters.fit(&value, true, end - x - 13);
            let label_x = x + 13 + c.say(&value, x + 13, at, Ink::Number, true) + 4;
            let label = c.letters.fit(look.word(key, word), false, end - label_x);
            c.say(&label, label_x, at, Ink::Soft, false);
        }
    }
    c.lines(&look.note, LEFT, y + most * row, WIDE + 12, Ink::Text);
}

/// The level as a big number, with its label and how far the next one is over the XP bar.
fn level(c: &mut Card, look: &Look, s: &UserStats, y: i64) {
    let value = look.value("level", s.level.to_string());
    // a value of words (values=level:Archmage) is written out instead: big, it would take the bar's place
    let big = value.chars().count() <= 4;
    let label = look.word("level", "Level");
    let x = if big { LEFT + c.big(&value, LEFT, y, Ink::Flame) + 6 } else { LEFT };
    let end = LEFT + WIDE;
    let words = if big { label.to_string() } else { format!("{label} {value}") };
    let words = c.letters.fit(&words, false, end - x);
    let used = c.say(&words, x, y - 1, Ink::Text, false);
    if !look.hide.contains("goal") {
        let (left, next) = (to_next_level(s), s.level + 1);
        let ways = [format!("{} XP to {next}", grouped(left)), format!("{} XP to {next}", compact(left)), format!("{} XP", compact(left))];
        let ways = look.values.get("goal").map_or(ways.to_vec(), |v| vec![c.letters.fit(v, false, end - x - used - 6)]);
        if let Some(goal) = ways.iter().find(|g| c.letters.width(g, false) <= end - x - used - 6) {
            c.say_right(goal, end, y - 1, Ink::Soft, false);
        }
    }
    c.bar((x, y + 9, end - x, 6), &[(s.xp, XP)]);
}

#[cfg(test)]
mod tests {
    use crate::scene::Assets;
    use crate::stats::UserStats;
    use crate::widgets::{Look, Widget, render as draw, sample};

    fn layer(look: &Look, s: &UserStats) -> crate::canvas::Image {
        draw(&Assets::embedded().unwrap(), Widget::Stats, look, s).unwrap().layer
    }

    #[test]
    fn the_title_is_the_person() {
        let (base, other) = (layer(&Look::default(), &sample()), layer(&Look::default(), &UserStats { name: "Ada".into(), ..sample() }));
        assert_ne!(base, other);
        let titled = Look { title: Some("Ada".into()), ..Default::default() };
        assert_eq!(layer(&titled, &sample()), other, "title= wins over the name");
    }

    #[test]
    fn huge_counts_stay_in_their_columns() {
        let n = 123_456_789;
        let s = UserStats { commits: n, prs: n, reviews: n, issues: n, stars: n, repos: n, followers: n, contributions: n, level: 2222, ..sample() };
        let a = Assets::embedded().unwrap();
        for scene in a.scene_names() {
            let img = draw(&a, Widget::Stats, &Look { scene: scene.into(), hide: ["title".to_string()].into(), ..Default::default() }, &s).unwrap().layer;
            let right = (0..img.px.len()).filter(|&i| img.px[i][3] > 0).map(|i| i % img.w).max().unwrap() as i64;
            assert!(right <= a.scene(scene).unwrap().stats_right + 1, "{scene}: {right}");
        }
    }
}
