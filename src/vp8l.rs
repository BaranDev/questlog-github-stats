//! A lossless WebP encoder for one kind of picture: few colors, every pixel enlarged to a square. A general encoder has
//! to find out again, a million pixels at a time, that each row and column repeats; this one looks at the small
//! picture and writes the repeats down as what they are. The format: https://developers.google.com/speed/webp/docs/webp_lossless_bitstream_specification
use crate::canvas::Image;

/// Offsets (left, up) with short codes of their own: code 1 is the pixel above, code 2 the one to the left.
#[rustfmt::skip]
const NEAR: [(i64, i64); 120] = [
    (0, 1), (1, 0), (1, 1), (-1, 1), (0, 2), (2, 0), (1, 2), (-1, 2), (2, 1), (-2, 1), (2, 2), (-2, 2), (0, 3), (3, 0),
    (1, 3), (-1, 3), (3, 1), (-3, 1), (2, 3), (-2, 3), (3, 2), (-3, 2), (0, 4), (4, 0), (1, 4), (-1, 4), (4, 1), (-4, 1),
    (3, 3), (-3, 3), (2, 4), (-2, 4), (4, 2), (-4, 2), (0, 5), (3, 4), (-3, 4), (4, 3), (-4, 3), (5, 0), (1, 5), (-1, 5),
    (5, 1), (-5, 1), (2, 5), (-2, 5), (5, 2), (-5, 2), (4, 4), (-4, 4), (3, 5), (-3, 5), (5, 3), (-5, 3), (0, 6), (6, 0),
    (1, 6), (-1, 6), (6, 1), (-6, 1), (2, 6), (-2, 6), (6, 2), (-6, 2), (4, 5), (-4, 5), (5, 4), (-5, 4), (3, 6), (-3, 6),
    (6, 3), (-6, 3), (0, 7), (7, 0), (1, 7), (-1, 7), (5, 5), (-5, 5), (7, 1), (-7, 1), (4, 6), (-4, 6), (6, 4), (-6, 4),
    (2, 7), (-2, 7), (7, 2), (-7, 2), (3, 7), (-3, 7), (7, 3), (-7, 3), (5, 6), (-5, 6), (6, 5), (-6, 5), (8, 0), (4, 7),
    (-4, 7), (7, 4), (-7, 4), (8, 1), (8, 2), (6, 6), (-6, 6), (8, 3), (5, 7), (-5, 7), (7, 5), (-7, 5), (8, 4), (6, 7),
    (-6, 7), (7, 6), (-7, 6), (8, 5), (7, 7), (-7, 7), (8, 6), (8, 7),
];
const LONGEST: usize = 4096;
/// The symbols of the first code: 256 colors, then how long a copy is. And of the distance code.
const GREEN: usize = 256 + 24;
const DISTANCES: usize = 40;

#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    held: u64,
    n: u32,
}

impl Bits {
    fn put(&mut self, v: u32, n: u32) {
        self.held |= u64::from(v) << self.n;
        self.n += n;
        while self.n >= 8 {
            self.out.push(self.held as u8);
            self.held >>= 8;
            self.n -= 8;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.out.push(self.held as u8);
        }
        self.out
    }
}

/// Code lengths of at most `most` bits for symbols that occur `freq` times.
fn lengths(freq: &[u32], most: u8) -> Vec<u8> {
    let mut freq = freq.to_vec();
    loop {
        let mut heap: std::collections::BinaryHeap<_> =
            freq.iter().enumerate().filter(|(_, f)| **f > 0).map(|(i, &f)| std::cmp::Reverse((f, i))).collect();
        let mut parent = vec![0usize; freq.len() * 2];
        let mut next = freq.len();
        while let (Some(std::cmp::Reverse((a, i))), Some(std::cmp::Reverse((b, j)))) = (heap.pop(), heap.pop()) {
            (parent[i], parent[j]) = (next, next);
            heap.push(std::cmp::Reverse((a + b, next)));
            next += 1;
            if heap.len() == 1 {
                break;
            }
        }
        let depth = |mut i: usize| {
            let mut d = 0;
            while parent[i] != 0 {
                (i, d) = (parent[i], d + 1);
            }
            d
        };
        let out: Vec<u8> = freq.iter().enumerate().map(|(i, &f)| if f > 0 { depth(i) } else { 0 }).collect();
        if out.iter().all(|&l| l <= most) {
            return out;
        }
        freq.iter_mut().filter(|f| **f > 0).for_each(|f| *f = *f / 2 + 1); // flatter, so the longest get shorter
    }
}

