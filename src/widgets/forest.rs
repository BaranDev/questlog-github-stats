//! /forest: the last twelve months as twelve trees, each in the weather of its month and as tall as the month was busy.
//! Sky and ground are painted for every month a year can end with. The trees and whoever lives beside them come in
//! sheets and are put in here, because they depend on the numbers.
use crate::canvas::{Image, Rgb};
use crate::card::{Card, Ink, LINE};
use crate::fmt::{compact, grouped};
use crate::scene::{Assets, Mark, OH, OW};
use crate::stats::UserStats;
use crate::widgets::{Drawn, LEFT, Look, head, layer};
use std::collections::{BTreeSet, HashMap};

pub const TITLE: &str = "Contribution Forest";
/// Room for the title and the line under it.
pub const ROOM: i64 = 230;

pub(super) const NAMES: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// The middle of the first tree, and from one tree to the next.
const FIRST: i64 = 17;
const APART: i64 = 26;
/// The row every tree stands on, and the one the animals in front of it stand on.
const FOOT: i64 = 101;
const FRONT: i64 = 106;
const COUNTS: i64 = 109;
/// Where the mark stands, in the sky over the tallest tree and its owl, and the row of the lanterns' words under it.
const MARK: (i64, i64) = (270, 1);
const UNDER_MARK: i64 = 12;

/// A sheet of pictures that stand on the same spot of their cell.
struct Sheet {
    img: Image,
    w: usize,
    h: usize,
    /// Where in a cell its feet are.
    foot: (i64, i64),
}

/// Twelve months wide and `SIZES` high: an empty place, thirteen trees and more, and the best month's with its door.
const TREE: (usize, usize, (i64, i64)) = (44, 76, (22, 72));
/// A row for each creature or thing, a column for each frame.
const LIFE: (usize, usize, (i64, i64)) = (48, 34, (24, 31));
const SIZES: usize = 16;
const BEST: usize = SIZES - 1;
/// The rows of the sheet of life after the twelve animals.
const SNAIL: usize = 12;
const BIRD: [usize; 2] = [13, 14];
const OWL: usize = 15;
const SMOKE: usize = 16;
const WASHING: usize = 17;
const WINDOW: usize = 18;

impl Sheet {
    fn new(img: Image, (w, h, foot): (usize, usize, (i64, i64))) -> Sheet {
        Sheet { img, w, h, foot }
    }

    /// Every painted pixel of a cell whose feet are at (x, y), as its place on the card and its color.
    fn cell(&self, row: usize, column: usize, (x, y): (i64, i64)) -> impl Iterator<Item = (usize, [u8; 4])> + '_ {
        (0..self.h).flat_map(move |cy| (0..self.w).map(move |cx| (cx, cy))).filter_map(move |(cx, cy)| {
            let p = self.img.px[(row * self.h + cy) * self.img.w + column * self.w + cx];
            let (px, py) = (x - self.foot.0 + cx as i64, y - self.foot.1 + cy as i64);
            let on_card = (0..OW as i64).contains(&px) && (0..OH as i64).contains(&py);
            (p[3] != 0 && on_card).then(|| (py as usize * OW + px as usize, p))
        })
    }
}

/// Somebody or something beside a tree: a row of a sheet, and how many frames ahead of the others it is.
struct Neighbor {
    walks: bool,
    row: usize,
    ahead: usize,
    at: (i64, i64),
}

/// What one person's year puts into the picture, and whether the finished picture gets bigger pixels.
pub struct Planted {
    trees: Image,
    life: Sheet,
    walk: Option<Sheet>,
    neighbors: Vec<Neighbor>,
    /// How much light of a lantern or the campfire falls on each pixel, 0 to 4.
    light: Vec<u8>,
    /// Every color of the picture in light 1 to 4, in colors it already has.
    warm: HashMap<Rgb, [Rgb; 4]>,
    chunky: bool,
    mark: Option<Mark>,
}

