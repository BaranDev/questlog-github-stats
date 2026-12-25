//! What a card adds to its picture: a see-through 320x128 layer with letters, icons and bars. Everything has a dark
//! line around it, so it reads on any picture.
use crate::canvas::{Image, Rgb};
use crate::letters::{Letters, stamp};
use crate::scene::{OH, OW, Scene};
use std::collections::HashMap;
use std::sync::OnceLock;

/// From one line of small text to the next.
pub const LINE: i64 = 10;
/// The lowest row small text may start on.
pub const LAST_LINE: i64 = OH as i64 - 8;

pub const EDGE: Rgb = [0x16, 0x0B, 0x08];
const TRACK: Rgb = [0x3A, 0x26, 0x1C];
pub const XP: Rgb = [0xF8, 0xA0, 0x3A];

/// Tones from the top of a letter to its foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ink {
    Title,
    /// The number the card is about.
    Flame,
    Number,
    Text,
    /// Labels, so the numbers beside them stand out.
    Soft,
}

impl Ink {
    pub fn tones(self) -> &'static [Rgb] {
        match self {
            Ink::Title => &[[0xFF, 0xFB, 0xE0], [0xFF, 0xEB, 0x9C], [0xFF, 0xCF, 0x5C], [0xF0, 0xA2, 0x3C]],
            Ink::Flame => &[[0xFF, 0xF8, 0xD0], [0xFF, 0xE0, 0x7A], [0xFF, 0xB0, 0x44], [0xF0, 0x70, 0x2C]],
            Ink::Number => &[[0xFF, 0xFF, 0xFF], [0xFF, 0xFF, 0xFF], [0xFF, 0xE9, 0xB0]],
            Ink::Text => &[[0xFF, 0xF6, 0xDC]],
            Ink::Soft => &[[0xEC, 0xD6, 0xA8]],
        }
    }
}

struct Icon {
    colors: Vec<Rgb>,
    rows: Vec<&'static str>,
}

fn icons() -> &'static HashMap<&'static str, Icon> {
    static ICONS: OnceLock<HashMap<&'static str, Icon>> = OnceLock::new();
    ICONS.get_or_init(|| {
        let icon = |line: &'static str| {
            let mut parts = line.split(' ');
            let name = parts.next().expect("a name");
            let colors = parts.next().expect("colors").split(',').map(|c| crate::params::color(c).expect("a color")).collect();
            (name, Icon { colors, rows: parts.collect() })
        };
        include_str!("icons.txt").lines().map(icon).collect()
    })
}

pub struct Card<'a> {
    pub letters: &'a Letters,
    pub scene: &'a Scene,
    pub layer: Image,
    /// Colors asked for in the address, used as given: titles and the big number, everything else, the dark line.
    pub title_color: Option<Rgb>,
    pub text_color: Option<Rgb>,
    pub outline_color: Option<Rgb>,
}

