//! /decorations/<name>: the painted banners that head a README section or divide two, and every scene as one, with an
//! optional title in large letters, two lines of text and a few commands, each where its owner wants it. They show no
//! stats, so they take only the options about these words and the image.
use crate::canvas::{Image, Rgb};
use crate::card::{EDGE, Ink, LINE};
use crate::letters::stamp;
use crate::params::{clip, color, note, text};
use crate::scene::{Align, Assets, FRAME_MS, OW, Shot};
use crate::widgets::Drawn;
use std::collections::HashMap;

pub const OPTIONS: [&str; 15] = ["title", "note", "code", "place", "text_place", "title_size", "text_size", "title_color", "text_color", "outline_color", "truncate", "animate", "scale", "time", "pixels"];

/// The board a command stands on, and its lit upper edge.
const BOARD: Rgb = [0x1A, 0x14, 0x22];
const RIM: Rgb = [0x3A, 0x2F, 0x4A];
/// The widest board: the picture without a margin of 10 on both sides.
const WIDE: i64 = OW as i64 - 20;
/// From one command to the next, and the board around a single one.
const STEP: i64 = 11;
const TALL: i64 = 16;
const MAX_CODE: usize = 3;

/// Where words can stand: a row from the top and a side.
pub type Place = (u8, Align);
const PLACES: [(&str, Place); 9] = [
    ("top-left", (0, Align::Left)),
    ("top", (0, Align::Center)),
    ("top-right", (0, Align::Right)),
    ("left", (1, Align::Left)),
    ("center", (1, Align::Center)),
    ("right", (1, Align::Right)),
    ("bottom-left", (2, Align::Left)),
    ("bottom", (2, Align::Center)),
    ("bottom-right", (2, Align::Right)),
];

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Size {
    Small,
    Big,
    Huge,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub title: String,
    /// Up to two lines of text under the title.
    pub note: Vec<String>,
    /// Commands, each drawn after a $ on one dark board.
    pub code: Vec<String>,
    /// Where the title stands; None is the painting's own spot for it.
    pub place: Option<Place>,
    /// Where the text and the commands stand; None is under the title.
    pub text_place: Option<Place>,
    pub title_size: Size,
    pub text_size: Size,
    pub title_color: Option<Rgb>,
    pub text_color: Option<Rgb>,
    pub outline_color: Option<Rgb>,
    pub truncate: bool,
    pub animate: bool,
    pub scale: u8,
    pub night: bool,
    /// `pixels=chunky`: the painting in pixels twice as big.
    pub chunky: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            title: String::new(),
            note: Vec::new(),
            code: Vec::new(),
            place: None,
            text_place: None,
            title_size: Size::Big,
            text_size: Size::Small,
            title_color: None,
            text_color: None,
            outline_color: None,
            truncate: true,
            animate: true,
            scale: 5,
            night: false,
            chunky: false,
        }
    }
}