impl Planted {
    /// Frame `at` with the trees and who lives there, behind whoever the painting has in front of them.
    pub fn stand_in(&self, at: usize, picture: &Image) -> Image {
        let behind = |i: usize| picture.px[i][3] == 255;
        let mut px: Vec<[u8; 4]> = picture.px.iter().zip(&self.trees.px).map(|(&p, &t)| if p[3] == 255 && t[3] != 0 { t } else { p }).collect();
        for n in &self.neighbors {
            let sheet = if n.walks { self.walk.as_ref().unwrap_or(&self.life) } else { &self.life };
            for (i, p) in sheet.cell(n.row, (at + n.ahead) % (sheet.img.w / sheet.w), n.at) {
                if behind(i) {
                    px[i] = p;
                }
            }
        }
        for (p, &light) in px.iter_mut().zip(&self.light) {
            let c = [p[0], p[1], p[2]];
            let [r, g, b] = if light == 0 { c } else { self.warm.get(&c).map_or(c, |w| w[light as usize - 1]) };
            *p = [r, g, b, 255];
        }
        let img = Image { w: picture.w, h: picture.h, px };
        let mut img = if self.chunky { img.chunky() } else { img };
        if let Some(mark) = &self.mark {
            mark.draw(&mut img);
        }
        img
    }
}

/// The row of the sheet of trees for each month: 0 for one without contributions, then taller with its share of the
/// best month, which has the last row for itself.
fn sizes(months: &[(u32, u64)]) -> Vec<usize> {
    let most = months.iter().map(|m| m.1).max().unwrap_or(0);
    let best = months.iter().rposition(|m| m.1 == most);
    let size = |(i, &(_, n)): (usize, &(u32, u64))| match n as f64 / most.max(1) as f64 {
        _ if n == 0 => 0,
        _ if Some(i) == best => BEST,
        share => ((16.0 * share.powf(0.72)).round() as usize).saturating_sub(2).max(1),
    };
    months.iter().enumerate().map(size).collect()
}

/// How many pixels high a tree of this size is.
fn high(size: usize) -> i64 {
    (8 + 4 * size as i64).min(64)
}

fn middle(place: usize) -> i64 {
    FIRST + APART * place as i64
}

/// Lanterns at a tree's foot: one for every five days in a row, at most six in a month.
fn lanterns(runs: &[u32]) -> Vec<i64> {
    runs.iter().map(|&n| i64::from(n / 5).min(6)).collect()
}

/// Who and what is around these trees. A taller tree has more company, but never more than fits beside it. `under_words`:
/// the lanterns' words reach down to where an owl on the tallest tree would be.
fn neighbors(months: &[(u32, u64)], sizes: &[usize], trees: &Image, under_words: bool) -> Vec<Neighbor> {
    let top = |x: i64| (0..FOOT).find(|&y| trees.px[y as usize * OW + x as usize][3] != 0).unwrap_or(FOOT);
    let mut out = Vec::new();
    for (i, (&(month, _), &size)) in months.iter().zip(sizes).enumerate() {
        let (x, m) = (middle(i), (month as usize + 11) % 12);
        let mut add = |walks, row, at| out.push(Neighbor { walks, row, ahead: i * 3, at });
        let fir = matches!(month, 12 | 1);
        let tall = |i: usize| (8..BEST).contains(&sizes[i]);
        if tall(i) {
            let left = i % 2 == 1;
            let at = if left { x - 5 } else { x + 5 };
            if !fir {
                add(false, WINDOW, (x, FOOT - high(size) / 5 + 2));
            }
            add(false, BIRD[usize::from(left)], (at, top(at) + 1));
        }
        // the last two places are the campfire's and the gardener's
        if i < 10 && tall(i) && tall(i + 1) {
            add(false, WASHING, (x + APART / 2, FOOT - 9));
        }
        match size {
            0 if i < 10 => add(false, SNAIL, (x + 10, FRONT - 1)),
            3.. if i < 9 => add(true, m, (x + if m % 2 == 1 { 16 } else { 10 }, FRONT)),
            _ => {}
        }
        if size == BEST {
            add(false, SMOKE, (x + 6, FOOT - 29));
            // on the top, or among the leaves where the words and the balloon are above
            add(false, OWL, if i > 8 && !under_words { (x, (x - 1..=x + 1).map(top).min().unwrap_or(FOOT) + 2) } else { (x - 5, FOOT - 31) });
        }
    }
    out
}

/// The light of these lanterns and of the campfire in front of the eleventh tree, in four steps with a woven seam.
fn light(lanterns: &[i64]) -> Vec<u8> {
    const WEAVE: [[f64; 4]; 4] = [[0., 8., 2., 10.], [12., 4., 14., 6.], [3., 11., 1., 9.], [15., 7., 13., 5.]];
    let mut out = vec![0; OW * OH];
    let fires = lanterns.iter().enumerate().filter(|(_, n)| **n > 0).map(|(i, &n)| (middle(i), n)).chain([(middle(10) - 8, 3)]);
    for (x, n) in fires {
        for (i, l) in out.iter_mut().enumerate() {
            let (px, py) = ((i % OW) as i64, i / OW);
            let across = ((px - x).abs() - 2 * n).max(0) as f64 / 7.0;
            let near = (1.0 - across.hypot((py as f64 - FOOT as f64) / 9.0)).max(0.0).powf(1.4);
            *l = (*l).max((near * 4.0 + (WEAVE[py % 4][px as usize % 4] / 16.0 + 1.0 / 32.0) * 0.8) as u8);
        }
    }
    out
}

