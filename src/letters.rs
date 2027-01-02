//! The card alphabet, drawn by hand in alphabet.txt: capitals 7 pixels tall, small letters 5, tails 2. Titles and big
//! numbers are the same letters at 2 or 4 times the size, with the steps of their slopes filled in. A letter the
//! alphabet does not have is drawn in Tiny5.
use crate::canvas::{Image, Rgb};
use crate::text::Font;
use std::collections::HashMap;

/// Rows above the capitals (room for accents), the capitals, and the tails under the line.
const ABOVE: usize = 2;
const CAPS: usize = 7;
const ROWS: usize = ABOVE + CAPS + 2;

/// Pixels on or off, `top` rows of them above the line the capitals start on.
#[derive(Clone, Debug, PartialEq)]
pub struct Mask {
    pub w: usize,
    pub h: usize,
    pub top: usize,
    pub on: Vec<bool>,
}

impl Mask {
    fn new(w: usize, h: usize, top: usize) -> Mask {
        Mask { w, h, top, on: vec![false; w * h] }
    }

    fn at(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h && self.on[y as usize * self.w + x as usize]
    }

    /// `other` drawn into this mask with its left edge at `x`.
    fn add(&mut self, other: &Mask, x: usize) {
        for y in 0..other.h.min(self.h) {
            for ox in 0..other.w.min(self.w.saturating_sub(x)) {
                self.on[y * self.w + x + ox] |= other.on[y * other.w + ox];
            }
        }
    }

    /// Every stroke one pixel wider to the right.
    fn heavier(&self) -> Mask {
        let mut out = Mask::new(self.w + 1, self.h, self.top);
        out.add(self, 0);
        out.add(self, 1);
        out
    }

    /// Rows with a gap in them that bold would fill from end to end: with two or more a letter is a block, not an M.
    fn closed(&self) -> usize {
        let bold = self.heavier();
        (0..self.h).filter(|y| self.on[y * self.w..][..self.w].contains(&false) && bold.on[y * bold.w..][..bold.w].iter().all(|&b| b)).count()
    }

    /// A letter bold would close, with its gaps of one pixel made two wide.
    fn open(self) -> Mask {
        if self.closed() < 2 {
            return self;
        }
        let gap = |x: usize| (0..self.h as i64).any(|y| self.at(x as i64 - 1, y) && !self.at(x as i64, y) && self.at(x as i64 + 1, y));
        let from: Vec<usize> = (0..self.w).flat_map(|x| vec![x; if gap(x) { 2 } else { 1 }]).collect();
        let mut out = Mask::new(from.len(), self.h, self.top);
        for (i, on) in out.on.iter_mut().enumerate() {
            *on = self.on[i / from.len() * self.w + from[i % from.len()]];
        }
        out
    }

    /// Twice the size; the inner corners of diagonal steps fill in, square corners stay square.
    fn twice(&self) -> Mask {
        let mut out = Mask::new(self.w * 2, self.h * 2, self.top * 2);
        for y in 0..self.h as i64 {
            for x in 0..self.w as i64 {
                let (up, down, left, right) = (self.at(x, y - 1), self.at(x, y + 1), self.at(x - 1, y), self.at(x + 1, y));
                let slope = up != down && left != right;
                let corner = |side: bool, row: bool| self.at(x, y) || (slope && side == row && side);
                for (dx, dy, on) in [(0, 0, corner(left, up)), (1, 0, corner(right, up)), (0, 1, corner(left, down)), (1, 1, corner(right, down))] {
                    out.on[(2 * y as usize + dy) * out.w + 2 * x as usize + dx] = on;
                }
            }
        }
        out
    }
}

