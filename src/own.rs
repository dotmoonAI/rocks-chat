//! Stickers and photos the person adds: cut square, kept short, and packed so an AI can look at them once.
use crate::look::Movie;
use image::{RgbaImage, imageops::{self, FilterType}};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
/// Longest one, in seconds, and how big it is kept.
pub const LONG: f32 = 3.; pub const N: u32 = 340; const FRAMES: usize = 45;
#[derive(Clone, Debug, Default, Serialize, Deserialize)] #[serde(default)] pub struct Own { pub id: u32, pub name: String, pub when: String, pub file: String, /// Never shown to an AI unless the person sends it.
    pub just_me: bool, /// Out of the drawer. The file stays while a message shows it.
    pub gone: bool, /// Not a sticker, a photo in the chat, this big.
    pub photo: bool, pub w: u32, pub h: u32, /// What each AI wrote down the first time it saw it.
    pub notes: BTreeMap<u32, String> }
/// Plain words only: no marks, no new lines, not long.
pub fn tidy(s: &str, max: usize) -> String { s.chars().filter(|c| !matches!(c, '[' | ']' | '<' | '>' | '{' | '}' | '`')).map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect() }

/// What came from the picker, before it is cut.
pub struct Raw { pub w: u32, pub h: u32, pub frames: Vec<(f32, RgbaImage)>, pub len: f32 }
impl Raw {
    pub fn read(b: &[u8]) -> Option<Self> {
        let small = |i: image::DynamicImage| if i.width().max(i.height()) > 720 { i.resize(720, 720, FilterType::Triangle).to_rgba8() } else { i.to_rgba8() }; let mut frames: Vec<(f32, RgbaImage)> = vec![];
        let mut take = |it: image::Frames| for f in it.take(400) { let Ok(f) = f else { break }; let (a, z) = f.delay().numer_denom_ms(); let ms = a as f32 / z.max(1) as f32; frames.push((if ms < 20. { 0.1 } else { ms / 1000. }, small(f.into_buffer().into()))); if frames.iter().map(|f| f.0).sum::<f32>() > 20. { break } };
        use image::AnimationDecoder; let c = || std::io::Cursor::new(b);
        if let Some((ms, v)) = crate::wall::pack(b) { for p in v { if let Ok(i) = image::load_from_memory(p) { frames.push((ms as f32 / 1000., small(i))) } } } else if b.starts_with(b"GIF8") { take(image::codecs::gif::GifDecoder::new(c()).ok()?.into_frames()) } else if b.get(8..12) == Some(b"WEBP") && let Ok(d) = image::codecs::webp::WebPDecoder::new(c()) && d.has_animation() { take(d.into_frames()) }
        if frames.is_empty() { frames.push((1., small(image::load_from_memory(b).ok()?))) } let (w, h) = frames[0].1.dimensions(); if w < 8 || h < 8 { return None } let len = frames.iter().map(|f| f.0).sum(); Some(Self { w, h, frames, len })
    }
    pub fn moves(&self) -> bool { self.frames.len() > 1 }
    pub fn at(&self, t: f32) -> usize { let mut t = t; for (i, f) in self.frames.iter().enumerate() { if t < f.0 { return i } t -= f.0 } self.frames.len() - 1 }
    /// The square around `mid` (0 to 1), `zoom` 1 shows all of the longer side.
    pub fn square(&self, i: usize, mid: [f32; 2], zoom: f32, n: u32) -> RgbaImage { let side = self.w.max(self.h) as f32 / zoom; let (x, y) = (mid[0] * self.w as f32 - side / 2., mid[1] * self.h as f32 - side / 2.); let mut o = RgbaImage::new(n, n); let k = n as f32 / side; let im = &self.frames[i].1;
        // only the part that shows, then into its place
        let (x0, y0) = (x.max(0.), y.max(0.)); let (x1, y1) = ((x + side).min(self.w as f32), (y + side).min(self.h as f32)); if x1 - x0 < 1. || y1 - y0 < 1. { return o } let c = imageops::crop_imm(im, x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32).to_image(); let r = imageops::resize(&c, (((x1 - x0) * k).round() as u32).clamp(1, n), (((y1 - y0) * k).round() as u32).clamp(1, n), FilterType::Triangle); imageops::replace(&mut o, &r, ((x0 - x) * k).round() as i64, ((y0 - y) * k).round() as i64); o }
    /// Cut, at most three seconds from `start`, as the file the app keeps.
    pub fn pack(&self, mid: [f32; 2], zoom: f32, start: f32) -> Vec<u8> {
        let len = (self.len - start).min(LONG).max(0.05); let fast = self.frames.iter().map(|f| f.0).fold(9f32, f32::min).max(LONG / FRAMES as f32); let k = if self.moves() { ((len / fast).round() as usize).clamp(1, FRAMES) } else { 1 }; let mut o = b"RCS1".to_vec(); for v in [N, k as u32, (len / k as f32 * 1000.) as u32] { o.extend(v.to_be_bytes()) }
        for i in 0..k { let im = self.square(self.at(start + (i as f32 + 0.5) * len / k as f32), mid, zoom, N); let mut p = std::io::Cursor::new(vec![]); im.write_to(&mut p, image::ImageFormat::Png).unwrap(); let p = p.into_inner(); o.extend((p.len() as u32).to_be_bytes()); o.extend(p) } o }
}
/// Frames of a kept sticker, not premultiplied.
fn frames(b: &[u8]) -> Option<(f32, Vec<RgbaImage>)> { if !b.starts_with(b"RCS1") { return Some((1., vec![image::load_from_memory(b).ok()?.to_rgba8()])) } let u = |i: usize| b.get(i..i + 4).map(|v| u32::from_be_bytes(v.try_into().unwrap())); let (k, ms) = (u(8)?.min(200), u(12)?); let mut i = 16; let mut v = vec![]; for _ in 0..k { let n = u(i)? as usize; v.push(image::load_from_memory(b.get(i + 4..i + 4 + n)?).ok()?.to_rgba8()); i += 4 + n } Some((ms as f32 / 1000., v)) }
pub fn movie(b: &[u8]) -> Option<Movie> { let (s, f) = frames(b)?; let n = f.first()?.width(); if f.iter().any(|f| f.dimensions() != (n, n)) { return None } let frames: Vec<(f32, Vec<u8>)> = f.into_iter().map(|mut im| { for p in im.pixels_mut() { let a = p.0[3] as u32; for k in 0..3 { p.0[k] = (p.0[k] as u32 * a / 255) as u8 } } (s, im.into_raw()) }).collect(); let len = s * frames.len() as f32; Some(Movie { n, h: n, frames, len }) }
/// A photo from the chat, ready for the screen.
pub fn still(b: &[u8]) -> Option<Movie> { let im = image::load_from_memory(b).ok()?.thumbnail(800, 800).to_rgba8(); Some(Movie { n: im.width(), h: im.height(), frames: vec![(1., im.into_raw())], len: 1. }) }
/// One picture for an AI: every second frame, numbered, left to right. A still is just itself. Says how many frames are in it.
pub fn grid(b: &[u8]) -> Option<(Vec<u8>, usize)> {
    let (_, f) = frames(b)?; let on = |im: &RgbaImage, n: u32| { let mut o = RgbaImage::from_pixel(n, n, image::Rgba([255; 4])); let r = image::DynamicImage::ImageRgba8(im.clone()).resize(n, n, FilterType::Triangle).to_rgba8(); let (x, y) = ((n - r.width()) / 2, (n - r.height()) / 2); imageops::overlay(&mut o, &r, x as i64, y as i64); o }; let jpg = |im: RgbaImage| { let mut o = vec![]; image::codecs::jpeg::JpegEncoder::new_with_quality(&mut o, 84).encode_image(&image::DynamicImage::ImageRgba8(im).to_rgb8()).ok()?; Some(o) };
    if f.len() == 1 { let im = &f[0]; let mut o = RgbaImage::from_pixel(im.width(), im.height(), image::Rgba([255; 4])); imageops::overlay(&mut o, im, 0, 0); return Some((jpg(o)?, 1)) }
    let half = f.len().div_ceil(2); let k = half.min(16); let cols = if k <= 4 { 2 } else if k <= 9 { 3 } else { 4 }; const C: u32 = 200; let rows = k.div_ceil(cols); let mut o = RgbaImage::from_pixel(cols as u32 * C, rows as u32 * C, image::Rgba([255; 4]));
    for i in 0..k { let im = on(&f[(i * half / k * 2).min(f.len() - 1)], C - 6); let (x, y) = ((i % cols) as u32 * C + 3, (i / cols) as u32 * C + 3); imageops::replace(&mut o, &im, x as i64, y as i64); digits(&mut o, i + 1, x + 4, y + 4) } Some((jpg(o)?, k))
}
fn digits(o: &mut RgbaImage, n: usize, x: u32, y: u32) { const F: [u16; 10] = [0b111101101101111, 0b010110010010111, 0b111001111100111, 0b111001111001111, 0b101101111001001, 0b111100111001111, 0b111100111101111, 0b111001001001001, 0b111101111101111, 0b111101111001111]; let s = n.to_string(); for yy in 0..19 { for xx in 0..s.len() as u32 * 12 + 4 { o.put_pixel(x + xx, y + yy, image::Rgba([255, 255, 255, 255])) } } for (i, c) in s.bytes().enumerate() { let g = F[(c - b'0') as usize]; for k in 0..15u32 { if g >> (14 - k) & 1 == 1 { for a in 0..3 { for b in 0..3 { o.put_pixel(x + 2 + i as u32 * 12 + k % 3 * 3 + a, y + 2 + k / 3 * 3 + b, image::Rgba([200, 20, 20, 255])) } } } } } }
/// A photo for the chat: turned into a JPEG no longer than 1280.
pub fn photo(b: &[u8]) -> Option<(Vec<u8>, u32, u32)> { let im = image::load_from_memory(b).ok()?; let im = if im.width().max(im.height()) > 1280 { im.resize(1280, 1280, FilterType::Triangle) } else { im }; let (w, h) = (im.width(), im.height()); let mut o = vec![]; image::codecs::jpeg::JpegEncoder::new_with_quality(&mut o, 86).encode_image(&im.to_rgb8()).ok()?; Some((o, w, h)) }
/// The same for a picture from somebody far away: nothing huge gets unpacked, and it always becomes a plain JPEG.
pub fn guest(b: &[u8]) -> Option<(Vec<u8>, u32, u32)> { let mut r = image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format().ok()?; let mut l = image::Limits::default(); (l.max_image_width, l.max_image_height, l.max_alloc) = (Some(8000), Some(8000), Some(160 << 20)); r.limits(l); let im = r.decode().ok()?; if im.width() < 8 || im.height() < 8 { return None } let im = im.to_rgba8(); let mut o = RgbaImage::from_pixel(im.width(), im.height(), image::Rgba([255; 4])); imageops::overlay(&mut o, &im, 0, 0); shrink(o.into(), 1280, 86) }
fn shrink(im: image::DynamicImage, max: u32, q: u8) -> Option<(Vec<u8>, u32, u32)> { let im = if im.width().max(im.height()) > max { im.resize(max, max, FilterType::Triangle) } else { im }; let mut o = vec![]; image::codecs::jpeg::JpegEncoder::new_with_quality(&mut o, q).encode_image(&im.to_rgb8()).ok()?; Some((o, im.width(), im.height())) }
/// Small enough for an agent's line.
pub fn light(b: Vec<u8>) -> Option<Vec<u8>> { if b.len() <= 900_000 { return Some(b) } shrink(image::load_from_memory(&b).ok()?, 1000, 75).map(|p| p.0) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn a_guest_picture_is_made_plain() { let mut o = std::io::Cursor::new(vec![]); RgbaImage::from_pixel(1600, 400, image::Rgba([9, 9, 9, 0])).write_to(&mut o, image::ImageFormat::Png).unwrap(); let (j, w, h) = guest(&o.into_inner()).unwrap(); assert_eq!((w, h), (1280, 320)); assert!(j.starts_with(&[255, 216]) && image::load_from_memory(&j).unwrap().to_rgb8().get_pixel(5, 5).0[0] > 250); let mut o = std::io::Cursor::new(vec![]); image::GrayImage::new(9000, 10).write_to(&mut o, image::ImageFormat::Png).unwrap(); assert!(guest(&o.into_inner()).is_none() && guest(b"<svg/>").is_none()); }
    fn gif(k: u32) -> Vec<u8> { let mut o = vec![]; { let mut e = image::codecs::gif::GifEncoder::new(&mut o); for i in 0..k { let im = RgbaImage::from_fn(120, 80, |x, y| if (x as i32 - 20 - i as i32 * 3).pow(2) + (y as i32 - 40).pow(2) < 200 { image::Rgba([255, 0, 0, 255]) } else { image::Rgba([0, 0, 0, 0]) }); e.encode_frame(image::Frame::from_parts(im, 0, 0, image::Delay::from_numer_denom_ms(100, 1))).unwrap(); } } o }
    #[test] fn a_gif_is_cut_kept_and_shown() { let r = Raw::read(&gif(50)).unwrap(); assert!(r.moves() && (r.len - 5.).abs() < 0.01); let p = r.pack([0.5, 0.5], 1., 1.); let m = movie(&p).unwrap(); assert_eq!((m.n, m.frames.len()), (N, 30)); assert!((m.len - 3.).abs() < 0.05); assert_eq!(m.frames[0].1[3], 0); let (j, k) = grid(&p).unwrap(); assert_eq!(k, 15); let im = image::load_from_memory(&j).unwrap(); assert_eq!((im.width(), im.height()), (800, 800)); assert!(j.len() < 200_000); }
    #[test] fn a_still_stays_one() { let mut o = std::io::Cursor::new(vec![]); RgbaImage::from_pixel(900, 300, image::Rgba([1, 2, 3, 255])).write_to(&mut o, image::ImageFormat::Png).unwrap(); let r = Raw::read(&o.into_inner()).unwrap(); assert_eq!(r.w, 720); let p = r.pack([0.5, 0.5], 1., 0.); assert_eq!(movie(&p).unwrap().frames.len(), 1); assert_eq!(grid(&p).unwrap().1, 1); assert!(Raw::read(b"no").is_none()); assert_eq!(tidy("a [[sticker:x]]\n  b", 9), "a sticker"); }
}
pub fn base64(b: &[u8]) -> String { const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"; let mut o = String::with_capacity(b.len() * 4 / 3 + 4); for c in b.chunks(3) { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; for k in 0..4 { o.push(if k <= c.len() { A[(n >> (18 - 6 * k) & 63) as usize] as char } else { '=' }) } } o }
#[test] fn base64_is_right() { assert_eq!([base64(b"M"), base64(b"Ma"), base64(b"Man"), base64(b"Many")], ["TQ==", "TWE=", "TWFu", "TWFueQ=="]); }