/// Each of these colors in warm light 1 to 4, as the nearest of the same colors, so a card keeps its palette.
fn warm(colors: &BTreeSet<Rgb>, night: bool) -> HashMap<Rgb, [Rgb; 4]> {
    let full = if night { [107.0, 66.0, 24.0] } else { [36.0, 22.0, 8.0] };
    let nearest = |to: [f32; 3]| {
        let far = |c: &Rgb| (0..3).map(|k| (f32::from(c[k]) - to[k]).powi(2)).sum::<f32>();
        *colors.iter().min_by(|a, b| far(a).total_cmp(&far(b))).expect("a color")
    };
    let lit = |c: &Rgb| std::array::from_fn(|l| nearest(std::array::from_fn(|k| f32::from(c[k]) + full[k] * (l + 1) as f32 / 4.0)));
    colors.iter().map(|c| (*c, lit(c))).collect()
}

/// `words` over the forest of these months; without any, over the bare ground of a year that ends in December.
pub fn draw(assets: &Assets, look: &Look, months: &[(u32, u64)], runs: &[u32], words: impl FnOnce(&mut Card)) -> Option<Drawn> {
    let layer = layer(assets, look, words)?;
    let last = months.last().map_or(12, |m| m.0);
    let moving = look.movement && look.animate;
    let backdrop = assets.own_backdrop(&format!("forest/{last}"), look.night, moving, false, None)?;
    let sheet = |name: &str, cell| Some(Sheet::new(assets.own_pieces(&format!("forest/{name}"), look.night)?, cell));
    let (all, life) = (sheet("trees", TREE)?, sheet("life", LIFE)?);
    let walk = if moving { Some(sheet("walk", LIFE)?) } else { None };
    let sizes = sizes(months);
    let mut trees = Image::new(OW, OH);
    for (i, (&(month, _), &size)) in months.iter().zip(&sizes).enumerate() {
        for (at, p) in all.cell(size, (month as usize + 11) % 12, (middle(i), FOOT)) {
            trees.px[at] = p;
        }
    }
    let colors = [&backdrop.first, &trees, &life.img].iter().flat_map(|img| &img.px).filter(|p| p[3] != 0).map(|p| [p[0], p[1], p[2]]).collect();
    let lanterns = if look.hide.contains("lanterns") { Vec::new() } else { lanterns(runs) };
    let planted = Planted {
        neighbors: neighbors(months, &sizes, &trees, look.mark && lanterns.iter().any(|&n| n > 0)),
        light: light(&lanterns),
        warm: warm(&colors, look.night),
        trees,
        life,
        walk,
        chunky: look.chunky,
        mark: assets.mark(look.mark.then_some(MARK)),
    };
    Some(Drawn { layer, backdrop, planted: Some(planted), animate: look.animate, scale: look.scale })
}

/// `n` small lanterns in a row around `x`, sharing their dark edges.
fn hang(c: &mut Card, x: i64, y: i64, n: i64) {
    const COLORS: [Rgb; 5] = [[28, 16, 12], [150, 84, 40], [255, 204, 92], [255, 250, 214], [255, 158, 58]];
    for k in 0..n {
        c.shape(&[".aaa.", "abbba", "acdca", "acdea", "abbba", ".aaa."], &COLORS, x - 2 * n + 4 * k, y, false);
    }
}

/// A month's count in the 26 pixels its tree has: 873, 1.2k, 12k, 1M.
fn short(n: u64) -> String {
    match n {
        10_000..1_000_000 => format!("{}k", n / 1000),
        10_000_000.. => format!("{}M", n / 1_000_000),
        _ => compact(n),
    }
}

