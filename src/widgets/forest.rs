//! /forest: the last twelve months as twelve trees, each in the weather of its month and as big as the month was. The
//! ground is painted for every month a year can end with, and so is every tree in every size, where it stands.
use crate::canvas::Image;
use crate::card::{Card, Ink, LINE};
use crate::fmt::{compact, grouped};
use crate::scene::{Assets, OH, OW};
use crate::stats::UserStats;
use crate::widgets::{Drawn, LEFT, Look, head, layer};

pub const TITLE: &str = "Contribution Forest";
/// Room for the title and the line under it.
pub const ROOM: i64 = 230;

pub(super) const NAMES: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const PLACES: usize = 12;
/// The middle of the first tree, and from one tree to the next.
const FIRST: i64 = 17;
const APART: i64 = 26;
/// The row each tree stands on.
const FEET: [i64; PLACES] = [97, 100, 96, 101, 97, 99, 101, 97, 100, 96, 101, 98];
/// One tree in the sheet of trees, twelve places wide and six sizes high; a tree's foot is `UP` rows down.
const CELL_W: usize = 84;
const CELL_H: usize = 88;
const UP: i64 = 80;
/// Alpha in the pictures: a tree or the ground, against the shade a tree throws or a creature in front of it.
const SOLID: u8 = 255;
const COUNTS: i64 = 109;

/// The trees of one person's year, and whether the finished picture gets bigger pixels.
pub struct Planted {
    trees: Image,
    chunky: bool,
}

impl Planted {
    /// The picture with its trees, behind the creatures and whatever falls or flies.
    pub fn stand_in(&self, picture: &Image) -> Image {
        let px = picture.px.iter().zip(&self.trees.px).map(|(&p, &t)| {
            let [r, g, b, _] = if p[3] == SOLID && t[3] != 0 { t } else { p };
            [r, g, b, 255]
        });
        let img = Image { w: picture.w, h: picture.h, px: px.collect() };
        if self.chunky { img.chunky() } else { img }
    }
}

/// How big each month's tree is: 0 a sign on empty ground, 1 a sapling, up to 4, and 5 for the best month.
fn sizes(months: &[(u32, u64)]) -> Vec<usize> {
    let most = months.iter().map(|m| m.1).max().unwrap_or(0);
    let best = months.iter().rposition(|m| m.1 == most);
    let size = |(i, &(_, n)): (usize, &(u32, u64))| match n as f64 / most.max(1) as f64 {
        _ if n == 0 => 0,
        _ if Some(i) == best => 5,
        share if share <= 0.12 => 1,
        share if share <= 0.28 => 2,
        share if share <= 0.52 => 3,
        _ => 4,
    };
    months.iter().enumerate().map(size).collect()
}

/// The trees where they stand: the shade under them first, then the trees from the back to the front.
fn plant(sheet: &Image, sizes: &[usize]) -> Image {
    let mut out = Image::new(OW, OH);
    let mut order: Vec<usize> = (0..sizes.len().min(PLACES)).collect();
    order.sort_by_key(|&i| FEET[i]);
    for solid in [false, true] {
        for &i in &order {
            let (left, top) = (FIRST + APART * i as i64 - CELL_W as i64 / 2, FEET[i] - UP);
            for (y, x) in (0..CELL_H).flat_map(|y| (0..CELL_W).map(move |x| (y, x))) {
                let p = sheet.px[(sizes[i] * CELL_H + y) * sheet.w + i * CELL_W + x];
                let (px, py) = (left + x as i64, top + y as i64);
                if p[3] != 0 && (p[3] == SOLID) == solid && (0..OW as i64).contains(&px) && (0..OH as i64).contains(&py) {
                    out.px[py as usize * OW + px as usize] = p;
                }
            }
        }
    }
    out
}

