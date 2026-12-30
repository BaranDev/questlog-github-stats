//! Embedded art and fonts. A scene is a folder of finished pictures, one for each card, by day and by night, standing
//! or moving: their frames one under the other, words left out. Everything a card adds is drawn over them. The README
//! banners in decorations/ are the same kind of picture, and so are the paintings in own/, for the cards that look the
//! same in every scene.
use crate::BoxError;
use crate::canvas::{Image, Rgb};
use crate::card::EDGE;
use crate::encode::{self, Tail};
use crate::letters::{Letters, Mask, stamp};
use crate::text::Font;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

pub mod embedded {
    include!(concat!(env!("OUT_DIR"), "/art_files.rs"));
}
/// A painting as it is saved under art/, "forest/streak-small-move.webp".
pub fn file(name: &str) -> Option<&'static [u8]> {
    embedded::FILES.iter().find(|(n, _)| *n == name).map(|(_, bytes)| *bytes)
}

static TEXT_FONT: &[u8] = include_bytes!("../fonts/Tiny5-Regular.ttf");

pub const OW: usize = 320;
pub const OH: usize = 128;
/// How long a frame shows. The flames repeat after 8 frames, creatures on the move after 48.
pub const FRAME_MS: u16 = 110;
/// The pictures of a scene: a card, or a fire of the streak card.
pub const PICTURES: [&str; 6] = ["stats", "languages", "streak-none", "streak-small", "streak-steady", "streak-bonfire"];
/// The four colors every flame is painted in, for fire=themed to replace.
const FLAME: [Rgb; 4] = [[176, 58, 28], [226, 114, 34], [246, 192, 64], [255, 240, 180]];
/// Where a card comes from, for whoever sees it without its link; mark=off leaves it out.
const MARK: &str = "questlog.cc";
pub(crate) const MARK_INK: Rgb = [0xD6, 0xC2, 0x98];
/// Backdrops kept ready. One takes about 0.2 MB, and its tails 0.02 to 0.1 MB.
const KEPT: usize = 400;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct DecorationTitle {
    pub x: i64,
    pub y: i64,
    pub w: i64,
    pub align: Align,
    /// Rows from the title's top to the first small line under it.
    #[serde(default = "below")]
    pub below: i64,
}

fn below() -> i64 {
    23
}

#[derive(Deserialize)]
struct DecorationFile {
    height: usize,
    title: DecorationTitle,
    #[serde(default)]
    letters_only: bool,
}

/// A README banner: 320 wide, its own height, and the place of its title.
pub struct Decoration {
    pub height: usize,
    pub title: DecorationTitle,
    /// Heads the newsletter's letters and is not offered as a banner.
    pub letters_only: bool,
    day: &'static [u8],
    night: &'static [u8],
}

/// Where the streak's words stand: beside or under the fire, wherever the scene is calm.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Block {
    pub x: i64,
    pub y: i64,
    pub w: i64,
}

/// Where the mark stands on each card: its left edge and the top row of its capitals, on calm ground nobody walks over.
#[derive(Clone, Copy, Debug, Deserialize)]
struct Marks {
    stats: (i64, i64),
    languages: (i64, i64),
    streak: (i64, i64),
}

#[derive(Clone, Debug, Deserialize)]
struct SceneFile {
    streak: Block,
    /// How far right the rows of the stats and the languages card may run before they reach the fire.
    stats: i64,
    languages: i64,
    mark: Marks,
    /// The scene's own fire, dark to bright.
    fire: [String; 4],
}

pub struct Scene {
    pub name: String,
    pub streak: Block,
    pub stats_right: i64,
    pub languages_right: i64,
    mark: Marks,
    fire: [Rgb; 4],
    files: HashMap<String, &'static [u8]>,
}

impl Scene {
    /// Where the mark stands on this picture, one of PICTURES.
    pub fn mark(&self, picture: &str) -> (i64, i64) {
        match picture {
            "stats" => self.mark.stats,
            "languages" => self.mark.languages,
            _ => self.mark.streak,
        }
    }
}

/// Which picture of a scene, and how it is shown.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Shot {
    pub scene: String,
    /// One of PICTURES.
    pub picture: &'static str,
    pub night: bool,
    /// Creatures walk, hop and fly in a loop of 48 frames; without it they stand, and the loop is 8.
    pub movement: bool,
    pub themed: bool,
    pub chunky: bool,
    /// Where the mark stands, if it is shown.
    pub mark: Option<(i64, i64)>,
}

impl Shot {
    fn ending(&self) -> &'static str {
        match (self.night, self.movement) {
            (false, false) => "",
            (true, false) => "-night",
            (false, true) => "-move",
            (true, true) => "-night-move",
        }
    }
}