/// The options, or the message for an error card. Card options such as `user` or `scene` are refused by name, so a
/// copied card address does not quietly draw something else.
pub fn parse(q: &HashMap<String, String>) -> Result<Options, String> {
    if let Some(k) = q.keys().filter(|k| !OPTIONS.contains(&k.as_str())).min() {
        return Err(format!("Decorations take {}; not '{}'", OPTIONS.join(", "), clip(k)));
    }
    let words = |k: &str| q.get(k).map(|t| text(t)).unwrap_or_default();
    let mut o = Options { title: words("title"), note: q.get("note").map(|n| note(n)).unwrap_or_default(), ..Default::default() };
    // one command a line, since a | is part of many; people copy them with their prompt
    let bare = |l: &str| text(l.trim().strip_prefix("$ ").unwrap_or(l));
    o.code = q.get("code").map(|c| c.lines().map(bare).filter(|l| !l.is_empty()).take(MAX_CODE).collect()).unwrap_or_default();
    for (k, slot) in [("place", &mut o.place), ("text_place", &mut o.text_place)] {
        if let Some(v) = q.get(k) {
            let known = PLACES.iter().find(|(n, _)| n == v).map(|&(_, p)| p);
            *slot = Some(known.ok_or_else(|| format!("Unknown {k} '{}' (use {})", clip(v), PLACES.map(|(n, _)| n).join(", ")))?);
        }
    }
    o.title_size = match q.get("title_size").map(String::as_str) {
        None | Some("big") => Size::Big,
        Some("small") => Size::Small,
        Some("huge") => Size::Huge,
        Some(v) => return Err(format!("Unknown title_size '{}' (use small, big or huge)", clip(v))),
    };
    o.text_size = match q.get("text_size").map(String::as_str) {
        None | Some("small") => Size::Small,
        Some("big") => Size::Big,
        Some(v) => return Err(format!("Unknown text_size '{}' (use small or big)", clip(v))),
    };
    let switch = |k: &str| match q.get(k).map(String::as_str) {
        None | Some("true") | Some("1") => Ok(true),
        Some("false") | Some("0") => Ok(false),
        Some(v) => Err(format!("Unknown {k} '{}' (use true or false)", clip(v))),
    };
    o.night = match q.get("time").map(String::as_str) {
        None | Some("day") => false,
        Some("night") => true,
        Some(t) => return Err(format!("Unknown time '{}' (use day or night)", clip(t))),
    };
    o.chunky = match q.get("pixels").map(String::as_str) {
        None | Some("fine") => false,
        Some("chunky") => true,
        Some(p) => return Err(format!("Unknown pixels '{}' (use fine or chunky)", clip(p))),
    };
    o.truncate = switch("truncate")?;
    o.animate = switch("animate")?;
    if let Some(v) = q.get("scale") {
        o.scale = match v.parse::<u8>() {
            Ok(n @ 1..=5) => n,
            _ => return Err(format!("Unknown scale '{}' (use 1 to 5)", clip(v))),
        };
    }
    for (k, slot) in [("title_color", &mut o.title_color), ("text_color", &mut o.text_color), ("outline_color", &mut o.outline_color)] {
        if let Some(v) = q.get(k) {
            *slot = Some(color(v).ok_or_else(|| format!("Bad {k} '{}': use a hex color like FFD700", clip(v)))?);
        }
    }
    Ok(o)
}

/// A part of the picture's width that words may use, and the side they keep to.
#[derive(Clone, Copy)]
struct Room {
    x: i64,
    w: i64,
    align: Align,
}

impl Room {
    /// The whole width, or one of `parts` when the title and the text share a row.
    fn side(align: Align, parts: i64) -> Room {
        let w = (WIDE - 6 * (parts - 1)) / parts;
        let x = match align {
            Align::Left => 10,
            Align::Center => 10 + (WIDE - w) / 2,
            Align::Right => 10 + WIDE - w,
        };
        Room { x, w, align }
    }

    fn at(&self, w: i64) -> i64 {
        match self.align {
            Align::Left => self.x,
            Align::Center => self.x + (self.w - w) / 2,
            Align::Right => self.x + self.w - w,
        }
    }
}

/// How many lines of text and commands fit in `h` rows, and how many rows they take. A command after the first goes
/// before the text does.
fn fitting(mut notes: i64, mut codes: i64, line: i64, h: i64) -> (usize, usize, i64) {
    loop {
        let tall = notes * line + if codes > 0 { TALL + (codes - 1) * STEP + if notes > 0 { 3 } else { 0 } } else { 0 };
        if tall <= h || notes + codes == 0 {
            return (notes as usize, codes as usize, tall);
        }
        if codes > 1 || notes == 0 { codes -= 1 } else { notes -= 1 }
    }
}

