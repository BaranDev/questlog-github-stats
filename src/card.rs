//! One card: the scene painting (night-toned on request) under a transparent 320×128 layer for text, bars and
//! sprites. Every color comes from the scene (palette rule) except URL text colors, used as given day and night.
use crate::canvas::{Image, Rgb};
use crate::fmt::{fit, wrap};
use crate::scene::{Assets, OH, OW, Painting, Rect, Scene, Style, TITLE_SMALL_SIZE};
use crate::text::{Font, TextMask};
use std::collections::HashMap;

pub const LINE: i64 = 10;
/// From one ember to the next.
pub const EMBER: i64 = 9;

pub struct Card<'a> {
    pub assets: &'a Assets,
    pub scene: &'a Scene,
    pub painting: &'a Painting,
    pub night: bool,
    pub layer: Image,
    /// Requested text colors (title fill, body fill, text outline), drawn untoned.
    pub title_color: Option<Rgb>,
    pub text_color: Option<Rgb>,
    pub outline_color: Option<Rgb>,
    /// truncate=false: a subtitle too long for its room is drawn whole instead of trimmed.
    pub truncate: bool,
    /// The title at twice the card's resolution, laid over every frame at scale 2 or more so big letters stay
    /// readable. None at scale 1, where the title is in `layer`.
    pub title_layer: Option<Image>,
    /// pixels=chunky: the painting drawn in 2x2 blocks; the text, bars and fire keep their own pixels.
    pub chunky: bool,
}

/// Where note lines may go: x, top y, width, and the y they must end above.
pub type Spot = (i64, i64, i64, i64);

