//! /quests: the repos somebody pushed to last, as notices on a board at the edge of the woods. Each is sealed in wax of
//! its language's color, and an empty place on the board stays empty.
use crate::canvas::{Image, Rgb};
use crate::card::{Card, Ink, LAST_LINE, LINE};
use crate::scene::{Assets, OH, OW};
use crate::stats::{Recent, UserStats};
use crate::widgets::languages::color_of;
use crate::widgets::{Drawn, LEFT, Look, TITLE_ROOM, WIDE, head, layer};

pub const TITLE: &str = "Recent Quests";
/// Places on the board.
const PLACES: usize = 3;
/// How wide a repo's name may be before it reaches the castle.
const NAME: i64 = 156;
/// A quest is a name and a line under it.
const SECOND: i64 = 11;
/// From one quest to the next: as far as it looks best, and as close as two still tell apart.
const APART: i64 = 30;
const CLOSEST: i64 = 23;

/// Where the mark stands, in the grass under the board.
const MARK: (i64, i64) = (270, 117);

const BALL: [&str; 8] = ["..abba..", ".bccbba.", "acbbbbba", "bbbbbbba", "abbbbbba", "abbbbbaa", ".abbbaa.", "..aaaa.."];
const SEAL: [&str; 11] = [
    "...aa...", ".abccba.", ".bdcccb.", "acccccba", "abccccba", ".bcccbb.", ".aeeeea.", "..eeee..", "..eeee..", "..eeee..", "....ee..",
];
/// The top left corner of each notice's seal.
const SEALS: [(i64, i64); PLACES] = [(229, 65), (254, 68), (279, 64)];

/// What hangs on the board: the newest repos, without the hidden ones.
pub fn on_the_board<'a>(look: &Look, s: &'a UserStats) -> Vec<&'a Recent> {
    // hide= keeps the first 40 characters of a word
    let hidden = |name: &str| look.hide.contains(&name.to_lowercase().chars().take(40).collect::<String>());
    s.recent.iter().filter(|r| !hidden(&r.name)).take(PLACES).collect()
}

pub fn draw(assets: &Assets, look: &Look, notices: usize, words: impl FnOnce(&mut Card)) -> Option<Drawn> {
    let pieces = assets.own_pieces("quests/notices", look.night)?;
    let layer = layer(assets, look, |c| {
        for px in pieces.px.chunks(OW * OH).take(notices) {
            let notice = Image { w: OW, h: OH, px: px.to_vec() };
            let notice = if look.chunky { notice.chunky() } else { notice };
            for (to, p) in c.layer.px.iter_mut().zip(notice.px).filter(|(_, p)| p[3] != 0) {
                *to = p;
            }
        }
        words(c);
    })?;
    let backdrop = assets.own_backdrop("quests/board", look.night, look.movement && look.animate, look.chunky, look.mark.then_some(MARK))?;
    Some(Drawn { layer, backdrop, planted: None, animate: look.animate, scale: look.scale })
}

/// Wax in a language's color: deeper than the color itself, which would be lost on paper, and darker by night.
fn wax(c: Rgb, night: bool) -> [Rgb; 5] {
    let (top, low) = (f64::from(c[0].max(c[1]).max(c[2])), f64::from(c[0].min(c[1]).min(c[2])));
    let depth = if top > 0.0 { (top - low) / top } else { 0.0 };
    let more = if depth > 0.12 { (depth * 1.7 + 0.05).min(1.0) / depth } else { 1.0 };
    let light = if night { 0.78 } else { 1.0 };
    let tone = |k: f64| c.map(|v| ((top - (top - f64::from(v)) * more) * k * light).clamp(0.0, 255.0) as u8);
    let glint = if night { [0xD4, 0xDD, 0xDE] } else { [0xEA, 0xEB, 0xE2] };
    [tone(0.36), tone(0.72), tone(1.0), glint, tone(0.56)]
}

/// `c` moved toward white.
fn paler(c: Rgb, k: f64) -> Rgb {
    c.map(|v| (f64::from(v) + (255.0 - f64::from(v)) * k) as u8)
}

fn when(look: &Look, days: u64) -> String {
    match days {
        0 => look.word("today", "today").into(),
        1 => look.word("yesterday", "yesterday").into(),
        2..=60 => format!("{days} {}", look.word("days", "days ago")),
        61..=729 => format!("{} {}", days / 30, look.word("months", "months ago")),
        _ => format!("{} {}", days / 365, look.word("years", "years ago")),
    }
}

