//! /stats, the Character Sheet: the level as a big number with its XP bar, then eight counts in two columns.
use crate::canvas::{Image, Rgb};
use crate::card::{Card, LINE};
use crate::fmt::{fit, grouped, line, number};
use crate::stats::{UserStats, to_next_level};
use crate::widgets::Look;

/// Between the two columns.
const GAP: i64 = 12;
/// The level's number, its label and its bar.
const HEAD: i64 = 16;

pub fn render(c: &mut Card, look: &Look, s: &UserStats) -> Vec<Image> {
    let (assets, scene, painting) = (c.assets, c.scene, c.painting);
    let font = &assets.text_font;
    let title_width = c.title(&look.title_or(scene, "stats"));
    c.subtitle_after(look.subtitle.as_deref().unwrap_or(&s.class), title_width);
    let shown = |k: &str| !look.hide.contains(k);
    let (left, right) = (painting.anchors.boxes["left"], painting.anchors.boxes["right"]);
    // the page the two boxes make, split again into columns with room between them
    let (x, top, w) = (left.x, left.y, right.x + right.w - left.x);
    let gap = if w < 130 { 8 } else { GAP };
    let col = (w - gap) / 2;
    let x2 = x + w - col;
    let bottom = top + left.h.max(right.h).max(HEAD + 4 * LINE - 2);
    let soft = c.soft_ink(left);

    let columns = [
        [("commits", s.commits), ("prs", s.prs), ("repos", s.repos), ("stars", s.stars)],
        [("issues", s.issues), ("reviews", s.reviews), ("followers", s.followers), ("contributions", s.contributions)],
    ]
    .map(|rows| rows.into_iter().filter(|(k, _)| shown(k)).collect::<Vec<_>>());
    let most = columns.iter().map(Vec::len).max().unwrap_or(0) as i64;
    let notes = look.note.len() as i64;

    // A note goes under the rows when all of it fits there; on a full page it stands beside the level, which then
    // keeps to the left column.
    let under = |rows: usize, head: i64| bottom - (top + head + rows as i64 * LINE) >= notes * LINE;
    let head = if shown("level") { HEAD } else { 0 };
    let beside = notes > 0 && head > 0 && !columns.iter().any(|rows| under(rows.len(), head));
    // two lines beside the level need a little more than it does
    let head = if beside && notes > 1 && top + 2 * LINE + 4 * LINE - 3 <= bottom { 2 * LINE } else { head };
    // a tall page gets air: more under the level first, then between the rows
    let spare = bottom - (top + head + most * LINE) - if beside { 0 } else { notes * LINE };
    let air = if head > 0 { spare.clamp(0, 3) } else { 0 };
    let row = LINE + ((spare - air) / (most - 1).max(1)).clamp(0, 2);

    if shown("level") {
        level(c, look, s, (x, top, if beside { col } else { w }), beside, soft);
    }
    let y0 = top + head + air;
    let mut ends = Vec::new();
    for (rows, x) in columns.iter().zip([x, x2]) {
        let mut y = y0;
        for &(k, v) in rows {
            let value = look.value(k, number(font, v, col / 2));
            let mut label = look.label(scene, k);
            // a narrow page has no room for the longest word: the shorter one the streak card uses says the same
            if k == "contributions" && !look.labels.contains_key(k) && font.length(&label) + font.length(&value) + 2 > col {
                label = look.label(scene, "total");
            }
            c.row(&label, &value, x, y, col, soft);
            y += row;
        }
        ends.push(y);
    }
    let spots = if beside {
        vec![(x2, top, col, top + head)]
    } else {
        vec![(x, ends[0].max(ends[1]), w, bottom), (x2, ends[1], col, bottom), (x, ends[0], col, bottom)]
    };
    c.note(&look.note, &spots);
    vec![c.frame()]
}

