//! Cards → lossless WebP. A card is a picture everybody shares with one person's words over it, and the words stand
//! still. So the frames after the first are compressed once (tail) and only the first is made for each card (card).
use crate::BoxError;
use crate::canvas::Image;
use crate::vp8l;
use webp::{AnimDecoder, Encoder, WebPConfig};

pub const CONTENT_TYPE: &str = "image/webp";

/// Lossless, so the settings only trade time for size. Measured at scale 5: method 1 at quality 25 gives the size of
/// method 4 at quality 75 in about three quarters of the time.
fn quick() -> Result<WebPConfig, BoxError> {
    let mut c = WebPConfig::new().map_err(|_| "webp: no config")?;
    c.lossless = 1;
    c.method = 1;
    c.quality = 25.0;
    Ok(c)
}

/// The frames of an animation after its first, ready to follow any first frame that agrees with them everywhere they
/// change nothing.
pub struct Tail {
    /// How long the first frame shows.
    first_ms: u32,
    chunks: Vec<u8>,
}

/// The VP8L chunk (header and all) of a WebP file.
fn picture(webp: &[u8]) -> Result<&[u8], BoxError> {
    let mut at = 12;
    while at + 8 <= webp.len() {
        let size = u32::from_le_bytes(webp[at + 4..at + 8].try_into()?) as usize;
        let end = at + 8 + size + size % 2;
        if &webp[at..at + 4] == b"VP8L" {
            return webp.get(at..end).ok_or_else(|| "webp: cut short".into());
        }
        at = end;
    }
    Err("webp: no lossless picture in it".into())
}

fn u24(n: usize) -> [u8; 3] {
    [n as u8, (n >> 8) as u8, (n >> 16) as u8]
}

/// Left, top, width, height.
type Place = (usize, usize, usize, usize);

/// One frame of an animation at (x, y), which must be even. `over` lays it over what is there; otherwise it replaces it.
fn frame_chunk(out: &mut Vec<u8>, picture: &[u8], (x, y, w, h): Place, ms: u32, over: bool) {
    out.extend(b"ANMF");
    out.extend((16 + picture.len() as u32).to_le_bytes());
    for n in [x / 2, y / 2, w - 1, h - 1, ms as usize] {
        out.extend(u24(n));
    }
    out.push(if over { 0 } else { 2 });
    out.extend(picture);
}

fn chunk(out: &mut Vec<u8>, content: &[u8]) {
    out.extend(b"VP8L");
    out.extend((content.len() as u32).to_le_bytes());
    out.extend(content);
    out.resize(out.len() + content.len() % 2, 0);
}

fn riff(body: Vec<u8>) -> Vec<u8> {
    let mut out = b"RIFF".to_vec();
    out.extend((body.len() as u32).to_le_bytes());
    out.extend(body);
    out
}

/// `im` at ×sc as a VP8L chunk. Cards always take the first way; libwebp is for a picture of more than 256 colors.
fn enlarged(im: &Image, sc: usize) -> Result<Vec<u8>, BoxError> {
    if let Some(content) = vp8l::encode(im, sc) {
        let mut out = Vec::with_capacity(content.len() + 9);
        chunk(&mut out, &content);
        return Ok(out);
    }
    let big = im.scaled(sc);
    let webp = Encoder::from_rgba(&big.px.concat(), big.w as u32, big.h as u32).encode_advanced(&quick()?).map_err(|e| format!("webp: {e:?}"))?;
    Ok(picture(&webp)?.to_vec())
}

