//! What a Rock wears: DotMoon's real 3D models, one flat color per part, no light. A port of Stage3D and dress() in rocks.js.
//! Drawn here on the CPU for pictures and tests. The models live in assets/rock_models.bin, made from rocks.js by tools/models.mjs.
use crate::rock::{Mat, Op, Pose, Rgb, V, clamp01, draw, luma, mj, outlines};
use resvg::tiny_skia::{self, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};
use std::sync::LazyLock;

pub type M3 = [[f64; 3]; 3];
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Item { Glasses, Hat, Laptop, Brush, Phones, Mug }
use Item::*;
pub const ITEMS: [Item; 6] = [Glasses, Hat, Laptop, Brush, Phones, Mug];
/// The parts people can color, with the color they start in.
pub fn parts(i: Item) -> &'static [(&'static str, Rgb)] { match i {
    Glasses => const { &[("Frame", hex(0x3d5bff)), ("Arms", hex(0x3d5bff)), ("Lenses", hex(0x8fd3ff))] }, Hat => const { &[("Hat", hex(0xff6b4a)), ("Band", hex(0xfff0dc))] },
    Laptop => const { &[("Laptop", hex(0x8c94a6)), ("Logo", hex(0xf4f4f4))] }, Brush => const { &[("Paint", hex(0xff4f8b)), ("Handle", hex(0xf0b45c)), ("Bristles", hex(0x5a3d2e))] },
    Phones => const { &[("Band", hex(0xff5f57)), ("Cups", hex(0xff5f57)), ("Pads", hex(0xfff0dc))] }, Mug => const { &[("Mug", hex(0xfff0dc)), ("Drink", hex(0x8a5a3a))] } } }
pub const fn hex(n: u32) -> Rgb { [(n >> 16) as u8, (n >> 8) as u8, n as u8] }
#[derive(Clone, Copy, PartialEq)] enum Tint { Part(&'static str, f64), Fixed(Rgb), Body, Eye }
fn mesh_tint(part: &str) -> Tint { use Tint::*; match part { "frame" => Part("Frame", 1.), "arms" => Part("Arms", 1.), "lens" => Part("Lenses", 1.), "hat" => Part("Hat", 1.), "brim" => Part("Hat", 0.86), "band" => Part("Band", 1.), "lid" => Part("Laptop", 1.), "base" => Part("Laptop", 0.8), "keys" => Part("Laptop", 0.5),
    "screen" => Fixed(hex(0xbfe3ff)), "logo" => Part("Logo", 1.), "him" => Body, "himeye" => Eye, "handle" => Part("Handle", 1.), "hair" => Part("Bristles", 1.), "paint" => Part("Paint", 1.), "metal" => Fixed(hex(0xc9d0da)), "shine" => Fixed(hex(0xffffff)),
    "arc" => Part("Band", 0.86), "strap" => Part("Band", 1.), "cushion" => Part("Cups", 0.80), "cup" => Part("Cups", 1.), "pad" => Part("Pads", 1.), "mug" => Part("Mug", 1.), "grip" => Part("Mug", 0.86), "inside" => Part("Mug", 0.72), "drink" => Part("Drink", 1.), _ => panic!("no color for {part}") } }

/// One thing on his head, one on each side. Glasses go with everything.
fn clash(i: Item) -> Option<Item> { match i { Hat => Some(Phones), Phones => Some(Hat), Brush => Some(Mug), Mug => Some(Brush), _ => None } }
#[derive(Clone, Debug)] pub struct Gear { pub on: [bool; 6], pub since: [f64; 6], pub picked: Vec<(Item, &'static str, Rgb)>, pub shape: &'static str, 
    /// Laptop, headphones, mug: wink, moon, term, star, none, or the mark of an AI (claude, codex, openai, gemini, grok, meta). Never on the Rock himself.
    pub logo: &'static str, pub phones_logo: &'static str, pub mug_logo: &'static str, /// phones-soft is Rocks Chat's own, phones is the one from Rocks.
    pub phones: &'static str, pub shades: bool, pub shine: bool, pub time: f64 }