/// The banner with its words. The title has the size asked for when it fits its room, else the next smaller one, and is
/// trimmed at the smallest unless truncate is off. None for an unknown name.
pub fn render(assets: &Assets, name: &str, o: &Options) -> Option<Drawn> {
    let (height, home) = assets.banner_room(name)?;
    let (l, h, edge) = (&assets.letters, height as i64, o.outline_color.unwrap_or(EDGE));
    let mut layer = Image::new(OW, height);

    let at = o.place.unwrap_or((0, home.align));
    let words = o.text_place.unwrap_or(at);
    let some = !o.note.is_empty() || !o.code.is_empty();
    let apart = words != at && some && !o.title.is_empty();
    let parts = match apart && words.0 == at.0 {
        false => 1,
        true if [at.1, words.1].contains(&Align::Center) => 3,
        true => 2,
    };
    let own_spot = Room { x: home.x, w: home.w, align: home.align };
    let title_room = if o.place.is_none() && parts == 1 { own_spot } else { Room::side(at.1, parts) };
    let text_room = if words == at { title_room } else { Room::side(words.1, parts) };
    let row = |row: u8, tall: i64| match row {
        0 => home.y,
        1 => (h - tall) / 2,
        _ => h - 6 - tall,
    };

    // the title: its letters, how far down its shadow falls, and how far under its top the text starts
    let title = (!o.title.is_empty()).then(|| {
        let (huge, big) = (l.huge(&o.title), l.big(&o.title));
        if o.title_size == Size::Huge && huge.w as i64 <= title_room.w {
            (huge, 0, 3, 41)
        } else if o.title_size >= Size::Big && big.w as i64 <= title_room.w {
            (big, 0, 2, 23)
        } else {
            let line = if o.truncate { l.fit(&o.title, true, title_room.w) } else { o.title.clone() };
            (l.line(&line, true), 4, 1, 23)
        }
    });
    let under = title.as_ref().map_or(0, |t| if o.place.is_none() { t.3 + home.below - 23 } else { t.3 });
    let line = if o.text_size == Size::Small { LINE } else { 2 * LINE };
    let fit = |h: i64| fitting(o.note.len() as i64, o.code.len() as i64, line, h);
    let (title_y, mut y, notes, codes);
    if apart {
        let tall = under - 5;
        title_y = row(at.0, tall);
        let (top, foot) = match words.0.cmp(&at.0) {
            std::cmp::Ordering::Greater => (title_y + tall + 2, h - 4),
            std::cmp::Ordering::Less => (home.y, title_y - 4),
            std::cmp::Ordering::Equal => (home.y, h - 4),
        };
        let (n, c, tall) = fit(foot - top);
        (notes, codes, y) = (n, c, row(words.0, tall).min(foot - tall).max(top));
    } else {
        let (n, c, tall) = fit(h - 4 - home.y - under);
        title_y = row(if title.is_some() { at.0 } else { words.0 }, if n + c > 0 { under + tall } else { under - 5 });
        (notes, codes, y) = (n, c, title_y + under);
    }

    if let Some((mask, lower, drop, _)) = title {
        let own = o.title_color.map(|c| [c]);
        let tones = own.as_ref().map_or(Ink::Title.tones(), |c| &c[..]);
        stamp(&mut layer, &mask, title_room.at(mask.w as i64).max(4), title_y + lower, tones, edge, drop);
    }
    let own = o.text_color.map(|c| [c]);
    let tones = own.as_ref().map_or(Ink::Text.tones(), |c| &c[..]);
    for words in &o.note[..notes] {
        let big = l.big(words);
        let (mask, drop) = if o.text_size > Size::Small && big.w as i64 <= text_room.w { (big, 2) } else { (l.line(&l.fit(words, false, text_room.w), false), 1) };
        stamp(&mut layer, &mask, text_room.at(mask.w as i64), y + (line - LINE) / 3 * i64::from(drop == 1), tones, edge, drop);
        y += line;
    }
    if codes > 0 {
        y += if notes == 0 { 0 } else { 3 };
        let most = if parts == 1 { WIDE } else { text_room.w };
        let masks: Vec<_> = o.code[..codes].iter().map(|c| l.line(&l.fit(c, false, most - 24), false)).collect();
        let (w, sign) = (masks.iter().map(|m| m.w as i64).max()? + 24, l.line("$", false));
        let (x, foot) = (text_room.at(w).clamp(10, 10 + WIDE - w), y + 14 + (codes as i64 - 1) * STEP);
        layer.fill_rect(x - 1, y - 1, x + w, foot + 1, edge);
        layer.fill_rect(x, y, x + w - 1, foot, BOARD);
        layer.fill_rect(x, y, x + w - 1, y, RIM);
        for (i, mask) in masks.iter().enumerate() {
            let y = y + 4 + i as i64 * STEP;
            stamp(&mut layer, &sign, x + 6, y, &Ink::Title.tones()[2..3], BOARD, 0);
            stamp(&mut layer, mask, x + 15, y, tones, BOARD, 0);
        }
    }
    Some(Drawn { layer, backdrop: assets.banner(name, o.night, o.chunky)?, planted: None, animate: o.animate, scale: o.scale })
}