/// What each frame changes, at ×scale: the smallest box around the change, see-through where nothing changed.
pub fn tail(frames: &[Image], scale: u8, frame_ms: u16) -> Result<Tail, BoxError> {
    let (sc, ms) = (scale as usize, u32::from(frame_ms));
    let mut times = vec![ms];
    let mut made: Vec<(Vec<u8>, Place)> = Vec::new();
    for pair in frames.windows(2) {
        let (old, new) = (&pair[0], &pair[1]);
        let changed: Vec<usize> = (0..new.px.len()).filter(|&i| old.px[i] != new.px[i]).collect();
        if changed.is_empty() {
            *times.last_mut().expect("a frame") += ms;
            continue;
        }
        let xs = || changed.iter().map(|i| i % new.w);
        let (left, right) = (xs().min().expect("a change"), xs().max().expect("a change") + 1);
        let (top, bottom) = (changed[0] / new.w, changed[changed.len() - 1] / new.w + 1);
        // the format only knows even places
        let even = |v: usize| if (v * sc).is_multiple_of(2) { v } else { v - 1 };
        let (x, y) = (even(left), even(top));
        let mut part = Image::new(right - x, bottom - y);
        for i in changed {
            part.px[(i / new.w - y) * part.w + i % new.w - x] = new.px[i];
        }
        made.push((enlarged(&part, sc)?, (x * sc, y * sc, part.w * sc, part.h * sc)));
        times.push(ms);
    }
    let mut chunks = Vec::new();
    for ((picture, at), ms) in made.iter().zip(&times[1..]) {
        frame_chunk(&mut chunks, picture, *at, *ms, true);
    }
    Ok(Tail { first_ms: times[0], chunks })
}

/// A card from its first frame, words and all, followed by the shared rest. Without a tail, a still picture.
pub fn card(first: &Image, tail: Option<&Tail>, scale: u8) -> Result<Vec<u8>, BoxError> {
    let sc = scale as usize;
    let (w, h) = (first.w * sc, first.h * sc);
    let still = enlarged(first, sc)?;
    let Some(tail) = tail.filter(|t| !t.chunks.is_empty()) else {
        return Ok(riff([&b"WEBP"[..], &still].concat()));
    };
    let mut body = Vec::with_capacity(still.len() + tail.chunks.len() + 64);
    body.extend(b"WEBPVP8X");
    body.extend(10u32.to_le_bytes());
    body.extend([0x12, 0, 0, 0]); // an animation, with see-through pixels in its frames
    body.extend(u24(w - 1));
    body.extend(u24(h - 1));
    body.extend(b"ANIM");
    body.extend(6u32.to_le_bytes());
    body.extend([0; 6]); // no background color, plays forever
    frame_chunk(&mut body, &still, (0, 0, w, h), tail.first_ms, false);
    body.extend(&tail.chunks);
    Ok(riff(body))
}

/// One image as a lossless WebP, for files kept as references (the goldens).
pub fn still(im: &Image) -> Result<Vec<u8>, BoxError> {
    let rgba: Vec<u8> = im.px.concat();
    let out = Encoder::from_rgba(&rgba, im.w as u32, im.h as u32).encode_advanced(&quick()?).map_err(|e| format!("webp: {e:?}"))?;
    Ok(out.to_vec())
}

/// Every frame of a WebP, still or animated, with how long it shows (ms).
pub fn decode(bytes: &[u8]) -> Result<Vec<(Image, i32)>, BoxError> {
    let anim = AnimDecoder::new(bytes).decode()?;
    let mut out: Vec<(Image, i32)> = Vec::new();
    let mut end_before = 0;
    for i in 0..anim.len() {
        let f = anim.get_frame(i).ok_or("webp: missing frame")?;
        let (w, h) = (f.width() as usize, f.height() as usize);
        let px = f.get_image().chunks(if f.get_layout().is_alpha() { 4 } else { 3 }).map(|c| [c[0], c[1], c[2], *c.get(3).unwrap_or(&255)]).collect();
        out.push((Image { w, h, px }, f.get_time_ms() - end_before));
        end_before = f.get_time_ms();
    }
    Ok(out)
}