/// The level as a big number, with its label and how far the next one is over the XP bar.
fn level(c: &mut Card, look: &Look, s: &UserStats, (x, y, w): (i64, i64, i64), brief: bool, soft: Rgb) {
    let font = &c.assets.text_font;
    let label = look.label(c.scene, "level");
    let value = look.value("level", s.level.to_string());
    // a value of words (values=level:Archmage) is written out instead: big, it would take the bar's place
    let big = value.chars().count() <= 4 && c.assets.title_small.length(&value) + 3 <= if brief { w / 2 } else { w / 3 };
    let inset = if big { c.big(&value, x - 1, y - 1, true) + 1 } else { 0 };
    let (x, w) = (x + inset, w - inset);
    let words = if big { fit(font, &label, w) } else { line(font, &label, &value, w) };
    c.say_in(&words, x, y, soft);
    let goal = look.value("goal", format!("{} to {} {}", grouped(to_next_level(s)), label.to_lowercase(), s.level + 1));
    if !brief && !look.hide.contains("goal") && font.length(&words) + 6 + font.length(&goal) <= w {
        c.say_in(&goal, x + w - font.length(&goal), y, soft);
    }
    c.bar(x, y + 8, w, s.xp, c.ink("xp"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Assets;
    use crate::widgets::{Widget, assert_scene_colors, empty, render as draw, sample};

    #[test]
    fn every_scene_has_room_for_the_longest_class() {
        let a = Assets::embedded().unwrap();
        let font = &a.text_font;
        let longest = crate::stats::CLASSES.iter().map(|c| font.length(c)).max().unwrap();
        let mut short = Vec::new();
        for name in a.scene_names() {
            let scene = a.scene(name).unwrap();
            let mut c = Card::new(&a, scene, "stats", false).unwrap();
            let title_width = c.title(&Look::default().title_or(scene, "stats"));
            let tb = c.painting.anchors.subtitle;
            let room = tb.x + tb.w - c.subtitle_x(title_width);
            if room < longest {
                short.push(format!("{name}: {room} of {longest}"));
            }
        }
        assert!(short.is_empty(), "no room for the longest class: {short:?}");
    }

    #[test]
    fn a_long_subtitle_is_trimmed_unless_truncate_is_off() {
        let a = Assets::embedded().unwrap();
        let long = Look { subtitle: Some("Senior Principal Staff Full Stack Developer".into()), ..Default::default() };
        let whole = Look { truncate: false, ..long.clone() };
        let trimmed = draw(&a, Widget::Stats, &long, &sample()).unwrap();
        assert_ne!(trimmed, draw(&a, Widget::Stats, &whole, &sample()).unwrap(), "drawn whole");
        let short = Look { subtitle: Some("Dev".into()), ..Default::default() };
        let short_whole = Look { truncate: false, ..short.clone() };
        assert_eq!(draw(&a, Widget::Stats, &short, &sample()), draw(&a, Widget::Stats, &short_whole, &sample()), "fits: the same");
    }

    #[test]
    fn draws_one_palette_frame_day_and_night() {
        let a = Assets::embedded().unwrap();
        for night in [false, true] {
            let look = Look { night, ..Default::default() };
            let drawn = draw(&a, Widget::Stats, &look, &sample()).unwrap();
            assert_eq!(drawn.frames.len(), 1);
            assert_scene_colors(&a, &look, &drawn);
        }
        draw(&a, Widget::Stats, &Look::default(), &empty()).unwrap();
    }

    #[test]
    fn hide_labels_and_subtitle_change_the_card() {
        let a = Assets::embedded().unwrap();
        let base = draw(&a, Widget::Stats, &Look::default(), &sample()).unwrap();
        let mut hidden = Look::default();
        hidden.hide.insert("prs".into());
        let mut renamed = Look::default();
        renamed.labels.insert("commits".into(), "Deeds".into());
        let sub = Look { subtitle: Some("Full Stack Developer".into()), ..Default::default() };
        for look in [hidden, renamed, sub] {
            assert_ne!(draw(&a, Widget::Stats, &look, &sample()).unwrap(), base, "{look:?}");
        }
    }
}