/// The ground of the newsletter's mails (letters/layout.html), which a letter's picture melts into at its foot.
const MAIL: Rgb = [0x0B, 0x2F, 0x38];
/// Rows of the picture that melt.
const MELT: usize = 10;

/// The moving picture at the top of a letter, as a GIF: the one format every mail program shows. `picture` is a
/// banner or a scene, by night. None for an unknown one.
pub fn letter(assets: &Assets, picture: &str, title: &str) -> Option<Vec<u8>> {
    let drawn = if assets.decorations.contains_key(picture) {
        render(assets, picture, &Options { title: title.into(), night: true, ..Default::default() })?
    } else {
        let mut c = crate::card::Card::new(&assets.letters, assets.scene(picture)?);
        c.title(title, 10, 8, OW as i64 - 20);
        let shot = Shot { scene: picture.into(), picture: "stats", night: true, movement: false, themed: false, chunky: false, mark: None };
        Drawn { layer: c.layer, backdrop: assets.backdrop(&shot)?, planted: None, animate: true, scale: 2 }
    };
    let mut frames = drawn.frames().ok()?;
    // an 8 by 8 ordered pattern: each row nearer the foot lets more of the ground through
    let order = |x: usize, y: usize| (0..3).fold(0, |v, bit| v << 2 | (((x ^ y) >> bit & 1) << 1 | (y >> bit & 1)));
    for f in &mut frames {
        let top = f.h - MELT;
        for (i, p) in f.px.iter_mut().enumerate().skip(top * OW) {
            let (x, y) = (i % OW, i / OW);
            if order(x, y) < (y - top + 1) * 64 / MELT {
                *p = [MAIL[0], MAIL[1], MAIL[2], 255];
            }
        }
    }
    crate::encode::gif(&frames, 2, FRAME_MS).inspect_err(|e| crate::error!("letter", "{picture}: {e}")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn only_the_title_and_image_options() {
        let o = parse(&q(&[("title", " About Me "), ("truncate", "false"), ("scale", "2"), ("title_color", "fff")])).unwrap();
        assert_eq!((o.title.as_str(), o.truncate, o.scale, o.title_color), ("About Me", false, 2, Some([255, 255, 255])));
        assert_eq!(parse(&q(&[])).unwrap(), Options::default(), "an empty title by default");
        let e = parse(&q(&[("title", "x"), ("user", "octocat")])).unwrap_err();
        assert!(e.starts_with("Decorations take title,") && e.ends_with("not 'user'"), "{e}");
        assert!(parse(&q(&[("scale", "9")])).unwrap_err().starts_with("Unknown scale '9'"));
        assert!(parse(&q(&[("outline_color", "red")])).unwrap_err().starts_with("Bad outline_color"));
        assert!(parse(&q(&[("time", "night")])).unwrap().night);
        assert!(parse(&q(&[("time", "noon")])).unwrap_err().starts_with("Unknown time 'noon'"));
        assert!(parse(&q(&[("pixels", "chunky")])).unwrap().chunky);
        assert!(parse(&q(&[("pixels", "huge")])).unwrap_err().starts_with("Unknown pixels 'huge'"));
    }

    #[test]
    fn a_banner_takes_two_lines_and_a_command() {
        let o = parse(&q(&[("note", " Small and fast | No setup|three"), ("code", " $ npm install my-project "), ("text_color", "fff")])).unwrap();
        assert_eq!(o.note, ["Small and fast", "No setup"]);
        assert_eq!((o.code[0].as_str(), o.text_color), ("npm install my-project", Some([255, 255, 255])), "the prompt is drawn, not typed");
        let a = Assets::embedded().unwrap();
        let drawn = |i: &Image| (0..i.px.len()).filter(|&p| i.px[p][3] != 0).map(|p| (p % OW, p / OW)).collect::<Vec<_>>();
        let (note, code) = (vec!["W".repeat(60); 2], vec!["npm install --save-dev ".repeat(3)[..60].to_string()]);
        for (name, d) in &a.decorations {
            let of = |o: Options| render(&a, name, &o).unwrap().layer;
            let title = of(Options { title: "Install".into(), ..Default::default() });
            let foot = drawn(&title).iter().map(|p| p.1).max().unwrap();
            for title in ["", "Install"] {
                let all = of(Options { title: title.into(), note: note.clone(), code: code.clone(), ..Default::default() });
                let px = drawn(&all);
                assert!(px.iter().all(|&(x, y)| (2..OW - 2).contains(&x) && y < d.height - 1), "{name}: inside the picture");
            }
            let words = of(Options { note: note.clone(), code: code.clone(), title: "Install".into(), ..Default::default() });
            let under = drawn(&words).iter().filter(|p| p.1 > foot).count();
            assert!(under > 1000, "{name}: both stand under the title, {under}");
            assert!((0..=foot).all(|y| words.px[y * OW..(y + 1) * OW] == title.px[y * OW..(y + 1) * OW]), "{name}: the title stays clear");
        }
    }

    #[test]
    fn words_stand_where_they_are_asked_to_and_never_on_each_other() {
        let o = parse(&q(&[("place", "bottom-right"), ("text_place", "top"), ("title_size", "huge"), ("text_size", "big"), ("code", "$ git clone a\r\n\n cd a | sh \nc\nd")])).unwrap();
        assert_eq!((o.place, o.text_place), (Some((2, Align::Right)), Some((0, Align::Center))));
        assert_eq!((o.title_size, o.text_size), (Size::Huge, Size::Big));
        assert_eq!(o.code, ["git clone a", "cd a | sh", "c"], "one command a line, three at most");
        assert!(parse(&q(&[("text_place", "roof")])).unwrap_err().starts_with("Unknown text_place 'roof' (use top-left,"));
        assert!(parse(&q(&[("title_size", "9")])).unwrap_err().starts_with("Unknown title_size '9'"));
        assert!(parse(&q(&[("text_size", "huge")])).unwrap_err().starts_with("Unknown text_size 'huge'"));

        let a = Assets::embedded().unwrap();
        let boxed = |name: &str, o: &Options| {
            let px: Vec<_> = render(&a, name, o).unwrap().layer.px.iter().enumerate().filter(|(_, p)| p[3] != 0).map(|(i, _)| (i % OW, i / OW)).collect();
            let side = |f: fn(&(usize, usize)) -> usize| (px.iter().map(f).min().unwrap(), px.iter().map(f).max().unwrap());
            (side(|p| p.0), side(|p| p.1), px.len())
        };
        let (title, note, code) = ("Install".to_string(), vec!["One line of text".to_string(); 2], vec!["npm install my-project".to_string(); 3]);
        for name in ["castle", "raven-moon", "forest-divider"] {
            let h = a.banner_room(name).unwrap().0;
            for (at, place) in PLACES {
                for size in [Size::Small, Size::Big, Size::Huge] {
                    let alone = boxed(name, &Options { title: title.clone(), place: Some(place), title_size: size, ..Default::default() });
                    let (cx, cy) = ((alone.0.0 + alone.0.1) / 2, (alone.1.0 + alone.1.1) / 2);
                    let third = |v: usize, all: usize| v * 3 / all;
                    let side = [Align::Left, Align::Center, Align::Right].iter().position(|&s| s == place.1).unwrap();
                    assert_eq!(third(cx, OW), side, "{name} {at} {size:?}");
                    assert!(size == Size::Huge || h < 128 || third(cy, h) == place.0 as usize, "{name} {at} {size:?}: row {cy} of {h}");
                    for (other, words) in PLACES {
                        let text = Options { place: Some(place), text_place: Some(words), title_size: size, note: note.clone(), code: code.clone(), ..Default::default() };
                        let both = boxed(name, &Options { title: title.clone(), ..text.clone() });
                        assert!(both.0.0 >= 2 && both.0.1 < OW - 2 && both.1.0 >= 2 && both.1.1 < h - 1, "{name} {at} {other} {size:?}: inside, {both:?}");
                        // every pixel of the title is still there, so nothing was drawn on it
                        let title_px = |o: &Options| render(&a, name, o).unwrap().layer.px.iter().filter(|p| p[3] != 0 && Ink::Title.tones()[0] == p[..3]).count();
                        let own = Options { title: title.clone(), ..text.clone() };
                        let bare = Options { note: vec![], code: vec![], text_place: None, ..own.clone() };
                        if place.0 != words.0 {
                            assert_eq!(title_px(&own), title_px(&bare), "{name} {at} {other} {size:?}: the title is whole");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_scene_is_a_banner_too() {
        let a = Assets::embedded().unwrap();
        for name in a.scene_names() {
            for night in [false, true] {
                let d = render(&a, name, &Options { title: "Install".into(), code: vec!["npm i".into()], night, ..Default::default() }).unwrap();
                assert!(d.layer.px.iter().any(|p| p[3] != 0), "{name}");
                assert_eq!(d.frames().unwrap().len(), 8, "{name}");
            }
        }
    }

    #[test]
    fn every_banner_draws_by_day_and_by_night_and_nothing_moves_behind_its_title() {
        let a = Assets::embedded().unwrap();
        assert_eq!(a.decorations.values().filter(|d| !d.letters_only).count(), 7);
        for (name, d) in &a.decorations {
            let of = |title: &str, night| render(&a, name, &Options { title: title.into(), night, ..Default::default() }).unwrap();
            assert!(of("", false).layer.px.iter().all(|p| p[3] == 0), "{name}: no title by default");
            assert_ne!(of("", false).first(), of("", true).first(), "{name}: night differs");
            for night in [false, true] {
                let b = a.banner(name, night, false).unwrap();
                assert_eq!((b.first.h, b.frames().unwrap().len()), (d.height, 8), "{name}");
                assert!(b.moves.iter().any(|&m| m), "{name}: something moves");
                // the widest title there can be: small letters over the whole room
                let full = of(&"W".repeat(60), night);
                assert!(full.layer.px.iter().any(|p| p[3] != 0) && full.on_calm_ground(), "{name} night={night}");
                assert!(of("About Me", night).on_calm_ground(), "{name} night={night}");
            }
        }
        assert!(render(&a, "nope", &Options::default()).is_none());
    }

    #[test]
    fn a_letter_has_a_moving_picture_that_melts_into_the_mail() {
        let a = Assets::embedded().unwrap();
        for picture in a.decorations.keys().map(String::as_str).chain(a.scene_names()) {
            let bytes = letter(&a, picture, "Version 2.1").unwrap_or_else(|| panic!("{picture}"));
            assert!(bytes.len() < 700_000, "{picture}: {} bytes", bytes.len());
            let mut o = gif::DecodeOptions::new();
            o.set_color_output(gif::ColorOutput::RGBA);
            let mut d = o.read_info(&bytes[..]).unwrap();
            assert_eq!(d.width(), 640);
            let (mut n, mut foot) = (0, vec![]);
            while let Some(f) = d.read_next_frame().unwrap() {
                if n == 0 {
                    foot = f.buffer[f.buffer.len() - 640 * 4..].to_vec();
                }
                n += 1;
            }
            assert_eq!(n, 8, "{picture}");
            assert!(foot.chunks(4).all(|p| p[..3] == MAIL), "{picture}: its last row is the mail's ground");
        }
        assert!(letter(&a, "nowhere", "x").is_none());
    }

    #[test]
    fn a_long_title_is_small_then_trimmed_unless_truncate_is_off() {
        let a = Assets::embedded().unwrap();
        let width = |title: &str, truncate| {
            let layer = render(&a, "raven-moon", &Options { title: title.into(), truncate, ..Default::default() }).unwrap().layer;
            let xs: Vec<usize> = (0..layer.px.len()).filter(|&i| layer.px[i][3] != 0).map(|i| i % layer.w).collect();
            xs.iter().max().unwrap() - xs.iter().min().unwrap()
        };
        let room = a.decorations["raven-moon"].title.w as usize + 2;
        assert!(width("Projects", true) > width("Projects and other things", true) / 2, "a short one is big");
        let long = "A very long section title that cannot fit";
        assert!(width(long, true) <= room && width(long, false) > room);
    }
}
