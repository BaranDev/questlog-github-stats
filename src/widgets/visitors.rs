//! /visitors: how often this card was shown, as the biggest number that fits. Every look at the README counts, so it is
//! visits, not people.
use crate::card::{Card, Ink, LINE};
use crate::dates::{civil_from_days, day_of};
use crate::fmt::{compact, grouped};
use crate::stats::UserStats;
use crate::widgets::forest::NAMES;
use crate::widgets::{LEFT, Look, TITLE_ROOM, WIDE, head};

pub const TITLE: &str = "Visitors";

pub fn render(c: &mut Card, look: &Look, s: &UserStats) {
    let shown = |k: &str| !look.hide.contains(k);
    let mut y = head(c, look, TITLE, TITLE_ROOM);
    if shown("visits") {
        let value = look.value("visits", grouped(s.visits));
        let short = look.value("visits", compact(s.visits));
        y += if c.letters.huge(&value).w as i64 <= TITLE_ROOM {
            c.huge(&value, LEFT, y, Ink::Flame);
            33
        } else {
            match [&value, &short].into_iter().find(|v| c.letters.big(v).w as i64 <= TITLE_ROOM) {
                Some(v) => c.big(v, LEFT, y, Ink::Flame),
                None => c.say(&c.letters.fit(&short, true, TITLE_ROOM), LEFT, y + 3, Ink::Flame, true),
            };
            19
        };
    }
    if shown("since") {
        let word = look.word("visits", if s.visits == 1 { "visit" } else { "visits" });
        let words = if s.visits_since == 0 {
            word.to_string()
        } else {
            let (year, month, _) = civil_from_days(day_of(s.visits_since));
            format!("{word} {} {} {year}", look.word("since", "since"), NAMES[month as usize - 1])
        };
        c.icon("followers", LEFT, y - 1);
        let words = c.letters.fit(&words, false, WIDE - 13);
        c.say(&words, LEFT + 13, y, Ink::Soft, false);
        y += LINE + 4;
    }
    c.lines(&look.note, LEFT, y, WIDE + 12, Ink::Text);
}

#[cfg(test)]
mod tests {
    use crate::scene::Assets;
    use crate::stats::UserStats;
    use crate::widgets::{Look, Widget, render as draw, sample};

    #[test]
    fn every_count_fits_and_looks_different() {
        let a = Assets::embedded().unwrap();
        let mut seen = std::collections::HashSet::new();
        for n in [0, 1, 999, 12_345, 1_234_567, 123_456_789, u64::MAX] {
            let img = draw(&a, Widget::Visitors, &Look::default(), &UserStats { visits: n, ..sample() }).unwrap().layer;
            let right = (0..img.px.len()).filter(|&i| img.px[i][3] > 0).map(|i| i % img.w).max().unwrap();
            assert!(right < 162, "{n}: {right}");
            assert!(seen.insert(img.px.clone()), "{n} is not told apart");
        }
    }
}
