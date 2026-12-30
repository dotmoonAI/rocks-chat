//! What the person dressed somebody in, small enough to save with the chat, and pictures instead of a Rock.
use glass::gear::{Gear, ITEMS, Item, hex, parts};
use serde::{Deserialize, Serialize};
pub const SHAPES: [&str; 4] = ["round", "square", "cat", "heart"];
/// What can stand on a laptop, a mug or a headphone.
pub const LOGOS: [&str; 9] = ["none", "wink", "moon", "term", "star", "claude", "openai", "gemini", "grok"];
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)] #[serde(default)] pub struct Dress { pub on: [bool; 6], /// Item, part, color.
    pub dyes: Vec<(u8, u8, u32)>, pub shape: u8, pub logos: [u8; 3], pub shades: bool, pub shine: bool }
impl Default for Dress { fn default() -> Self { Self { on: [false; 6], dyes: vec![], shape: 0, logos: [1, 0, 0], shades: false, shine: true } } }
/// Which of the three logos an item carries.
pub fn logo_slot(i: Item) -> Option<usize> { match i { Item::Laptop => Some(0), Item::Phones => Some(1), Item::Mug => Some(2), _ => None } }
impl Dress {
    pub fn gear(&self) -> Gear {
        let l = |n: usize| LOGOS[self.logos[n] as usize % LOGOS.len()]; let mut g = Gear { shape: SHAPES[self.shape as usize % 4], logo: l(0), phones_logo: l(1), mug_logo: l(2), shades: self.shades, shine: self.shine, ..Default::default() };
        for (n, i) in ITEMS.into_iter().enumerate() { if self.on[n] { g.wear(i); g.since[n] = 9. } } for (i, p, c) in &self.dyes { if let Some(i) = ITEMS.get(*i as usize) && let Some(p) = parts(*i).get(*p as usize) { g.dye(*i, p.0, hex(*c)) } } g
    }
    /// On or off. What can't be worn together comes off.
    pub fn toggle(&mut self, n: usize) { if self.on[n] { self.on[n] = false; return } let mut g = self.gear(); g.wear(ITEMS[n]); self.on = g.on; }
    pub fn dye(&mut self, i: usize, p: usize, c: u32) { self.dyes.retain(|d| (d.0, d.1) != (i as u8, p as u8)); self.dyes.push((i as u8, p as u8, c)); }
    pub fn color(&self, i: usize, p: usize, body: u32) -> u32 { let c = self.gear().color(ITEMS[i], parts(ITEMS[i])[p].0, hex(body)); (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32 }
}
/// Every color there is: around by x, light to dark by y, all equally strong to the eye. The last strip on the right is grey.
pub fn spectrum(x: f32, y: f32) -> u32 {
    let (x, y) = (x.clamp(0., 1.), y.clamp(0., 1.)); let l = 0.96 - 0.78 * y; let grey = x > 0.93; let h = (x / 0.93 * 360. + 20.).to_radians(); let mut c = if grey { 0. } else { 0.21 * (1. - (2. * y - 0.72).abs().powf(2.2) * 0.62).max(0.15) };
    // the strongest version that a screen can show
    loop { let (a, b) = (c * h.cos(), c * h.sin()); let q = |k: f32, m: f32| (l + k * a + m * b).powi(3); let (r, g, u) = (q(0.396_337_78, 0.215_803_76), q(-0.105_561_346, -0.063_854_17), q(-0.089_484_18, -1.291_485_5)); let rgb = [4.076_741_7 * r - 3.307_711_6 * g + 0.230_969_93 * u, -1.268_438 * r + 2.609_757_4 * g - 0.341_319_4 * u, -0.004_196_086_3 * r - 0.703_418_6 * g + 1.707_614_7 * u];
        if c < 0.004 || rgb.iter().all(|v| (-0.002..=1.002).contains(v)) { let f = |v: f32| { let v = v.clamp(0., 1.); ((if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1. / 2.4) - 0.055 }) * 255.).round() as u32 }; return f(rgb[0]) << 16 | f(rgb[1]) << 8 | f(rgb[2]) } c -= 0.004 }
}
/// A picture that may move, ready for the screen.
pub struct Movie { pub n: u32, pub h: u32, pub frames: Vec<(f32, Vec<u8>)>, pub len: f32 }
const MAGIC: &[u8] = b"RCP1";
impl Movie {
    /// A photo, a gif, or the frames that Java took out of a video.
    pub fn read(b: &[u8], n: u32) -> Option<Self> {
        let mut frames = vec![];
        if b.starts_with(MAGIC) { let u = |i: usize| b.get(i..i + 4).map(|v| u32::from_be_bytes(v.try_into().unwrap())); let (n, k, ms) = (u(4)?, u(8)?, u(12)?); if n == 0 || n > 1024 || k == 0 || k > 600 { return None } let f = (n * n * 4) as usize; for i in 0..k as usize { frames.push((ms as f32 / 1000., b.get(16 + i * f..16 + (i + 1) * f)?.to_vec())) } let len = frames.iter().map(|f| f.0).sum(); return Some(Self { n, h: n, frames, len }) }
        let square = |im: image::RgbaImage| { let mut im = image::DynamicImage::ImageRgba8(im).resize_to_fill(n, n, image::imageops::FilterType::Triangle).to_rgba8(); for p in im.pixels_mut() { let a = p.0[3] as u32; for k in 0..3 { p.0[k] = (p.0[k] as u32 * a / 255) as u8 } } im.into_raw() };
        if b.starts_with(b"GIF8") { use image::AnimationDecoder; let d = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(b)).ok()?; for f in d.into_frames().take(120) { let Ok(f) = f else { break }; let (a, z) = f.delay().numer_denom_ms(); let ms = a as f32 / z.max(1) as f32; frames.push((if ms < 20. { 0.1 } else { ms / 1000. }, square(f.into_buffer()))) } }
        else if let Some((ms, v)) = crate::wall::pack(b) { for p in v { if let Ok(i) = image::load_from_memory(p) { frames.push((ms as f32 / 1000., square(i.to_rgba8()))) } } }
        else { frames.push((1., square(image::load_from_memory(b).ok()?.to_rgba8()))) }
        if frames.is_empty() { return None } let len = frames.iter().map(|f| f.0).sum(); Some(Self { n, h: n, frames, len })
    }
    pub fn at(&self, t: f32) -> usize { let mut t = t % self.len.max(0.01); for (i, f) in self.frames.iter().enumerate() { if t < f.0 { return i } t -= f.0 } self.frames.len() - 1 }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn clothes_follow_the_rules() { let mut d = Dress::default(); d.toggle(1); d.toggle(4); assert!(!d.on[1] && d.on[4]); d.toggle(3); d.toggle(5); assert!(!d.on[3] && d.on[5]); d.dye(4, 1, 0x808890); assert_eq!(d.color(4, 1, 0xff0000), 0x808890); let s = serde_json::to_string(&d).unwrap(); assert_eq!(serde_json::from_str::<Dress>(&s).unwrap(), d); }
    #[test] fn a_video_pack_is_checked() { let mut b = MAGIC.to_vec(); for v in [2u32, 2, 100] { b.extend(v.to_be_bytes()) } b.extend([9; 32]); let m = Movie::read(&b, 64).unwrap(); assert_eq!((m.n, m.frames.len(), m.at(0.05), m.at(0.15)), (2, 2, 0, 1)); assert!(Movie::read(&b[..40], 64).is_none()); assert!(Movie::read(b"nonsense", 64).is_none()); }
}