pub fn render(c: &mut Card, look: &Look, s: &UserStats) {
    let shown = |k: &str| !look.hide.contains(k);
    let lanterns = if shown("lanterns") { lanterns(&s.month_runs) } else { Vec::new() };
    if lanterns.iter().any(|&n| n > 0) {
        let t = c.letters.fit(look.word("lanterns", "5 days in a row"), false, 64);
        let x = OW as i64 - 7 - c.letters.width(&t, false);
        let y = if look.mark { UNDER_MARK } else { 9 };
        // a title too long to be big runs all the way over there
        let title = look.title.as_deref().filter(|t| shown("title") && c.letters.big(t).w as i64 > ROOM);
        if title.is_none_or(|t| LEFT + c.letters.width(t, true) < x - 14) {
            c.say(&t, x, y, Ink::Soft, false);
            hang(c, x - 7, y, 1);
        }
    }
    let mut y = head(c, look, TITLE, ROOM) - 1;
    let facts = [
        ("current", "flame", "day streak", u64::from(s.current_streak)),
        ("best", "best", "best", u64::from(s.best_streak)),
        ("total", "total", "total", s.contributions),
    ];
    let facts: Vec<_> = facts.into_iter().filter(|f| shown(f.0)).collect();
    let mut x = LEFT;
    for (i, &(key, icon, word, n)) in facts.iter().enumerate() {
        // what is left of the row, shared by the facts still to come
        let end = x + (OW as i64 - 8 - x) / (facts.len() - i) as i64;
        c.icon(icon, x, y - 1);
        let number = c.letters.fit(&look.value(key, grouped(n)), true, end - x - 11);
        x += 11 + c.say(&number, x + 11, y, Ink::Text, true);
        let label = c.letters.fit(look.word(key, word), false, end - x - 11);
        x += 3 + c.say(&label, x + 3, y, Ink::Soft, false) + 8;
    }
    if !facts.is_empty() {
        y += LINE + 2;
    }
    c.lines(&look.note, LEFT, y, ROOM, Ink::Text);
    for (i, &(month, n)) in s.months.iter().enumerate() {
        let middle = middle(i);
        let name = NAMES[(month as usize + 11) % 12];
        let key = name.to_lowercase();
        if let Some(&n) = lanterns.get(i) {
            hang(c, middle, FOOT + 1, n);
        }
        // this month stands out from the ones that are over
        let (number, word) = if i + 1 == s.months.len() { (Ink::Title, Ink::Title) } else { (Ink::Text, Ink::Soft) };
        if shown("counts") {
            let t = c.letters.fit(&look.value(&key, short(n)), true, APART - 1);
            c.say(&t, middle - c.letters.width(&t, true) / 2, COUNTS, number, true);
        }
        if shown("months") {
            let t = c.letters.fit(look.word(&key, name), false, APART - 1);
            c.say(&t, middle - c.letters.width(&t, false) / 2, COUNTS + 9, word, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::{Widget, render as draw_card, sample};

    fn year(n: &[u64]) -> Vec<(u32, u64)> {
        n.iter().enumerate().map(|(i, &n)| (i as u32 + 1, n)).collect()
    }

    #[test]
    fn a_tree_is_as_tall_as_its_month() {
        let of = |n: &[u64]| sizes(&year(n));
        assert_eq!(of(&[0, 1, 5, 10, 25, 50, 75, 99, 100]), [0, 1, 1, 1, 4, 8, 11, 14, 15]);
        assert_eq!(of(&[7, 3, 7]), [14, 7, 15], "of two best months the later one");
        assert_eq!(of(&[0; 12]), [0; 12], "a year without contributions has no best month");
        assert_eq!(of(&[0, 1]), [0, 15]);
        assert!(sizes(&[]).is_empty());
        assert_eq!([1, 8, 14, 15].map(high), [12, 40, 64, 64]);
    }

    #[test]
    fn a_lantern_is_five_days_in_a_row() {
        assert_eq!(lanterns(&[0, 4, 5, 9, 10, 29, 31]), [0, 0, 1, 1, 2, 5, 6]);
    }

    #[test]
    fn counts_fit_under_their_tree() {
        let a = Assets::embedded().unwrap();
        for (n, t) in [(0, "0"), (999, "999"), (1893, "1.8k"), (12_345, "12k"), (999_999, "999k"), (1_250_000, "1.2M"), (88_000_000, "88M")] {
            assert_eq!(short(n), t);
            assert!(a.letters.width(t, true) < APART, "{t}");
        }
    }

    /// The sheets are painted for this code: every tree stands on its row and is as tall as it says, and everybody has
    /// a picture in every frame.
    #[test]
    fn the_sheets_hold_what_the_card_asks_for() {
        let a = Assets::embedded().unwrap();
        for night in [false, true] {
            let sheet = |name: &str, cell| Sheet::new(a.own_pieces(&format!("forest/{name}"), night).unwrap(), cell);
            let trees = sheet("trees", TREE);
            assert_eq!((trees.img.w, trees.img.h), (12 * trees.w, SIZES * trees.h));
            for month in 0..12 {
                for size in 0..SIZES {
                    let rows: Vec<i64> = trees.cell(size, month, (160, FOOT)).map(|(i, _)| (i / OW) as i64).collect();
                    let (top, foot) = (*rows.iter().min().unwrap(), *rows.iter().max().unwrap());
                    assert!((FOOT - 1..=FOOT + 1).contains(&foot), "month {month} size {size}: foot {foot}");
                    assert!(size == 0 || (FOOT - top - high(size)).abs() <= 6, "month {month} size {size}: {} high", FOOT - top);
                }
            }
            let (life, walk) = (sheet("life", LIFE), sheet("walk", LIFE));
            assert_eq!((life.img.w, life.img.h, walk.img.w, walk.img.h), (8 * life.w, (WINDOW + 1) * life.h, 48 * walk.w, 12 * walk.h));
            for (s, rows, frames) in [(&life, WINDOW + 1, 8), (&walk, 12, 48)] {
                for (row, frame) in (0..rows).flat_map(|r| (0..frames).map(move |f| (r, f))) {
                    assert!(s.cell(row, frame, (160, 80)).count() > 20, "row {row} frame {frame}");
                }
            }
        }
    }

    /// Lanterns light what is there in colors the picture already has: more than 256 and a card takes far longer.
    #[test]
    fn every_year_keeps_to_256_colors() {
        let a = Assets::embedded().unwrap();
        for last in 1..=12u32 {
            for night in [false, true] {
                let months = (1..=12).map(|k| ((last + k - 1) % 12 + 1, u64::from(k * k) * 7)).collect();
                let s = UserStats { months, month_runs: vec![0, 5, 10, 15, 20, 25, 30, 9, 11, 0, 5, 30], ..sample() };
                let img = draw_card(&a, Widget::Forest, &Look { night, ..Default::default() }, &s).unwrap().first();
                let colors: BTreeSet<_> = img.px.iter().collect();
                assert!(colors.len() <= 256, "{last} night={night}: {} colors", colors.len());
                assert!(img.px.iter().all(|p| p[3] == 255), "no see-through pixels in a finished card");
            }
        }
    }

    #[test]
    fn no_word_and_no_mark_is_over_the_owl() {
        let a = Assets::embedded().unwrap();
        for best in 0..12 {
            for runs in [vec![0; 12], vec![5; 12]] {
                let months = (0..12).map(|i| (i as u32 + 1, if i == best { 900 } else { 100 })).collect();
                let s = UserStats { months, month_runs: runs, ..sample() };
                let d = draw_card(&a, Widget::Forest, &Look::default(), &s).unwrap();
                let planted = d.planted.as_ref().unwrap();
                let owl = planted.neighbors.iter().find(|n| n.row == OWL).unwrap();
                let bare = planted.stand_in(0, &d.backdrop.first);
                for (i, p) in planted.life.cell(OWL, owl.ahead % 8, owl.at) {
                    assert_eq!(d.layer.px[i][3], 0, "best {best}: words over the owl");
                    assert!(planted.light[i] > 0 || bare.px[i] == p || d.backdrop.first.px[i][3] != 255, "best {best}: the owl is hidden");
                }
            }
        }
    }

    #[test]
    fn the_painting_s_own_folk_are_in_front_of_the_trees() {
        let a = Assets::embedded().unwrap();
        for movement in [false, true] {
            let d = draw_card(&a, Widget::Forest, &Look { movement, ..Default::default() }, &sample()).unwrap();
            let planted = d.planted.as_ref().unwrap();
            let pictures = d.backdrop.frames().unwrap();
            assert_eq!(pictures.len(), if movement { 48 } else { 8 });
            let mut met = 0;
            for (at, picture) in pictures.iter().enumerate() {
                let got = planted.stand_in(at, picture);
                for i in (0..picture.px.len()).filter(|&i| picture.px[i][3] != 255 && planted.light[i] == 0) {
                    assert_eq!(got.px[i][..3], picture.px[i][..3], "frame {at} pixel {i}");
                    met += usize::from(planted.trees.px[i][3] != 0);
                }
            }
            assert!(met > 20, "somebody passes a tree: {met}");
        }
    }
}