/// `words` over the forest of these months; without any, over the bare ground of a year that ends in December.
pub fn draw(assets: &Assets, look: &Look, months: &[(u32, u64)], words: impl FnOnce(&mut Card)) -> Option<Drawn> {
    let layer = layer(assets, look, words)?;
    let last = months.last().map_or(12, |m| m.0);
    let trees = if months.is_empty() {
        Image::new(OW, OH)
    } else {
        plant(&assets.own_pieces(&format!("forest/trees-{last}"), look.night)?, &sizes(months))
    };
    let backdrop = assets.own_backdrop(&format!("forest/{last}"), look.night, look.movement && look.animate, false)?;
    let planted = Some(Planted { trees, chunky: look.chunky });
    Some(Drawn { layer, backdrop, planted, animate: look.animate, scale: look.scale })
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
        let middle = FIRST + APART * i as i64;
        let name = NAMES[(month as usize + 11) % 12];
        let key = name.to_lowercase();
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

    #[test]
    fn a_tree_is_as_big_as_its_month() {
        let year = |n: &[u64]| n.iter().enumerate().map(|(i, &n)| (i as u32 + 1, n)).collect::<Vec<_>>();
        assert_eq!(sizes(&year(&[0, 12, 13, 28, 29, 52, 53, 99, 100])), [0, 1, 2, 2, 3, 3, 4, 4, 5]);
        assert_eq!(sizes(&year(&[7, 3, 7])), [4, 3, 5], "of two best months the later one");
        assert_eq!(sizes(&year(&[0; 12])), [0; 12], "a year without contributions has no best month");
        assert_eq!(sizes(&year(&[0, 1])), [0, 5]);
        assert!(sizes(&[]).is_empty());
    }

    #[test]
    fn counts_fit_under_their_tree() {
        let a = Assets::embedded().unwrap();
        for (n, t) in [(0, "0"), (999, "999"), (1893, "1.8k"), (12_345, "12k"), (999_999, "999k"), (1_250_000, "1.2M"), (88_000_000, "88M")] {
            assert_eq!(short(n), t);
            assert!(a.letters.width(t, true) < APART, "{t}");
        }
    }

    /// The sheets are painted for this code: every tree stands on its row, whole, in every size, month and light.
    #[test]
    fn every_year_has_its_trees() {
        let a = Assets::embedded().unwrap();
        for last in 1..=12u32 {
            for night in [false, true] {
                let sheet = a.own_pieces(&format!("forest/trees-{last}"), night).unwrap();
                assert_eq!((sheet.w, sheet.h), (PLACES * CELL_W, 6 * CELL_H));
                for size in 0..6 {
                    let img = plant(&sheet, &[size; PLACES]);
                    for (i, &foot) in FEET.iter().enumerate() {
                        let x = (FIRST + APART * i as i64) as usize;
                        let near = |y: usize| (x - 6..=(x + 6).min(OW - 1)).any(|x| img.px[y * OW + x][3] == SOLID);
                        assert!((foot as usize - 3..=foot as usize + 1).any(near), "{last} night={night} size {size} place {i}: nothing on row {foot}");
                    }
                }
            }
        }
    }

    #[test]
    fn creatures_walk_in_front_of_the_trees() {
        let a = Assets::embedded().unwrap();
        let d = draw_card(&a, Widget::Forest, &Look { movement: true, ..Default::default() }, &sample()).unwrap();
        let (trees, pictures) = (&d.planted.as_ref().unwrap().trees, d.backdrop.frames().unwrap());
        let mut met = 0;
        for (picture, card) in pictures.iter().zip(d.frames().unwrap()) {
            for i in 0..picture.px.len() {
                let (p, t, got) = (picture.px[i], trees.px[i], card.px[i]);
                assert_eq!(got[3], 255, "no see-through pixels in a finished card");
                if d.layer.px[i][3] == 0 {
                    let want = if p[3] == SOLID && t[3] != 0 { t } else { p };
                    assert_eq!(got[..3], want[..3]);
                    met += usize::from(p[3] != SOLID && t[3] == SOLID);
                }
            }
        }
        assert!(met > 200, "somebody passes a tree: {met}");
    }
}
