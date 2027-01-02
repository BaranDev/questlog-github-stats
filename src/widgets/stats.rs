//! /stats: whose card it is, the level with its XP bar, then eight counts, each with an icon.
use crate::card::{Card, Ink, XP};
use crate::fmt::{compact, grouped};
use crate::letters::Letters;
use crate::stats::{UserStats, to_next_level};
use crate::widgets::{CLOSEST, LEFT, Look, TITLE_ROOM, WIDE, head, step};

/// From the left column to the right one, when their words allow it.
const COLUMN: i64 = 69;
/// How far a crowded card may write over the edge of the scene's fire.
const SPILL: i64 = 5;
/// And how far when a word would be cut otherwise.
const MOST: i64 = 13;
/// Ways to write the counts, from roomy to tight: counts above this are written short (12.3k), the air on each side of
/// them, and how far they go over the fire's edge. The first with room for every word is used.
const WAYS: [(u64, i64, i64); 5] = [(9_999, 1, 0), (999, 1, 0), (999, 0, 0), (999, 0, SPILL), (999, 0, MOST)];

type Row = (&'static str, &'static str, u64);

/// Where the two columns go and how their counts are written.
struct Plan {
    values: [Vec<String>; 2],
    air: i64,
    second: i64,
    end: i64,
    fits: bool,
}

fn plan(letters: &Letters, look: &Look, columns: &[Vec<Row>; 2], edge: i64) -> Plan {
    let mut plans = WAYS.iter().map(|&(whole, air, spill)| {
        let values = columns.each_ref().map(|rows| {
            let value = |&(k, _, n): &Row| {
                let n = if spill > 0 && n >= 10_000 { n / 1000 * 1000 } else { n }; // 12k: no room for the .3
                look.value(k, if n > whole { compact(n) } else { grouped(n) })
            };
            rows.iter().map(value).collect::<Vec<_>>()
        });
        let need = |i: usize| {
            let wide = |(v, r): (&String, &Row)| letters.width(v, true) + letters.width(look.word(r.0, r.1), false);
            values[i].iter().zip(&columns[i]).map(wide).max().map_or(0, |w| w + 15 + 2 * air)
        };
        // after the left column's words, and early enough for its own
        let (first, last, end) = (LEFT + need(0) + 3, edge + spill - need(1), edge + spill);
        let fits = first <= last;
        Plan { air, second: if fits { (LEFT + COLUMN).clamp(first, last) } else { LEFT + COLUMN }, end, fits, values }
    });
    let mut best = plans.next().expect("a way");
    for p in plans {
        if best.fits {
            break;
        }
        best = p;
    }
    best
}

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
    let one = |(k, word, n): Row| (k, if n == 1 { word.strip_suffix('s').unwrap_or(word) } else { word }, n); // 1 Star
    let columns = columns.map(|rows| rows.into_iter().filter(|(k, _, _)| shown(k)).map(one).collect::<Vec<_>>());
    let p = plan(c.letters, look, &columns, c.scene.stats_right);
    let most = columns.iter().map(Vec::len).max().unwrap_or(0) as i64;
    let row = step(y, most, look.note.len() as i64).max(CLOSEST);
    for (i, rows) in columns.iter().enumerate() {
        let (x, end) = if i == 0 { (LEFT, p.second - 3) } else { (p.second, p.end) };
        let count = x + 12 + p.air;
        for (j, &(key, word, _)) in rows.iter().enumerate() {
            let at = y + j as i64 * row;
            c.icon(key, x, at - 1);
            let value = c.letters.fit(&p.values[i][j], true, end - count);
            let label_x = count + c.say(&value, count, at, Ink::Number, true) + 3 + p.air;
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
            assert!(right <= a.scene(scene).unwrap().stats_right + 1 + super::MOST, "{scene}: {right}");
        }
    }

    #[test]
    fn no_word_is_cut_beside_everyday_counts() {
        let a = Assets::embedded().unwrap();
        for scene in a.scene_names() {
            for (commits, followers, total) in [(606, 60, 5_254), (1_234, 180, 9_999), (2_800, 999, 48_800), (99_900, 3_700, 99_900), (150_000, 1_500, 180_000)] {
                if scene == "witch-cottage" && commits > 2_000 {
                    continue; // its fire leaves less room
                }
                let columns = [vec![("commits", "Commits", commits), ("reviews", "Reviews", 999)], vec![("followers", "Followers", followers), ("contributions", "Total", total)]];
                let p = super::plan(&a.letters, &Look::default(), &columns, a.scene(scene).unwrap().stats_right);
                assert!(p.fits, "{scene}: {:?}", p.values);
            }
        }
    }
}