struct Code {
    lengths: Vec<u8>,
    bits: Vec<u32>,
}

impl Code {
    fn new(lengths: Vec<u8>) -> Code {
        let (mut bits, mut next) = (vec![0; lengths.len()], 0u32);
        for l in 1..=15u8 {
            for (i, _) in lengths.iter().enumerate().filter(|(_, x)| **x == l) {
                bits[i] = next.reverse_bits() >> (32 - u32::from(l));
                next += 1;
            }
            next <<= 1;
        }
        Code { lengths, bits }
    }

    /// Writes the code itself, then hands it back to write with.
    fn write(freq: &[u32], out: &mut Bits) -> Code {
        let used: Vec<usize> = (0..freq.len()).filter(|&i| freq[i] > 0).collect();
        if used.len() <= 1 && used.first().is_none_or(|&s| s < 256) {
            // a single symbol takes no bits at all
            out.put(0b101, 3);
            out.put(used.first().copied().unwrap_or(0) as u32, 8);
            return Code { lengths: vec![0; freq.len()], bits: vec![0; freq.len()] };
        }
        let mut freq = freq.to_vec();
        if used.len() == 1 {
            freq[0] = 1;
        }
        let code = Code::new(lengths(&freq, 15));
        // the lengths, runs shortened: (symbol, extra bits, how many)
        let mut runs: Vec<(usize, u32, u32)> = Vec::new();
        let l = &code.lengths;
        let (mut i, mut before) = (0, 8u8);
        while i < l.len() {
            let same = l[i..].iter().take_while(|&&x| x == l[i]).count();
            let n = match (l[i], same) {
                (0, 11..) => { let n = same.min(138); runs.push((18, n as u32 - 11, 7)); n }
                (0, 3..) => { runs.push((17, same as u32 - 3, 3)); same }
                (x, 3..) if x == before => { let n = same.min(6); runs.push((16, n as u32 - 3, 2)); n }
                (x, _) => { runs.push((x as usize, 0, 0)); if x > 0 { before = x } 1 }
            };
            i += n;
        }
        let mut f = vec![0u32; 19];
        runs.iter().for_each(|r| f[r.0] += 1);
        if f.iter().filter(|x| **x > 0).count() == 1 {
            let other = usize::from(f[0] > 0);
            f[other] = 1;
        }
        let small = Code::new(lengths(&f, 7));
        const ORDER: [usize; 19] = [17, 18, 0, 1, 2, 3, 4, 5, 16, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let n = ORDER.iter().rposition(|&s| small.lengths[s] > 0).map_or(4, |p| (p + 1).max(4));
        out.put(0, 1);
        out.put(n as u32 - 4, 4);
        ORDER[..n].iter().for_each(|&s| out.put(u32::from(small.lengths[s]), 3));
        out.put(0, 1); // lengths for the whole alphabet follow
        for (s, extra, bits) in runs {
            small.put(s, out);
            out.put(extra, bits);
        }
        code
    }

    fn put(&self, s: usize, out: &mut Bits) {
        out.put(self.bits[s], u32::from(self.lengths[s]));
    }
}

/// A length or a distance as its symbol, and the bits after it.
fn prefix(v: usize) -> (usize, u32, u32) {
    let d = v as u32 - 1;
    if d < 4 {
        return (d as usize, 0, 0);
    }
    let h = 31 - d.leading_zeros();
    (2 * h as usize + (d >> (h - 1) & 1) as usize, d & ((1 << (h - 1)) - 1), h - 1)
}

#[derive(Clone, Copy)]
enum Token {
    Color(u8),
    /// This many pixels again, from a distance given by its code.
    Copy(usize, usize),
}

/// What tokens cost in bits, as learned from a first try.
struct Costs {
    color: Vec<f32>,
    length: Vec<f32>,
    distance: Vec<f32>,
}

impl Costs {
    fn guess() -> Costs {
        Costs { color: vec![6.0; 256], length: vec![4.0; 24], distance: vec![3.0; DISTANCES] }
    }

    fn learned(green: &[u32], distance: &[u32]) -> Costs {
        let bits = |f: &[u32]| -> Vec<f32> {
            let all = f.iter().sum::<u32>().max(1) as f32;
            f.iter().map(|&n| (all / (n as f32).max(0.3)).log2().max(0.2)).collect()
        };
        let mut g = bits(green);
        let length = g.split_off(256);
        Costs { color: g, length, distance: bits(distance) }
    }