impl<'a> Card<'a> {
    pub fn new(assets: &'a Assets, scene: &'a Scene, widget: &str, night: bool) -> Option<Card<'a>> {
        let painting = scene.paintings.get(widget)?;
        Some(Card {
            assets,
            scene,
            painting,
            night,
            layer: Image::new(OW, OH),
            title_color: None,
            text_color: None,
            outline_color: None,
            truncate: true,
            title_layer: None,
            chunky: false,
        })
    }

    pub fn ink(&self, name: &str) -> Rgb {
        self.scene.ink(name, self.night)
    }

    pub fn text(&mut self, s: &str, x: i64, y: i64, c: Rgb) {
        let m = self.assets.text_font.render(s);
        stamp(&mut self.layer, &m, x, y, c);
    }

    fn title_ink(&self) -> Rgb {
        self.title_color.unwrap_or(self.ink("title"))
    }

    /// Text in `fill` with a 1 px dark edge (and a drop shadow), stamped as offsets like the Pillow cards.
    pub fn outlined(&mut self, font: &Font, s: &str, x: i64, y: i64, shadow: bool, fill: Rgb) {
        let edge = self.outline_color.unwrap_or(self.ink("title_edge"));
        outline(&mut self.layer, &font.render(s), x + 1, y + 1, 1, shadow, (edge, fill));
    }

    /// Body text in the painting's style: plain ink on paper, outlined on busy art.
    pub fn say(&mut self, s: &str, x: i64, y: i64) {
        self.say_in(s, x, y, self.ink("text"));
    }

    /// Body text whose ink on paper is `ink`, unless the card has a text color of its own.
    pub fn say_in(&mut self, s: &str, x: i64, y: i64, ink: Rgb) {
        match self.painting.anchors.style {
            Style::Ink => self.text(s, x, y, self.text_color.unwrap_or(ink)),
            Style::Outlined => {
                let fill = self.text_color.unwrap_or(self.ink("title"));
                self.outlined(&self.assets.text_font, s, x, y, false, fill)
            }
        }
    }

    /// The font a title box asks for (`size` 20 is the smaller one).
    pub fn title_font(&self) -> &'a Font {
        let assets = self.assets;
        if self.painting.anchors.title.size == TITLE_SMALL_SIZE { &assets.title_small } else { &assets.title_font }
    }

    /// Draws the title; returns the width of its first line, so a subtitle can follow it on the same line.
    pub fn title(&mut self, s: &str) -> i64 {
        let tb = self.painting.anchors.title;
        let lines = wrap(self.title_font(), s, tb.w, tb.lines);
        let widths: Vec<i64> =
            lines.iter().enumerate().map(|(i, l)| self.big(l, tb.x, tb.y + i as i64 * tb.line_h, tb.size == TITLE_SMALL_SIZE)).collect();
        widths.first().copied().unwrap_or(0)
    }

    /// Letters as the title has them, in its large or `small` size, for the numbers that matter most; returns their
    /// width, edge and shadow included.
    pub fn big(&mut self, s: &str, x: i64, y: i64, small: bool) -> i64 {
        let assets = self.assets;
        let (font, fine) =
            if small { (&assets.title_small, &assets.title_small_fine) } else { (&assets.title_font, &assets.title_fine) };
        let ink = (self.outline_color.unwrap_or(self.ink("title_edge")), self.title_ink());
        if let Some(layer) = &mut self.title_layer {
            // the same letters at twice the size on a grid twice as fine, outlined 1 card pixel as before
            outline(layer, &fine.render(s), 2 * (x + 1), 2 * (y + 1), 2, true, ink);
        } else {
            self.outlined(font, s, x, y, true, ink.1);
        }
        font.length(s) + 3
    }

    /// Where the subtitle starts: after the title's real width on the title's line, or at its own x when the
    /// scene puts it on a line of its own under the title (a page too narrow for both).
    pub fn subtitle_x(&self, title_width: i64) -> i64 {
        let (tb, title) = (self.painting.anchors.subtitle, self.painting.anchors.title);
        if tb.y >= title.y + title.line_h { tb.x } else { tb.x.max(title.x + title_width + 6) }
    }

    /// The subtitle after the title: the title always gets its room and the subtitle takes what is left,
    /// trimmed unless truncate=false.
    pub fn subtitle_after(&mut self, s: &str, title_width: i64) {
        let tb = self.painting.anchors.subtitle;
        let x = self.subtitle_x(title_width);
        let line = if self.truncate { fit(&self.assets.text_font, s, tb.x + tb.w - x) } else { s.to_string() };
        self.outlined(&self.assets.text_font, &line, x, tb.y, false, self.title_ink());
    }

    /// A softer ink for labels, so the numbers beside them stand out: the scene's color nearest to halfway between
    /// the text and the paper under `r` that still reads well on it (4.5 to 1), or the text ink when there is none.
    pub fn soft_ink(&self, r: Rect) -> Rgb {
        let page = self.page();
        let mut seen: HashMap<Rgb, usize> = HashMap::new();
        for y in r.y.max(0)..(r.y + r.h).min(OH as i64) {
            for x in r.x.max(0)..(r.x + r.w).min(OW as i64) {
                let p = page.px[y as usize * page.w + x as usize];
                *seen.entry([p[0], p[1], p[2]]).or_default() += 1;
            }
        }
        let text = self.ink("text");
        let Some((&paper, _)) = seen.iter().max_by_key(|&(c, n)| (*n, *c)) else { return text };
        let mid = std::array::from_fn(|i| ((text[i] as u32 * 11 + paper[i] as u32 * 9) / 20) as u8);
        self.nearest(mid, |c| contrast(c, paper) >= 4.5).unwrap_or(text)
    }

    /// The scene's color nearest to `want`, among those that pass.
    fn nearest(&self, want: Rgb, pass: impl Fn(Rgb) -> bool) -> Option<Rgb> {
        let far = |c: &Rgb| (0..3).map(|i| (c[i] as i32 - want[i] as i32).pow(2)).sum::<i32>();
        let colors = self.scene.palette.iter().map(|&c| self.scene.tone(c, self.night));
        colors.filter(|&c| pass(c)).min_by_key(|c| (far(c), *c))
    }

    /// The empty part of a bar: dark, because every fill is light. On a paper-colored track a pale language color
    /// (Rust, say) could not be told from the track, and half a bar looked like a full one.
    fn track(&self) -> Rgb {
        self.nearest([50, 41, 39], |_| true).unwrap_or(self.ink("title_edge"))
    }

    /// Label left, value right-aligned; the label gives way (trimmed) so big numbers never collide. A value
    /// wider than the row is trimmed too.
    pub fn row(&mut self, label: &str, value: &str, x: i64, y: i64, w: i64, ink: Rgb) -> String {
        let value = fit(&self.assets.text_font, value, w);
        let vw = self.assets.text_font.length(&value);
        let label = fit(&self.assets.text_font, label, w - vw - 2);
        self.say_in(&label, x, y, ink);
        self.say(&value, x + w - vw, y);
        label
    }

    /// Note lines in the first spot that holds the most of them, each trimmed to the spot's width. Lines that fit
    /// nowhere are dropped.
    pub fn note(&mut self, lines: &[String], spots: &[Spot]) {
        let room = |&(_, y, _, bottom): &Spot| ((bottom - y) / LINE).max(0) as usize;
        let Some(&spot) = spots.iter().rev().max_by_key(|s| room(s).min(lines.len())) else { return };
        let (x, y, w, _) = spot;
        for (i, line) in lines.iter().take(room(&spot)).enumerate() {
            let line = fit(&self.assets.text_font, line, w);
            self.say(&line, x, y + i as i64 * LINE);
        }
    }

    /// A bar 6 px high with a dark edge, `w` px wide with it, filled to `frac` of its length. Anything above 0 shows.
    pub fn bar(&mut self, x: i64, y: i64, w: i64, frac: f64, fill: Rgb) {
        self.layer.fill_rect(x, y, x + w - 1, y + 5, self.ink("title_edge"));
        self.layer.fill_rect(x + 1, y + 1, x + w - 2, y + 4, self.track());
        let n = ((w - 2) as f64 * frac.clamp(0.0, 1.0)).round() as i64;
        if frac > 0.0 {
            self.layer.fill_rect(x + 1, y + 1, x + n.max(1), y + 4, fill);
        }
    }

    /// A row of embers, the first `lit` of them glowing.
    pub fn embers(&mut self, x: i64, y: i64, n: i64, lit: i64) {
        let (edge, on, off) = (self.ink("title_edge"), self.ink("xp"), self.track());
        for i in 0..n {
            let x = x + EMBER * i;
            self.layer.fill_rect(x, y, x + EMBER - 2, y + 5, edge);
            self.layer.fill_rect(x + 1, y + 1, x + EMBER - 3, y + 4, if i < lit { on } else { off });
        }
    }

    /// An art-scale sprite standing on `ground`, centered on `cx`, night-toned. Returns its top y. It is drawn twice its
    /// size: with Eagle on fine cards, so its pixels match the painting's, and pixel for pixel on chunky ones.
    pub fn sprite(&mut self, img: &Image, cx: i64, ground: i64) -> i64 {
        let small = self.scene.tint(img, self.night);
        let big = if self.chunky { small.scaled(2) } else { small.eagle() };
        let (x, y) = (cx - (big.w as i64 / 2 / 2 * 2), ground - big.h as i64);
        self.layer.alpha_composite(&big, x, y);
        y
    }

    /// A message centered in the painting's message area (placeholder and error cards).
    pub fn message(&mut self, msg: &str) {
        let r = self.painting.anchors.message;
        let font = &self.assets.text_font;
        let lines = wrap(font, msg, r.w, (r.h / LINE).max(1) as usize);
        let lens: Vec<i64> = lines.iter().map(|l| font.length(l)).collect();
        let top = r.y + (r.h - lines.len() as i64 * LINE) / 2;
        for (i, (line, len)) in lines.iter().zip(lens).enumerate() {
            self.say(line, r.x + (r.w - len) / 2, top + i as i64 * LINE);
        }
    }

    /// The painting alone, by day or by night.
    fn page(&self) -> Image {
        match (&self.painting.night, self.night) {
            (Some(night), true) => night.clone(),
            _ => self.scene.tint(&self.painting.image, self.night),
        }
    }

    pub fn frame(&self) -> Image {
        let mut out = self.page();
        if self.chunky {
            out = out.chunky();
        }
        out.alpha_composite(&self.layer, 0, 0);
        out
    }
}