/// An accent: its rows above a small letter (or, two rows higher, a capital), or below the line.
enum Mark {
    Over([&'static str; 2]),
    Under([&'static str; 2]),
}

fn accent(c: char) -> Option<(char, Mark)> {
    use Mark::*;
    const ACUTE: Mark = Over(["..#.", ".#.."]);
    const GRAVE: Mark = Over([".#..", "..#."]);
    const HAT: Mark = Over([".##.", "#..#"]);
    const TILDE: Mark = Over([".#.#", "#.#."]);
    const DOTS: Mark = Over(["#..#", "...."]);
    const RING: Mark = Over([".##.", ".##."]);
    const CUP: Mark = Over(["#..#", ".##."]);
    const DOT: Mark = Over([".##.", "...."]);
    const LINE: Mark = Over([".###", "...."]);
    const TAIL: Mark = Under(["..#.", ".#.."]);
    const HOOK: Mark = Under(["..#.", "..##"]);
    Some(match c {
        'á' => ('a', ACUTE), 'é' => ('e', ACUTE), 'í' => ('ı', ACUTE), 'ó' => ('o', ACUTE), 'ú' => ('u', ACUTE), 'ý' => ('y', ACUTE),
        'ć' => ('c', ACUTE), 'ń' => ('n', ACUTE), 'ś' => ('s', ACUTE), 'ź' => ('z', ACUTE), 'ő' => ('o', ACUTE), 'ű' => ('u', ACUTE),
        'Á' => ('A', ACUTE), 'É' => ('E', ACUTE), 'Í' => ('I', ACUTE), 'Ó' => ('O', ACUTE), 'Ú' => ('U', ACUTE), 'Ý' => ('Y', ACUTE),
        'Ć' => ('C', ACUTE), 'Ń' => ('N', ACUTE), 'Ś' => ('S', ACUTE), 'Ź' => ('Z', ACUTE), 'Ő' => ('O', ACUTE), 'Ű' => ('U', ACUTE),
        'à' => ('a', GRAVE), 'è' => ('e', GRAVE), 'ì' => ('ı', GRAVE), 'ò' => ('o', GRAVE), 'ù' => ('u', GRAVE),
        'À' => ('A', GRAVE), 'È' => ('E', GRAVE), 'Ì' => ('I', GRAVE), 'Ò' => ('O', GRAVE), 'Ù' => ('U', GRAVE),
        'â' => ('a', HAT), 'ê' => ('e', HAT), 'î' => ('ı', HAT), 'ô' => ('o', HAT), 'û' => ('u', HAT),
        'Â' => ('A', HAT), 'Ê' => ('E', HAT), 'Î' => ('I', HAT), 'Ô' => ('O', HAT), 'Û' => ('U', HAT),
        'ã' => ('a', TILDE), 'ñ' => ('n', TILDE), 'õ' => ('o', TILDE), 'Ã' => ('A', TILDE), 'Ñ' => ('N', TILDE), 'Õ' => ('O', TILDE),
        'ä' => ('a', DOTS), 'ë' => ('e', DOTS), 'ï' => ('ı', DOTS), 'ö' => ('o', DOTS), 'ü' => ('u', DOTS), 'ÿ' => ('y', DOTS),
        'Ä' => ('A', DOTS), 'Ë' => ('E', DOTS), 'Ï' => ('I', DOTS), 'Ö' => ('O', DOTS), 'Ü' => ('U', DOTS),
        'å' => ('a', RING), 'ů' => ('u', RING), 'Å' => ('A', RING), 'Ů' => ('U', RING),
        'ğ' => ('g', CUP), 'ă' => ('a', CUP), 'č' => ('c', CUP), 'ě' => ('e', CUP), 'ň' => ('n', CUP), 'ř' => ('r', CUP), 'š' => ('s', CUP), 'ž' => ('z', CUP),
        'Ğ' => ('G', CUP), 'Ă' => ('A', CUP), 'Č' => ('C', CUP), 'Ě' => ('E', CUP), 'Ň' => ('N', CUP), 'Ř' => ('R', CUP), 'Š' => ('S', CUP), 'Ž' => ('Z', CUP),
        'İ' => ('I', DOT), 'ż' => ('z', DOT), 'Ż' => ('Z', DOT), 'ė' => ('e', DOT),
        'ā' => ('a', LINE), 'ē' => ('e', LINE), 'ī' => ('ı', LINE), 'ō' => ('o', LINE), 'ū' => ('u', LINE),
        'ç' => ('c', TAIL), 'ş' => ('s', TAIL), 'ţ' => ('t', TAIL), 'ș' => ('s', TAIL), 'ț' => ('t', TAIL),
        'Ç' => ('C', TAIL), 'Ş' => ('S', TAIL), 'Ţ' => ('T', TAIL), 'Ș' => ('S', TAIL), 'Ț' => ('T', TAIL),
        'ą' => ('a', HOOK), 'ę' => ('e', HOOK), 'Ą' => ('A', HOOK), 'Ę' => ('E', HOOK), 'į' => ('i', HOOK),
        _ => return None,
    })
}

pub struct Letters {
    glyphs: HashMap<char, Mask>,
    other: Font,
}

impl Letters {
    pub fn new(other: Font) -> Letters {
        let mut glyphs: HashMap<char, Mask> = HashMap::new();
        for row in include_str!("alphabet.txt").lines() {
            let mut parts = row.split(' ');
            let c = parts.next().and_then(|k| k.chars().next()).expect("a letter");
            let rows: Vec<&str> = parts.collect();
            let mut m = Mask::new(rows[0].len(), ROWS, ABOVE);
            for (y, r) in rows.iter().enumerate() {
                for (x, b) in r.bytes().enumerate() {
                    m.on[(ABOVE + y) * m.w + x] = b == b'#';
                }
            }
            glyphs.insert(c, m);
        }
        glyphs.insert(' ', Mask::new(2, ROWS, ABOVE));
        for (from, to) in [('’', '\''), ('‘', '\''), ('“', '"'), ('”', '"'), ('–', '-'), ('—', '-'), ('\u{a0}', ' ')] {
            glyphs.insert(from, glyphs[&to].clone());
        }
        Letters { glyphs, other }
    }

    fn glyph(&self, c: char) -> Mask {
        if let Some(g) = self.glyphs.get(&c) {
            return g.clone();
        }
        if let Some((base, mark)) = accent(c) {
            let g = &self.glyphs[&base];
            let w = g.w.max(if g.w < 3 { 3 } else { 4 });
            let mut out = Mask::new(w, ROWS, ABOVE);
            out.add(g, (w - g.w) / 2);
            let (rows, y) = match mark {
                Mark::Over(r) => (r, if base.is_uppercase() { 0 } else { ABOVE }),
                Mark::Under(r) => (r, ABOVE + CAPS),
            };
            for (i, r) in rows.iter().enumerate() {
                for (x, b) in r.bytes().enumerate().filter(|&(x, _)| x < w) {
                    out.on[(y + i) * w + x] |= b == b'#';
                }
            }
            return out;
        }
        // Tiny5 sits on the same line, two pixels lower than our capitals
        let m = self.other.render(&c.to_string());
        let mut out = Mask::new((m.x_offset + m.width).max(1) as usize, ROWS, ABOVE);
        let down = (ABOVE + CAPS) as i64 - self.other.ascender() + m.y_offset;
        for y in 0..m.height {
            for x in 0..m.width {
                let (ox, oy) = (x + m.x_offset, y + down);
                if m.on[(y * m.width + x) as usize] && ox >= 0 && (0..ROWS as i64).contains(&oy) {
                    out.on[oy as usize * out.w + ox as usize] = true;
                }
            }
        }
        out.open()
    }

    fn set(&self, s: &str, gap: usize, shape: impl Fn(Mask) -> Mask) -> Mask {
        let glyphs: Vec<Mask> = s.chars().map(|c| shape(self.glyph(c))).collect();
        let Some(first) = glyphs.first() else { return Mask::new(0, ROWS, ABOVE) };
        let mut out = Mask::new(glyphs.iter().map(|g| g.w + gap).sum::<usize>() - gap, first.h, first.top);
        let mut x = 0;
        for g in &glyphs {
            out.add(g, x);
            x += g.w + gap;
        }
        out
    }

    /// One line of small text, its strokes two pixels wide when `bold`.
    pub fn line(&self, s: &str, bold: bool) -> Mask {
        self.set(s, 1, |g| if bold { g.heavier() } else { g })
    }

    /// Letters with capitals 14 pixels tall.
    pub fn big(&self, s: &str) -> Mask {
        self.set(s, 2, |g| g.twice().heavier())
    }

    /// Numbers 28 pixels tall.
    pub fn huge(&self, s: &str) -> Mask {
        self.set(s, 3, |g| g.twice().heavier().twice())
    }

    pub fn width(&self, s: &str, bold: bool) -> i64 {
        self.line(s, bold).w as i64
    }

    /// `s`, or as much of it as fits in `w` with "..." after it.
    pub fn fit(&self, s: &str, bold: bool, w: i64) -> String {
        if s.is_empty() || self.width(s, bold) <= w {
            return s.to_string();
        }
        let chars: Vec<char> = s.chars().collect();
        let mut room = w - self.width("...", bold);
        // how many letters fit before the dots, each with the gap after it
        let keep = chars[..chars.len() - 1].iter().take_while(|c| {
            room -= self.width(c.encode_utf8(&mut [0; 4]), bold) + 1;
            room >= 0
        });
        match keep.collect::<String>() {
            kept if kept.is_empty() => kept,
            kept => format!("{}...", kept.trim_end()),
        }
    }

    /// Words on lines of at most `w`; what does not fit on `max` lines ends the last one with "...".
    pub fn wrap(&self, s: &str, w: i64, max: usize) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        for word in s.split_whitespace() {
            let longer = lines.last().map(|l| format!("{l} {word}")).filter(|l| self.width(l, false) <= w || lines.len() == max);
            match longer {
                Some(l) => *lines.last_mut().expect("a line") = l,
                None => lines.push(word.to_string()),
            }
        }
        lines.iter().map(|l| self.fit(l, false, w)).collect()
    }
}

/// `m` with its capitals starting at row `y`: in `tones` from its top row to its foot, a dark line all around it, and
/// the line again `drop` rows lower as a shadow.
pub fn stamp(img: &mut Image, m: &Mask, x: i64, y: i64, tones: &[Rgb], edge: Rgb, drop: i64) {
    let y = y - m.top as i64;
    for (i, _) in m.on.iter().enumerate().filter(|&(_, on)| *on) {
        let (px, py) = (x + (i % m.w) as i64, y + (i / m.w) as i64);
        img.fill_rect(px - 1, py - 1, px + 1, py + 1 + drop, edge);
    }
    let caps = (m.h * CAPS / ROWS).max(1);
    for (i, _) in m.on.iter().enumerate().filter(|&(_, on)| *on) {
        let row = (i / m.w).saturating_sub(m.top);
        let tone = tones[(row * tones.len() / caps).min(tones.len() - 1)];
        img.set(x + (i % m.w) as i64, y + (i / m.w) as i64, tone);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Assets;

    fn show(m: &Mask) -> Vec<String> {
        m.on.chunks(m.w).map(|r| r.iter().map(|&b| if b { '#' } else { '.' }).collect()).collect()
    }

    #[test]
    fn letters_are_drawn_as_the_alphabet_has_them() {
        let l = &Assets::embedded().unwrap().letters;
        assert_eq!(show(&l.line("L", false))[2..9], ["#...", "#...", "#...", "#...", "#...", "#...", "####"]);
        assert_eq!(l.width("Li", false), 6, "a gap of one pixel");
        assert_eq!(l.width("", false), 0);
        assert_eq!(show(&l.line("l", true))[8], ".##", "bold: two pixels wide");
    }

    #[test]
    fn big_letters_keep_their_corners() {
        let l = &Assets::embedded().unwrap().letters;
        let d = show(&l.big("D"));
        assert!(d[4].starts_with("##"), "the corner that tells D from O: {d:?}");
        assert_eq!((l.big("D").h, l.huge("D").h), (22, 44));
    }

    #[test]
    fn bold_letters_keep_their_gaps() {
        let l = &Assets::embedded().unwrap().letters;
        for &c in l.glyphs.keys().chain(&['Ш', 'Ж', 'М', 'ш', 'ж', 'м', 'Ω']) {
            assert!(l.glyph(c).closed() < 2, "{c} is a block in bold: {:?}", show(&l.line(&c.to_string(), true)));
        }
        assert_eq!(show(&l.line("m", true))[5], "##.##.##");
    }

    #[test]
    fn accents_and_other_scripts_are_not_lost() {
        let l = &Assets::embedded().unwrap().letters;
        for (plain, marked) in [("a", "ä"), ("s", "ş"), ("g", "ğ"), ("I", "İ"), ("i", "ı"), ("O", "Ö"), ("e", "é")] {
            assert_ne!(l.line(plain, false).on, l.line(marked, false).on, "{marked}");
        }
        for c in "漢Жßøλ∞".chars() {
            assert!(l.line(&c.to_string(), false).on.iter().any(|&b| b), "{c} draws something");
        }
    }

    #[test]
    fn text_is_trimmed_and_wrapped_to_its_room() {
        let l = &Assets::embedded().unwrap().letters;
        assert_eq!(l.fit("short", false, 60), "short");
        let t = l.fit("a-very-long-repository-name", false, 60);
        assert!(t.ends_with("...") && l.width(&t, false) <= 60, "{t}");
        assert_eq!(l.fit("abcdef", false, 0), "");
        let lines = l.wrap("Too busy right now, try again in a minute or so, or in two", 60, 3);
        assert!(lines.len() == 3 && lines.iter().all(|t| l.width(t, false) <= 60), "{lines:?}");
        assert!(lines[2].ends_with("..."), "{lines:?}");
        assert!(l.wrap("", 60, 2).is_empty());
    }
}
