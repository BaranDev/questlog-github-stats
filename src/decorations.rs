//! /decorations/<name>: the painted banners that head a README section or divide two, with an optional title in
//! large letters, two lines of small text and a command. They show no stats, so they take only the options about
//! these words and the image.
use crate::canvas::{Image, Rgb};
use crate::card::{EDGE, Ink, LINE};
use crate::letters::stamp;
use crate::params::{clip, color, note, text};
use crate::scene::{Align, Assets, FRAME_MS, OW, Shot};
use crate::widgets::Drawn;
use std::collections::HashMap;

pub const OPTIONS: [&str; 11] = ["title", "note", "code", "title_color", "text_color", "outline_color", "truncate", "animate", "scale", "time", "pixels"];

/// The board a command stands on, and its lit upper edge.
const BOARD: Rgb = [0x1A, 0x14, 0x22];
const RIM: Rgb = [0x3A, 0x2F, 0x4A];
/// The widest board: the picture without a margin of 10 on both sides.
const WIDE: i64 = OW as i64 - 20;

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub title: String,
    /// Up to two lines of small text under the title.
    pub note: Vec<String>,
    /// A command, drawn after a $ on a dark board.
    pub code: String,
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
            code: String::new(),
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
    let mut o = Options { title: words("title"), note: q.get("note").map(|n| note(n)).unwrap_or_default(), code: words("code"), ..Default::default() };
    // people copy a command with its prompt
    if let Some(bare) = o.code.strip_prefix("$ ") {
        o.code = bare.trim_start().to_string();
    }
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

/// The banner with its words. The title is big when it fits its room, else small and bold, and trimmed unless truncate
/// is off. None for an unknown name.
pub fn render(assets: &Assets, name: &str, o: &Options) -> Option<Drawn> {
    let d = assets.decorations.get(name)?;
    let mut layer = Image::new(OW, d.height);
    let (l, room, edge) = (&assets.letters, d.title.w, o.outline_color.unwrap_or(EDGE));
    let place = |w: i64| match d.title.align {
        Align::Left => d.title.x,
        Align::Center => d.title.x + (room - w) / 2,
        Align::Right => d.title.x + room - w,
    };
    let mut y = d.title.y;
    if !o.title.is_empty() {
        y += d.title.below;
        let big = l.big(&o.title);
        let (mask, top, drop) = if big.w as i64 <= room {
            (big, d.title.y, 2)
        } else {
            let line = if o.truncate { l.fit(&o.title, true, room) } else { o.title.clone() };
            (l.line(&line, true), d.title.y + 4, 1)
        };
        let own = o.title_color.map(|c| [c]);
        let tones = own.as_ref().map_or(Ink::Title.tones(), |c| &c[..]);
        stamp(&mut layer, &mask, place(mask.w as i64).max(4), top, tones, edge, drop);
    }
    let own = o.text_color.map(|c| [c]);
    let tones = own.as_ref().map_or(Ink::Text.tones(), |c| &c[..]);
    for line in &o.note {
        let mask = l.line(&l.fit(line, false, room), false);
        stamp(&mut layer, &mask, place(mask.w as i64), y, tones, edge, 1);
        y += LINE;
    }
    if !o.code.is_empty() {
        y += if o.note.is_empty() { 0 } else { 3 };
        let (mask, sign) = (l.line(&l.fit(&o.code, false, WIDE - 24), false), l.line("$", false));
        let w = mask.w as i64 + 24;
        let x = place(w).clamp(10, 10 + WIDE - w);
        layer.fill_rect(x - 1, y - 1, x + w, y + 15, edge);
        layer.fill_rect(x, y, x + w - 1, y + 14, BOARD);
        layer.fill_rect(x, y, x + w - 1, y, RIM);
        stamp(&mut layer, &sign, x + 6, y + 4, &Ink::Title.tones()[2..3], BOARD, 0);
        stamp(&mut layer, &mask, x + 15, y + 4, tones, BOARD, 0);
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
        assert_eq!((o.code.as_str(), o.text_color), ("npm install my-project", Some([255, 255, 255])), "the prompt is drawn, not typed");
        let a = Assets::embedded().unwrap();
        let drawn = |i: &Image| (0..i.px.len()).filter(|&p| i.px[p][3] != 0).map(|p| (p % OW, p / OW)).collect::<Vec<_>>();
        let (note, code) = (vec!["W".repeat(60); 2], "npm install --save-dev ".repeat(3)[..60].to_string());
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
