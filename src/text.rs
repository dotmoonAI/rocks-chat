//! Words to pictures. Shaping, fallback fonts and color emoji by cosmic-text, line breaks by us, because lines step aside for the Rock.
use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, SwashCache, SwashContent, Weight, Fallback, Wrap, fontdb};
use std::collections::HashMap;

pub struct Type { fs: FontSystem, cache: SwashCache, widths: HashMap<(String, u32, bool), f32> }
/// Premultiplied RGBA.
pub struct Pic { pub w: u32, pub h: u32, pub px: Vec<u8> }
struct Fall;
impl Fallback for Fall {
    fn common_fallback(&self) -> &'static [&'static str] { &["Inter", "Noto Color Emoji", "Roboto", "Noto Sans", "Noto Sans Symbols", "Noto Sans CJK JP", "Noto Sans CJK SC", "Droid Sans Fallback"] }
    fn forbidden_fallback(&self) -> &'static [&'static str] { &[] }
    fn script_fallback(&self, _: unicode_script::Script, _: &str) -> &'static [&'static str] { &[] }
}
impl Type {
    /// `more` is a folder with the phone's own fonts, for every script Inter lacks.
    pub fn new(more: Option<&str>) -> Self {
        let mut db = fontdb::Database::new();
        for f in [&include_bytes!("../assets/Inter-Regular.otf")[..], include_bytes!("../assets/Inter-SemiBold.otf"), include_bytes!("../assets/NotoColorEmoji.ttf")] { db.load_font_source(fontdb::Source::Binary(std::sync::Arc::new(f))); }
        if let Some(d) = more { db.load_fonts_dir(d) }
        Self { fs: FontSystem::new_with_locale_and_db_and_fallback("en-US".into(), db, Fall), cache: SwashCache::new(), widths: HashMap::new() }
    }
    fn shape(&mut self, s: &str, px: f32, bold: bool) -> Buffer {
        let mut b = Buffer::new(&mut self.fs, Metrics::new(px, px * 1.3)); b.set_wrap(Wrap::None); b.set_size(None, None);
        let base = Attrs::new().family(Family::Name("Inter")); let semi = base.clone().weight(Weight::SEMIBOLD);
        // an @name inside a line is bold
        let mut spans = vec![]; let color = base.clone().family(Family::Name("Noto Color Emoji")); let (mut from, mut kind) = (0, 0u8);
        let of = |k: u8| match k { 0 => if bold { semi.clone() } else { base.clone() }, 1 => semi.clone(), _ => color.clone() };
        let all: Vec<(usize, char)> = s.char_indices().collect();
        for (n, &(at, c)) in all.iter().enumerate() { let next = all.get(n + 1).map(|c| c.1);
            let k = if c as u32 >= 0x1f000 || next == Some('\u{fe0f}') || matches!(c, '\u{fe0f}' | '\u{200d}') && kind == 2 { 2 } else if c == '@' && !bold { 1 } else if kind == 1 && c.is_alphanumeric() { 1 } else { 0 };
            if k != kind || c == '@' { if at > from { spans.push((&s[from..at], of(kind))) } from = at; kind = k } }
        if from < s.len() { spans.push((&s[from..], of(kind))) }
        b.set_rich_text(spans, &base, Shaping::Advanced, None); b.shape_until_scroll(&mut self.fs, false); b
    }
    pub fn width(&mut self, s: &str, size: f32, bold: bool) -> f32 {
        if s.is_empty() { return 0. } let k = (s.to_string(), (size * 8.) as u32, bold); if let Some(w) = self.widths.get(&k) { return *w }
        // spaces at the end count too
        let t = format!("{s}\u{200b}"); let w = self.shape(&t, size, bold).layout_runs().map(|r| r.line_w).fold(0., f32::max);
        if self.widths.len() > 6000 { self.widths.clear() } self.widths.insert(k, w); w
    }
    /// Lines no wider than `room(line)`. A word that is too long on its own is cut.
    pub fn wrap(&mut self, s: &str, size: f32, room: &dyn Fn(usize) -> f32) -> Vec<String> {
        let mut out = vec![]; let space = self.width("a a", size, false) - self.width("aa", size, false);
        for para in s.split('\n') {
            out.push(String::new()); let mut x = 0.;
            for word in para.split(' ') {
                let w = self.width(word, size, word.starts_with('@')); let max = room(out.len() - 1); let gap = if out.last().unwrap().is_empty() { 0. } else { space };
                if x + gap + w <= max { let l = out.last_mut().unwrap(); if gap > 0. { l.push(' ') } l.push_str(word); x += gap + w; continue }
                if gap > 0. { out.push(String::new()); x = 0.; }
                if w <= room(out.len() - 1) { out.last_mut().unwrap().push_str(word); x = w; continue }
                for c in word.chars() { let cw = self.width(c.encode_utf8(&mut [0; 4]), size, false); if x + cw > room(out.len() - 1) && x > 0. { out.push(String::new()); x = 0.; } out.last_mut().unwrap().push(c); x += cw; }
            }
        } out
    }
    /// Lines on top of each other, `lead` pixels apart, 2 pixels of air around. The first baseline sits at 2 + `base`.
    pub fn draw(&mut self, lines: &[&str], px: f32, lead: f32, base: f32, bold: bool, ink: [u8; 3]) -> Pic {
        let shaped: Vec<Buffer> = lines.iter().map(|l| self.shape(l, px, bold)).collect();
        let w = shaped.iter().flat_map(|b| b.layout_runs().map(|r| r.line_w)).fold(1f32, f32::max).ceil() as u32 + 6; let h = (lead * (lines.len() - 1) as f32 + base + px * 0.42).ceil() as u32 + 4;
        let mut pic = Pic { w, h, px: vec![0; (w * h * 4) as usize] };
        for (n, b) in shaped.iter().enumerate() { let y0 = 2. + base + lead * n as f32;
            for run in b.layout_runs() { for g in run.glyphs { let p = g.physical((2., y0), 1.); let Some(img) = self.cache.get_image(&mut self.fs, p.cache_key) else { continue };
                let (gw, gh) = (img.placement.width as i32, img.placement.height as i32); let (gx, gy) = (p.x + img.placement.left, p.y - img.placement.top);
                for j in 0..gh { for i in 0..gw { let (x, y) = (gx + i, gy + j); if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { continue } let k = (j * gw + i) as usize;
                    let c: [u32; 4] = match img.content { SwashContent::Mask => { let a = img.data[k] as u32; [ink[0] as u32 * a / 255, ink[1] as u32 * a / 255, ink[2] as u32 * a / 255, a] }
                        _ => { let q = &img.data[k * 4..k * 4 + 4]; let a = q[3] as u32; [q[0] as u32 * a / 255, q[1] as u32 * a / 255, q[2] as u32 * a / 255, a] } };
                    if c[3] == 0 { continue } let o = ((y as u32 * w + x as u32) * 4) as usize; let d = &mut pic.px[o..o + 4]; for m in 0..4 { d[m] = (c[m] + d[m] as u32 * (255 - c[3]) / 255).min(255) as u8 } } } } } }
        pic
    }
}


