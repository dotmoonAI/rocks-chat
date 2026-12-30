use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub struct Spring { pub x: f32, pub v: f32, pub to: f32, pub response: f32, pub damping: f32 }

impl Spring {
    pub const fn new(x: f32, response: f32, damping: f32) -> Self { Self { x, v: 0.0, to: x, response, damping } }
    pub const fn morph(x: f32) -> Self { Self::new(x, 0.30, 0.80) }
    pub const fn press(x: f32) -> Self { Self::new(x, 0.26, 0.72) }
    pub const fn knob(x: f32) -> Self { Self::new(x, 0.28, 0.90) }

    pub fn step(&mut self, dt: f32) -> f32 {
        let w = TAU / self.response;
        let z = self.damping.min(0.9999);
        let wd = w * (1.0 - z * z).sqrt();
        let (a, b) = (self.x - self.to, (self.v + z * w * (self.x - self.to)) / wd);
        let (s, c) = (wd * dt).sin_cos();
        let e = (-z * w * dt).exp();
        self.x = self.to + e * (a * c + b * s);
        self.v = e * ((b * wd - z * w * a) * c - (a * wd + z * w * b) * s);
        self.x
    }
    pub fn settled(&self) -> bool { (self.x - self.to).abs() < 1e-3 && self.v.abs() < 1e-2 }
}
