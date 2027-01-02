//! /languages: one bar shared out by code size, then each language with its color, share and name.
use crate::canvas::Rgb;
use crate::card::{Card, Ink};
use crate::stats::UserStats;
use crate::widgets::{CLOSEST, LEFT, Look, TITLE_ROOM, WIDE, head, step};

/// Language and its GitHub linguist color.
pub const LANGS: &[(&str, Rgb)] = &[
    ("Python", [0x35, 0x72, 0xA5]),
    ("JavaScript", [0xF1, 0xE0, 0x5A]),
    ("TypeScript", [0x31, 0x78, 0xC6]),
    ("Java", [0xB0, 0x72, 0x19]),
    ("C#", [0x17, 0x86, 0x00]),
    ("C++", [0xF3, 0x4B, 0x7D]),
    ("C", [0x55, 0x55, 0x55]),
    ("PHP", [0x4F, 0x5D, 0x95]),
    ("Go", [0x00, 0xAD, 0xD8]),
    ("Rust", [0xDE, 0xA5, 0x84]),
    ("Ruby", [0x70, 0x15, 0x16]),
    ("Kotlin", [0xA9, 0x7B, 0xFF]),
    ("Swift", [0xF0, 0x51, 0x38]),
    ("Dart", [0x00, 0xB4, 0xAB]),
    ("Shell", [0x89, 0xE0, 0x51]),
    ("PowerShell", [0x01, 0x24, 0x56]),
    ("HTML", [0xE3, 0x4C, 0x26]),
    ("CSS", [0x66, 0x33, 0x99]),
    ("SCSS", [0xC6, 0x53, 0x8C]),
    ("Jupyter Notebook", [0xDA, 0x5B, 0x0B]),
    ("Vue", [0x41, 0xB8, 0x83]),
    ("Svelte", [0xFF, 0x3E, 0x00]),
    ("Lua", [0x00, 0x00, 0x80]),
    ("R", [0x19, 0x8C, 0xE7]),
    ("Scala", [0xC2, 0x2D, 0x40]),
    ("Objective-C", [0x43, 0x8E, 0xFF]),
    ("Perl", [0x02, 0x98, 0xC3]),
    ("Haskell", [0x5E, 0x50, 0x86]),
    ("Elixir", [0x6E, 0x4A, 0x7E]),
    ("Dockerfile", [0x38, 0x4D, 0x54]),
];
const OTHER: Rgb = [0xC8, 0x9B, 0x3C];

/// Blend toward white by 15% until the color is light enough to tell from the dark track of a bar.
pub fn readable(c: Rgb) -> Rgb {
    let luma = |c: Rgb| (0.299 * c[0] as f64 + 0.587 * c[1] as f64 + 0.114 * c[2] as f64) / 255.0;
    let mut c = c;
    while luma(c) < 0.42 {
        c = c.map(|v| (v as f64 + (255.0 - v as f64) * 0.15).round() as u8);
    }
    c
}

/// A language's color, made readable; unknown ones are gold.
pub fn color_of(name: &str) -> Rgb {
    readable(LANGS.iter().find(|(n, _)| *n == name).map_or(OTHER, |l| l.1))
}

