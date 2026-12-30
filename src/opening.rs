//! The first time somebody opens the app: one Rock, a few, a thousand, one white pebble. He spins and becomes the name. 
use super::*; use crate::word; use std::f32::consts::PI;
/// Where a tap skips to: the name stands, the button comes.
pub const END: f32 = 5.35;
const GO: f32 = 2.38; const LAST: f32 = 3.16; const SPIN: f32 = 3.62; const NAME: f32 = 4.42; const CHAT: f32 = 4.74; const HOP: f32 = 2.12;
struct One { c: P, r: f32, at: f32, off: f32, seed: f32, col: [f32; 3], star: Option<usize> }
#[derive(Default)] pub struct Crowd { all: Vec<One>, stars: Vec<Rock>, size: P, blink: f32, tag: u64 }
/// Color, across, down, what he wears, his logo.
const STARS: [(u32, f32, f32, usize, usize); 6] = [(0xE5744A, 0.70, 0.60, 2, 0), (0x2FBF92, 0.25, 0.33, 4, 0), (0x4C7DFF, 0.72, 0.25, 0, 3), (0x4b4b57, 0.23, 0.68, 0, 1), (0xf2c14e, 0.45, 0.84, 1, 0), (0xb98cf0, 0.88, 0.80, 5, 0)];
const COLORS: [u32; 14] = [0xff9a3c, 0xE5744A, 0x2FBF92, 0x4C7DFF, 0x4b4b57, 0xf2c14e, 0xb98cf0, 0xff7aa8, 0x7cc4ff, 0x8fd16a, 0xd94f4f, 0xf4ead8, 0x3f8f8a, 0xffb58a];
fn soft(p: f32) -> f32 { let p = p.clamp(0., 1.); p * p * (3. - 2. * p) }
fn hop(p: f32) -> f32 { if (0. ..1.).contains(&p) { (p * PI).sin() } else { 0. } }
fn land(p: f32) -> f32 { if p <= 0. { 0. } else { 1. - (1. + 8. * p) * (-8. * p).exp() * (1. - 0.0 * p) + 0.16 * (p * 7.5).sin() * (-5. * p).exp() } }
fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
impl Crowd {
    fn fill(&mut self, w: f32, h: f32) {
        self.size = [w, h]; self.all.clear(); let mut n = 0x9e37_79b9u32; let mut any = move || { n ^= n << 13; n ^= n >> 17; n ^= n << 5; (n >> 8) as f32 / 16777216. }; let mid = [w / 2., h * 0.42];
        // three rows deep: a full wall of small ones, then bigger ones with gaps
        for (r, gap, deep) in [(14.5f32, 24.5f32, 0.30f32), (21., 47., 0.12), (31., 98., 0.)] { let (nx, ny) = ((w / gap) as i32 + 2, (h / (gap * 0.87)) as i32 + 2); for j in 0..ny { for i in 0..nx { let c = [(i as f32 + if j % 2 == 0 { 0. } else { 0.5 }) * gap + (any() - 0.5) * gap * 0.34, (j as f32 + 0.3) * gap * 0.87 + (any() - 0.5) * gap * 0.34]; let k = rgb(COLORS[(any() * 13.99) as usize], 1.); let k = [0, 1, 2].map(|i| mix(k[i], [0.05, 0.10, 0.28][i], deep)); if r > 30. && STARS.iter().any(|s| (s.1 * w - c[0]).hypot(s.2 * h - c[1]) < 58.) || r > 30. && (c[0] - mid[0]).hypot(c[1] - h * 0.5) < 60. { continue } self.all.push(One { c, r: r * (0.9 + 0.22 * any()), at: 0., off: 0., seed: any(), col: k, star: None }) } } }
        let k = rgb(0xff9a3c, 1.); self.all.push(One { c: [mid[0], h * 0.5], r: 36., at: 0., off: 0., seed: 0.5, col: [k[0], k[1], k[2]], star: None }); let first = self.all.len() - 1;
        for (n, s) in STARS.iter().enumerate() { let k = rgb(s.0, 1.); self.all.push(One { c: [s.1 * w, s.2 * h], r: 35., at: 0., off: 0., seed: 0.2 + 0.1 * n as f32, col: [k[0], k[1], k[2]], star: Some(n) }) }
        let mut order: Vec<(f32, usize)> = self.all.iter().enumerate().map(|(i, o)| ((o.c[0] - mid[0]).hypot(o.c[1] - h * 0.55) * if o.r > 30. { 0.35 } else if o.r > 19. { 0.75 } else { 1.05 } + o.seed * 130., i)).filter(|o| o.1 != first).collect(); order.sort_by(|a, b| a.0.total_cmp(&b.0)); let all = (order.len() as f32).ln();
        for (n, (_, i)) in order.iter().enumerate() { self.all[*i].at = 0.66 + 1.05 * (((n + 1) as f32).ln() / all).powf(0.9) } self.all[first].at = 0.08;
        let far = w.hypot(h) / 2.; for o in &mut self.all { let d = (o.c[0] - mid[0]).hypot(o.c[1] - mid[1]) / far; o.off = GO + 0.30 * d + 0.06 * o.seed } let l = self.all.len(); self.all[l - 6].off = LAST;
        self.stars = STARS.iter().map(|s| { let mut g = Dress::default(); g.on[s.3] = true; if s.3 == 0 { g.shape = s.4 as u8 as _; if s.4 == 1 { g.shades = true; g.dye(0, 0, 0xf4f4f4) } } if s.3 == 2 { g.logos[0] = 0 } if s.3 == 4 { for p in 0..3 { g.dye(4, p, [0x8a8a90, 0x8a8a90, 0x5c5c60][p]) } } Rock::new(hex(s.0), g.gear()) }).collect();
    }
}
impl<H: Host> App<H> {
    pub(super) fn welcome(&mut self, st: &mut Stage, l: &mut Layer, dt: f32) {
        if self.hello == 0. && self.world.met { self.hello = END } if self.sheet == Sheet::None || self.hello < END { self.hello += dt } let q = self.hello; if q > END && !self.world.met { self.world.met = true; self.dirty = true } if q < END + 1.5 || !self.poked.is_empty() || self.greeted.is_some() { self.still = 0. } let away = 1. - ease(self.nav.x * 2.); if away <= 0. { return }
        let (w, h) = (self.w, self.h); let mid = [w / 2., h * 0.42]; if q < GO + 1.4 && self.crowd.size != [w, h] { self.crowd.fill(w, h) }
        l.under.round([0., 0., w, h], 0., [0.0, 0.20, 0.56, 0.36 * soft((q - 0.5) / 1.5) * away]); let u = (w - 44.) / word::WIDE; let x0 = mid[0] - word::WIDE / 2. * u; let base = mid[1] + u * 0.5;
        // the thousand
        if q < LAST + 0.5 { let crowd = std::mem::take(&mut self.crowd); for (n, o) in crowd.all.iter().enumerate() { let p = (q - o.at) / 0.5; if p <= 0. { continue } let e = ((q - o.off) / if o.off == LAST { 0.30 } else { 0.40 }).clamp(0., 1.); if e >= 1. { continue }
            let up = 50. + 90. * o.seed; let mut c = if p < 1. { let g = h + o.r + 10.; [o.c[0] + (1. - p) * (o.seed - 0.5) * 60., mix(g, o.c[1], p) - 4. * p * (1. - p) * up - (g - o.c[1]) * p * (1. - p)] } else { let t = (p - 1.) * 0.5; [o.c[0], o.c[1] - 9. * (t * 16.).sin().abs() * (-7. * t).exp()] };
            if n + 7 == crowd.all.len() && p >= 1. { c[1] -= 30. * hop((q - 0.72) / 0.34) }
            let d = [o.c[0] - mid[0], o.c[1] - mid[1]]; let late = d[0].hypot(d[1]) * 0.00022; c[1] -= (16. + 14. * o.seed) * hop((q - HOP - late) / 0.27);
            let t = self.t * 0.6 + o.seed * 40.; let glance = |k: f32| ((t * k).sin() * 1.7).clamp(-1., 1.); let mut look = [0.42 * glance(1.9), 0.26 * glance(1.3) - 0.05]; let mut lid: f32 = if (t * 0.9 + o.seed * 7.).fract() < 0.05 { 0.1 } else { 1. }; let mut glad = if o.seed > 0.72 { 1. } else { 0. }; let mut roll = (1. - p.min(1.)) * (o.seed - 0.5) * 5.; let mut eyes: f32 = 1.08; let mut r = o.r; let mut col = o.col;
            if n + 7 == crowd.all.len() { glad = 0.; if p > 1. && q < 1.0 { look = [0.0, -0.05] } if q > 0.95 { look = [0.45 * glance(3.), -0.1] } }
            if o.off == LAST && q > GO + 0.36 { let t = q - GO - 0.36; glad = 0.; lid = 1.; look = if t < 0.14 { [-0.5, 0.] } else if t < 0.27 { [0.5, 0.05] } else { eyes = 1.32; [-0.42, -0.42] }; c[1] -= 11. * hop((t - 0.27) / 0.13) }
            if e > 0. { let k = e.powf(2.4); let a = 1.5 * k; let d = [c[0] - mid[0], c[1] - mid[1]]; c = [mid[0] + (d[0] * a.cos() - d[1] * a.sin()) * (1. - k), mid[1] + (d[0] * a.sin() + d[1] * a.cos()) * (1. - k)]; r *= 1. - 0.72 * k; roll += if o.off == LAST { 2. * PI * k } else { a }; let f = k * k; col = [0, 1, 2].map(|i| mix(col[i], [0.965, 0.957, 0.941][i], f)); if o.off != LAST { lid = lid.max(0.8) } eyes = eyes.max(1.2) }
            if let Some(s) = o.star { let mut rock = Rock::new(crowd.stars[s].body, crowd.stars[s].gear.clone()); rock.pose = Pose { yaw: look[0] as f64, pitch: look[1] as f64, lidL: lid as f64, lidR: lid as f64, size: eyes as f64, happy: glad as f64, roll: roll as f64, ..rock::REST }; self.rock(st, &mut l.under, 1 << 31 | s as u64, &rock, c, r, away) } else { l.under.ball(c, r, [col[0], col[1], col[2], away], [look[0], look[1], lid, lid], roll, glad, eyes) }
        } self.crowd = crowd; }
        if q < GO + 0.12 { self.zones.clear(); self.zones.push(([0., 0., w, h], Tap::Skip)); return }
        // the pebble, who is the o
        let full = 25.; let got = soft((q - GO - 0.12) / 0.55); let bump = 0.16 * (((q - LAST - 0.27) * 18.).sin() * (-(q - LAST - 0.27) * 7.).exp()) * (q > LAST + 0.27) as u8 as f32; let m = soft((q - NAME) / 0.42); let o = [x0 + word::O[0] * u, base + word::O[1] * u]; let mut c = [mix(mid[0], o[0], m), mix(mid[1], o[1], m)]; let r = mix(full * (0.35 + 0.65 * got) * (1. + bump + 0.05 * (q * 40.).sin() * got * (1. - got) * 4.), u * 0.5, m) * got.max(0.25).min(1.);
        let hi = self.greeted.map(|g| q - g); let finger = (self.hold.is_some() && q > END).then_some(self.finger); let near = |v: f32, s: f32| (v / s).clamp(-0.5, 0.5); let mut look = [0f32, 0.]; let mut roll = 0.; let mut lid = 1f32; let mut glad = 0f32;
        if q < SPIN { if q > GO + 0.6 && q < LAST + 0.2 { look = [0.34, 0.34] } lid = 1. - hop((q - LAST - 0.36) / 0.16); } else if q < SPIN + 0.98 { let p = rock::sample("think", ((q - SPIN) * 1.32 + 0.12) as f64); (look, roll) = ([p.yaw as f32, p.pitch as f32], p.roll as f32); lid = p.lidL as f32 }
        else { let t = q - END; self.crowd.blink = if (t * 0.27 + 0.5).rem_euclid(1.) < 0.045 { 0.08 } else { 1. }; lid = self.crowd.blink; look = match finger { Some(f) => [near(f[0] - c[0], 230.), near(f[1] - c[1], 300.)], None if t < 0. => [0.38 * soft((q - CHAT) / 0.2) * (1. - soft((q - END + 0.12) / 0.2)), 0.], None => { let k = (t * 0.23).rem_euclid(1.); if t < 1.6 { [0., 0.] } else if k < 0.2 { [0.4, -0.1] } else if (0.5..0.62).contains(&k) { [0.05, 0.35] } else { [0., -0.02] } } } }
        let poked = |n: usize| self.poked.iter().find(|p| p.1 == n).map(|p| self.t - p.0).unwrap_or(9.); let leap = |t: f32| 15. * hop(t / 0.30) + 5. * hop((t - 0.30) / 0.2); if poked(1) < 1.1 { glad = 1. } if let Some(t) = hi { glad = soft(t / 0.15) } c[1] -= leap(poked(1)) + hi.map(|t| 24. * hop(t / 0.36) + 12. * hop((t - 0.36) / 0.28)).unwrap_or(0.);
        // the look eases, he never jerks
        let s = &mut self.gaze; if (SPIN..SPIN + 0.98).contains(&q) { (s[0].x, s[1].x, s[0].v, s[1].v) = (look[0] - (2. * PI) * (look[0] / (2. * PI)).round(), look[1], 0., 0.) } else { (s[0].to, s[1].to) = (look[0], look[1]); s[0].step(dt); s[1].step(dt); look = [s[0].x, s[1].x] }
        // letters come out of him, then the second word one by one
        if q > NAME - 0.02 { let grow: Vec<[f32; 3]> = (0..9).map(|i| if i < 5 { let far = (i as f32 - 1.).abs(); let p = (q - NAME - 0.035 * far) / 0.5; [land(p), soft(p * 1.5 - 0.12), 1.] } else { let p = (q - CHAT - 0.075 * (i - 5) as f32) / 0.42; [1., soft(p * 1.25 - 0.1), land(p * 1.1)] }).collect(); let still = grow.iter().all(|g| (g[0] - 1.).abs() < 0.004 && g[1] >= 1. && (g[2] - 1.).abs() < 0.004); let tag = if still { 1 } else { 2 + (q * 1000.) as u64 };
            let pad = 0.6; let (ww, hh) = (word::WIDE + pad * 2., 2.6); let k = u * self.s; let key = ROCK | 1 << 40; let hops: Vec<f32> = (0..9).map(|i| leap(poked(i)) + hi.map(|t| 13. * hop((t - 0.10 - 0.03 * (i as f32 - 1.).abs()) / 0.32)).unwrap_or(0.)).collect(); let moving = hops.iter().any(|v| *v > 0.01); let tag = if moving { 2 + (self.t * 1000.) as u64 } else { tag };
            if self.crowd.tag != tag || !st.has(key) { self.crowd.tag = tag; let mut m = Pixmap::new((ww * k) as u32 + 1, (hh * k) as u32 + 1).unwrap(); let mut paint = resvg::tiny_skia::Paint::default(); paint.set_color_rgba8(255, 255, 255, 255); paint.anti_alias = true;
                for (i, (_, pts)) in word::LETTERS.iter().enumerate() { if i == 1 { continue } let [go, turn, big] = grow[i]; if big <= 0.01 || i < 5 && go <= 0.01 { continue } let to = word::MIDDLE[i]; let cx = if i < 5 { mix((c[0] - x0) / u, to, go) } else { to }; let mut b = resvg::tiny_skia::PathBuilder::new(); for (j, p) in pts.iter().enumerate() { let a = j as f32 / 128. * 2. * PI; let (px, py) = (mix(0.5 * a.sin(), p[0] - to, turn), mix(-0.5 * a.cos(), p[1] + 0.5, turn)); let (x, y) = ((cx + px * big + pad) * k, (py * big - 0.5 + 0.5 * (1. - big) + 2. - hops[i] / u) * k); if j == 0 { b.move_to(x, y) } else { b.line_to(x, y) } } b.close(); if let Some(p) = b.finish() { m.fill_path(&p, &paint, resvg::tiny_skia::FillRule::Winding, Default::default(), None); } }
                st.put(key, m.width(), m.height(), m.data()); }
            let (tw, th) = st.size_of(key); l.under.pic(key, [x0 - pad * u, base - 2. * u, tw as f32 / self.s, th as f32 / self.s], away);
            // every hole in a letter is an eye, and blinks along
            for (i, e) in word::HOLES { let g = grow[i]; let k = (if i < 5 { g[1] } else { g[2] * g[1] }).clamp(0., 1.); let (rx, ry) = (0.108 * u * k, 0.122 * u * k * lid.max(0.16) * if poked(i) < 0.9 { 0.3 } else { 1. }); let d = [look[0].clamp(-0.5, 0.5) * 0.10 * u, look[1].clamp(-0.5, 0.5) * 0.10 * u]; let go = if q > SPIN + 0.98 { 1. } else { 0. }; let p = [x0 + e[0] * u + d[0] * go, base + e[1] * u + d[1] * go - hops[i]]; if k > 0.02 { l.under.shape([p[0] - rx, p[1] - ry, rx * 2., ry * 2.], [rx.min(ry); 4], [0.114, 0.114, 0.114, away * soft(k * 2. - 1.)], None) } }
            if q > END { for i in 0..9 { let a = x0 + word::MIDDLE[i] * u; self.zones.push(([a - u * 0.5, base - u * 1.5, u, u * 1.7], Tap::Poke(i))) } }
        }
        l.under.ball(c, r, [1., 1., 1., away], [look[0], look[1], lid, lid], roll, glad, 1.02); self.poked.retain(|p| self.t - p.0 < 1.4);
        if q < END { self.zones.clear(); self.zones.push(([0., 0., w, h], Tap::Skip)); return }
        // the button is the first thing you say: it shrinks into your bubble
        let k = ease((q - END) / 0.5) * away; let y = h - self.bottom - 138. + 24. * (1. - k); let d = if self.down == Some(Tap::Hello) { self.glow.x } else { 0. }; let s = t("say hi"); let m = hi.map(|t| soft(t / 0.36)).unwrap_or(0.); let tw = self.ty.width(s, 17., true) + 40.; let b = [mix(24. + 2. * d, w - 18. - tw, m), mix(y + d, y - 34., m), mix(w - 48. - 4. * d, tw, m), mix(54. - 2. * d, 42., m)]; l.over.round(b, 27., [1., 1., 1., k]); let words = if m > 0.5 { t("hi") } else { s }; self.word(st, &mut l.over, words, b[0] + b[2] / 2., b[1] + b[3] / 2. + 6., 17., m <= 0.5, false, 0.5, k * (m * 2. - 1.).abs());
        if k > 0.5 && hi.is_none() { self.zones.push(([24., y, w - 48., 54.], Tap::Hello)); self.zones.push(([60., y + 62., w - 120., 50.], Tap::Demo)) } self.word(st, &mut l.over, t("look around first"), mid[0], y + 93., 15.5, true, true, 0.5, k * (1. - m) * 0.9);
        if hi.is_some_and(|t| t > 0.95) && self.sheet == Sheet::None { self.greeted = None; self.hello = END + 2.; self.go(Sheet::Invite(Step::Pick)) }
    }
}