/// An endless GIF at ×scale, for mails: many mail programs show no WebP. Lossless as long as the frames share at most
/// 255 colors, which is an error otherwise; the paintings have 128.
pub fn gif(frames: &[Image], scale: usize, frame_ms: u16) -> Result<Vec<u8>, BoxError> {
    let first = frames.first().ok_or("gif: no frames")?;
    let mut colors: Vec<[u8; 4]> = frames.iter().flat_map(|f| f.px.iter().copied()).collect();
    colors.sort_unstable();
    colors.dedup();
    if colors.len() > 255 {
        return Err(format!("gif: {} colors", colors.len()).into());
    }
    let same = colors.len() as u8; // the index that lets the frame before show through
    let mut palette: Vec<u8> = colors.iter().flat_map(|c| [c[0], c[1], c[2]]).collect();
    palette.extend([0; 3]);
    let mut out = Vec::new();
    let mut enc = gif::Encoder::new(&mut out, (first.w * scale) as u16, (first.h * scale) as u16, &palette)?;
    enc.set_repeat(gif::Repeat::Infinite)?;
    for (n, f) in frames.iter().enumerate() {
        let mut rows = Vec::with_capacity(f.px.len() * scale * scale);
        for y in 0..f.h {
            let row: Vec<u8> = (0..f.w)
                .flat_map(|x| {
                    let i = y * f.w + x;
                    let old = n > 0 && frames[n - 1].px[i] == f.px[i];
                    let c = if old { same } else { colors.binary_search(&f.px[i]).expect("a color of the palette") as u8 };
                    std::iter::repeat_n(c, scale)
                })
                .collect();
            for _ in 0..scale {
                rows.extend_from_slice(&row);
            }
        }
        let mut frame = gif::Frame::from_indexed_pixels((f.w * scale) as u16, (f.h * scale) as u16, rows, Some(same));
        frame.delay = frame_ms / 10;
        frame.dispose = gif::DisposalMethod::Keep;
        enc.write_frame(&frame)?;
    }
    drop(enc);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(c: [u8; 3]) -> Image {
        let mut f = Image::new(4, 2);
        f.fill_rect(0, 0, 3, 1, [10, 20, 30]);
        f.set(1, 1, c);
        f
    }

    #[test]
    fn a_still_card_is_lossless_and_scaled() {
        for sc in 1..=5u8 {
            let frames = decode(&card(&frame([1, 2, 3]), None, sc).unwrap()).unwrap();
            assert_eq!(frames.len(), 1);
            assert_eq!(frames[0].0, frame([1, 2, 3]).scaled(sc as usize), "scale {sc}: pixel for pixel");
        }
    }

    /// The point of the split: a shared tail behind somebody's own first frame shows exactly what drawing their words
    /// into every frame would.
    #[test]
    fn words_stay_through_a_shared_tail() {
        let mut frames = vec![frame([1, 2, 3]), frame([4, 5, 6]), frame([4, 5, 6]), frame([7, 8, 9])];
        frames[3].set(3, 0, [200, 0, 0]);
        for sc in 1..=5u8 {
            let shared = tail(&frames, sc, 110).unwrap();
            let words = |f: &Image| {
                let mut f = f.clone();
                f.set(0, 0, [250, 250, 250]); // between the two places that change, where nothing does
                f.set(2, 1, [250, 250, 250]);
                f
            };
            let got = decode(&card(&words(&frames[0]), Some(&shared), sc).unwrap()).unwrap();
            let want = [(&frames[0], 110), (&frames[1], 220), (&frames[3], 110)];
            assert_eq!(got.len(), 3, "a frame that changes nothing only shows longer");
            for ((img, ms), (f, for_ms)) in got.iter().zip(want) {
                assert_eq!(*ms, for_ms);
                assert_eq!(img, &words(f).scaled(sc as usize), "scale {sc}");
            }
        }
    }

    #[test]
    fn a_reference_image_round_trips() {
        let img = frame([1, 2, 3]).scaled(2);
        assert_eq!(decode(&still(&img).unwrap()).unwrap()[0].0, img);
    }
}