pub fn render(c: &mut Card, look: &Look, s: &UserStats) {
    let quests = on_the_board(look, s);
    for (&(x, y), r) in SEALS.iter().zip(&quests) {
        c.shape(&SEAL, &wax(color_of(&r.language), look.night), x, y, false);
    }
    let y = head(c, look, TITLE, TITLE_ROOM) + 4;
    if quests.is_empty() {
        let lines = c.letters.wrap(look.word("empty", "No public code yet"), WIDE, 4);
        c.lines(&lines, LEFT, y, WIDE, Ink::Text);
        return;
    }
    // a note takes the place of the last quest when both do not fit
    let last = LAST_LINE - look.note.len() as i64 * LINE - SECOND;
    let step = |n: i64| if n > 1 { ((last - y) / (n - 1)).min(APART) } else { APART };
    let rows = (1..=quests.len() as i64).rev().find(|&n| step(n) >= CLOSEST).unwrap_or(1);
    for (i, r) in quests.iter().take(rows as usize).enumerate() {
        let (at, color) = (y + i as i64 * step(rows), color_of(&r.language));
        let dark = color.map(|v| (f64::from(v) * 0.62) as u8);
        c.shape(&BALL, &[dark, color, paler(color, 0.65)], LEFT, at, true);
        let name = c.letters.fit(&look.value(&(i + 1).to_string(), r.name.clone()), true, NAME);
        c.say(&name, LEFT + 13, at, Ink::Text, true);
        let mut x = LEFT + 13;
        let second = at + SECOND;
        if !r.language.is_empty() {
            let language = look.labels.get(&r.language.to_lowercase()).unwrap_or(&r.language);
            let language = c.letters.fit(language, false, NAME / 2);
            x += c.say_in(&language, x, second, paler(color, 0.45)) + 7;
        }
        let when = c.letters.fit(&when(look, r.days), false, LEFT + 13 + NAME - x);
        c.say(&when, x, second, Ink::Soft, false);
    }
    let notes = LAST_LINE - (look.note.len() as i64 - 1) * LINE;
    c.lines(&look.note, LEFT, notes.min(y + rows * step(rows)), NAME + 13, Ink::Text);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::{Widget, render as draw_card, sample};

    fn card(look: &Look, s: &UserStats) -> Image {
        thread_local!(static ASSETS: Assets = Assets::embedded().unwrap());
        ASSETS.with(|a| draw_card(a, Widget::Quests, look, s).unwrap().layer)
    }

    #[test]
    fn when_it_was() {
        let said: Vec<String> = [0, 1, 2, 60, 61, 364, 729, 730, 4000].map(|d| when(&Look::default(), d)).into();
        assert_eq!(said, ["today", "yesterday", "2 days ago", "60 days ago", "2 months ago", "12 months ago", "24 months ago", "2 years ago", "10 years ago"]);
    }

    #[test]
    fn a_hidden_repo_makes_room_for_the_next() {
        let s = sample();
        let hide = |n: &str| Look { hide: [n.to_lowercase()].into(), ..Default::default() };
        let names = |look: &Look| on_the_board(look, &s).iter().map(|r| r.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&Look::default()).len(), 3);
        let left = names(&hide(&s.recent[0].name));
        assert_eq!(left, s.recent[1..4].iter().map(|r| r.name.clone()).collect::<Vec<_>>());
        let long = UserStats { recent: vec![Recent { name: "N".repeat(100), ..Default::default() }], ..sample() };
        assert!(on_the_board(&hide(&"n".repeat(40)), &long).is_empty(), "hide= is cut at 40 characters");
    }

    #[test]
    fn the_board_has_as_many_notices_as_there_are_repos() {
        let paper = |n: usize| {
            let s = UserStats { recent: sample().recent[..n].to_vec(), ..sample() };
            let layer = card(&Look { hide: ["title".to_string()].into(), ..Default::default() }, &s);
            (0..layer.px.len()).filter(|&i| i % OW > 200 && layer.px[i][3] != 0).count()
        };
        let counts = [0, 1, 2, 3].map(paper);
        assert_eq!(counts[0], 0);
        assert!(counts[1] > 500 && counts[2] > counts[1] + 500 && counts[3] > counts[2] + 500, "{counts:?}");
    }
}