pub fn render(c: &mut Card, look: &Look, s: &UserStats) {
    let y = head(c, look, "Languages", TITLE_ROOM) + 2;
    let list = y + 17;
    // a note takes the place of the last languages when both do not fit
    let notes = look.note.len() as i64;
    let rows = (1..=i64::from(look.langs)).rev().find(|&n| step(list, n, notes) >= CLOSEST).unwrap_or(1);
    let langs: Vec<&(String, f64)> = s.languages.iter().filter(|(n, _)| !look.hide.contains(&n.to_lowercase())).take(rows as usize).collect();
    if langs.is_empty() {
        let lines = c.letters.wrap(look.word("empty", "No public code yet"), WIDE, 4);
        c.lines(&lines, LEFT, y, WIDE, Ink::Text);
        return;
    }
    let row = step(list, langs.len() as i64, notes);
    let parts: Vec<(f64, Rgb)> = langs.iter().map(|(name, share)| (*share, color_of(name))).collect();
    c.bar((LEFT, y, WIDE, 9), &parts);
    let shares: Vec<String> = langs
        .iter()
        .map(|(name, share)| {
            // a small share is not none, and then the big one is not all
            let n = if *share < 1.0 { (share * 100.0).round().min(99.0) as u64 } else { 100 };
            let real = format!("{}{}", if n == 0 && *share > 0.0 { "<1".into() } else { n.to_string() }, look.word("percent", "%"));
            c.letters.fit(&look.value(&name.to_lowercase(), real), true, 60)
        })
        .collect();
    // shares end together and names start together, so both columns can be read down
    let end = LEFT + 13 + shares.iter().map(|t| c.letters.width(t, true)).max().unwrap_or(0).max(20);
    let right = c.scene.languages_right;
    for (i, ((name, _), share)) in langs.iter().zip(&shares).enumerate() {
        let at = list + i as i64 * row;
        c.bar((LEFT + 1, at, 7, 7), &[(1.0, color_of(name))]);
        c.say_right(share, end, at, Ink::Number, true);
        let room = right - end - 6;
        let whole = |l: &str| c.letters.width(l, false) <= room;
        let label = look.labels.get(&name.to_lowercase()).unwrap_or(name);
        // Jupyter says more than Jupyter Noteb...
        let label = match label.rsplit_once(' ') {
            Some((start, _)) if !whole(label) && whole(start) => start.to_string(),
            _ => c.letters.fit(label, false, room),
        };
        c.say(&label, end + 6, at, Ink::Text, false);
    }
    c.lines(&look.note, LEFT, list + langs.len() as i64 * row, WIDE, Ink::Text);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Assets;
    use crate::widgets::{Widget, empty, render as draw, sample};

    fn layer(look: &Look, s: &UserStats) -> crate::canvas::Image {
        draw(&Assets::embedded().unwrap(), Widget::Languages, look, s).unwrap().layer
    }

    #[test]
    fn a_small_share_is_not_none_and_a_long_name_ends_with_a_word() {
        let langs = |l: &[(&str, f64)]| UserStats { languages: l.iter().map(|&(n, s)| (n.to_string(), s)).collect(), ..sample() };
        let said = |words: &str| Look { values: [("python".to_string(), words.to_string())].into(), ..Default::default() };
        let plain = |share: f64| layer(&Look::default(), &langs(&[("Python", share)]));
        for (share, words) in [(0.003, "<1%"), (0.998, "99%"), (1.0, "100%"), (0.0, "0%")] {
            assert_eq!(plain(share), layer(&said(words), &langs(&[("Python", share)])), "{share}");
        }
        let named = |l: &str| Look { labels: [("jupyter notebook".to_string(), l.to_string())].into(), ..Default::default() };
        let jupyter = langs(&[("Jupyter Notebook", 0.9), ("Python", 0.1)]);
        assert_eq!(layer(&Look::default(), &jupyter), layer(&named("Jupyter"), &jupyter));
    }

    #[test]
    fn hide_promotes_the_next_language() {
        let look = Look { hide: ["typescript".to_string()].into(), ..Default::default() };
        let promoted = UserStats { languages: sample().languages[1..].to_vec(), ..sample() };
        assert_eq!(layer(&look, &sample()), layer(&Look::default(), &promoted));
    }

    #[test]
    fn langs_3_lists_the_first_three() {
        let three = Look { langs: 3, ..Default::default() };
        let hidden = Look { hide: ["javascript", "html"].map(String::from).into(), ..Default::default() };
        assert_eq!(layer(&three, &sample()), layer(&hidden, &sample()));
        assert_ne!(layer(&three, &sample()), layer(&Look::default(), &sample()));
    }

    #[test]
    fn every_language_color_stands_out_from_the_track() {
        for (name, _) in LANGS {
            let c = color_of(name);
            assert!(0.299 * c[0] as f64 + 0.587 * c[1] as f64 + 0.114 * c[2] as f64 >= 0.42 * 255.0, "{name}: {c:?}");
        }
        assert_eq!(color_of("JavaScript"), [0xF1, 0xE0, 0x5A], "light ones stay as they are");
        assert_eq!(color_of("Brainfuck"), OTHER);
    }

    #[test]
    fn an_empty_account_says_so() {
        let mut look = Look::default();
        let plain = layer(&look, &empty());
        assert!(plain.px.iter().any(|p| p[3] > 0));
        look.labels.insert("empty".into(), "Nothing here".into());
        assert_ne!(layer(&look, &empty()), plain);
    }
}