/// How much two colors stand apart, from 1 to 21 (WCAG).
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let lum = |c: Rgb| {
        let l = c.map(|v| {
            let v = v as f64 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        });
        0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]
    };
    let (a, b) = (lum(a), lum(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Pillow's `ImageDraw.text` with fontmode "1": every mask pixel becomes exactly `c`.
fn stamp(img: &mut Image, m: &TextMask, x: i64, y: i64, c: Rgb) {
    for row in 0..m.height {
        for col in 0..m.width {
            if m.on[(row * m.width + col) as usize] {
                img.set(x + m.x_offset + col, y + m.y_offset + row, c);
            }
        }
    }
}

/// Text in `ink.1` over an edge in `ink.0` `unit` pixels wide (and a drop shadow as wide again), stamped as offsets
/// like the Pillow cards, with the ink's top left at (x, y).
pub(crate) fn outline(img: &mut Image, m: &TextMask, x: i64, y: i64, unit: i64, shadow: bool, ink: (Rgb, Rgb)) {
    let (x, y) = (x - m.x_offset, y - m.y_offset);
    let reach = if shadow { 2 * unit } else { unit };
    for dx in -unit..=reach {
        for dy in -unit..=reach {
            stamp(img, m, x + dx, y + dy, ink.0);
        }
    }
    stamp(img, m, x, y, ink.1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Assets;
    use crate::scene::fixture::*;

    fn drawn_right_edge(img: &Image) -> i64 {
        let mut right = -1;
        for y in 0..img.h {
            for x in 0..img.w {
                if img.px[y * img.w + x][3] > 0 {
                    right = right.max(x as i64);
                }
            }
        }
        right
    }

    #[test]
    fn default_title_wraps_onto_two_lines() {
        let a = Assets::embedded().unwrap();
        assert_eq!(wrap(&a.title_font, "Character Sheet", 100, 2), vec!["Character", "Sheet"]);
        for scene in a.scenes.values() {
            let c = Card::new(&a, scene, "stats", false).unwrap();
            let tb = c.painting.anchors.title;
            let font = if tb.size == 20 { &a.title_small } else { &a.title_font };
            let lines = wrap(font, "Character Sheet", tb.w, tb.lines);
            assert!(lines.iter().all(|l| font.length(l) <= tb.w), "{}: {lines:?}", scene.name);
        }
    }

    #[test]
    fn hostile_titles_stay_in_their_box() {
        let a = Assets::embedded().unwrap();
        let s = a.scene("forest").unwrap();
        for title in ["x".repeat(200), "🐉🐉🐉 漢字漢字 ünïcödé".to_string(), "W".repeat(60)] {
            let mut c = Card::new(&a, s, "stats", false).unwrap();
            let tb = c.painting.anchors.title;
            c.title(&title);
            assert!(drawn_right_edge(&c.layer) <= tb.x + tb.w + 3, "title {title:?} overflows");
        }
    }

    #[test]
    fn rows_keep_the_value_whole() {
        let a = Assets::embedded().unwrap();
        let mut c = Card::new(&a, a.scene("forest").unwrap(), "stats", false).unwrap();
        let label = c.row("Commits", "12,345", 0, 0, 48, [0; 3]);
        assert!(a.text_font.length(&label) + 2 + a.text_font.length("12,345") <= 48, "{label}");
    }

    #[test]
    fn rows_with_a_huge_value_never_overlap() {
        let a = Assets::embedded().unwrap();
        let mut c = Card::new(&a, a.scene("forest").unwrap(), "stats", false).unwrap();
        let label = c.row("Commits", "123,456,789", 0, 0, 30, [0; 3]);
        let f = &a.text_font;
        assert!(label.is_empty() || f.length(&label) + 2 + f.length("123,456,789") <= 30, "{label:?}");
    }

    #[test]
    fn frames_use_only_scene_colors() {
        let a = Assets::embedded().unwrap();
        let s = a.scene("forest").unwrap();
        for night in [false, true] {
            let mut c = Card::new(&a, s, "streak", night).unwrap();
            c.title("Campfire");
            c.say("Current 4 days", 196, 60);
            c.bar(196, 80, 40, 0.5, c.ink("xp"));
            c.sprite(&s.sprites["flame-steady-0"], 160, 112);
            let allowed = s.allowed();
            assert!(c.frame().px.iter().all(|p| allowed.contains(&[p[0], p[1], p[2]])), "night={night}");
        }
    }

    #[test]
    fn night_painting_is_used_when_present_and_the_tint_when_absent() {
        let night_png = solid(OW, OH, [0xAA, 0xBB, 0xCC]);
        let with_night = with(scene("t"), vec![("t/stats-night.webp", Some(night_png))]).unwrap();
        let t = with_night.scene("t").unwrap();
        assert_eq!(t.paintings.len(), 3, "-night.webp is not a widget");
        let day = Card::new(&with_night, t, "stats", false).unwrap().frame();
        let night = Card::new(&with_night, t, "stats", true).unwrap().frame();
        assert_eq!([day.px[0][0], day.px[0][1], day.px[0][2]], COLOR);
        assert_eq!(night.px[0], [0xAA, 0xBB, 0xCC, 255], "own night painting");

        let tinted = with(scene("t"), vec![]).unwrap();
        let night = Card::new(&tinted, tinted.scene("t").unwrap(), "stats", true).unwrap().frame();
        assert_eq!([night.px[0][0], night.px[0][1], night.px[0][2]], NIGHT_COLOR, "falls back to the night table");
    }

    #[test]
    fn small_titles_wrap_and_fit_inside_their_box() {
        let anchors = |size: u32| ANCHORS.replace(r#""line_h":18"#, &format!(r#""line_h":18,"size":{size}"#));
        let a = with(
            [scene("t"), scene("u")].concat(),
            vec![
                ("t/stats.json", Some(leak(anchors(20).into_bytes()))),
                ("u/stats.json", Some(leak(anchors(30).into_bytes()))),
            ],
        )
        .unwrap();
        let (small, big) = (Card::new(&a, a.scene("t").unwrap(), "stats", false).unwrap(), Card::new(&a, a.scene("u").unwrap(), "stats", false).unwrap());
        assert!(std::ptr::eq(small.title_font(), &a.title_small) && std::ptr::eq(big.title_font(), &a.title_font));
        assert!(a.title_small.length("Character") < a.title_font.length("Character"));
        let tb = small.painting.anchors.title;
        for title in ["x".repeat(200), "🐉🐉🐉 漢字漢字 ünïcödé".to_string(), "W".repeat(60), "Character Sheet of Doom".to_string()] {
            let mut c = Card::new(&a, a.scene("t").unwrap(), "stats", false).unwrap();
            c.title(&title);
            assert!(drawn_right_edge(&c.layer) <= tb.x + tb.w + 3, "title {title:?} overflows");
            let lines = wrap(&a.title_small, &title, tb.w, tb.lines);
            assert!(lines.len() <= tb.lines && lines.iter().all(|l| a.title_small.length(l) <= tb.w), "{title:?}");
        }
        let bad = ANCHORS.replace(r#""line_h":18"#, r#""line_h":18,"size":25"#);
        assert!(with(scene("t"), vec![("t/stats.json", Some(leak(bad.into_bytes())))]).is_err(), "only 30 and 20 are allowed");
    }

    #[test]
    fn missing_painting_is_none() {
        let a = Assets::embedded().unwrap();
        assert!(Card::new(&a, a.scene("forest").unwrap(), "trophies", false).is_none());
    }
}