/// Longer words and anything with an emoji in it are drawn by somebody else: the first look at an emoji takes longer than a frame.
pub struct Scribe { tx: std::sync::mpsc::Sender<Sheet>, rx: std::sync::mpsc::Receiver<(u64, Pic)>, asked: std::collections::HashSet<u64> }
struct Sheet { key: u64, lines: Vec<String>, px: f32, lead: f32, base: f32, bold: bool, ink: [u8; 3] }
impl Scribe {
    pub fn new(more: Option<&str>) -> Self { let more = more.map(str::to_string); let (tx, r) = std::sync::mpsc::channel::<Sheet>(); let (t, rx) = std::sync::mpsc::channel(); std::thread::Builder::new().name("words".into()).stack_size(4 << 20).spawn(move || { let mut ty = Type::new(more.as_deref()); for e in ["😂", "❤️", "👍", "😡", "🎉", "😄"] { ty.draw(&[e], 29., 29., 29., false, [0; 3]); } while let Ok(s) = r.recv() { let v: Vec<&str> = s.lines.iter().map(|l| l.as_str()).collect(); let p = ty.draw(&v, s.px, s.lead, s.base, s.bold, s.ink); if t.send((s.key, p)).is_err() { return } } }).unwrap(); Self { tx, rx, asked: Default::default() } }
    pub fn slow(lines: &[&str]) -> bool { lines.len() > 1 || lines.iter().any(|l| l.chars().count() > 34 || l.chars().any(|c| c as u32 >= 0x1f000 || c == '\u{fe0f}')) }
    #[allow(clippy::too_many_arguments)] pub fn ask(&mut self, key: u64, lines: &[&str], px: f32, lead: f32, base: f32, bold: bool, ink: [u8; 3]) { if self.asked.insert(key) { let _ = self.tx.send(Sheet { key, lines: lines.iter().map(|l| l.to_string()).collect(), px, lead, base, bold, ink }); } }
    pub fn take(&mut self, wait: bool) -> Option<(u64, Pic)> { if self.asked.is_empty() { return None } let g = if wait { self.rx.recv().ok() } else { self.rx.try_recv().ok() }?; self.asked.remove(&g.0); Some(g) }
}