impl Default for Gear { fn default() -> Self { Self { on: [false; 6], since: [9.; 6], picked: vec![], shape: "round", logo: "wink", phones_logo: "none", mug_logo: "none", phones: "phones-soft", shades: false, shine: true, time: 0. } } }
impl Gear {
    pub fn has(&self, i: Item) -> bool { self.on[i as usize] }
    /// Puts it on: it pops, the only bounce he has.
    pub fn wear(&mut self, i: Item) { if let Some(c) = clash(i) { self.off(c) } if !self.has(i) { self.since[i as usize] = 0. } self.on[i as usize] = true; }
    pub fn off(&mut self, i: Item) { self.on[i as usize] = false }
    pub fn dye(&mut self, i: Item, part: &'static str, c: Rgb) { self.picked.retain(|p| (p.0, p.1) != (i, part)); self.picked.push((i, part, c)); }
    /// Builder: already worn, no pop.
    pub fn with(mut self, i: Item, colors: &[(&'static str, u32)]) -> Self { self.wear(i); self.since[i as usize] = 9.; for c in colors { self.dye(i, c.0, hex(c.1)) } self }
    /// The same mark on everything that can carry one.
    pub fn brand(mut self, mark: &'static str) -> Self { (self.logo, self.phones_logo, self.mug_logo) = (mark, mark, mark); self }
    pub fn step(&mut self, dt: f64) { self.time += dt; for s in &mut self.since { *s += dt } }
    fn pop(&self, i: Item) -> f64 { let s = self.since[i as usize]; 1. - (-9. * s).exp() * (13. * s).cos() }
    /// The color a part is drawn in. One that would get lost on his body changes by itself.
    pub fn color(&self, i: Item, part: &str, body: Rgb) -> Rgb {
        let main = match i { Glasses => "Frame", Hat => "Hat", Laptop => "Laptop", Brush => "Handle", Phones => "Cups", Mug => "Mug" };
        let pick = |p: &str| self.picked.iter().find(|q| q.0 == i && q.1 == p).map(|q| q.2); let base = |p: &str| parts(i).iter().find(|q| q.0 == p).unwrap().1;
        let was = pick(main).unwrap_or(base(main)); let now = lit(clear(was, body)); let moved = (now != was).then_some(now);
        let own = |p: &str| if p == main || (i == Phones && p == "Band") { moved.or(pick(p)) } else { pick(p) };
        if let Some(c) = own(part) { return c } if part == "Lenses" && self.shades { return hex(0x1d1d1d) } if part == "Arms" && let Some(c) = own("Frame") { return c } base(part)
    }
}
fn gap(a: Rgb, b: Rgb) -> f64 { let d = |i: usize| a[i] as f64 - b[i] as f64; ((d(0) * 0.8).powi(2) + d(1).powi(2) + (d(2) * 0.7).powi(2)).sqrt() }
fn clear(c: Rgb, on: Rgb) -> Rgb { let (cream, navy) = (hex(0xfff0dc), hex(0x2b3674)); if gap(c, on) > 75. { c } else if luma(on) > 0.62 { hex(0x262626) } else if luma(on) < 0.3 || gap(cream, on) > gap(navy, on) { cream } else { navy } }
/// Black gets lost on a dark page.
fn lit(c: Rgb) -> Rgb { if luma(c) < 0.19 { hex(0x4b4b57) } else { c } }

struct Mesh { model: String, part: String, v: Vec<[f64; 3]>, i: Vec<u16> }
static MODELS: LazyLock<Vec<Mesh>> = LazyLock::new(|| { let mut all = load(include_bytes!("../assets/rock_models.bin")); all.extend(load(include_bytes!("../assets/phones_soft.bin"))); all });
fn load(mut b: &[u8]) -> Vec<Mesh> {
    fn take<'a>(b: &mut &'a [u8], n: usize) -> &'a [u8] { let (a, r) = b.split_at(n); *b = r; a } fn u16_(b: &mut &[u8]) -> usize { let t = take(b, 2); u16::from_le_bytes([t[0], t[1]]) as usize }
    let text = |b: &mut &[u8]| { let n = take(b, 1)[0] as usize; String::from_utf8(take(b, n).into()).unwrap() };
    (0..u16_(&mut b)).map(|_| { let model = text(&mut b); let part = text(&mut b); let n = u16_(&mut b);
        let v = take(&mut b, n * 6).chunks(6).map(|c| [0, 2, 4].map(|k| (i16::from_le_bytes([c[k], c[k + 1]]) as f64 / 32767.).max(-1.))).collect(); let n = u16_(&mut b); let i = take(&mut b, n * 2).chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect(); Mesh { model, part, v, i } }).collect() }

fn mul(a: M3, b: M3) -> M3 { std::array::from_fn(|r| std::array::from_fn(|c| (0..3).map(|k| a[r][k] * b[k][c]).sum())) }
fn on(m: &M3, v: [f64; 3]) -> [f64; 3] { std::array::from_fn(|r| (0..3).map(|k| m[r][k] * v[k]).sum()) }
fn rx(a: f64) -> M3 { let (s, c) = a.sin_cos(); [[1., 0., 0.], [0., c, -s], [0., s, c]] }
fn ry(a: f64) -> M3 { let (s, c) = a.sin_cos(); [[c, 0., s], [0., 1., 0.], [-s, 0., c]] }
fn rz(a: f64) -> M3 { let (s, c) = a.sin_cos(); [[c, -s, 0.], [s, c, 0.], [0., 0., 1.]] }
/// How each thing is held: the pivot where it touches him, R moves the pivot, M turns the model around it.
fn held(i: Item, p: &Pose, t: f64) -> ([f64; 3], M3, M3) {
    let roll = rz(-p.roll); let turn = mul(ry(p.yaw), rx(p.pitch)); let whole = mul(roll, turn); let side = |x: f64| mul(rz(-p.roll * 0.6), mul(rx(x), mul(ry(p.yaw), rx(p.pitch * 0.35))));
    match i {
        Glasses => ([0., 0.05, 1.], whole, whole), Phones => ([0., 1., 0.], whole, whole),
        Hat => { let lean = mul(roll, mul(rz(-0.16 * p.yaw.sin()), rx(0.13))); let m = mul(lean, mul(ry(p.yaw), mul(rx(p.pitch * 1.25), mul(rz(0.13), rx(-0.05))))); ([0., 0.8, 0.], m, m) }
        Mug => { let m = side(0.3); ([1.02, -0.5, 0.62], m, mul(m, rz(0.03 * (t * 1.6).sin()))) }
        Laptop => { let m = side(0.2); ([-1.02, -0.62, 0.86], m, mul(m, rx(0.008 * (t * 2.1).sin()))) }
        Brush => ([0.906, -0.377, 0.427], whole, mul(whole, mul(rz(0.07 * (t * 1.9).sin() + 0.03 * (t * 3.7).sin()), rx(0.05 * (t * 1.4).cos())))),
    }
}
/// One mesh, placed: m * v + o in ball units (x right, y up, z to you), premultiplied color.
pub struct Part { pub color: [f64; 4], pub o: [f64; 3], pub m: M3, pub tris: usize, mesh: usize, stamp: Option<Stamp> }
pub fn place(p: &Pose, g: &Gear, body: Rgb, eye: Rgb) -> (Vec<Part>, f64) {
    let r0 = outlines(p).1; let fit = 1. - mj(clamp01(p.split) / 0.3); let mut out = vec![]; if fit < 0.02 { return (out, r0) }
    for i in [Hat, Laptop, Brush, Phones, Mug, Glasses] { if !g.has(i) { continue }
        let (pivot, r, m) = held(i, p, g.time); let z = fit * g.pop(i) * r0; let (a, b) = (on(&r, pivot), on(&m, pivot)); let o = [p.x + a[0] * r0 - b[0] * z, -p.y + a[1] * r0 - b[1] * z, a[2] * r0 - b[2] * z]; let m = m.map(|r| r.map(|v| v * 2.2 * z));
        let mut names = match i { Glasses => vec![format!("glasses-{}", g.shape)], Hat => vec!["hat".into()], Laptop => vec!["laptop".into()], Brush => vec!["brush".into()], Phones => vec![g.phones.into()], Mug => vec!["mug".into()] };
        if i == Laptop && MODELS.iter().any(|m| m.model == format!("logo-{}", g.logo)) { names.push(format!("logo-{}", g.logo)) }
        for name in names { let mut set: Vec<usize> = (0..MODELS.len()).filter(|&k| MODELS[k].model == name && (g.shine || MODELS[k].part != "shine")).collect(); assert!(!set.is_empty(), "no model {name}"); set.sort_by_key(|&k| match MODELS[k].part.as_str() { "lens" => 1, "shine" => 2, _ => 0 });
            for k in set { let part = &MODELS[k].part; let (c, f) = match mesh_tint(part) { Tint::Part(n, f) => (g.color(i, n, body), f), Tint::Fixed(c) => (c, 1.), Tint::Body => (body, 1.), Tint::Eye => (eye, 1.) };
                let a = match (part.as_str(), g.shades) { ("lens", true) => 0.94, ("lens", _) => 0.34, ("shine", true) => 0.55, ("shine", _) => 0.9, _ => 1. }; let c = c.map(|v| v as f64 / 255. * f * a); out.push(Part { color: [c[0], c[1], c[2], a], o, m, tris: MODELS[k].i.len() / 3, mesh: k, stamp: stamp(g, i, part, k, body) }); } }
    }
    (out, r0)
}

/// A logo painted flat on a part of the model, so it turns with it. Model space: middle, right, up, out, and half its width.
struct Stamp { mask: &'static Mips, c: [f64; 3], right: [f64; 3], up: [f64; 3], out: [f64; 3], half: f64, color: [f32; 3] }
const MASK: usize = 256;
/// The mark in 256, 128 ... 8 pixels, so it stays calm when it is small.
type Mips = Vec<Vec<f32>>;
fn mips(m: Vec<f32>) -> Mips { let mut all = vec![m]; let mut n = MASK; while n > 8 { let a = all.last().unwrap(); let h = n / 2; let b = (0..h * h).map(|i| { let (x, y) = (i % h * 2, i / h * 2); (a[y * n + x] + a[y * n + x + 1] + a[(y + 1) * n + x] + a[(y + 1) * n + x + 1]) / 4. }).collect(); all.push(b); n = h; } all }
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn unit(a: [f64; 3]) -> [f64; 3] { let l = dot(a, a).sqrt(); a.map(|v| v / l) }
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
/// The laptop's lid: middle, right, up, out. Read from the moon that sits on it.
static LID: LazyLock<[[f64; 3]; 4]> = LazyLock::new(|| {
    let m = MODELS.iter().find(|m| m.model == "logo-moon").unwrap(); let mut n = [0.; 3]; for t in m.i.chunks(3) { let [a, b, c] = [0, 1, 2].map(|k| m.v[t[k] as usize]); let d = |p: [f64; 3]| [p[0] - a[0], p[1] - a[1], p[2] - a[2]]; let mut x = cross(d(b), d(c)); if x[2] < 0. { x = x.map(|v| -v) } for k in 0..3 { n[k] += x[k] } }
    let out = unit(n); let y = [0., 1., 0.]; let k = dot(y, out); let up = unit(std::array::from_fn(|i| y[i] - out[i] * k)); let right = cross(up, out);
    let lid = MODELS.iter().find(|m| m.part == "lid").unwrap(); let mid = |a: [f64; 3]| { let (lo, hi) = lid.v.iter().map(|v| dot(*v, a) * 2.2).fold((9f64, -9f64), |b, v| (b.0.min(v), b.1.max(v))); (lo + hi) / 2. };
    let (r, u, o) = (mid(right), mid(up), lid.v.iter().map(|v| dot(*v, out) * 2.2).fold(-9., f64::max)); [std::array::from_fn(|i| right[i] * r + up[i] * u + out[i] * o), right, up, out] });
/// Any mark as a white picture: an AI's from assets/marks, or one of ours from its own model.
pub fn mark(name: &str) -> Option<(usize, &'static [f32])> { mask(name).map(|m| (MASK, &m[0][..])) }
fn mask(name: &str) -> Option<&'static Mips> {
    static ALL: LazyLock<Vec<(&str, Mips)>> = LazyLock::new(|| {
        let mut v: Vec<(&str, Vec<f32>)> = [("claude", include_str!("../assets/marks/claude.svg")), ("codex", include_str!("../assets/marks/codex.svg")), ("openai", include_str!("../assets/marks/openai.svg")), ("gemini", include_str!("../assets/marks/gemini.svg")), ("grok", include_str!("../assets/marks/grok.svg")), ("meta", include_str!("../assets/marks/meta.svg"))].into_iter().map(|(n, s)| {
            let body = &s[s.find("<path").unwrap()..s.rfind("</svg>").unwrap()]; let t = resvg::usvg::Tree::from_str(&format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{MASK}" height="{MASK}" viewBox="0 0 24 24"><g fill="#fff" fill-rule="evenodd">{body}</g></svg>"##), &Default::default(), &Default::default()).unwrap();
            let mut px = Pixmap::new(MASK as u32, MASK as u32).unwrap(); resvg::render(&t, Transform::identity(), &mut px.as_mut()); (n, px.pixels().iter().map(|p| p.alpha() as f32 / 255.).collect()) }).collect();
        let [_, right, up, _] = *LID; for (n, model) in [("wink", "logo-wink"), ("moon", "logo-moon"), ("term", "logo-term"), ("star", "logo-star")] {
            let set: Vec<_> = MODELS.iter().filter(|m| m.model == model).collect(); let flat = |p: &[f64; 3]| [dot(*p, right), -dot(*p, up)]; let all: Vec<V> = set.iter().flat_map(|m| m.v.iter().map(flat)).collect(); let b = |k: usize| all.iter().fold((9f64, -9f64), |b, v| (b.0.min(v[k]), b.1.max(v[k]))); let (x, y) = (b(0), b(1)); let s = MASK as f64 * 0.96 / (x.1 - x.0).max(y.1 - y.0);
            let mut px = Pixmap::new(MASK as u32, MASK as u32).unwrap(); for m in set { let mut paint = Paint { anti_alias: false, ..Default::default() }; paint.set_color_rgba8(255, 255, 255, 255); if m.part == "himeye" { paint.blend_mode = tiny_skia::BlendMode::DestinationOut }
                for t in m.i.chunks(3) { let mut pb = PathBuilder::new(); for (n, k) in t.iter().enumerate() { let q = flat(&m.v[*k as usize]); let q = [(q[0] - (x.0 + x.1) / 2.) * s + MASK as f64 / 2., (q[1] - (y.0 + y.1) / 2.) * s + MASK as f64 / 2.].map(|v| v as f32); if n == 0 { pb.move_to(q[0], q[1]) } else { pb.line_to(q[0], q[1]) } } pb.close(); if let Some(p) = pb.finish() { px.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None) } } }
            v.push((n, px.pixels().iter().map(|p| p.alpha() as f32 / 255.).collect())); } v.into_iter().map(|(n, m)| (n, mips(m))).collect() });
    ALL.iter().find(|m| m.0 == name).map(|m| &m.1)
}
fn stamp(g: &Gear, i: Item, part: &str, mesh: usize, body: Rgb) -> Option<Stamp> {
    let (name, base) = match (i, part) { (Laptop, "lid") if !matches!(g.logo, "wink" | "moon" | "term" | "star") => (g.logo, "Laptop"), (Phones, "cup") => (g.phones_logo, "Cups"), (Mug, "mug") => (g.mug_logo, "Mug"), _ => return None };
    let mask = mask(name)?; let under = g.color(i, base, body); let color = g.picked.iter().find(|p| p.0 == i && p.1 == "Logo").map(|p| p.2).unwrap_or(if luma(under) > 0.62 { hex(0x262626) } else { hex(0xf4f4f4) }).map(|v| v as f32 / 255.);
    Some(match i { Laptop => { let [c, right, up, out] = *LID; Stamp { mask, c, right, up, out, half: 0.27, color } }
        Phones => { let s = MODELS[mesh].v.iter().map(|v| v[0]).sum::<f64>().signum(); let own = g.phones == "phones"; Stamp { mask, c: [if own { 1.32 } else { 1.28 } * s, if own { -0.02 } else { -0.03 }, 0.], right: [0., 0., -s], up: [0., 1., 0.], out: [s, 0., 0.], half: if own { 0.27 } else { 0.17 }, color } }
        _ => Stamp { mask, c: [1.2, -0.62, 0.96], right: [1., 0., 0.], up: [0., 1., 0.], out: [0., 0., 1.], half: 0.23, color } })
}
impl Stamp {
    /// How strong the mark is here. `px` is how many samples half of it covers.
    fn at(&self, p: [f64; 3], deep: f64, px: f64) -> f32 { let d = [p[0] - self.c[0], p[1] - self.c[1], p[2] - self.c[2]]; if dot(d, self.out) < -deep { return 0. } let level = ((MASK as f64 / 2. / px).log2().floor().max(0.) as usize).min(self.mask.len() - 1); let size = MASK >> level; let mask = &self.mask[level];
        let k = size as f64 / 2.; let (x, y) = ((dot(d, self.right) / self.half + 1.) * k - 0.5, (1. - dot(d, self.up) / self.half) * k - 0.5); if x < 0. || y < 0. || x >= (size - 1) as f64 || y >= (size - 1) as f64 { return 0. }
        let (i, j) = (x as usize, y as usize); let (u, v) = ((x - i as f64) as f32, (y - j as f64) as f32); let m = |i: usize, j: usize| mask[j * size + i]; (m(i, j) * (1. - u) + m(i + 1, j) * u) * (1. - v) + (m(i, j + 1) * (1. - u) + m(i + 1, j + 1) * u) * v }
    /// Too small or turned too far to read: gone, instead of a smudge. `k` is his radius in pixels.
    fn seen(&self, m: &M3, k: f64) -> f32 { let o = on(m, self.out); let face = o[2] / dot(o, o).sqrt().max(1e-9); if face < 0.35 { 0. } else { clamp01((self.half * 2. * k * face - 9.) / 5.) as f32 } }
}

/// Paints what he wears over him. `at` is his middle and `k` his radius, in pixels.
fn paint_gear(px: &mut Pixmap, p: &Pose, parts: &[Part], r0: f64, at: V, k: f64) {
    if parts.is_empty() { return } let ss = if k < 130. { 3 } else { 2 } as i32; let half = (k * 2.2).ceil() as i32; let (x0, y0) = (at[0].floor() as i32 - half, at[1].floor() as i32 - half); let n = half * 2; let w = (n * ss) as usize; let s = k * ss as f64; let c = [(at[0] - x0 as f64) * ss as f64, (at[1] - y0 as f64) * ss as f64];
    let mut depth = vec![f64::MIN; w * w]; let mut col = vec![[0f32; 4]; w * w];
    // the ball itself only writes depth, so whatever goes behind him is really hidden
    let (r, bx, by) = (r0 * 0.995, c[0] + p.x * s, c[1] + p.y * s); for y in 0..w { for x in 0..w { let (u, v) = ((x as f64 + 0.5 - bx) / s, (y as f64 + 0.5 - by) / s); let h = r * r - u * u - v * v; if h > 0. { depth[y * w + x] = h.sqrt() } } }
    for q in parts { let m = &MODELS[q.mesh]; let v: Vec<[f64; 3]> = m.v.iter().map(|v| { let e = on(&q.m, *v); [c[0] + (e[0] + q.o[0]) * s, c[1] - (e[1] + q.o[1]) * s, e[2] + q.o[2]] }).collect(); let color = q.color.map(|v| v as f32); let seen = q.stamp.as_ref().map(|s| s.seen(&q.m, k)).unwrap_or(0.);
        for t in m.i.chunks(3) { let [a, b, d] = [v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]]; let area = (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0]); if area.abs() < 1e-9 { continue }
            let lo = |i: usize| (a[i].min(b[i]).min(d[i]) - 0.5).ceil().max(0.) as usize; let hi = |i: usize| ((a[i].max(b[i]).max(d[i]) - 0.5).floor() + 1.).clamp(0., w as f64) as usize;
            for y in lo(1)..hi(1) { for x in lo(0)..hi(0) { let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5); let e = |p: [f64; 3], q: [f64; 3]| ((q[0] - p[0]) * (fy - p[1]) - (q[1] - p[1]) * (fx - p[0])) / area; let (wa, wb) = (e(b, d), e(d, a)); let wd = 1. - wa - wb; if wa < -1e-9 || wb < -1e-9 || wd < -1e-9 { continue }
                let z = wa * a[2] + wb * b[2] + wd * d[2]; let i = y * w + x; if z >= depth[i] { depth[i] = z; let mut color = color; if seen > 0. && let Some(s) = &q.stamp { let [a, b, d] = [0, 1, 2].map(|n| m.v[t[n] as usize]); let a = s.at(std::array::from_fn(|n| 2.2 * (wa * a[n] + wb * b[n] + wd * d[n])), if s.out[2] == 1. { 0.2 } else { 0.05 }, s.half * k * ss as f64) * seen; for n in 0..3 { color[n] += (s.color[n] - color[n]) * a } } let o = &mut col[i]; for n in 0..4 { o[n] = color[n] + o[n] * (1. - color[3]) } } } } } }
    let (pw, ph) = (px.width() as i32, px.height() as i32); let data = px.pixels_mut(); let norm = 1. / (ss * ss) as f32;
    for y in 0..n { for x in 0..n { let (sx, sy) = (x + x0, y + y0); if sx < 0 || sy < 0 || sx >= pw || sy >= ph { continue } let mut a = [0f32; 4]; for j in 0..ss { for i in 0..ss { let c = col[((y * ss + j) as usize) * w + (x * ss + i) as usize]; for n in 0..4 { a[n] += c[n] } } } if a[3] == 0. { continue }
        let a = a.map(|v| v * norm); let d = &mut data[(sy * pw + sx) as usize]; let al = ((a[3] + d.alpha() as f32 / 255. * (1. - a[3])) * 255.).round().min(255.) as u8; let mix = |v: f32, d: u8| ((v + d as f32 / 255. * (1. - a[3])) * 255.).round().clamp(0., al as f32) as u8;
        *d = tiny_skia::PremultipliedColorU8::from_rgba(mix(a[0], d.red()), mix(a[1], d.green()), mix(a[2], d.blue()), al).unwrap(); } }
}
fn paint_ops(px: &mut Pixmap, ops: &[Op]) {
    for op in ops { let m = op.m.0.map(|v| v as f32); let t = Transform::from_row(m[0], m[1], m[2], m[3], m[4], m[5]); let mut pb = PathBuilder::new(); for (i, p) in op.pts.iter().enumerate() { let (x, y) = (p[0] as f32, p[1] as f32); if i == 0 { pb.move_to(x, y) } else { pb.line_to(x, y) } } if op.line.is_none() { pb.close() } let Some(path) = pb.finish() else { continue };
        let mut paint = Paint { anti_alias: true, ..Default::default() }; paint.set_color_rgba8(op.color[0], op.color[1], op.color[2], (op.alpha * 255.).round() as u8);
        let mask = op.inside.and_then(|r| { let mut k = tiny_skia::Mask::new(px.width(), px.height())?; let c = PathBuilder::from_circle(0., 0., r as f32)?; k.fill_path(&c, FillRule::Winding, true, t); Some(k) });
        match op.line { None => px.fill_path(&path, &paint, FillRule::Winding, t, mask.as_ref()), Some(w) => px.stroke_path(&path, &paint, &Stroke { width: w as f32, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, t, mask.as_ref()) } }
}
/// Him and everything he wears, once. `r` is his radius in pixels, `fade` 1 is solid.
pub fn paint(to: &mut Pixmap, p: &Pose, body: Rgb, g: &Gear, at: V, r: f64, fade: f32) {
    let half = (r * 2.3).ceil() + 2.; let (ox, oy) = ((at[0] - half).floor(), (at[1] - half).floor()); let n = (half * 2.) as u32 + 2; let mut px = Pixmap::new(n, n).unwrap(); let c = [at[0] - ox, at[1] - oy];
    let (ops, front) = draw(Mat::new(c[0], c[1], r), p, body, g.time); let eye = if luma(body) < 0.42 { [0xf4; 3] } else { [0x1d; 3] };
    paint_ops(&mut px, &ops[..front]); let (parts, r0) = place(p, g, body, eye); paint_gear(&mut px, p, &parts, r0, c, r); paint_ops(&mut px, &ops[front..]);
    to.draw_pixmap(ox as i32, oy as i32, px.as_ref(), &tiny_skia::PixmapPaint { opacity: fade, ..Default::default() }, Transform::identity(), None);
}