impl<'a> Card<'a> {
    pub fn new(letters: &'a Letters, scene: &'a Scene) -> Card<'a> {
        Card { letters, scene, layer: Image::new(OW, OH), title_color: None, text_color: None, outline_color: None }
    }

    fn edge(&self) -> Rgb {
        self.outline_color.unwrap_or(EDGE)
    }

    fn put(&mut self, m: &crate::letters::Mask, x: i64, y: i64, ink: Ink, drop: i64) -> i64 {
        let own = if matches!(ink, Ink::Title | Ink::Flame) { self.title_color } else { self.text_color };
        let edge = self.edge();
        match own {
            Some(c) => stamp(&mut self.layer, m, x, y, &[c], edge, drop),
            None => stamp(&mut self.layer, m, x, y, ink.tones(), edge, drop),
        }
        m.w as i64
    }

    /// A line of small text with its capitals starting at row `y`; returns its width.
    pub fn say(&mut self, s: &str, x: i64, y: i64, ink: Ink, bold: bool) -> i64 {
        let m = self.letters.line(s, bold);
        self.put(&m, x, y, ink, 1)
    }

    /// The same in a color of its own, unless the address asks for one.
    pub fn say_in(&mut self, s: &str, x: i64, y: i64, c: Rgb) -> i64 {
        let m = self.letters.line(s, false);
        let edge = self.edge();
        stamp(&mut self.layer, &m, x, y, &[self.text_color.unwrap_or(c)], edge, 1);
        m.w as i64
    }

    /// The same, ending at `right`.
    pub fn say_right(&mut self, s: &str, right: i64, y: i64, ink: Ink, bold: bool) -> i64 {
        let m = self.letters.line(s, bold);
        self.put(&m, right - m.w as i64, y, ink, 1)
    }

    /// Letters 14 pixels tall.
    pub fn big(&mut self, s: &str, x: i64, y: i64, ink: Ink) -> i64 {
        let m = self.letters.big(s);
        self.put(&m, x, y, ink, 2)
    }

    /// A number 28 pixels tall.
    pub fn huge(&mut self, s: &str, x: i64, y: i64, ink: Ink) -> i64 {
        let m = self.letters.huge(s);
        self.put(&m, x, y, ink, 2)
    }

    /// The title in the 14 rows from `y`: big when it fits in `room`, else small and bold, and trimmed at the card's edge.
    pub fn title(&mut self, s: &str, x: i64, y: i64, room: i64) {
        if self.letters.big(s).w as i64 <= room {
            self.big(s, x, y, Ink::Title);
        } else {
            let line = self.letters.fit(s, true, OW as i64 - x - 8);
            self.say(&line, x, y + 4, Ink::Title, true);
        }
    }

    /// The line under a title, trimmed to `room` unless it is asked to run on to the card's edge.
    pub fn subtitle(&mut self, s: &str, x: i64, y: i64, room: i64, truncate: bool) {
        let line = self.letters.fit(s, false, if truncate { room } else { OW as i64 - x - 4 });
        self.say(&line, x, y, Ink::Title, false);
    }

    pub fn icon(&mut self, name: &str, x: i64, y: i64) {
        let icon = &icons()[name];
        self.shape(&icon.rows, &icon.colors, x, y, true);
    }

    /// Rows of letters, `a` for the first color and so on, `.` for nothing.
    pub fn shape(&mut self, rows: &[&str], colors: &[Rgb], x: i64, y: i64, edged: bool) {
        let edge = self.edge();
        let cells = || rows.iter().enumerate().flat_map(|(r, row)| row.bytes().enumerate().map(move |(c, b)| (x + c as i64, y + r as i64, b))).filter(|&(_, _, b)| b != b'.');
        for (px, py, _) in cells().filter(|_| edged) {
            self.layer.fill_rect(px - 1, py - 1, px + 1, py + 1, edge);
        }
        for (px, py, b) in cells() {
            self.layer.set(px, py, colors[(b - b'a') as usize]);
        }
    }

    /// A bar whose parts take their share of its length, lit from above, on a dark track.
    pub fn bar(&mut self, (x, y, w, h): (i64, i64, i64, i64), parts: &[(f64, Rgb)]) {
        let edge = self.edge();
        self.layer.fill_rect(x, y - 1, x + w - 1, y + h, edge);
        self.layer.fill_rect(x - 1, y, x + w, y + h - 1, edge);
        self.layer.fill_rect(x, y, x + w - 1, y + h - 1, TRACK);
        self.layer.fill_rect(x, y, x + w - 1, y, TRACK.map(|v| v / 10 * 7));
        let mut done = 0.0;
        for &(share, c) in parts {
            let at = |s: f64| x + (s.clamp(0.0, 1.0) * w as f64).round() as i64;
            let (a, mut b) = (at(done), at(done + share));
            if share > 0.0 && b == a && done == 0.0 {
                b = a + 1; // anything above nothing shows
            }
            done += share;
            if b <= a {
                continue;
            }
            let lighter = |k: f64| c.map(|v| (v as f64 + (255.0 - v as f64) * k) as u8);
            let darker = |k: f64| c.map(|v| (v as f64 * k) as u8);
            for row in 0..h {
                let tone = match row {
                    0 => lighter(0.55),
                    r if 2 * r < h => lighter(0.12),
                    r if r < h - 1 => darker(0.82),
                    _ => darker(0.58),
                };
                self.layer.fill_rect(a, y + row, b - 1, y + row, tone);
            }
            if b < x + w && b - a > 1 {
                self.layer.fill_rect(b - 1, y, b - 1, y + h - 1, darker(0.58)); // where the next part begins
            }
            if b - a > 6 {
                self.layer.fill_rect(a + 1, y + 1, a + 2, y + 1, [255, 255, 255]);
            }
        }
    }

    /// Lines of small text from row `y` down, as many as fit on the card.
    pub fn lines(&mut self, lines: &[String], x: i64, y: i64, w: i64, ink: Ink) {
        for (i, l) in lines.iter().enumerate() {
            let at = y + i as i64 * LINE;
            if at <= LAST_LINE {
                let l = self.letters.fit(l, false, w);
                self.say(&l, x, at, ink, false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Assets;

    fn with(f: impl FnOnce(&mut Card)) -> Image {
        let a = Assets::embedded().unwrap();
        let mut c = Card::new(&a.letters, a.scene("forest").unwrap());
        f(&mut c);
        c.layer
    }

    fn drawn(img: &Image) -> Vec<(usize, usize)> {
        (0..img.px.len()).filter(|&i| img.px[i][3] > 0).map(|i| (i % img.w, i / img.w)).collect()
    }

    #[test]
    fn hostile_titles_stay_on_the_card() {
        for t in ["x".repeat(200), "漢字漢字 ünïcödé".to_string(), "W".repeat(60), String::new()] {
            let img = with(|c| c.title(&t, 9, 7, 200));
            assert!(drawn(&img).iter().all(|&(x, y)| x < OW - 4 && y < 26), "{t:?}");
        }
    }

    #[test]
    fn a_title_too_long_to_be_big_is_small_and_whole() {
        let img = with(|c| c.title("a-login-as-long-as-github-lets-them-be", 9, 7, 200));
        let widest = drawn(&img).iter().map(|p| p.0).max().unwrap();
        assert!(widest > 200 && widest < OW - 8, "39 characters fit without dots: {widest}");
    }

    #[test]
    fn a_bar_is_filled_by_the_share_it_shows() {
        for share in [0.0, 0.001, 0.25, 0.51, 1.0] {
            let img = with(|c| c.bar((10, 10, 128, 9), &[(share, [0, 0, 255])]));
            let blue = (10..138).filter(|&x| { let p = img.px[16 * OW + x]; p[2] > p[0].max(p[1]) + 60 }).count() as f64;
            assert!((blue / 128.0 - share).abs() < 0.02, "{share}: {blue} of 128");
            assert_eq!(blue > 0.0, share > 0.0, "anything above nothing shows");
        }
    }

    #[test]
    fn every_icon_is_whole() {
        for (name, i) in icons() {
            assert!(i.rows.iter().all(|r| r.len() == i.rows[0].len()), "{name}: rows of one width");
            assert!(i.rows.iter().flat_map(|r| r.bytes()).all(|b| b == b'.' || ((b - b'a') as usize) < i.colors.len()), "{name}");
        }
    }
}