/// A picture without words, ready to be used by any number of cards: only the words differ from person to person, so
/// the frames after the first are compressed once and shared.
pub struct Backdrop {
    pub first: Image,
    /// Pixels that ever change. Words may only stand on the others, or every frame has to be drawn with them.
    pub moves: Vec<bool>,
    source: &'static [u8],
    recolor: Option<[Rgb; 4]>,
    chunky: bool,
    mark: Option<Mark>,
    tails: Mutex<HashMap<u8, Arc<Tail>>>,
}

impl Backdrop {
    fn load(source: &'static [u8], h: usize, recolor: Option<[Rgb; 4]>, chunky: bool, mark: Option<Mark>) -> Result<Backdrop, BoxError> {
        let mut b = Backdrop { first: Image::new(OW, h), moves: vec![false; OW * h], source, recolor, chunky, mark, tails: Mutex::default() };
        let mut frames = b.frames()?;
        for f in &frames[1..] {
            for (m, (a, c)) in b.moves.iter_mut().zip(frames[0].px.iter().zip(&f.px)) {
                *m |= a != c;
            }
        }
        b.first = frames.swap_remove(0);
        Ok(b)
    }

    /// Every frame, unpacked.
    pub fn frames(&self) -> Result<Vec<Image>, BoxError> {
        let all = Image::decode(self.source)?;
        let h = self.first.h;
        if all.w != OW || all.h % h != 0 || all.h == 0 {
            return Err(format!("a picture must be frames of {OW}x{h} one under the other, got {}x{}", all.w, all.h).into());
        }
        Ok(all
            .px
            .chunks(OW * h)
            .map(|px| {
                let f = Image { w: OW, h, px: px.to_vec() };
                let f = match self.recolor {
                    Some(to) => f.map_colors(|c| FLAME.iter().position(|&q| q == c).map_or(c, |i| to[i])),
                    None => f,
                };
                let mut f = if self.chunky { f.chunky() } else { f };
                if let Some(mark) = &self.mark {
                    mark.draw(&mut f);
                }
                f
            })
            .collect())
    }

    /// The frames after the first at `scale`, compressed on first use.
    pub fn tail(&self, scale: u8) -> Result<Arc<Tail>, BoxError> {
        if let Some(t) = self.tails.lock().expect("tails").get(&scale) {
            return Ok(t.clone());
        }
        let t = Arc::new(encode::tail(&self.frames()?, scale, FRAME_MS)?);
        Ok(self.tails.lock().expect("tails").entry(scale).or_insert(t).clone())
    }
}

/// The mark, ready to be drawn: like the cards' words, but dimmer.
pub struct Mark {
    mask: Mask,
    at: (i64, i64),
}

impl Mark {
    pub fn draw(&self, img: &mut Image) {
        stamp(img, &self.mask, self.at.0, self.at.1, &[MARK_INK], EDGE, 0);
    }
}

pub struct Assets {
    pub scenes: HashMap<String, Scene>,
    pub decorations: HashMap<String, Decoration>,
    pub letters: Letters,
    /// What art/own/ holds, by its path there without the ending: quests/board-night-move, forest/12, forest/trees-12.
    own: HashMap<String, &'static [u8]>,
    backdrops: RwLock<HashMap<Shot, Arc<Backdrop>>>,
}

fn hex(s: &str) -> Result<Rgb, BoxError> {
    let s = s.trim_start_matches('#');
    if s.len() != 6 {
        return Err(format!("bad color {s:?}").into());
    }
    let ch = |i: usize| u8::from_str_radix(&s[i..i + 2], 16);
    Ok([ch(0)?, ch(2)?, ch(4)?])
}