    fn length(&self, n: usize) -> f32 {
        let (s, _, extra) = prefix(n.min(LONGEST));
        self.length[s] + extra as f32
    }

    fn distance(&self, code: usize) -> f32 {
        let (s, _, extra) = prefix(code);
        self.distance[s] + extra as f32
    }
}

fn histogram(tokens: &[Token]) -> (Vec<u32>, Vec<u32>) {
    let (mut green, mut distance) = (vec![0; GREEN], vec![0; DISTANCES]);
    for t in tokens {
        match *t {
            Token::Color(c) => green[c as usize] += 1,
            Token::Copy(len, code) => {
                green[256 + prefix(len).0] += 1;
                distance[prefix(code).0] += 1;
            }
        }
    }
    (green, distance)
}

/// Where repeats are often found, right beside: (left, up) in the small picture.
const BESIDE: [(i64, i64); 9] = [(0, 1), (1, 1), (-1, 1), (2, 0), (0, 2), (2, 1), (-2, 1), (4, 0), (0, 4)];
/// How many earlier places that start with the same three pixels are tried. Three times as many save 0.5%.
const TRIES: usize = 4;
/// Inside a flat stretch at least this long nothing beats going on with it.
const FLAT: usize = 4;

/// The picture `px` (indexes into the colors, `w` wide) at ×`sc`, as tokens. Looks for repeats in the small picture:
/// a stretch seen before, anywhere above or to the left, was seen before enlarged too. Of `every` n rows only one is
/// written, to learn from.
fn tokens(px: &[u8], w: usize, sc: usize, every: usize, costs: &Costs) -> Vec<Token> {
    let wide = (w * sc) as i64;
    let mut short = [[0u8; 16]; 8];
    for (i, &(x, y)) in NEAR.iter().enumerate() {
        short[y as usize][(x + 7) as usize] = i as u8 + 1;
    }
    // the short code of an enlarged offset, or the plain distance after the 120 short ones
    let code = |dx: i64, dy: i64| {
        let (x, y) = (dx * sc as i64, dy * sc as i64);
        let near = if (-7..=8).contains(&x) && y < 8 { short[y as usize][(x + 7) as usize] as usize } else { 0 };
        if near > 0 { near } else { (y * wide + x) as usize + 120 }
    };
    let beside = BESIDE.map(|(dx, dy)| (dx, dy, code(dx, dy), costs.distance(code(dx, dy))));
    // what a copy of so many small pixels costs, without its distance; and a color with its square's first row
    let copy: Vec<f32> = (0..=w).map(|n| if n > 0 { costs.length(n * sc) } else { 0.0 }).collect();
    let left = costs.distance(2);
    let fill: Vec<f32> = (0..=w).map(|n| if n * sc > 1 { costs.length(n * sc - 1) + left } else { 0.0 }).collect();
    let mut out = Vec::with_capacity(px.len() / every);
    let mut down = 0;
    let flush = |out: &mut Vec<Token>, down: &mut usize| {
        while *down > 0 {
            let n = (*down).min(LONGEST);
            out.push(Token::Copy(n, 1));
            *down -= n;
        }
    };
    // where each three pixels in a row were last seen
    const SLOTS: usize = 1 << 13;
    let mut last = vec![u32::MAX; SLOTS];
    let mut before = vec![u32::MAX; px.len()];
    let slot = |p: &[u8]| p[..3].iter().fold(0, |h, &c| (h * 0x9E5 + c as usize) % 0x3FFF1) % SLOTS;
    let mut cost = vec![0f32; w + 1];
    let mut how = vec![(0usize, 0usize); w + 1]; // (pixels, distance code; 0 for a new color)
    let mut runs = vec![0usize; w + 1];
    let mut steps = Vec::with_capacity(w);
    for (y, row) in px.chunks(w).enumerate() {
        let start = y * w;
        if y % every != 0 {
            continue;
        }
        if y > 0 && px[start - w..start] == *row {
            down += sc * w * sc;
            continue;
        }
        flush(&mut out, &mut down);
        cost[1..].fill(f32::INFINITY);
        for x in (0..w).rev() {
            runs[x] = if x + 1 < w && row[x] == row[x + 1] { runs[x + 1] + 1 } else { 1 };
        }
        for x in 0..w {
            let (at, run) = (cost[x], runs[x]);
            let mut offer = |n: usize, c: f32, code: usize| {
                if at + c < cost[x + n] {
                    cost[x + n] = at + c;
                    how[x + n] = (n, code);
                }
            };
            let fresh = costs.color[row[x] as usize];
            offer(run, fresh + fill[run], 0);
            offer(1, fresh + fill[1], 0);
            if run >= FLAT && x > 0 && row[x - 1] == row[x] {
                continue;
            }
            let mut again = |from: usize, code: usize, distance: f32| {
                let (there, here) = (&px[from..(from / w + 1) * w], &row[x..]);
                let n = there.iter().zip(here).take_while(|(a, b)| a == b).count();
                if n > 0 {
                    offer(n, copy[n] + distance, code);
                    for m in 1..n.min(4) {
                        offer(m, copy[m] + distance, code);
                    }
                }
                n
            };
            for &(dx, dy, code, distance) in &beside {
                let from = x as i64 - dx;
                if from >= 0 && from < w as i64 && dy <= y as i64 {
                    again((y as i64 - dy) as usize * w + from as usize, code, distance);
                }
            }
            if x + 3 <= w {
                let s = slot(&row[x..]);
                let (mut from, mut best) = (last[s], 2);
                for _ in 0..TRIES {
                    if from == u32::MAX {
                        break;
                    }
                    let f = from as usize;
                    if x + best < w && f % w + best < w && px[f + best] == row[x + best] {
                        let c = code(x as i64 - (f % w) as i64, (y - f / w) as i64);
                        best = best.max(again(f, c, costs.distance(c)));
                    }
                    from = before[f];
                }
                before[start + x] = last[s];
                last[s] = (start + x) as u32;
            }
        }
        steps.clear();
        let mut x = w;
        while x > 0 {
            steps.push((x - how[x].0, how[x]));
            x -= how[x].0;
        }
        for &(x, (n, code)) in steps.iter().rev() {
            if code == 0 {
                out.push(Token::Color(row[x]));
            }
            let (mut rest, code) = if code == 0 { (n * sc - 1, 2) } else { (n * sc, code) };
            while rest > 0 {
                out.push(Token::Copy(rest.min(LONGEST), code));
                rest -= rest.min(LONGEST);
            }
        }
        down += (sc - 1) * w * sc;
    }
    flush(&mut out, &mut down);
    out
}

/// The colors in an order where each is close to the one before: they are written as differences.
fn in_steps(mut colors: Vec<[u8; 4]>) -> Vec<[u8; 4]> {
    let away = |a: [u8; 4], b: [u8; 4]| (0..4).map(|c| u32::from(a[c].wrapping_sub(b[c]).min(b[c].wrapping_sub(a[c])))).sum::<u32>();
    let mut at = [0; 4];
    for i in 0..colors.len() {
        let next = (i..colors.len()).min_by_key(|&k| away(colors[k], at)).expect("a color");
        colors.swap(i, next);
        at = colors[i];
    }
    colors
}

/// `im` with every pixel `sc` times as wide and tall, as the content of a VP8L chunk; None when it has more than 256
/// colors or is too large for the format.
pub fn encode(im: &Image, sc: usize) -> Option<Vec<u8>> {
    let (w, h) = (im.w * sc, im.h * sc);
    if w == 0 || h == 0 || w > 1 << 14 || h > 1 << 14 {
        return None;
    }
    let mut seen: std::collections::HashMap<[u8; 4], u8> = std::collections::HashMap::new();
    let mut newest = None;
    for &p in &im.px {
        if newest != Some(p) {
            seen.insert(p, 0);
            newest = Some(p);
        }
        if seen.len() > 256 {
            return None;
        }
    }
    let mut colors: Vec<[u8; 4]> = seen.keys().copied().collect();
    colors.sort_unstable();
    let mut colors = in_steps(colors);
    colors.iter().enumerate().for_each(|(i, c)| *seen.get_mut(c).expect("a color seen") = i as u8);
    let mut newest = ([0; 4], None);
    let px: Vec<u8> = im
        .px
        .iter()
        .map(|&p| match newest {
            (q, Some(i)) if q == p => i,
            _ => {
                newest = (p, Some(seen[&p]));
                seen[&p]
            }
        })
        .collect();
    let see_through = colors.iter().any(|c| c[3] != 255);
    while colors.len() < 17 {
        colors.push([0; 4]); // with 16 or fewer, several pixels would share a byte
    }
    let (green, distance) = histogram(&tokens(&px, im.w, sc, 8, &Costs::guess()));
    let tokens = tokens(&px, im.w, sc, 1, &Costs::learned(&green, &distance));

    let mut b = Bits::default();
    b.put(0x2F, 8);
    b.put(w as u32 - 1, 14);
    b.put(h as u32 - 1, 14);
    b.put(u32::from(see_through), 1);
    b.put(0, 3);
    // the colors, each as its difference from the one before
    b.put(0b111, 3);
    b.put(colors.len() as u32 - 1, 8);
    let steps: Vec<[u8; 4]> = (0..colors.len()).map(|i| std::array::from_fn(|c| colors[i][c].wrapping_sub(if i > 0 { colors[i - 1][c] } else { 0 }))).collect();
    b.put(0, 1);
    let codes: Vec<Code> = [1, 0, 2, 3]
        .iter()
        .map(|&c| {
            let mut f = vec![0; if c == 1 { GREEN } else { 256 }];
            steps.iter().for_each(|s| f[s[c] as usize] += 1);
            Code::write(&f, &mut b)
        })
        .collect();
    Code::write(&[0; DISTANCES], &mut b);
    for s in &steps {
        for (code, c) in codes.iter().zip([1, 0, 2, 3]) {
            code.put(s[c] as usize, &mut b);
        }
    }
    // the pixels: nothing else to undo, no color cache, one set of codes; only green and the distances say anything
    b.put(0, 3);
    let (green, distance) = histogram(&tokens);
    let green = Code::write(&green, &mut b);
    for alphabet in [256, 256, 256] {
        Code::write(&vec![0; alphabet], &mut b);
    }
    let distance = Code::write(&distance, &mut b);
    for t in &tokens {
        match *t {
            Token::Color(c) => green.put(c as usize, &mut b),
            Token::Copy(len, code) => {
                let ((l, lx, ln), (d, dx, dn)) = (prefix(len), prefix(code));
                green.put(256 + l, &mut b);
                b.put(lx, ln);
                distance.put(d, &mut b);
                b.put(dx, dn);
            }
        }
    }
    Some(b.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode::{card, decode};

    fn check(im: &Image, what: &str) {
        for sc in 1..=5 {
            assert!(encode(im, sc).is_some(), "{what}");
            let out = decode(&card(im, None, sc as u8).unwrap()).expect(what);
            assert_eq!(out.len(), 1);
            assert!(out[0].0 == im.scaled(sc), "{what} at scale {sc}");
        }
    }

    fn noise(w: usize, h: usize, colors: u32, seed: u32) -> Image {
        let mut r = seed;
        let mut next = || {
            r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            r >> 16
        };
        Image { w, h, px: (0..w * h).map(|_| { let c = next() % colors; [c as u8, (c * 7) as u8, (c * 31) as u8, 255] }).collect() }
    }

    #[test]
    fn any_picture_of_few_colors_comes_back_exactly() {
        for (w, h, colors) in [(1, 1, 1), (1, 9, 2), (9, 1, 3), (7, 5, 2), (64, 40, 5), (33, 21, 200), (320, 16, 16), (320, 16, 17), (40, 40, 256)] {
            check(&noise(w, h, colors, (w * 31 + h) as u32), &format!("{w}x{h}, {colors} colors"));
        }
        check(&Image { px: vec![[9, 8, 7, 255]; 320 * 128], w: 320, h: 128 }, "one color, copies longer than one token holds");
    }

    #[test]
    fn a_pattern_that_repeats_takes_little_room() {
        let px = (0..320 * 128).map(|i| if (i / 320 / 4 + i % 320 / 4) % 2 == 0 { [1, 2, 3, 255] } else { [200, 100, 50, 255] }).collect();
        let im = Image { w: 320, h: 128, px };
        check(&im, "checkers");
        let bytes = encode(&im, 5).unwrap().len();
        assert!(bytes < 1200, "{bytes}");
    }

    #[test]
    fn too_many_colors_are_left_to_the_general_encoder() {
        let px = (0..320 * 2).map(|i| [i as u8, (i / 256) as u8, 0, 255]).collect();
        assert!(encode(&Image { w: 320, h: 2, px }, 5).is_none());
        assert!(encode(&Image::new(4000, 10), 5).is_none(), "wider than the format allows");
    }

    #[test]
    fn codes_never_get_too_long() {
        let steep: Vec<u32> = (0..40).map(|i| 1 << (i / 2)).collect();
        let l = lengths(&steep, 15);
        assert!(l.iter().all(|&x| (1..=15).contains(&x)), "{l:?}");
        assert!((l.iter().map(|&x| 0.5f64.powi(i32::from(x))).sum::<f64>() - 1.0).abs() < 1e-9, "a full code");
    }
}
