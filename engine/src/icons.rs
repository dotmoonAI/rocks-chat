use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Glyph { Back, Plus, Circle, Triangle, Square, Hexagon, Share, Heart, List, Search, Person, Bulb, Bag, One, Pause, Prev, Next, Up, Photo, Reply, Copy, Bin }

impl Glyph {
    pub fn filled(self) -> bool { matches!(self, Glyph::Pause | Glyph::Prev | Glyph::Next) }
    pub fn segments(self) -> Vec<[f32; 4]> {
        let mut p = Pen::default();
        match self {
            Glyph::Back => { p.line(&[(0.42, -0.86), (-0.42, 0.0), (0.42, 0.86)]); }
            Glyph::Plus => { p.line(&[(-0.86, 0.0), (0.86, 0.0)]); p.line(&[(0.0, -0.86), (0.0, 0.86)]); }
            Glyph::Circle => p.arc(0.0, 0.0, 0.86, 0.0, TAU),
            Glyph::Triangle => p.poly(&[(0.0, -0.96), (1.00, 0.78), (-1.00, 0.78)], 0.22),
            Glyph::Square => p.poly(&[(-0.78, -0.78), (0.78, -0.78), (0.78, 0.78), (-0.78, 0.78)], 0.16),
            Glyph::Hexagon => {
                let v: Vec<_> = (0..6).map(|i| { let a = PI / 6.0 + i as f32 * PI / 3.0; (0.92 * a.cos(), 0.92 * a.sin()) }).collect();
                p.poly(&v, 0.16);
            }
            Glyph::Share => {
                p.line(&[(0.0, -0.98), (0.0, 0.30)]);
                p.line(&[(-0.36, -0.62), (0.0, -0.98), (0.36, -0.62)]);
                p.line(&[(0.34, -0.26), (0.46, -0.26)]);
                p.arc(0.46, 0.02, 0.28, -PI / 2.0, 0.0);
                p.line(&[(0.74, 0.02), (0.74, 0.66)]);
                p.arc(0.46, 0.66, 0.28, 0.0, PI / 2.0);
                p.line(&[(0.46, 0.94), (-0.46, 0.94)]);
                p.arc(-0.46, 0.66, 0.28, PI / 2.0, PI);
                p.line(&[(-0.74, 0.66), (-0.74, 0.02)]);
                p.arc(-0.46, 0.02, 0.28, PI, 1.5 * PI);
                p.line(&[(-0.46, -0.26), (-0.34, -0.26)]);
            }
            Glyph::Heart => {
                for s in [1.0, -1.0] {
                    p.curve((0.0, 0.84), (s * 0.55, 0.46), (s * 0.94, 0.08), (s * 0.94, -0.34));
                    p.curve((s * 0.94, -0.34), (s * 0.94, -0.92), (s * 0.22, -1.00), (0.0, -0.46));
                }
            }
            Glyph::List => for y in [-0.6, 0.0, 0.6] {
                p.line(&[(-0.86, y), (-0.84, y)]);
                p.line(&[(-0.40, y), (0.88, y)]);
            },
            Glyph::Search => { p.arc(-0.18, -0.18, 0.62, 0.0, TAU); p.line(&[(0.27, 0.27), (0.84, 0.84)]); }
            Glyph::Person => {
                p.arc(0.0, -0.42, 0.40, 0.0, TAU);
                p.curve((-0.78, 0.82), (-0.78, 0.10), (0.78, 0.10), (0.78, 0.82));
                p.line(&[(0.78, 0.82), (-0.78, 0.82)]);
            }
            Glyph::Bulb => {
                p.arc(0.0, -0.34, 0.60, 0.75 * PI, 2.25 * PI);
                p.curve((0.42, 0.08), (0.24, 0.30), (0.26, 0.36), (0.24, 0.52));
                p.curve((-0.42, 0.08), (-0.24, 0.30), (-0.26, 0.36), (-0.24, 0.52));
                p.line(&[(-0.24, 0.52), (0.24, 0.52)]);
                p.line(&[(-0.22, 0.74), (0.22, 0.74)]);
                p.line(&[(-0.10, 0.94), (0.10, 0.94)]);
            }
            Glyph::Bag => {
                p.poly(&[(-0.74, -0.44), (0.74, -0.44), (0.74, 0.90), (-0.74, 0.90)], 0.18);
                p.arc(0.0, -0.50, 0.34, PI, TAU);
            }
            Glyph::Up => { p.line(&[(0.0, 0.86), (0.0, -0.80)]); p.line(&[(-0.66, -0.16), (0.0, -0.82), (0.66, -0.16)]); }
            Glyph::Photo => { p.poly(&[(-0.94, -0.76), (0.94, -0.76), (0.94, 0.76), (-0.94, 0.76)], 0.30); p.line(&[(-0.90, 0.52), (-0.36, -0.06), (0.10, 0.42), (0.40, 0.12), (0.92, 0.60)]); p.arc(0.42, -0.30, 0.13, 0.0, TAU); }
            Glyph::Reply => { p.line(&[(-0.24, -0.72), (-0.86, -0.12), (-0.24, 0.48)]); p.line(&[(-0.84, -0.12), (0.24, -0.12)]); p.curve((0.24, -0.12), (0.68, -0.12), (0.86, 0.20), (0.86, 0.72)); }
            Glyph::Copy => { p.poly(&[(-0.40, -0.40), (0.86, -0.40), (0.86, 0.90), (-0.40, 0.90)], 0.26); p.line(&[(-0.62, 0.44), (-0.70, 0.44)]); p.curve((-0.62, 0.44), (-0.84, 0.44), (-0.86, 0.30), (-0.86, 0.20)); p.line(&[(-0.86, 0.20), (-0.86, -0.64)]); p.curve((-0.86, -0.64), (-0.86, -0.82), (-0.78, -0.90), (-0.60, -0.90)); p.line(&[(-0.60, -0.90), (0.16, -0.90)]); p.curve((0.16, -0.90), (0.32, -0.90), (0.40, -0.80), (0.40, -0.62)); }
            Glyph::Bin => { p.line(&[(-0.78, -0.56), (0.78, -0.56)]); p.line(&[(-0.60, -0.56), (-0.50, 0.70)]); p.curve((-0.50, 0.70), (-0.48, 0.90), (-0.40, 0.94), (-0.26, 0.94)); p.line(&[(-0.26, 0.94), (0.26, 0.94)]); p.curve((0.26, 0.94), (0.40, 0.94), (0.48, 0.90), (0.50, 0.70)); p.line(&[(0.50, 0.70), (0.60, -0.56)]); p.line(&[(-0.30, -0.58), (-0.22, -0.90), (0.22, -0.90), (0.30, -0.58)]); }
            Glyph::One => p.line(&[(-0.30, -0.48), (0.08, -0.76), (0.08, 0.76)]),
            Glyph::Pause => for x in [-0.44, 0.44] { p.rect(x - 0.17, -0.74, x + 0.17, 0.74); },
            Glyph::Prev | Glyph::Next => {
                let s = if self == Glyph::Next { 1.0 } else { -1.0 };
                p.line(&[(s * -0.72, -0.62), (s * 0.44, 0.0), (s * -0.72, 0.62), (s * -0.72, -0.62)]);
                let (a, b) = (s * 0.60, s * 0.74);
                p.rect(a.min(b), -0.62, a.max(b), 0.62);
            }
        }
        p.0
    }
}