/// decorations/<name>/decoration.json with day.webp and night.webp beside it.
fn decorations(files: &[(&str, &'static [u8])]) -> Result<HashMap<String, Decoration>, BoxError> {
    let mut out = HashMap::new();
    for (path, bytes) in files {
        let Some(name) = path.strip_prefix("decorations/").and_then(|p| p.strip_suffix("/decoration.json")) else { continue };
        let df: DecorationFile = serde_json::from_slice(bytes).map_err(|e| format!("{path}: {e}"))?;
        let picture = |time: &str| {
            let file = format!("decorations/{name}/{time}.webp");
            files.iter().find(|(p, _)| *p == file).map(|(_, b)| *b).ok_or(format!("{file} missing"))
        };
        out.insert(name.to_string(), Decoration { height: df.height, title: df.title, letters_only: df.letters_only, day: picture("day")?, night: picture("night")? });
    }
    Ok(out)
}

impl Assets {
    pub fn embedded() -> Result<Assets, BoxError> {
        Assets::from_files(embedded::FILES)
    }

    /// `files` are (path under art/, bytes): <scene>/scene.json and <scene>/<picture>[-night][-move].webp. A scene that
    /// lacks a picture fails here, naming it, not when somebody asks for the card.
    pub fn from_files(files: &[(&str, &'static [u8])]) -> Result<Assets, BoxError> {
        let mut scenes = HashMap::new();
        for (path, bytes) in files {
            let Some(name) = path.strip_suffix("/scene.json") else { continue };
            let sf: SceneFile = serde_json::from_slice(bytes).map_err(|e| format!("{path}: {e}"))?;
            let prefix = format!("{name}/");
            let mut fire = FLAME;
            for (to, c) in fire.iter_mut().zip(&sf.fire) {
                *to = hex(c)?;
            }
            let scene = Scene {
                name: name.to_string(),
                streak: sf.streak,
                stats_right: sf.stats,
                languages_right: sf.languages,
                mark: sf.mark,
                fire,
                files: files
                    .iter()
                    .filter_map(|(p, b)| Some((p.strip_prefix(&prefix)?.strip_suffix(".webp")?.to_string(), *b)))
                    .collect(),
            };
            for p in PICTURES {
                for end in ["", "-night", "-move", "-night-move"] {
                    if !scene.files.contains_key(&format!("{p}{end}")) {
                        return Err(format!("{name}: {p}{end}.webp missing").into());
                    }
                }
            }
            scenes.insert(name.to_string(), scene);
        }
        Ok(Assets {
            scenes,
            decorations: decorations(files)?,
            letters: Letters::new(Font::from_bytes(TEXT_FONT, 8)?),
            own: files.iter().filter_map(|(p, b)| Some((p.strip_prefix("own/")?.strip_suffix(".webp")?.to_string(), *b))).collect(),
            backdrops: RwLock::default(),
        })
    }

    pub fn backdrop(&self, shot: &Shot) -> Option<Arc<Backdrop>> {
        let scene = self.scene(&shot.scene)?;
        let name = format!("{}{}", shot.picture, shot.ending());
        self.kept(shot, &name, || Backdrop::load(scene.files.get(&name).ok_or("missing")?, OH, shot.themed.then_some(scene.fire), shot.chunky, self.mark(shot.mark)))
    }

    /// The mark at this place, if it is shown.
    pub fn mark(&self, at: Option<(i64, i64)>) -> Option<Mark> {
        at.map(|at| Mark { mask: self.letters.line(MARK, false), at })
    }

    /// The painting of a card that has its own, such as quests/board or forest/12.
    pub fn own_backdrop(&self, painting: &str, night: bool, movement: bool, chunky: bool, mark: Option<(i64, i64)>) -> Option<Arc<Backdrop>> {
        let shot = Shot { scene: format!("own/{painting}"), picture: "own", night, movement, themed: false, chunky, mark };
        let name = format!("{painting}{}", shot.ending());
        self.kept(&shot, &name, || Backdrop::load(self.own.get(&name).ok_or("missing")?, OH, None, chunky, self.mark(mark)))
    }

    /// The pieces that go with such a painting, all in one picture.
    pub fn own_pieces(&self, name: &str, night: bool) -> Option<Image> {
        let name = format!("{name}{}", if night { "-night" } else { "" });
        let load = || Image::decode(self.own.get(&name).ok_or("missing")?);
        load().inspect_err(|e| crate::error!("art", "own/{name}: {e}")).ok()
    }

    /// The height of a README banner and its own spot for a title: a painted one, or a scene.
    pub fn banner_room(&self, name: &str) -> Option<(usize, DecorationTitle)> {
        match self.decorations.get(name) {
            Some(d) => Some((d.height, d.title)),
            None => self.scene(name).map(|_| (OH, DecorationTitle { x: 10, y: 7, w: 200, align: Align::Left, below: below() })),
        }
    }

    /// The picture of a README banner.
    pub fn banner(&self, name: &str, night: bool, chunky: bool) -> Option<Arc<Backdrop>> {
        let Some(d) = self.decorations.get(name) else {
            return self.backdrop(&Shot { scene: name.into(), picture: "stats", night, movement: false, themed: false, chunky, mark: None });
        };
        let shot = Shot { scene: format!("decorations/{name}"), picture: "banner", night, movement: false, themed: false, chunky, mark: None };
        self.kept(&shot, if night { "night" } else { "day" }, || Backdrop::load(if night { d.night } else { d.day }, d.height, None, chunky, None))
    }

    /// `shot` as it was unpacked before, else as `load` unpacks it now.
    fn kept(&self, shot: &Shot, name: &str, load: impl FnOnce() -> Result<Backdrop, BoxError>) -> Option<Arc<Backdrop>> {
        if let Some(b) = self.backdrops.read().expect("backdrops").get(shot) {
            return Some(b.clone());
        }
        let b = Arc::new(load().inspect_err(|e| crate::error!("art", "{}/{name}: {e}", shot.scene)).ok()?);
        let mut kept = self.backdrops.write().expect("backdrops");
        if kept.len() >= KEPT {
            kept.clear(); // every picture of every scene fits; only a mix of the rarer options gets here
        }
        Some(kept.entry(shot.clone()).or_insert(b).clone())
    }

    pub fn scene(&self, name: &str) -> Option<&Scene> {
        self.scenes.get(name)
    }

    pub fn scene_names(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.scenes.keys().map(String::as_str).collect();
        v.sort();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(scene: &str, picture: &'static str) -> Shot {
        Shot { scene: scene.into(), picture, night: false, movement: false, themed: false, chunky: false, mark: None }
    }

    fn leak(img: &Image) -> &'static [u8] {
        Box::leak(img.to_png().into_boxed_slice())
    }

    /// A scene whose every picture is `frames` flat colors.
    fn flat(frames: &[Rgb]) -> Vec<(String, &'static [u8])> {
        let mut img = Image::new(OW, OH * frames.len());
        for (i, c) in frames.iter().enumerate() {
            img.fill_rect(0, (i * OH) as i64, OW as i64, ((i + 1) * OH) as i64 - 1, *c);
        }
        let json = r##"{"streak":{"x":4,"y":4,"w":132},"stats":153,"languages":118,"mark":{"stats":[270,117],"languages":[270,117],"streak":[270,117]},"fire":["#010101","#020202","#030303","#040404"]}"##;
        let mut files: Vec<(String, &'static [u8])> = vec![("t/scene.json".into(), json.as_bytes())];
        for p in PICTURES {
            files.extend(["", "-night", "-move", "-night-move"].map(|end| (format!("t/{p}{end}.webp"), leak(&img))));
        }
        files
    }

    fn load(files: &[(String, &'static [u8])]) -> Result<Assets, BoxError> {
        Assets::from_files(&files.iter().map(|(p, b)| (p.as_str(), *b)).collect::<Vec<_>>())
    }

    #[test]
    fn every_scene_stands_and_moves_by_day_and_by_night() {
        let a = Assets::embedded().unwrap();
        assert_eq!(a.scenes.len(), 16);
        for scene in a.scene_names() {
            for picture in PICTURES {
                for (night, movement) in [(false, false), (true, false), (false, true), (true, true)] {
                    let b = a.backdrop(&Shot { night, movement, ..shot(scene, picture) }).unwrap_or_else(|| panic!("{scene} {picture}"));
                    assert_eq!(b.frames().unwrap().len(), if movement { 48 } else { 8 }, "{scene} {picture}");
                    assert!(b.moves.iter().any(|&m| m), "{scene} {picture} night={night}: something moves");
                }
            }
        }
    }

    #[test]
    fn nothing_moves_where_the_streak_s_words_stand() {
        let a = Assets::embedded().unwrap();
        for s in a.scenes.values() {
            for picture in &PICTURES[2..] {
                let b = a.backdrop(&Shot { movement: true, ..shot(&s.name, picture) }).unwrap();
                let Block { x, y, w } = s.streak;
                let busy = (y..y + 52).flat_map(|py| (x..x + w).map(move |px| (px, py))).find(|&(px, py)| b.moves[py as usize * OW + px as usize]);
                assert!(busy.is_none(), "{} {picture}: {busy:?}", s.name);
            }
        }
    }

    #[test]
    fn a_missing_picture_is_named_at_start() {
        let mut files = flat(&[[9, 9, 9]]);
        assert!(load(&files).is_ok());
        files.retain(|(p, _)| p != "t/stats-night.webp");
        assert_eq!(load(&files).err().unwrap().to_string(), "t: stats-night.webp missing");
    }

    #[test]
    fn themed_fire_recolors_the_flames_and_nothing_else() {
        let a = load(&flat(&[FLAME[2], [9, 9, 9]])).unwrap();
        let of = |themed| a.backdrop(&Shot { themed, ..shot("t", "stats") }).unwrap();
        assert_eq!(of(false).first.px[0][..3], FLAME[2]);
        assert_eq!(of(true).first.px[0][..3], [3, 3, 3]);
        assert_eq!(of(true).frames().unwrap()[1].px[0][..3], [9, 9, 9]);
        assert!(of(true).moves.iter().all(|&m| m));
    }

    #[test]
    fn a_backdrop_is_made_once() {
        let a = Assets::embedded().unwrap();
        let (one, two) = (a.backdrop(&shot("forest", "stats")).unwrap(), a.backdrop(&shot("forest", "stats")).unwrap());
        assert!(Arc::ptr_eq(&one, &two) && Arc::ptr_eq(&one.tail(2).unwrap(), &two.tail(2).unwrap()));
        assert!(a.backdrop(&shot("nowhere", "stats")).is_none());
    }
}
