//! /decorations/<name>: the painted banners that head a README section or divide two, with an optional title in
//! large letters. They show no stats, so they take only the options about their title and the image.
use crate::canvas::{Image, Rgb};
use crate::card::{EDGE, Ink};
use crate::letters::stamp;
use crate::params::{clip, color, text};
use crate::scene::{Align, Assets, FRAME_MS, OW, Shot};
use crate::widgets::Drawn;
use std::collections::HashMap;

pub const OPTIONS: [&str; 8] = ["title", "title_color", "outline_color", "truncate", "animate", "scale", "time", "pixels"];

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub title: String,
    pub title_color: Option<Rgb>,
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
        Options { title: String::new(), title_color: None, outline_color: None, truncate: true, animate: true, scale: 5, night: false, chunky: false }
    }
}

/// The options, or the message for an error card. Card options such as `user` or `scene` are refused by name, so a
/// copied card address does not quietly draw something else.
pub fn parse(q: &HashMap<String, String>) -> Result<Options, String> {
    if let Some(k) = q.keys().filter(|k| !OPTIONS.contains(&k.as_str())).min() {
        return Err(format!("Decorations take {}; not '{}'", OPTIONS.join(", "), clip(k)));
    }
    let mut o = Options { title: q.get("title").map(|t| text(t)).unwrap_or_default(), ..Default::default() };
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
    for (k, slot) in [("title_color", &mut o.title_color), ("outline_color", &mut o.outline_color)] {
        if let Some(v) = q.get(k) {
            *slot = Some(color(v).ok_or_else(|| format!("Bad {k} '{}': use a hex color like FFD700", clip(v)))?);
        }
    }
    Ok(o)
}

/// The banner with its title: big when it fits its room, else small and bold, and trimmed unless truncate is off.
/// None for an unknown name.
pub fn render(assets: &Assets, name: &str, o: &Options) -> Option<Drawn> {
    let d = assets.decorations.get(name)?;
    let mut layer = Image::new(OW, d.height);
    if !o.title.is_empty() {
        let l = &assets.letters;
        let (big, room) = (l.big(&o.title), d.title.w);
        let (mask, y, drop) = if big.w as i64 <= room {
            (big, d.title.y, 2)
        } else {
            let line = if o.truncate { l.fit(&o.title, true, room) } else { o.title.clone() };
            (l.line(&line, true), d.title.y + 4, 1)
        };
        let w = mask.w as i64;
        let x = match d.title.align {
            Align::Left => d.title.x,
            Align::Center => d.title.x + (room - w) / 2,
            Align::Right => d.title.x + room - w,
        };
        let own = o.title_color.map(|c| [c]);
        let tones = own.as_ref().map_or(Ink::Title.tones(), |c| &c[..]);
        stamp(&mut layer, &mask, x.max(4), y, tones, o.outline_color.unwrap_or(EDGE), drop);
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