#[derive(Default)]
struct Pen(Vec<[f32; 4]>);
impl Pen {
    fn line(&mut self, v: &[(f32, f32)]) { for w in v.windows(2) { self.0.push([w[0].0, w[0].1, w[1].0, w[1].1]); } }
    fn arc(&mut self, x: f32, y: f32, r: f32, a: f32, b: f32) {
        let n = ((b - a).abs() / TAU * 40.0).ceil().max(3.0) as usize;
        let v: Vec<_> = (0..=n).map(|i| { let t = a + (b - a) * i as f32 / n as f32; (x + r * t.cos(), y + r * t.sin()) }).collect();
        self.line(&v);
    }
    fn curve(&mut self, a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) {
        let v: Vec<_> = (0..=12).map(|i| {
            let t = i as f32 / 12.0; let u = 1.0 - t;
            let f = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
            (f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1))
        }).collect();
        self.line(&v);
    }
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) { self.line(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)]); }
    fn poly(&mut self, v: &[(f32, f32)], r: f32) {
        let n = v.len();
        let toward = |a: (f32, f32), b: (f32, f32)| { let (x, y) = (b.0 - a.0, b.1 - a.1); let l = x.hypot(y); (a.0 + x / l * r, a.1 + y / l * r) };
        for i in 0..n {
            let (prev, cur, next) = (v[(i + n - 1) % n], v[i], v[(i + 1) % n]);
            let (a, b) = (toward(cur, prev), toward(cur, next));
            self.curve(a, cur, cur, b);
            self.line(&[b, toward(next, cur)]);
        }
    }
}
